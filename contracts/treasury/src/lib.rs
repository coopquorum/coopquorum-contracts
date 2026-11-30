//! CoopQuorum treasury: one co-operative's funds in one Stellar asset.
//!
//! Members pay dues, propose spending or membership and config changes, vote
//! one-member-one-vote (directly or through the SMS relay), and anyone can
//! execute a proposal that passed once its delay has elapsed. `SPEC.md` is
//! the source of truth for every rule here.
#![no_std]

mod events;
mod storage;

use coopquorum_types::{
    Config, MemberInfo, Proposal, ProposalKind, ProposalState, ProposalStatus,
    EXECUTION_WINDOW_SECS, MAX_FOUNDERS, MAX_MEMBERS, MAX_OPEN_PROPOSALS,
};
use soroban_sdk::{
    contract, contracterror, contractimpl, panic_with_error, token, Address, BytesN, Env, Vec,
};

pub use coopquorum_types as types;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidConfig = 1,
    NotMember = 2,
    InvalidAmount = 3,
    TooManyOpenProposals = 4,
    ProposalNotFound = 5,
    VotingClosed = 6,
    AlreadyVoted = 7,
    NotRelay = 8,
    NotRegisteredForSms = 9,
    ReplayedNonce = 10,
    NotPassed = 11,
    DelayNotElapsed = 12,
    AlreadyExecuted = 13,
    InsufficientFunds = 14,
    NotProposer = 15,
    AlreadyMember = 16,
    TargetNotMember = 17,
    MemberLimitReached = 18,
    LastMember = 19,
    NotEligible = 20,
    VotingNotEnded = 21,
    ProposalExpired = 22,
    ProposalCancelled = 23,
    PhoneAlreadyRegistered = 24,
}

#[contract]
pub struct Treasury;

#[contractimpl]
impl Treasury {
    pub fn __constructor(
        env: Env,
        asset: Address,
        founders: Vec<Address>,
        quorum_bps: u32,
        approval_bps: u32,
        voting_secs: u64,
        delay_secs: u64,
    ) {
        let config = Config {
            quorum_bps,
            approval_bps,
            voting_secs,
            delay_secs,
            relay: None,
        };
        if !config.is_valid() || founders.is_empty() || founders.len() > MAX_FOUNDERS {
            panic_with_error!(&env, Error::InvalidConfig);
        }
        let mut members = Vec::new(&env);
        for founder in founders.iter() {
            if members.contains(&founder) {
                panic_with_error!(&env, Error::InvalidConfig);
            }
            storage::set_member(&env, &founder, &MemberInfo { since_proposal: 0 });
            members.push_back(founder);
        }
        storage::set_members(&env, &members);
        storage::set_asset(&env, &asset);
        storage::set_config(&env, &config);
        storage::set_next_id(&env, 0);
        storage::bump_instance(&env);
    }

    // ---- dues -------------------------------------------------------------

    pub fn pay_dues(env: Env, member: Address, amount: i128) -> Result<(), Error> {
        member.require_auth();
        storage::bump_instance(&env);
        require_member(&env, &member)?;
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        token::Client::new(&env, &storage::asset(&env)).transfer(
            &member,
            env.current_contract_address(),
            &amount,
        );
        let total = storage::dues(&env, &member)
            .checked_add(amount)
            .ok_or(Error::InvalidAmount)?;
        storage::set_dues(&env, &member, total);
        events::dues_paid(&env, member, amount);
        Ok(())
    }

    // ---- proposals --------------------------------------------------------

    pub fn propose(
        env: Env,
        member: Address,
        kind: ProposalKind,
        description_hash: BytesN<32>,
    ) -> Result<u64, Error> {
        member.require_auth();
        storage::bump_instance(&env);
        require_member(&env, &member)?;
        check_kind(&env, &kind, false)?;

        let now = env.ledger().timestamp();
        let open = prune_open(&env, &member, now);
        if open.len() >= MAX_OPEN_PROPOSALS {
            return Err(Error::TooManyOpenProposals);
        }

        let config = storage::config(&env);
        let id = storage::next_id(&env);
        let voting_ends_at = now + config.voting_secs;
        let proposal = Proposal {
            id,
            proposer: member.clone(),
            kind: kind.clone(),
            description_hash,
            created_at: now,
            voting_ends_at,
            executable_at: voting_ends_at + config.delay_secs,
            eligible: storage::members(&env).len(),
            quorum_bps: config.quorum_bps,
            approval_bps: config.approval_bps,
            yes: 0,
            no: 0,
            state: ProposalState::Open,
        };
        storage::set_proposal(&env, &proposal);
        storage::set_next_id(&env, id + 1);
        let mut open = open;
        open.push_back(id);
        storage::set_open(&env, &member, &open);
        events::proposed(&env, id, member, kind);
        Ok(id)
    }

    pub fn vote(env: Env, member: Address, id: u64, support: bool) -> Result<(), Error> {
        member.require_auth();
        storage::bump_instance(&env);
        cast_vote(&env, &member, id, support, false)
    }

