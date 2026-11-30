# coopquorum-contracts specification

The public surface of this repo. Change this file first, in its own commit, then the code, then the tests. Never renumber an error code or change an event's fields after a version is tagged.

Seeded from the CoopQuorum project plan on 2026-11-28 and completed at milestone M0 on 2026-11-30 with the exact types, storage keys, error codes and events. Version: `0.1.0` (untagged; codes and events may still change until the first tag).

## Contracts

| Contract | Crate | Wasm |
| --- | --- | --- |
| `treasury` | `contracts/treasury` | `treasury.wasm` |

Shared types and constants live in `crates/types` (`coopquorum-types`).

## `treasury`

One deployed instance holds one co-operative's treasury in one Stellar asset. Members pay dues into it, propose spending or membership and config changes, vote one-member-one-vote, and anyone can execute a proposal that has passed, once its delay has elapsed.

### Functions

| Function | Auth | Errors | Events |
| --- | --- | --- | --- |
| `__constructor(asset: Address, founders: Vec<Address>, quorum_bps: u32, approval_bps: u32, voting_secs: u64, delay_secs: u64)` | none | `InvalidConfig` | none |
| `pay_dues(member: Address, amount: i128)` | `member` | `NotMember`, `InvalidAmount` | `dues_paid` |
| `propose(member: Address, kind: ProposalKind, description_hash: BytesN<32>) -> u64` | `member` | `NotMember`, `TooManyOpenProposals`, plus the kind checks below | `proposed` |
| `vote(member: Address, id: u64, support: bool)` | `member` | `NotMember`, `ProposalNotFound`, `VotingClosed`, `AlreadyVoted`, `NotEligible` | `voted` (`via_sms: false`) |
| `register_phone(member: Address, phone_hash: BytesN<32>)` | `member` | `NotMember`, `PhoneAlreadyRegistered` | `phone_registered` |
| `unregister_phone(member: Address)` | `member` | `NotMember`, `NotRegisteredForSms` | `phone_unregistered` |
| `vote_by_relay(relay: Address, member: Address, id: u64, support: bool, sms_nonce: u64)` | `relay` | `NotRelay`, `NotRegisteredForSms`, `ReplayedNonce`, plus every `vote` error | `voted` (`via_sms: true`) |
| `execute(id: u64)` | none (anyone) | `ProposalNotFound`, `ProposalCancelled`, `AlreadyExecuted`, `VotingNotEnded`, `NotPassed`, `DelayNotElapsed`, `ProposalExpired`, `InsufficientFunds`, plus the kind checks below | `executed`, and one of `paid`, `member_added`, `member_removed`, `config_changed` |
| `cancel(member: Address, id: u64)` | `member` | `ProposalNotFound`, `NotProposer`, `ProposalCancelled`, `VotingClosed` | `cancelled` |
| `proposal(id: u64) -> Proposal` | view | `ProposalNotFound` | |
| `status(id: u64) -> ProposalStatus` | view | `ProposalNotFound` | |
| `has_voted(id: u64, member: Address) -> bool` | view | | |
| `members() -> Vec<Address>` | view | | |
| `is_member(member: Address) -> bool` | view | | |
| `config() -> Config` | view | | |
| `asset() -> Address` | view | | |
| `balance() -> i128` | view: the treasury's balance of `asset` | | |
| `dues_paid(member: Address) -> i128` | view: cumulative dues, `0` if none | | |
| `phone_hash(member: Address) -> Option<BytesN<32>>` | view | | |
| `member_by_phone(phone_hash: BytesN<32>) -> Option<Address>` | view, used by the SMS bot | | |
| `sms_nonce(member: Address) -> u64` | view: the last nonce the relay used, `0` if none | | |
| `next_proposal_id() -> u64` | view | | |

There is no admin and no upgrade function. Every change to members or config goes through a proposal. To change the code, the co-operative deploys a new treasury and passes a `Payment` proposal that moves the funds to it (see `docs/DECISIONS.md`).

### Kind checks

`propose` checks the kind against the current state, and `execute` checks it again, because state can change while a proposal is open.

