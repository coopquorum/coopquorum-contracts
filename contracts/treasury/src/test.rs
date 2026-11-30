//! Unit tests for the treasury. One success test per function and one test per
//! error it can return, asserting the exact error code from `SPEC.md`.
extern crate std;

use crate::{Error, Treasury, TreasuryClient};
use coopquorum_types::{
    Config, ProposalKind, ProposalState, ProposalStatus, EXECUTION_WINDOW_SECS, MAX_FOUNDERS,
    MAX_MEMBERS, MAX_OPEN_PROPOSALS, MIN_VOTING_SECS,
};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _, MockAuth, MockAuthInvoke},
    token::{StellarAssetClient, TokenClient},
    vec, Address, BytesN, Env, IntoVal, Vec,
};

const T0: u64 = 1_700_000_000;
const VOTING: u64 = 2 * 86_400;
const DELAY: u64 = 86_400;
const UNIT: i128 = 10_000_000;

struct Setup {
    env: Env,
    treasury: TreasuryClient<'static>,
    token: TokenClient<'static>,
    sac: StellarAssetClient<'static>,
    members: std::vec::Vec<Address>,
}

impl Setup {
    /// A treasury with `n` founders, quorum 50%, approval 60%, each founder
    /// holding 1_000 units of the asset.
    fn new(n: u32) -> Self {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().set_timestamp(T0);
        let issuer = Address::generate(&env);
        let asset = env.register_stellar_asset_contract_v2(issuer);
        let sac = StellarAssetClient::new(&env, &asset.address());
        let token = TokenClient::new(&env, &asset.address());
        let members: std::vec::Vec<Address> = (0..n).map(|_| Address::generate(&env)).collect();
        let mut founders = Vec::new(&env);
        for m in &members {
            founders.push_back(m.clone());
            sac.mint(m, &(1_000 * UNIT));
        }
        let id = env.register(
            Treasury,
            (asset.address(), founders, 5_000u32, 6_000u32, VOTING, DELAY),
        );
        let treasury = TreasuryClient::new(&env, &id);
        Setup {
            env,
            treasury,
            token,
            sac,
            members,
        }
    }

    fn m(&self, i: usize) -> Address {
        self.members[i].clone()
    }

    fn hash(&self, byte: u8) -> BytesN<32> {
        BytesN::from_array(&self.env, &[byte; 32])
    }

    fn propose(&self, i: usize, kind: ProposalKind) -> u64 {
        self.treasury.propose(&self.m(i), &kind, &self.hash(1))
    }

    fn fund(&self, amount: i128) {
        self.treasury.pay_dues(&self.m(0), &amount);
    }

    fn advance(&self, secs: u64) {
        let now = self.env.ledger().timestamp();
        self.env.ledger().set_timestamp(now + secs);
    }

    /// Votes yes from members `0..yes` and no from the next `no` members.
    fn votes(&self, id: u64, yes: usize, no: usize) {
        for i in 0..yes {
            self.treasury.vote(&self.m(i), &id, &true);
        }
        for i in yes..yes + no {
            self.treasury.vote(&self.m(i), &id, &false);
        }
    }

    /// Runs a proposal from member 0 through a unanimous vote and execution.
    fn pass(&self, kind: ProposalKind) -> u64 {
        let id = self.propose(0, kind);
        self.votes(id, self.members.len(), 0);
        self.advance(VOTING + DELAY);
        self.treasury.execute(&id);
        id
    }

    fn config(&self) -> Config {
        self.treasury.config()
    }
}

fn err<T, E>(r: Result<Result<T, E>, Result<Error, soroban_sdk::InvokeError>>) -> Error
where
    T: core::fmt::Debug,
    E: core::fmt::Debug,
{
    match r {
        Err(Ok(e)) => e,
        other => panic!("expected a contract error, got {other:?}"),
    }
}

// ---- constructor -----------------------------------------------------------

#[test]
fn constructor_stores_founders_asset_and_config() {
    let s = Setup::new(3);
    assert_eq!(s.treasury.members().len(), 3);
    for m in &s.members {
        assert!(s.treasury.is_member(m));
    }
    assert_eq!(s.treasury.asset(), s.token.address);
    assert_eq!(
        s.config(),
        Config {
            quorum_bps: 5_000,
            approval_bps: 6_000,
            voting_secs: VOTING,
            delay_secs: DELAY,
            relay: None,
        }
    );
    assert_eq!(s.treasury.next_proposal_id(), 0);
    assert_eq!(s.treasury.balance(), 0);
}

