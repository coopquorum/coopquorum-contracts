# Handoff

The state of this repo for whoever works on it next, human or agent. Rewrite this file at the end of every working session; do not append a diary. Keep it under one screen.

Last updated: 2026-11-30

## Status

Current milestone: M0 done locally on branch `m0-bootstrap`; M1 contract code and unit tests are written, but the testnet deploy is not done.
The repo is not on GitHub yet: the `coopquorum` organization does not exist, and only a human can create it.

## Done in the last session

- `SPEC.md` completed: types, rules, 24 error codes, 11 events, constants, storage keys.
- Workspace (Rust 1.100.0, soroban-sdk 30.0.0), `coopquorum-types` and the full `treasury` contract with 51 unit tests, all passing.
- CI: fmt, clippy, tests, wasm build and size budget, coverage (90% gate), cargo audit, gitleaks. Every action is pinned to a SHA.
- LICENSE (Apache-2.0), CODE_OF_CONDUCT, README quick start, ARCHITECTURE, DECISIONS, CHANGELOG, `scripts/deploy-testnet.sh`.

## In progress

- Nothing half-done in the code.

## Next step

Create the GitHub organization `coopquorum` (owner: EthTobi). Then create the three repos, push `main` and `m0-bootstrap`, and open the M0 pull request and check that CI is green.

## Open questions

- Licence: Apache-2.0 is in place; the organization owner confirms it.
- Contact for the code of conduct, which currently points to the organization profile (organization owner).

## Things that will bite you

- On this Windows machine the msvc 1.100.0 toolchain has no working cargo. Prefix commands with `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu`.
- soroban-sdk 30 needs Stellar CLI 30+. The CLI installed on this machine is 28.1 (other projects use it), so a verified 30.0.1 binary was used from the session scratchpad. Install 30.x side by side before building.
- A first build needs several GB free; the C: drive was full on 2026-11-30.
- The event snapshot harness (`tests/events`) is not built yet. Add it in M1, together with a testnet run of `scripts/deploy-testnet.sh`.

## Do not change without asking

- The repo and organization names (checked as free on 2026-11-28).
- Commit identity: EthTobi only (`294755310+EthTobi@users.noreply.github.com`).
