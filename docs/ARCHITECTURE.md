# Architecture: coopquorum-contracts

How this repo fits into CoopQuorum and how it is built inside. Update it in the same pull request as any change that adds a component, a dependency between repos, or a trust boundary.

## The project as a whole

```mermaid
flowchart LR
  subgraph Stellar testnet
    treasury[(coopquorum-contracts: treasury)]
    asset[(Stellar asset contract)]
  end
  web[coopquorum-web] -- "Stellar RPC: read, simulate, submit" --> treasury
  bot[coopquorum-sms-bot] -- "vote_by_relay, views" --> treasury
  gateway([SMS gateway]) -- webhook --> bot
  treasury -- transfer --> asset
  web -. "description documents (sha256 on chain)" .- storage[(off-chain storage)]
```

| Repo | What it is |
| --- | --- |
| [`coopquorum-contracts`](https://github.com/coopquorum/coopquorum-contracts) | Soroban smart contracts (Rust) |
| [`coopquorum-web`](https://github.com/coopquorum/coopquorum-web) | Web front end (Next.js, TypeScript) |
| [`coopquorum-sms-bot`](https://github.com/coopquorum/coopquorum-sms-bot) | TypeScript service (Fastify, PostgreSQL) |

This repo: **coopquorum-contracts** (Soroban smart contracts (Rust)).

## Inside this repo

Filled in at M0 from `SPEC.md`: one row per module or contract, with its path and responsibility.

| Component | Path | Responsibility |
| --- | --- | --- |
| `treasury` contract | `contracts/treasury/src/lib.rs` | Public functions; dues, proposals, voting, execution, SMS relay |
| Storage | `contracts/treasury/src/storage.rs` | `DataKey` and typed accessors; TTL extension |
| Events | `contracts/treasury/src/events.rs` | Every event in the `SPEC.md` table |
| Shared types | `crates/types/src/lib.rs` | `Config`, `Proposal`, `ProposalKind`, statuses, the pass rule, constants |

## Data flow

A payment, from dues to the supplier:

1. Members call `pay_dues`. The treasury pulls the asset from each member's account through the asset contract and adds the amount to `Dues(member)`.
2. A member calls `propose(Payment(supplier, amount), sha256(description))`. The proposal records a snapshot of the member count and the quorum and approval thresholds.
3. Members vote with `vote`. Members without smartphones reply to an SMS, and the bot calls `vote_by_relay` with an increasing nonce.
4. Once `voting_ends_at + delay_secs` is reached, anyone calls `execute`. The treasury re-checks the pass rule and its balance, then transfers `amount` to the supplier.

## Trust boundaries

| Boundary | What crosses it | How it is checked |
| --- | --- | --- |
| User wallet to contract | signed invocation | `require_auth` on the acting address |
| SMS relay to contract | `vote_by_relay` invocation | `require_auth` on the relay; relay must equal `config.relay`; member must have a registered phone hash; nonce must increase; a vote is the only effect |
| Contract to asset contract | `transfer` | The treasury authorises only transfers it makes itself, in `execute` (payments). `pay_dues` transfers need the member's authorisation. |
| Members to config | `ChangeConfig` proposal | Same pass rule and delay as a payment; no admin key exists |

## State

| Where | What is stored | Who can change it |
| --- | --- | --- |
| Instance storage | asset, config, next proposal id | constructor; `execute` (config) |
| Persistent storage | members, proposals, votes, dues, phone hashes, SMS nonces, open-proposal lists | members through their own calls; passed proposals through `execute`; the relay (votes and nonces only) |
| Asset contract | the treasury's balance | `pay_dues` (in), `execute` of a `Payment` (out) |

## External dependencies

| Dependency | Used for | What happens if it is down |
| --- | --- | --- |
| Stellar RPC (testnet) | reads, simulation, submission | Nobody can vote or execute until it is back. Funds stay in the contract, and a passed proposal can be executed later, within its 14-day window. |

## Deployment

Testnet only until the mainnet milestone. Contract ids are recorded in `deployments/testnet.json` in the contracts repo, and [`TESTNET.md`](TESTNET.md) describes the demo treasury and its smoke run.