| Kind | Check | Error |
| --- | --- | --- |
| `Payment(to, amount)` | `amount > 0` | `InvalidAmount` |
| `Payment(to, amount)` | at execute only: `balance() >= amount` | `InsufficientFunds` |
| `AddMember(a)` | `a` is not a member | `AlreadyMember` |
| `AddMember(a)` | member count `< MAX_MEMBERS` | `MemberLimitReached` |
| `RemoveMember(a)` | `a` is a member | `TargetNotMember` |
| `RemoveMember(a)` | member count `> 1` | `LastMember` |
| `ChangeConfig(c)` | `c` passes the config rules | `InvalidConfig` |

### Types

```rust
pub struct Config {
    pub quorum_bps: u32,        // 1..=10_000: share of eligible members who must vote
    pub approval_bps: u32,      // 5_001..=10_000: share of votes cast that must be yes
    pub voting_secs: u64,       // MIN_VOTING_SECS..=MAX_VOTING_SECS
    pub delay_secs: u64,        // 0..=MAX_DELAY_SECS, between voting end and execution
    pub relay: Option<Address>, // the SMS relay allowed to call vote_by_relay; None at deploy
}

pub enum ProposalKind {
    Payment(Address, i128),     // (to, amount) in the asset's smallest unit
    AddMember(Address),
    RemoveMember(Address),
    ChangeConfig(Config),
}

pub enum ProposalState { Open, Executed, Cancelled }   // stored

pub enum ProposalStatus {                              // derived by status(id)
    Voting,    // state Open and now < voting_ends_at
    Rejected,  // voting ended and the pass rule failed
    Passed,    // voting ended, pass rule met, not executed, not expired
    Expired,   // passed but now >= executable_at + EXECUTION_WINDOW_SECS
    Executed,
    Cancelled,
}

pub struct Proposal {
    pub id: u64,
    pub proposer: Address,
    pub kind: ProposalKind,
    pub description_hash: BytesN<32>, // sha256 of the off-chain description document
    pub created_at: u64,              // ledger timestamp
    pub voting_ends_at: u64,          // created_at + config.voting_secs
    pub executable_at: u64,           // voting_ends_at + config.delay_secs
    pub eligible: u32,                // member count when proposed (turnout denominator)
    pub quorum_bps: u32,              // config snapshot at propose time
    pub approval_bps: u32,            // config snapshot at propose time
    pub yes: u32,
    pub no: u32,
    pub state: ProposalState,
}

pub struct MemberInfo {
    pub since_proposal: u64, // next_proposal_id when the member joined
}
```

The Rust SDK only supports tuple variants in contract enums, so the project plan's `Payment { to, amount }` is `Payment(to, amount)`.

### Rules

**Config.** `quorum_bps` is in `1..=10_000`. `approval_bps` is in `5_001..=10_000`, a strict majority, so that two contradictory proposals cannot both pass on a tie. `voting_secs` is in `MIN_VOTING_SECS..=MAX_VOTING_SECS`, and `delay_secs` is at most `MAX_DELAY_SECS`. Founders number `1..=MAX_FOUNDERS` with no duplicates. The founder cap is lower than `MAX_MEMBERS` because the constructor writes one ledger entry per founder, and a Soroban transaction may write at most 200 entries. Further members join through `AddMember` proposals. A constructor that breaks any of these rules fails with `InvalidConfig`, and so does a `ChangeConfig` proposal that breaks them.

**Eligibility.** A member may vote on proposal `id` only if `member.since_proposal <= id`. A member added after the proposal was made gets `NotEligible`, so the eligible count recorded on the proposal stays an upper bound on the number of voters. Founders have `since_proposal = 0`.

**Voting window.** Votes are accepted while `now < voting_ends_at`; after that the vote fails with `VotingClosed`. Each member votes once per proposal and cannot change the vote (`AlreadyVoted`). This applies whether the vote comes from the member or from the relay.

**Pass rule.** Let `cast = yes + no`. A proposal passes when all of the following hold:

- `cast * 10_000 >= quorum_bps * eligible` (turnout)
- `yes * 10_000 >= approval_bps * cast` (approval)
- `yes > 0`

The comparisons use `u64`, so nothing is rounded: a vote exactly at a threshold passes.

**Execution.** An `Open` proposal can be executed once `now >= executable_at` and while `now < executable_at + EXECUTION_WINDOW_SECS`. Before `voting_ends_at` the call fails with `VotingNotEnded`. Between the end of voting and the end of the delay it fails with `DelayNotElapsed`, and after the window with `ProposalExpired`. If the pass rule fails, the call fails with `NotPassed`. A proposal executes at most once (`AlreadyExecuted`). The pass rule uses the `quorum_bps` and `approval_bps` stored on the proposal, so a later config change does not change the outcome of proposals that are already open.

**Cancelling.** Only the proposer can cancel (`NotProposer`), and only while `now < voting_ends_at` (`VotingClosed`).

**Open-proposal cap.** A member can have at most `MAX_OPEN_PROPOSALS` proposals whose voting has not ended and which have not been cancelled. A further proposal fails with `TooManyOpenProposals`.

**Dues.** `pay_dues` transfers `amount` of the asset from `member` to the treasury and adds it to `dues_paid(member)`. Anyone can also transfer the asset to the treasury directly, and `balance()` counts it, but only `pay_dues` is recorded as dues.

**Removing a member.** Removing a member deletes their member record, their phone registration and their open-proposal list. Votes they already cast stay counted. Dues history is kept.

### SMS relay

1. A member links a phone by calling `register_phone` from their own wallet. At an in-person onboarding day, the committee's wallet can sponsor the transaction while the member signs. The contract stores only `phone_hash`, an opaque 32-byte value; `coopquorum-sms-bot/docs/API.md` defines how it is derived. A hash already linked to another member fails with `PhoneAlreadyRegistered`. Re-registering replaces the member's previous hash.
2. Members vote to trust a relay with a `ChangeConfig` proposal that sets `relay`. `relay` is `None` at deploy, so SMS voting is off until the members turn it on.
3. `vote_by_relay` requires the relay's authorisation and `relay == config.relay` (`NotRelay`). It also requires the member to have a registered phone (`NotRegisteredForSms`) and `sms_nonce` to be greater than the last nonce used for that member (`ReplayedNonce`). After that, every `vote` rule applies.
4. The relay can only cast votes. No function lets it move funds, propose, cancel or change config. If the relay is compromised, the members vote it out with `ChangeConfig`. Any member can also `unregister_phone` themselves at any time, for example after a SIM swap.

### Errors (`#[contracterror] enum Error`, `u32`)

| Code | Name | Meaning |
| --- | --- | --- |
| 1 | `InvalidConfig` | Config or founders break the config rules |
| 2 | `NotMember` | The acting address is not a member |
| 3 | `InvalidAmount` | Amount is zero or negative |
| 4 | `TooManyOpenProposals` | Proposer already has `MAX_OPEN_PROPOSALS` open |
| 5 | `ProposalNotFound` | No proposal with this id |
| 6 | `VotingClosed` | Voting period has ended |
| 7 | `AlreadyVoted` | Member already voted on this proposal |
| 8 | `NotRelay` | Caller is not the configured relay, or no relay is configured |
| 9 | `NotRegisteredForSms` | Member has no registered phone hash |
| 10 | `ReplayedNonce` | `sms_nonce` is not greater than the member's last nonce |
| 11 | `NotPassed` | Voting ended without meeting the pass rule |
| 12 | `DelayNotElapsed` | Voting ended but `executable_at` is not reached |
| 13 | `AlreadyExecuted` | Proposal was already executed |
| 14 | `InsufficientFunds` | Treasury balance is below the payment |
| 15 | `NotProposer` | Only the proposer can cancel |
| 16 | `AlreadyMember` | `AddMember` target is already a member |
| 17 | `TargetNotMember` | `RemoveMember` target is not a member |
| 18 | `MemberLimitReached` | Member count is at `MAX_MEMBERS` |
| 19 | `LastMember` | Removing would leave the treasury with no members |
| 20 | `NotEligible` | Member joined after the proposal was made |
| 21 | `VotingNotEnded` | Execute called while voting is still open |
| 22 | `ProposalExpired` | Execution window has passed |
| 23 | `ProposalCancelled` | Proposal was cancelled |
| 24 | `PhoneAlreadyRegistered` | Phone hash is linked to another member |