    pub fn cancel(env: Env, member: Address, id: u64) -> Result<(), Error> {
        member.require_auth();
        storage::bump_instance(&env);
        let mut proposal = storage::proposal(&env, id).ok_or(Error::ProposalNotFound)?;
        if proposal.proposer != member {
            return Err(Error::NotProposer);
        }
        match proposal.state {
            ProposalState::Cancelled => return Err(Error::ProposalCancelled),
            ProposalState::Executed => return Err(Error::AlreadyExecuted),
            ProposalState::Open => {}
        }
        if env.ledger().timestamp() >= proposal.voting_ends_at {
            return Err(Error::VotingClosed);
        }
        proposal.state = ProposalState::Cancelled;
        storage::set_proposal(&env, &proposal);
        remove_open(&env, &member, id);
        events::cancelled(&env, id);
        Ok(())
    }

    pub fn execute(env: Env, id: u64) -> Result<(), Error> {
        storage::bump_instance(&env);
        let mut proposal = storage::proposal(&env, id).ok_or(Error::ProposalNotFound)?;
        match status_of(&env, &proposal) {
            ProposalStatus::Passed => {}
            ProposalStatus::Voting => return Err(Error::VotingNotEnded),
            ProposalStatus::Rejected => return Err(Error::NotPassed),
            ProposalStatus::Expired => return Err(Error::ProposalExpired),
            ProposalStatus::Executed => return Err(Error::AlreadyExecuted),
            ProposalStatus::Cancelled => return Err(Error::ProposalCancelled),
        }
        if env.ledger().timestamp() < proposal.executable_at {
            return Err(Error::DelayNotElapsed);
        }
        check_kind(&env, &proposal.kind, true)?;

        proposal.state = ProposalState::Executed;
        storage::set_proposal(&env, &proposal);
        remove_open(&env, &proposal.proposer, id);
        events::executed(&env, id);

        match proposal.kind {
            ProposalKind::Payment(to, amount) => {
                token::Client::new(&env, &storage::asset(&env)).transfer(
                    &env.current_contract_address(),
                    &to,
                    &amount,
                );
                events::paid(&env, to, id, amount);
            }
            ProposalKind::AddMember(member) => {
                let mut members = storage::members(&env);
                members.push_back(member.clone());
                storage::set_members(&env, &members);
                storage::set_member(
                    &env,
                    &member,
                    &MemberInfo {
                        since_proposal: storage::next_id(&env),
                    },
                );
                events::member_added(&env, member, id);
            }
            ProposalKind::RemoveMember(member) => {
                let mut members = storage::members(&env);
                if let Some(index) = members.first_index_of(&member) {
                    members.remove(index);
                }
                storage::set_members(&env, &members);
                storage::remove_member(&env, &member);
                storage::remove_open(&env, &member);
                if let Some(hash) = storage::phone(&env, &member) {
                    storage::remove_phone(&env, &member, &hash);
                }
                events::member_removed(&env, member, id);
            }
            ProposalKind::ChangeConfig(config) => {
                storage::set_config(&env, &config);
                events::config_changed(&env, id, config);
            }
        }
        Ok(())
    }

    // ---- SMS --------------------------------------------------------------

    pub fn register_phone(env: Env, member: Address, phone_hash: BytesN<32>) -> Result<(), Error> {
        member.require_auth();
        storage::bump_instance(&env);
        require_member(&env, &member)?;
        if let Some(owner) = storage::phone_owner(&env, &phone_hash) {
            if owner != member {
                return Err(Error::PhoneAlreadyRegistered);
            }
        }
        if let Some(old) = storage::phone(&env, &member) {
            storage::remove_phone(&env, &member, &old);
        }
        storage::set_phone(&env, &member, &phone_hash);
        events::phone_registered(&env, member);
        Ok(())
    }

    pub fn unregister_phone(env: Env, member: Address) -> Result<(), Error> {
        member.require_auth();
        storage::bump_instance(&env);
        require_member(&env, &member)?;
        let hash = storage::phone(&env, &member).ok_or(Error::NotRegisteredForSms)?;
        storage::remove_phone(&env, &member, &hash);
        events::phone_unregistered(&env, member);
        Ok(())
    }

    pub fn vote_by_relay(
        env: Env,
        relay: Address,
        member: Address,
        id: u64,
        support: bool,
        sms_nonce: u64,
    ) -> Result<(), Error> {
        relay.require_auth();
        storage::bump_instance(&env);
        if storage::config(&env).relay != Some(relay) {
            return Err(Error::NotRelay);
        }
        require_member(&env, &member)?;
        if storage::phone(&env, &member).is_none() {
            return Err(Error::NotRegisteredForSms);
        }
        if sms_nonce <= storage::sms_nonce(&env, &member) {
            return Err(Error::ReplayedNonce);
        }
        storage::set_sms_nonce(&env, &member, sms_nonce);
        cast_vote(&env, &member, id, support, true)
    }

    // ---- views ------------------------------------------------------------

    pub fn proposal(env: Env, id: u64) -> Result<Proposal, Error> {
        storage::proposal(&env, id).ok_or(Error::ProposalNotFound)
    }

