//! Shared types and constants for the CoopQuorum contracts.
//!
//! Everything here is part of the public surface described in `SPEC.md`.
//! Changing a type's fields or a constant's value is a spec change: update
//! `SPEC.md` first, in its own commit.
#![no_std]

use soroban_sdk::{contracttype, Address, BytesN};

/// Ledgers per day at a 5-second close time.
pub const DAY_IN_LEDGERS: u32 = 17_280;
/// Extend the instance TTL once it falls below this many ledgers.
pub const INSTANCE_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
/// The instance TTL an extension sets.
pub const INSTANCE_EXTEND_TO: u32 = 90 * DAY_IN_LEDGERS;
/// Extend a persistent entry once its TTL falls below this many ledgers.
pub const PERSISTENT_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
/// The persistent TTL an extension sets.
pub const PERSISTENT_EXTEND_TO: u32 = 90 * DAY_IN_LEDGERS;

/// Most members one treasury can have; bounds every loop over members.
pub const MAX_MEMBERS: u32 = 500;
/// Most founders the constructor accepts. The constructor writes one entry
/// per founder and a transaction may write at most 200 entries, so the rest
/// of the members join through `AddMember` proposals.
pub const MAX_FOUNDERS: u32 = 100;
/// Most proposals one member can have open (voting not ended, not cancelled).
pub const MAX_OPEN_PROPOSALS: u32 = 3;
/// Shortest allowed voting period: 1 hour, so SMS voters have time to reply.
pub const MIN_VOTING_SECS: u64 = 3_600;
/// Longest allowed voting period: 30 days.
pub const MAX_VOTING_SECS: u64 = 30 * 86_400;
/// Longest allowed delay between the end of voting and execution: 7 days.
pub const MAX_DELAY_SECS: u64 = 7 * 86_400;
/// How long a passed proposal stays executable after its delay: 14 days.
pub const EXECUTION_WINDOW_SECS: u64 = 14 * 86_400;
/// Basis points in 100%.
pub const BPS_DENOMINATOR: u32 = 10_000;
/// Smallest allowed approval threshold: a strict majority of votes cast.
pub const MIN_APPROVAL_BPS: u32 = 5_001;

/// Governance settings. Changed only by a passed `ChangeConfig` proposal.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    /// Share of eligible members who must vote, in basis points (1..=10_000).
    pub quorum_bps: u32,
    /// Share of votes cast that must be yes, in basis points (5_001..=10_000).
    pub approval_bps: u32,
    /// Length of the voting period in seconds.
    pub voting_secs: u64,
    /// Seconds between the end of voting and the earliest execution.
    pub delay_secs: u64,
    /// The SMS relay allowed to call `vote_by_relay`; `None` turns SMS voting off.
    pub relay: Option<Address>,
}

impl Config {
    /// True when every field is within the bounds in `SPEC.md`.
    pub fn is_valid(&self) -> bool {
        (1..=BPS_DENOMINATOR).contains(&self.quorum_bps)
            && (MIN_APPROVAL_BPS..=BPS_DENOMINATOR).contains(&self.approval_bps)
            && (MIN_VOTING_SECS..=MAX_VOTING_SECS).contains(&self.voting_secs)
            && self.delay_secs <= MAX_DELAY_SECS
    }
}

/// What a proposal does when it is executed.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProposalKind {
    /// Pay `(to, amount)` from the treasury, in the asset's smallest unit.
    Payment(Address, i128),
    AddMember(Address),
    RemoveMember(Address),
    ChangeConfig(Config),
}

/// The stored lifecycle state of a proposal.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProposalState {
    Open,
    Executed,
    Cancelled,
}

/// The status `status(id)` derives from the stored state and the clock.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProposalStatus {
    Voting,
    Rejected,
    Passed,
    Expired,
    Executed,
    Cancelled,
}

/// A proposal and its running tally.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proposal {
    pub id: u64,
    pub proposer: Address,
    pub kind: ProposalKind,
    /// sha256 of the off-chain description document.
    pub description_hash: BytesN<32>,
    pub created_at: u64,
    pub voting_ends_at: u64,
    pub executable_at: u64,
    /// Member count when the proposal was made; the turnout denominator.
    pub eligible: u32,
    pub quorum_bps: u32,
    pub approval_bps: u32,
    pub yes: u32,
    pub no: u32,
    pub state: ProposalState,
}