### Events

Each event is a `#[contractevent]`. The first topic is the event name as a `Symbol`, the fields marked topic follow it in order, and the remaining fields form the data map.

| Name | Topics | Data |
| --- | --- | --- |
| `dues_paid` | `member: Address` | `{ amount: i128 }` |
| `proposed` | `id: u64`, `proposer: Address` | `{ kind: ProposalKind }` |
| `voted` | `id: u64`, `member: Address` | `{ support: bool, via_sms: bool }` |
| `executed` | `id: u64` | `{}` (empty map) |
| `paid` | `to: Address` | `{ id: u64, amount: i128 }` |
| `member_added` | `member: Address` | `{ id: u64 }` |
| `member_removed` | `member: Address` | `{ id: u64 }` |
| `config_changed` | none besides the name | `{ id: u64, config: Config }` |
| `cancelled` | `id: u64` | `{}` (empty map) |
| `phone_registered` | `member: Address` | `{}` (empty map) |
| `phone_unregistered` | `member: Address` | `{}` (empty map) |

`executed` is emitted before the kind-specific event in the same call. The phone hash itself is never put in an event.

The exact events of each call are pinned by the snapshot files in `contracts/treasury/tests/events/`, which CI compares on every run. A change to this table must come with regenerated snapshots, and the diff of those files shows what indexers and the SMS bot will see differently.

### Constants (`coopquorum-types`)

| Name | Value |
| --- | --- |
| `MAX_MEMBERS` | `500` |
| `MAX_FOUNDERS` | `100` (founders at deploy) |
| `MAX_OPEN_PROPOSALS` | `3` per member |
| `MIN_VOTING_SECS` | `3_600` (1 hour) |
| `MAX_VOTING_SECS` | `2_592_000` (30 days) |
| `MAX_DELAY_SECS` | `604_800` (7 days) |
| `EXECUTION_WINDOW_SECS` | `1_209_600` (14 days) |
| `BPS_DENOMINATOR` | `10_000` |
| `DAY_IN_LEDGERS` | `17_280` |
| `INSTANCE_THRESHOLD` / `INSTANCE_EXTEND_TO` | `30` / `90` days in ledgers |
| `PERSISTENT_THRESHOLD` / `PERSISTENT_EXTEND_TO` | `30` / `90` days in ledgers |

### Storage

| Key (`DataKey`) | Storage | Value | Written by |
| --- | --- | --- | --- |
| `Asset` | instance | `Address` | constructor |
| `Config` | instance | `Config` | constructor, `execute` (`ChangeConfig`) |
| `NextProposalId` | instance | `u64` | `propose` |
| `Members` | persistent | `Vec<Address>` (at most `MAX_MEMBERS`) | constructor, `execute` |
| `Member(Address)` | persistent | `MemberInfo` | constructor, `execute` |
| `Proposal(u64)` | persistent | `Proposal` | `propose`, `vote*`, `execute`, `cancel` |
| `Vote(u64, Address)` | persistent | `bool` (support) | `vote*` |
| `Dues(Address)` | persistent | `i128` | `pay_dues` |
| `Phone(Address)` | persistent | `BytesN<32>` | `register_phone`, `unregister_phone`, `execute` |
| `PhoneOwner(BytesN<32>)` | persistent | `Address` | same as `Phone` |
| `SmsNonce(Address)` | persistent | `u64` | `vote_by_relay` |
| `Open(Address)` | persistent | `Vec<u64>` (at most `MAX_OPEN_PROPOSALS`) | `propose`, `cancel`, `execute` |

Every call extends the instance TTL. A persistent entry is extended whenever it is written, and also when it is read by `vote`, `execute` or `members`.
