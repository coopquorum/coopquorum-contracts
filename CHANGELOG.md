# Changelog

All notable changes to this repo are recorded here. The format follows Keep a Changelog.

## [Unreleased]

### Added

- M0: Cargo workspace with Rust 1.100.0 pinned, soroban-sdk 30, CI (fmt, clippy, tests, wasm build, size budgets, coverage, cargo audit, gitleaks), Apache-2.0 licence, code of conduct, complete `SPEC.md`.
- `coopquorum-types`: `Config`, `Proposal`, `ProposalKind`, statuses, the pass rule and constants.
- `treasury`: dues, proposals (payment, add or remove member, change config), one-member-one-vote, SMS relay voting with phone-hash registration and nonces, execution with delay and expiry window, cancellation, and views.
- `scripts/deploy-testnet.sh` writes `deployments/testnet.json`.
- M1: event snapshot tests (`contracts/treasury/tests/events/*.json`) for every call, plus a check that each event in `SPEC.md` has a snapshot.
- M1: demo treasury deployed to testnet and smoke-tested end to end; see `docs/TESTNET.md`.
- M4: `docs/THREAT_MODEL.md`, the one threat model for all CoopQuorum repos: relay compromise, SIM swap, committee capture, other threats, and ten open problems each linked to an issue.

### Changed

- `SPEC.md`: events without data are documented as carrying an empty map, which is what the SDK emits.
