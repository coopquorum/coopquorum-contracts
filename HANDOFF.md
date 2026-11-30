# Handoff

The state of this repo for whoever works on it next, human or agent. Rewrite this file at the end of every working session; do not append a diary. Keep it under one screen.

Last updated: 2026-11-30

## Status

M0 is merged. M1 is done on branch `m1-events-and-deploy`: event snapshots, plus a demo treasury on testnet that was smoke-tested end to end (dues, proposal, votes, execution, an SMS relay vote and a rejected replay). See `docs/TESTNET.md`.

## Done in the last session

- Event snapshot tests: `contracts/treasury/src/test_events.rs` writes and checks `contracts/treasury/tests/events/*.json`. Another test requires a snapshot for every event in `SPEC.md`.
- `SPEC.md`: events with no data are documented as an empty map, which is what the SDK emits.
- Testnet treasury `CD7Q44I7BD4OEF3VL5HI23CD4V54VBESI6Y5FZZ6DRU7QGJ4IPGVSRLU`, recorded in `deployments/testnet.json` and `docs/TESTNET.md`.

## In progress

- Nothing in this repo. The web app (M2) reads this treasury; the SMS bot (M3) will use the relay identity.

## Next step

Merge the M1 pull request. Then the starter issues in `docs/PROJECT_PLAN.md` can be opened (M4).

## Open questions

- Licence: Apache-2.0 is in place; the organization owner confirms it.
- Contact for the code of conduct, which currently points to the organization profile (organization owner).

## Things that will bite you

- On this Windows machine, prefix cargo with `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu` (the msvc toolchain has no working cargo), and use `CARGO_BUILD_JOBS=2`.
- A Rust integration test under `tests/*.rs` makes the GNU linker build the contract as a host DLL, which fails with "export ordinal too large". Put host tests in `src/` as `#[cfg(test)]` modules.
- soroban-sdk 30 needs Stellar CLI 30+. The CLI installed system-wide is 28.1 (other projects use it); install 30.x side by side.
- The testnet identities (`coopquorum-deployer`, `-founder-1..3`, `-relay`) are only in the local `stellar keys` store of the machine that deployed. Testnet resets wipe the contract; redeploy with `scripts/deploy-testnet.sh`.
- `getEvents` scans 10,000 ledgers per request; reading 7 days of history needs about 12 pages.

## Do not change without asking

- The repo and organization names.
- Commit identity: EthTobi only (`294755310+EthTobi@users.noreply.github.com`).
