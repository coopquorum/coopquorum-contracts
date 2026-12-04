# coopquorum-contracts

Part of **CoopQuorum**. Soroban smart contracts (Rust).

CoopQuorum is a shared treasury for farmer and worker co-operatives. Members pay dues into it and propose spending (seeds, equipment, transport). They vote one member, one vote, and the treasury pays out only when a proposal passes quorum. Members without smartphones vote by SMS through a bot. The bot can cast votes for registered members, but it can never move money.

## Status

- **M0 (bootstrap):** done. Workspace, pinned toolchain, CI, the full [`SPEC.md`](SPEC.md), licence and code of conduct.
- **M1 (contracts):** the `treasury` contract and its unit tests cover every proposal kind, the quorum and approval edges, delay, expiry, double votes and relay replay. Event snapshots in `contracts/treasury/tests/events/` pin every event the contract emits. A demo treasury runs on testnet; see [`docs/TESTNET.md`](docs/TESTNET.md).
- **M4 (Wave-ready):** done. [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md) for all CoopQuorum repos, and open Wave issues with complexity labels.

Unaudited. Testnet only. Do not use with real funds.

## Deployment (testnet)

| Contract | Id | Explorer | Deploy transaction | Ledger | Deployer |
| --- | --- | --- | --- | --- | --- |
| `treasury` | `CD7Q44I7BD4OEF3VL5HI23CD4V54VBESI6Y5FZZ6DRU7QGJ4IPGVSRLU` | [stellar.expert](https://stellar.expert/explorer/testnet/contract/CD7Q44I7BD4OEF3VL5HI23CD4V54VBESI6Y5FZZ6DRU7QGJ4IPGVSRLU) | [`27ae1b68…`](https://stellar.expert/explorer/testnet/tx/27ae1b685425afd518271c9fa9b1c62b891ab12633a0aed7da77557f0294fcc9) | 6005787 | `GDZ4VQTEV4M4OTTZPXSS2XAETXB6AYM3NHEG7AGPBAS3D63KPQOC4PE7` |

Deployed 2026-11-30 with 3 founders, quorum 50%, approval 60%, 1-hour voting and no delay (demo settings), holding testnet XLM. The machine-readable record is [`deployments/testnet.json`](deployments/testnet.json); the smoke run is in [`docs/TESTNET.md`](docs/TESTNET.md). Read its live state with:

```bash
stellar contract invoke --id CD7Q44I7BD4OEF3VL5HI23CD4V54VBESI6Y5FZZ6DRU7QGJ4IPGVSRLU --network testnet --source <any-identity> --send=no -- members
```

## Architecture

```mermaid
flowchart LR
  member([Member wallet]) -- "pay_dues / propose / vote" --> treasury
  web[coopquorum-web] -- "reads, builds transactions" --> treasury
  phone([Member phone]) -- "SMS: YES 12" --> bot[coopquorum-sms-bot]
  bot -- "vote_by_relay (votes only)" --> treasury
  treasury[(treasury contract)] -- "transfer on execute" --> supplier([Supplier])
  treasury <-- "transfer" --> asset[(Stellar asset contract)]
```

| Path | What it is |
| --- | --- |
| [`contracts/treasury`](contracts/treasury) | The treasury contract: dues, proposals, votes, execution, SMS relay |
| [`crates/types`](crates/types) | Shared types (`Config`, `Proposal`, `ProposalKind`), the pass rule, constants |
| [`scripts/deploy-testnet.sh`](scripts/deploy-testnet.sh) | Builds and deploys a treasury, then writes `deployments/testnet.json` |
| [`scripts/check-wasm-sizes.py`](scripts/check-wasm-sizes.py) | Fails when a wasm grows past its budget in `size-budgets.json` |

## Quick start

You need [Rust via rustup](https://rustup.rs) and the [Stellar CLI](https://developers.stellar.org/docs/tools/cli) 30.0 or newer (soroban-sdk 30 refuses to build with older CLIs). `rust-toolchain.toml` pins Rust 1.100.0 with the `wasm32v1-none` target, and rustup installs it on first use.

```bash
git clone https://github.com/coopquorum/coopquorum-contracts.git
cd coopquorum-contracts
cargo test                       # unit tests for types and treasury
stellar contract build           # builds target/wasm32v1-none/release/treasury.wasm
python3 scripts/check-wasm-sizes.py
```

The same checks that CI runs:

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
stellar contract build
```

Deploy your own treasury to testnet:

```bash
stellar keys generate deployer --network testnet --fund
ASSET=$(stellar contract id asset --asset native --network testnet)
scripts/deploy-testnet.sh deployer "$ASSET" "$(stellar keys address deployer)"
```

On Windows, if the msvc toolchain cannot find a linker, use the GNU host: `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu cargo test`.

## Documents

| Document | What it holds |
| --- | --- |
| [`SPEC.md`](SPEC.md) | Functions, errors, events, storage keys, rules. The source of truth. |
| [`docs/PRD.md`](docs/PRD.md) | What the product must do and for whom |
| [`docs/PROJECT_PLAN.md`](docs/PROJECT_PLAN.md) | Every repo, milestones, starter issues |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | How this repo fits into CoopQuorum |
| [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md) | What can go wrong with the money and the votes, and what limits it. The one threat model for all CoopQuorum repos |
| [`docs/DECISIONS.md`](docs/DECISIONS.md) | Dated decisions |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | How to pick an issue and open a pull request |
| [`AGENTS.md`](AGENTS.md) | Rules for anyone, human or agent, changing this repo |

## Other CoopQuorum repos

- [`coopquorum-web`](https://github.com/coopquorum/coopquorum-web): web front end (Next.js, TypeScript)
- [`coopquorum-sms-bot`](https://github.com/coopquorum/coopquorum-sms-bot): SMS voting relay (Fastify, PostgreSQL)

## Licence

[Apache-2.0](LICENSE)