impl Proposal {
    /// The pass rule from `SPEC.md`: turnout, approval and at least one yes.
    /// Exact integer comparisons, so a vote exactly at a threshold passes.
    pub fn meets_pass_rule(&self) -> bool {
        let yes = u64::from(self.yes);
        let cast = yes + u64::from(self.no);
        let denom = u64::from(BPS_DENOMINATOR);
        yes > 0
            && cast * denom >= u64::from(self.quorum_bps) * u64::from(self.eligible)
            && yes * denom >= u64::from(self.approval_bps) * cast
    }
}

/// Per-member record.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MemberInfo {
    /// `next_proposal_id` when the member joined. The member may vote on
    /// proposal `id` only if `since_proposal <= id`.
    pub since_proposal: u64,
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn config() -> Config {
        Config {
            quorum_bps: 5_000,
            approval_bps: 6_000,
            voting_secs: MIN_VOTING_SECS,
            delay_secs: 0,
            relay: None,
        }
    }

    fn proposal(env: &Env, eligible: u32, yes: u32, no: u32) -> Proposal {
        Proposal {
            id: 0,
            proposer: Address::generate(env),
            kind: ProposalKind::AddMember(Address::generate(env)),
            description_hash: BytesN::from_array(env, &[0; 32]),
            created_at: 0,
            voting_ends_at: 0,
            executable_at: 0,
            eligible,
            quorum_bps: 5_000,
            approval_bps: 6_000,
            yes,
            no,
            state: ProposalState::Open,
        }
    }

    #[test]
    fn config_bounds_are_inclusive() {
        let mut c = config();
        assert!(c.is_valid());
        c.quorum_bps = 1;
        c.approval_bps = MIN_APPROVAL_BPS;
        c.voting_secs = MAX_VOTING_SECS;
        c.delay_secs = MAX_DELAY_SECS;
        assert!(c.is_valid());
        c.quorum_bps = BPS_DENOMINATOR;
        c.approval_bps = BPS_DENOMINATOR;
        assert!(c.is_valid());
    }

    #[test]
    fn config_rejects_each_out_of_range_field() {
        let cases: [fn(&mut Config); 7] = [
            |c| c.quorum_bps = 0,
            |c| c.quorum_bps = BPS_DENOMINATOR + 1,
            |c| c.approval_bps = MIN_APPROVAL_BPS - 1,
            |c| c.approval_bps = BPS_DENOMINATOR + 1,
            |c| c.voting_secs = MIN_VOTING_SECS - 1,
            |c| c.voting_secs = MAX_VOTING_SECS + 1,
            |c| c.delay_secs = MAX_DELAY_SECS + 1,
        ];
        for break_it in cases {
            let mut c = config();
            break_it(&mut c);
            assert!(!c.is_valid(), "{c:?}");
        }
    }

    #[test]
    fn pass_rule_turnout_exactly_at_quorum_passes() {
        let env = Env::default();
        // 10 eligible, quorum 50%: 5 votes is exactly quorum.
        assert!(proposal(&env, 10, 5, 0).meets_pass_rule());
        assert!(!proposal(&env, 10, 4, 0).meets_pass_rule());
    }

    #[test]
    fn pass_rule_approval_exactly_at_threshold_passes() {
        let env = Env::default();
        // approval 60%: 3 of 5 is exactly 60%, 3 of 6 is 50%.
        assert!(proposal(&env, 10, 3, 2).meets_pass_rule());
        assert!(!proposal(&env, 10, 3, 3).meets_pass_rule());
    }

    #[test]
    fn pass_rule_needs_a_yes_vote() {
        let env = Env::default();
        let mut p = proposal(&env, 1, 0, 0);
        p.quorum_bps = 1;
        assert!(!p.meets_pass_rule());
        assert!(!proposal(&env, 10, 0, 10).meets_pass_rule());
    }

    #[test]
    fn pass_rule_does_not_overflow_at_the_member_cap() {
        let env = Env::default();
        let mut p = proposal(&env, MAX_MEMBERS, MAX_MEMBERS, 0);
        p.quorum_bps = BPS_DENOMINATOR;
        p.approval_bps = BPS_DENOMINATOR;
        assert!(p.meets_pass_rule());
    }
}