    pub fn status(env: Env, id: u64) -> Result<ProposalStatus, Error> {
        let proposal = storage::proposal(&env, id).ok_or(Error::ProposalNotFound)?;
        Ok(status_of(&env, &proposal))
    }

    pub fn has_voted(env: Env, id: u64, member: Address) -> bool {
        storage::vote(&env, id, &member).is_some()
    }

    pub fn members(env: Env) -> Vec<Address> {
        storage::members(&env)
    }

    pub fn is_member(env: Env, member: Address) -> bool {
        storage::member(&env, &member).is_some()
    }

    pub fn config(env: Env) -> Config {
        storage::config(&env)
    }

    pub fn asset(env: Env) -> Address {
        storage::asset(&env)
    }

    pub fn balance(env: Env) -> i128 {
        token::Client::new(&env, &storage::asset(&env)).balance(&env.current_contract_address())
    }

    pub fn dues_paid(env: Env, member: Address) -> i128 {
        storage::dues(&env, &member)
    }

    pub fn phone_hash(env: Env, member: Address) -> Option<BytesN<32>> {
        storage::phone(&env, &member)
    }

    pub fn member_by_phone(env: Env, phone_hash: BytesN<32>) -> Option<Address> {
        storage::phone_owner(&env, &phone_hash)
    }

    pub fn sms_nonce(env: Env, member: Address) -> u64 {
        storage::sms_nonce(&env, &member)
    }

    pub fn next_proposal_id(env: Env) -> u64 {
        storage::next_id(&env)
    }
}

fn require_member(env: &Env, member: &Address) -> Result<MemberInfo, Error> {
    storage::member(env, member).ok_or(Error::NotMember)
}

/// The kind checks table in `SPEC.md`. `at_execute` adds the balance check.
fn check_kind(env: &Env, kind: &ProposalKind, at_execute: bool) -> Result<(), Error> {
    match kind {
        ProposalKind::Payment(_, amount) => {
            if *amount <= 0 {
                return Err(Error::InvalidAmount);
            }
            if at_execute {
                let balance = token::Client::new(env, &storage::asset(env))
                    .balance(&env.current_contract_address());
                if balance < *amount {
                    return Err(Error::InsufficientFunds);
                }
            }
        }
        ProposalKind::AddMember(member) => {
            if storage::member(env, member).is_some() {
                return Err(Error::AlreadyMember);
            }
            if storage::members(env).len() >= MAX_MEMBERS {
                return Err(Error::MemberLimitReached);
            }
        }
        ProposalKind::RemoveMember(member) => {
            if storage::member(env, member).is_none() {
                return Err(Error::TargetNotMember);
            }
            if storage::members(env).len() <= 1 {
                return Err(Error::LastMember);
            }
        }
        ProposalKind::ChangeConfig(config) => {
            if !config.is_valid() {
                return Err(Error::InvalidConfig);
            }
        }
    }
    Ok(())
}

fn cast_vote(
    env: &Env,
    member: &Address,
    id: u64,
    support: bool,
    via_sms: bool,
) -> Result<(), Error> {
    let info = require_member(env, member)?;
    let mut proposal = storage::proposal(env, id).ok_or(Error::ProposalNotFound)?;
    if proposal.state != ProposalState::Open || env.ledger().timestamp() >= proposal.voting_ends_at
    {
        return Err(Error::VotingClosed);
    }
    if storage::vote(env, id, member).is_some() {
        return Err(Error::AlreadyVoted);
    }
    if info.since_proposal > id {
        return Err(Error::NotEligible);
    }
    if support {
        proposal.yes += 1;
    } else {
        proposal.no += 1;
    }
    storage::set_vote(env, id, member, support);
    storage::set_proposal(env, &proposal);
    events::voted(env, id, member.clone(), support, via_sms);
    Ok(())
}

fn status_of(env: &Env, proposal: &Proposal) -> ProposalStatus {
    match proposal.state {
        ProposalState::Executed => return ProposalStatus::Executed,
        ProposalState::Cancelled => return ProposalStatus::Cancelled,
        ProposalState::Open => {}
    }
    let now = env.ledger().timestamp();
    if now < proposal.voting_ends_at {
        ProposalStatus::Voting
    } else if !proposal.meets_pass_rule() {
        ProposalStatus::Rejected
    } else if now >= proposal.executable_at.saturating_add(EXECUTION_WINDOW_SECS) {
        ProposalStatus::Expired
    } else {
        ProposalStatus::Passed
    }
}

/// The member's open proposals with ended or no-longer-open ones dropped.
fn prune_open(env: &Env, member: &Address, now: u64) -> Vec<u64> {
    let mut kept = Vec::new(env);
    for id in storage::open(env, member).iter() {
        if let Some(p) = storage::proposal(env, id) {
            if p.state == ProposalState::Open && now < p.voting_ends_at {
                kept.push_back(id);
            }
        }
    }
    kept
}

fn remove_open(env: &Env, member: &Address, id: u64) {
    let mut open = storage::open(env, member);
    if let Some(index) = open.first_index_of(id) {
        open.remove(index);
        storage::set_open(env, member, &open);
    }
}

#[cfg(test)]
mod test;
#[cfg(test)]
mod test_events;