fn register_with(env: &Env, founders: Vec<Address>, quorum: u32, approval: u32, voting: u64) {
    let asset = Address::generate(env);
    env.register(Treasury, (asset, founders, quorum, approval, voting, 0u64));
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn constructor_rejects_no_founders() {
    let env = Env::default();
    register_with(&env, Vec::new(&env), 5_000, 6_000, VOTING);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn constructor_rejects_duplicate_founders() {
    let env = Env::default();
    let a = Address::generate(&env);
    register_with(&env, vec![&env, a.clone(), a], 5_000, 6_000, VOTING);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn constructor_rejects_too_many_founders() {
    let env = Env::default();
    let mut founders = Vec::new(&env);
    for _ in 0..=MAX_FOUNDERS {
        founders.push_back(Address::generate(&env));
    }
    register_with(&env, founders, 5_000, 6_000, VOTING);
}

#[test]
fn constructor_with_max_founders_fits_network_limits() {
    // The test host enforces the per-transaction footprint and write-entry
    // limits, so this fails if MAX_FOUNDERS is set too high.
    let env = Env::default();
    let mut founders = Vec::new(&env);
    for _ in 0..MAX_FOUNDERS {
        founders.push_back(Address::generate(&env));
    }
    let asset = Address::generate(&env);
    let id = env.register(
        Treasury,
        (asset, founders, 5_000u32, 6_000u32, VOTING, 0u64),
    );
    assert_eq!(TreasuryClient::new(&env, &id).members().len(), MAX_FOUNDERS);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn constructor_rejects_approval_at_half() {
    let env = Env::default();
    let founders = vec![&env, Address::generate(&env)];
    register_with(&env, founders, 5_000, 5_000, VOTING);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn constructor_rejects_short_voting_period() {
    let env = Env::default();
    let founders = vec![&env, Address::generate(&env)];
    register_with(&env, founders, 5_000, 6_000, MIN_VOTING_SECS - 1);
}

// ---- dues ------------------------------------------------------------------

#[test]
fn pay_dues_moves_funds_and_records_total() {
    let s = Setup::new(2);
    s.treasury.pay_dues(&s.m(0), &(10 * UNIT));
    s.treasury.pay_dues(&s.m(0), &(5 * UNIT));
    assert_eq!(s.treasury.dues_paid(&s.m(0)), 15 * UNIT);
    assert_eq!(s.treasury.dues_paid(&s.m(1)), 0);
    assert_eq!(s.treasury.balance(), 15 * UNIT);
    assert_eq!(s.token.balance(&s.m(0)), 985 * UNIT);
}

#[test]
fn pay_dues_rejects_non_member() {
    let s = Setup::new(1);
    let outsider = Address::generate(&s.env);
    s.sac.mint(&outsider, &UNIT);
    assert_eq!(
        err(s.treasury.try_pay_dues(&outsider, &UNIT)),
        Error::NotMember
    );
}

#[test]
fn pay_dues_rejects_zero_and_negative() {
    let s = Setup::new(1);
    assert_eq!(
        err(s.treasury.try_pay_dues(&s.m(0), &0)),
        Error::InvalidAmount
    );
    assert_eq!(
        err(s.treasury.try_pay_dues(&s.m(0), &-1)),
        Error::InvalidAmount
    );
}

#[test]
fn pay_dues_requires_the_members_signature() {
    let s = Setup::new(2);
    s.env.mock_auths(&[MockAuth {
        address: &s.m(1),
        invoke: &MockAuthInvoke {
            contract: &s.treasury.address,
            fn_name: "pay_dues",
            args: (s.m(0), UNIT).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.treasury.try_pay_dues(&s.m(0), &UNIT).is_err());
}

// ---- propose ---------------------------------------------------------------

#[test]
fn propose_stores_a_snapshot_of_config_and_members() {
    let s = Setup::new(4);
    let to = Address::generate(&s.env);
    let id = s.propose(1, ProposalKind::Payment(to.clone(), UNIT));
    assert_eq!(id, 0);
    let p = s.treasury.proposal(&id);
    assert_eq!(p.proposer, s.m(1));
    assert_eq!(p.kind, ProposalKind::Payment(to, UNIT));
    assert_eq!(p.description_hash, s.hash(1));
    assert_eq!(p.created_at, T0);
    assert_eq!(p.voting_ends_at, T0 + VOTING);
    assert_eq!(p.executable_at, T0 + VOTING + DELAY);
    assert_eq!(p.eligible, 4);
    assert_eq!((p.quorum_bps, p.approval_bps), (5_000, 6_000));
    assert_eq!((p.yes, p.no), (0, 0));
    assert_eq!(p.state, ProposalState::Open);
    assert_eq!(s.treasury.status(&id), ProposalStatus::Voting);
    assert_eq!(s.treasury.next_proposal_id(), 1);
}

#[test]
fn propose_rejects_non_member() {
    let s = Setup::new(1);
    let outsider = Address::generate(&s.env);
    let kind = ProposalKind::AddMember(outsider.clone());
    assert_eq!(
        err(s.treasury.try_propose(&outsider, &kind, &s.hash(1))),
        Error::NotMember
    );
}

#[test]
fn propose_caps_open_proposals_per_member() {
    let s = Setup::new(2);
    let to = Address::generate(&s.env);
    for _ in 0..MAX_OPEN_PROPOSALS {
        s.propose(0, ProposalKind::Payment(to.clone(), UNIT));
    }
    let kind = ProposalKind::Payment(to.clone(), UNIT);
    assert_eq!(
        err(s.treasury.try_propose(&s.m(0), &kind, &s.hash(1))),
        Error::TooManyOpenProposals
    );
    // Another member is not affected.
    s.propose(1, kind.clone());
    // Cancelling one frees a slot.
    s.treasury.cancel(&s.m(0), &0);
    s.propose(0, kind.clone());
    // Once voting ends, the slots free up.
    s.advance(VOTING);
    for _ in 0..MAX_OPEN_PROPOSALS {
        s.propose(0, kind.clone());
    }
}

#[test]
fn propose_runs_the_kind_checks() {
    let s = Setup::new(1);
    let cases = [
        (
            ProposalKind::Payment(Address::generate(&s.env), 0),
            Error::InvalidAmount,
        ),
        (ProposalKind::AddMember(s.m(0)), Error::AlreadyMember),
        (
            ProposalKind::RemoveMember(Address::generate(&s.env)),
            Error::TargetNotMember,
        ),
        (ProposalKind::RemoveMember(s.m(0)), Error::LastMember),
        (
            ProposalKind::ChangeConfig(Config {
                quorum_bps: 0,
                ..s.config()
            }),
            Error::InvalidConfig,
        ),
    ];
    for (kind, expected) in cases {
        assert_eq!(
            err(s.treasury.try_propose(&s.m(0), &kind, &s.hash(1))),
            expected
        );
    }
}

#[test]
fn propose_add_member_rejects_at_member_cap() {
    let s = Setup::new(1);
    // Reaching 500 members through 499 proposals would be slow; fill the
    // member list in storage directly, which is what the cap check reads.
    s.env.as_contract(&s.treasury.address, || {
        let mut members = crate::storage::members(&s.env);
        while members.len() < MAX_MEMBERS {
            members.push_back(Address::generate(&s.env));
        }
        crate::storage::set_members(&s.env, &members);
    });
    let kind = ProposalKind::AddMember(Address::generate(&s.env));
    assert_eq!(
        err(s.treasury.try_propose(&s.m(0), &kind, &s.hash(1))),
        Error::MemberLimitReached
    );
}

#[test]
fn propose_requires_the_members_signature() {
    let s = Setup::new(2);
    let kind = ProposalKind::AddMember(Address::generate(&s.env));
    s.env.mock_auths(&[MockAuth {
        address: &s.m(1),
        invoke: &MockAuthInvoke {
            contract: &s.treasury.address,
            fn_name: "propose",
            args: (s.m(0), kind.clone(), s.hash(1)).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.treasury.try_propose(&s.m(0), &kind, &s.hash(1)).is_err());
}

// ---- vote ------------------------------------------------------------------

#[test]
fn vote_counts_yes_and_no() {
    let s = Setup::new(3);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.votes(id, 2, 1);
    let p = s.treasury.proposal(&id);
    assert_eq!((p.yes, p.no), (2, 1));
    assert!(s.treasury.has_voted(&id, &s.m(2)));
}

#[test]
fn vote_errors() {
    let s = Setup::new(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    let outsider = Address::generate(&s.env);
    assert_eq!(
        err(s.treasury.try_vote(&outsider, &id, &true)),
        Error::NotMember
    );
    assert_eq!(
        err(s.treasury.try_vote(&s.m(0), &99, &true)),
        Error::ProposalNotFound
    );
    s.treasury.vote(&s.m(0), &id, &true);
    assert_eq!(
        err(s.treasury.try_vote(&s.m(0), &id, &false)),
        Error::AlreadyVoted
    );
    s.advance(VOTING);
    assert_eq!(
        err(s.treasury.try_vote(&s.m(1), &id, &true)),
        Error::VotingClosed
    );
}

#[test]
fn vote_one_second_before_the_end_counts() {
    let s = Setup::new(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.advance(VOTING - 1);
    s.treasury.vote(&s.m(1), &id, &true);
}

#[test]
fn vote_on_cancelled_proposal_is_closed() {
    let s = Setup::new(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.treasury.cancel(&s.m(0), &id);
    assert_eq!(
        err(s.treasury.try_vote(&s.m(1), &id, &true)),
        Error::VotingClosed
    );
}

#[test]
fn member_added_later_cannot_vote_on_older_proposals() {
    let s = Setup::new(2);
    let newcomer = Address::generate(&s.env);
    let add = s.propose(0, ProposalKind::AddMember(newcomer.clone()));
    s.votes(add, 2, 0);
    s.advance(VOTING - 10);
    // Proposal 1 is made before the newcomer joins and is still voting when
    // the AddMember proposal executes.
    let pending = s.propose(1, ProposalKind::Payment(Address::generate(&s.env), UNIT));
    s.advance(10 + DELAY);
    s.treasury.execute(&add);
    assert_eq!(s.treasury.status(&pending), ProposalStatus::Voting);
    assert_eq!(
        err(s.treasury.try_vote(&newcomer, &pending, &true)),
        Error::NotEligible
    );
    // Proposals made after joining are open to the newcomer.
    let later = s.propose(1, ProposalKind::Payment(Address::generate(&s.env), UNIT));
    s.treasury.vote(&newcomer, &later, &true);
}

#[test]
fn vote_requires_the_members_signature() {
    let s = Setup::new(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.env.mock_auths(&[MockAuth {
        address: &s.m(1),
        invoke: &MockAuthInvoke {
            contract: &s.treasury.address,
            fn_name: "vote",
            args: (s.m(0), id, true).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.treasury.try_vote(&s.m(0), &id, &true).is_err());
}

// ---- execute: every kind ---------------------------------------------------

#[test]
fn execute_payment_moves_exactly_the_amount() {
    let s = Setup::new(2);
    s.fund(100 * UNIT);
    let supplier = Address::generate(&s.env);
    let id = s.pass(ProposalKind::Payment(supplier.clone(), 40 * UNIT));
    assert_eq!(s.token.balance(&supplier), 40 * UNIT);
    assert_eq!(s.treasury.balance(), 60 * UNIT);
    assert_eq!(s.treasury.status(&id), ProposalStatus::Executed);
    // Conservation: members + treasury + supplier hold what was minted.
    let total: i128 = s.members.iter().map(|m| s.token.balance(m)).sum::<i128>()
        + s.treasury.balance()
        + s.token.balance(&supplier);
    assert_eq!(total, 2 * 1_000 * UNIT);
}

#[test]
fn execute_add_member() {
    let s = Setup::new(2);
    let newcomer = Address::generate(&s.env);
    s.pass(ProposalKind::AddMember(newcomer.clone()));
    assert!(s.treasury.is_member(&newcomer));
    assert_eq!(s.treasury.members().len(), 3);
}

#[test]
fn execute_remove_member_clears_their_phone() {
    let s = Setup::new(3);
    s.treasury.register_phone(&s.m(2), &s.hash(9));
    s.pass(ProposalKind::RemoveMember(s.m(2)));
    assert!(!s.treasury.is_member(&s.m(2)));
    assert_eq!(s.treasury.members().len(), 2);
    assert_eq!(s.treasury.phone_hash(&s.m(2)), None);
    assert_eq!(s.treasury.member_by_phone(&s.hash(9)), None);
}

#[test]
fn execute_change_config() {
    let s = Setup::new(2);
    let relay = Address::generate(&s.env);
    let new = Config {
        quorum_bps: 7_500,
        relay: Some(relay),
        ..s.config()
    };
    s.pass(ProposalKind::ChangeConfig(new.clone()));
    assert_eq!(s.config(), new);
}

#[test]
fn execute_uses_thresholds_snapshotted_at_propose_time() {
    let s = Setup::new(10);
    // Proposal A: 5 of 10 vote yes. Quorum 50% at propose time, so it passes
    // even though config is raised to 90% quorum before A is executed.
    let a = s.propose(1, ProposalKind::AddMember(Address::generate(&s.env)));
    s.votes(a, 5, 0);
    let strict = Config {
        quorum_bps: 9_000,
        ..s.config()
    };
    let c = s.propose(0, ProposalKind::ChangeConfig(strict));
    s.votes(c, 10, 0);
    s.advance(VOTING + DELAY);
    s.treasury.execute(&c);
    s.treasury.execute(&a);
}

// ---- execute: errors and edges --------------------------------------------

#[test]
fn execute_errors_across_the_timeline() {
    let s = Setup::new(2);
    assert_eq!(err(s.treasury.try_execute(&7)), Error::ProposalNotFound);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.votes(id, 2, 0);
    assert_eq!(err(s.treasury.try_execute(&id)), Error::VotingNotEnded);
    s.advance(VOTING);
    assert_eq!(s.treasury.status(&id), ProposalStatus::Passed);
    assert_eq!(err(s.treasury.try_execute(&id)), Error::DelayNotElapsed);
    s.advance(DELAY - 1);
    assert_eq!(err(s.treasury.try_execute(&id)), Error::DelayNotElapsed);
    s.advance(1);
    s.treasury.execute(&id);
    assert_eq!(err(s.treasury.try_execute(&id)), Error::AlreadyExecuted);
}

#[test]
fn execute_rejected_proposal_fails() {
    let s = Setup::new(4);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.votes(id, 1, 3);
    s.advance(VOTING + DELAY);
    assert_eq!(s.treasury.status(&id), ProposalStatus::Rejected);
    assert_eq!(err(s.treasury.try_execute(&id)), Error::NotPassed);
}

#[test]
fn quorum_exactly_at_threshold_passes_one_below_fails() {
    // 10 members, quorum 50%: 5 votes pass, 4 do not.
    let s = Setup::new(10);
    let at = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    let below = s.propose(1, ProposalKind::AddMember(Address::generate(&s.env)));
    s.votes(at, 5, 0);
    s.votes(below, 4, 0);
    s.advance(VOTING);
    assert_eq!(s.treasury.status(&at), ProposalStatus::Passed);
    assert_eq!(s.treasury.status(&below), ProposalStatus::Rejected);
}

#[test]
fn approval_exactly_at_threshold_passes_one_below_fails() {
    // approval 60%: 3 yes of 5 passes; 3 yes of 6 does not.
    let s = Setup::new(10);
    let at = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    let below = s.propose(1, ProposalKind::AddMember(Address::generate(&s.env)));
    s.votes(at, 3, 2);
    s.votes(below, 3, 3);
    s.advance(VOTING);
    assert_eq!(s.treasury.status(&at), ProposalStatus::Passed);
    assert_eq!(s.treasury.status(&below), ProposalStatus::Rejected);
}

#[test]
fn execute_after_the_window_is_expired() {
    let s = Setup::new(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.votes(id, 2, 0);
    s.advance(VOTING + DELAY + EXECUTION_WINDOW_SECS - 1);
    assert_eq!(s.treasury.status(&id), ProposalStatus::Passed);
    s.advance(1);
    assert_eq!(s.treasury.status(&id), ProposalStatus::Expired);
    assert_eq!(err(s.treasury.try_execute(&id)), Error::ProposalExpired);
}

#[test]
fn execute_payment_without_funds_fails_and_can_retry() {
    let s = Setup::new(2);
    let to = Address::generate(&s.env);
    let id = s.propose(0, ProposalKind::Payment(to.clone(), 50 * UNIT));
    s.votes(id, 2, 0);
    s.advance(VOTING + DELAY);
    assert_eq!(err(s.treasury.try_execute(&id)), Error::InsufficientFunds);
    s.fund(50 * UNIT);
    s.treasury.execute(&id);
    assert_eq!(s.token.balance(&to), 50 * UNIT);
}

#[test]
fn execute_rechecks_the_kind_against_current_state() {
    let s = Setup::new(2);
    let newcomer = Address::generate(&s.env);
    let first = s.propose(0, ProposalKind::AddMember(newcomer.clone()));
    let second = s.propose(1, ProposalKind::AddMember(newcomer));
    s.votes(first, 2, 0);
    s.votes(second, 2, 0);
    s.advance(VOTING + DELAY);
    s.treasury.execute(&first);
    assert_eq!(err(s.treasury.try_execute(&second)), Error::AlreadyMember);
}

#[test]
fn execute_cancelled_proposal_fails() {
    let s = Setup::new(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.treasury.cancel(&s.m(0), &id);
    s.advance(VOTING + DELAY);
    assert_eq!(err(s.treasury.try_execute(&id)), Error::ProposalCancelled);
}

// ---- cancel ----------------------------------------------------------------

#[test]
fn cancel_by_proposer() {
    let s = Setup::new(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.treasury.cancel(&s.m(0), &id);
    assert_eq!(s.treasury.status(&id), ProposalStatus::Cancelled);
}

#[test]
fn cancel_errors() {
    let s = Setup::new(2);
    assert_eq!(
        err(s.treasury.try_cancel(&s.m(0), &5)),
        Error::ProposalNotFound
    );
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    assert_eq!(err(s.treasury.try_cancel(&s.m(1), &id)), Error::NotProposer);
    s.treasury.cancel(&s.m(0), &id);
    assert_eq!(
        err(s.treasury.try_cancel(&s.m(0), &id)),
        Error::ProposalCancelled
    );
    let late = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.advance(VOTING);
    assert_eq!(
        err(s.treasury.try_cancel(&s.m(0), &late)),
        Error::VotingClosed
    );
}

#[test]
fn cancel_requires_the_proposers_signature() {
    let s = Setup::new(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.env.mock_auths(&[MockAuth {
        address: &s.m(1),
        invoke: &MockAuthInvoke {
            contract: &s.treasury.address,
            fn_name: "cancel",
            args: (s.m(0), id).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.treasury.try_cancel(&s.m(0), &id).is_err());
}

// ---- phone registration ----------------------------------------------------

#[test]
fn register_and_replace_phone() {
    let s = Setup::new(2);
    s.treasury.register_phone(&s.m(0), &s.hash(1));
    assert_eq!(s.treasury.phone_hash(&s.m(0)), Some(s.hash(1)));
    assert_eq!(s.treasury.member_by_phone(&s.hash(1)), Some(s.m(0)));
    s.treasury.register_phone(&s.m(0), &s.hash(2));
    assert_eq!(s.treasury.member_by_phone(&s.hash(1)), None);
    assert_eq!(s.treasury.member_by_phone(&s.hash(2)), Some(s.m(0)));
    // Registering the same hash again is a no-op, not an error.
    s.treasury.register_phone(&s.m(0), &s.hash(2));
}

#[test]
fn register_phone_errors() {
    let s = Setup::new(2);
    let outsider = Address::generate(&s.env);
    assert_eq!(
        err(s.treasury.try_register_phone(&outsider, &s.hash(1))),
        Error::NotMember
    );
    s.treasury.register_phone(&s.m(0), &s.hash(1));
    assert_eq!(
        err(s.treasury.try_register_phone(&s.m(1), &s.hash(1))),
        Error::PhoneAlreadyRegistered
    );
}

#[test]
fn unregister_phone() {
    let s = Setup::new(1);
    assert_eq!(
        err(s.treasury.try_unregister_phone(&s.m(0))),
        Error::NotRegisteredForSms
    );
    s.treasury.register_phone(&s.m(0), &s.hash(1));
    s.treasury.unregister_phone(&s.m(0));
    assert_eq!(s.treasury.phone_hash(&s.m(0)), None);
    assert_eq!(s.treasury.member_by_phone(&s.hash(1)), None);
    let outsider = Address::generate(&s.env);
    assert_eq!(
        err(s.treasury.try_unregister_phone(&outsider)),
        Error::NotMember
    );
}

#[test]
fn register_phone_requires_the_members_signature() {
    let s = Setup::new(2);
    s.env.mock_auths(&[MockAuth {
        address: &s.m(1),
        invoke: &MockAuthInvoke {
            contract: &s.treasury.address,
            fn_name: "register_phone",
            args: (s.m(0), s.hash(1)).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.treasury.try_register_phone(&s.m(0), &s.hash(1)).is_err());
}

// ---- SMS relay -------------------------------------------------------------

fn with_relay(n: u32) -> (Setup, Address) {
    let s = Setup::new(n);
    let relay = Address::generate(&s.env);
    s.pass(ProposalKind::ChangeConfig(Config {
        relay: Some(relay.clone()),
        ..s.config()
    }));
    for i in 0..n as usize {
        s.treasury.register_phone(&s.m(i), &s.hash(100 + i as u8));
    }
    (s, relay)
}

#[test]
fn relay_vote_is_recorded() {
    let (s, relay) = with_relay(3);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.treasury.vote_by_relay(&relay, &s.m(1), &id, &true, &1);
    assert!(s.treasury.has_voted(&id, &s.m(1)));
    assert_eq!(s.treasury.proposal(&id).yes, 1);
    assert_eq!(s.treasury.sms_nonce(&s.m(1)), 1);
}

#[test]
fn relay_cannot_vote_twice_for_a_member() {
    let (s, relay) = with_relay(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.treasury.vote_by_relay(&relay, &s.m(1), &id, &true, &1);
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&relay, &s.m(1), &id, &false, &2)),
        Error::AlreadyVoted
    );
    // Nor after the member voted directly.
    s.treasury.vote(&s.m(0), &id, &true);
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&relay, &s.m(0), &id, &true, &3)),
        Error::AlreadyVoted
    );
}

#[test]
fn relay_replayed_nonce_is_rejected() {
    let (s, relay) = with_relay(2);
    let a = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    let b = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    s.treasury.vote_by_relay(&relay, &s.m(1), &a, &true, &5);
    for nonce in [5u64, 4, 0] {
        assert_eq!(
            err(s
                .treasury
                .try_vote_by_relay(&relay, &s.m(1), &b, &true, &nonce)),
            Error::ReplayedNonce
        );
    }
    s.treasury.vote_by_relay(&relay, &s.m(1), &b, &true, &6);
}

#[test]
fn relay_errors() {
    let (s, relay) = with_relay(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    let impostor = Address::generate(&s.env);
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&impostor, &s.m(1), &id, &true, &1)),
        Error::NotRelay
    );
    s.treasury.unregister_phone(&s.m(1));
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&relay, &s.m(1), &id, &true, &1)),
        Error::NotRegisteredForSms
    );
    let outsider = Address::generate(&s.env);
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&relay, &outsider, &id, &true, &1)),
        Error::NotMember
    );
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&relay, &s.m(0), &99, &true, &1)),
        Error::ProposalNotFound
    );
    s.advance(VOTING);
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&relay, &s.m(0), &id, &true, &1)),
        Error::VotingClosed
    );
}

#[test]
fn no_relay_configured_means_not_relay() {
    let s = Setup::new(2);
    s.treasury.register_phone(&s.m(1), &s.hash(1));
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    let anyone = Address::generate(&s.env);
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&anyone, &s.m(1), &id, &true, &1)),
        Error::NotRelay
    );
}

#[test]
fn relay_requires_the_relays_signature() {
    let (s, relay) = with_relay(2);
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    // The member signing is not enough: the relay itself must authorise.
    s.env.mock_auths(&[MockAuth {
        address: &s.m(1),
        invoke: &MockAuthInvoke {
            contract: &s.treasury.address,
            fn_name: "vote_by_relay",
            args: (relay.clone(), s.m(1), id, true, 1u64).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s
        .treasury
        .try_vote_by_relay(&relay, &s.m(1), &id, &true, &1)
        .is_err());
}

#[test]
fn voted_out_relay_loses_access() {
    let (s, relay) = with_relay(2);
    s.pass(ProposalKind::ChangeConfig(Config {
        relay: None,
        ..s.config()
    }));
    let id = s.propose(0, ProposalKind::AddMember(Address::generate(&s.env)));
    assert_eq!(
        err(s
            .treasury
            .try_vote_by_relay(&relay, &s.m(1), &id, &true, &1)),
        Error::NotRelay
    );
}

// ---- views -----------------------------------------------------------------

#[test]
fn views_for_unknown_proposal() {
    let s = Setup::new(1);
    assert_eq!(err(s.treasury.try_proposal(&0)), Error::ProposalNotFound);
    assert_eq!(err(s.treasury.try_status(&0)), Error::ProposalNotFound);
    assert!(!s.treasury.has_voted(&0, &s.m(0)));
    assert_eq!(s.treasury.sms_nonce(&s.m(0)), 0);
}
