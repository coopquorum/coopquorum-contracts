# coopquorum-contracts specification

The public surface of this repo. Change this file first, in its own commit, then the code, then the tests. Never renumber an error code or change an event's fields after a version is tagged.

Seeded from the CoopQuorum project plan on 2026-11-28. Milestone M0 expands it with the exact types, storage keys and error codes; later milestones keep it in step with the code.

## Contracts (`coopquorum-contracts`)



### `treasury`

| Function | Auth | Errors | Event |
| --- | --- | --- | --- |
| `__constructor(asset, founders: Vec<Address>, quorum_bps: u32, approval_bps: u32, voting_secs: u64, delay_secs: u64)` | none | `InvalidConfig` | |
| `pay_dues(member, amount)` | member | `NotMember`, `InvalidAmount` | `dues_paid {member} amount` |
| `propose(member, kind: ProposalKind, description_hash: BytesN<32>) -> id` | member | `NotMember`, `TooManyOpenProposals` | `proposed {id, proposer} kind` |
| `vote(member, id, support: bool)` | member | `NotMember`, `ProposalNotFound`, `VotingClosed`, `AlreadyVoted` | `voted {id, member} support` |
| `vote_by_relay(relay, member, id, support, sms_nonce: u64)` | registered relay, with the member's prior on-chain registration of their phone hash | `NotRelay`, `NotRegisteredForSms`, `ReplayedNonce`, plus all `vote` errors | `voted {id, member} support` with `via_sms: true` |
| `execute(id)` | anyone | `NotPassed`, `DelayNotElapsed`, `AlreadyExecuted`, `InsufficientFunds` | `executed {id}` and `paid {to} amount` for payments |
| `cancel(member, id)` | proposer, before voting ends | `NotProposer`, `VotingClosed` | `cancelled {id}` |
| `proposal(id)`, `members()`, `balance()` | view | | |

`ProposalKind` is `Payment { to, amount }`, `AddMember(Address)`, `RemoveMember(Address)` or `ChangeConfig(Config)`. Members are capped at 500 (`MAX_MEMBERS`). Passing requires turnout ≥ quorum and yes votes ≥ approval share of votes cast.

SMS relay safety: a member registers `phone_hash` on chain once from their own wallet (or at an in-person onboarding where the committee's wallet sponsors the transaction and the member signs). The relay can only cast that member's vote, once per proposal, with an increasing nonce; it can never move money.
