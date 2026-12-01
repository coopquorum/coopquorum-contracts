# Handoff

The state of this repo for whoever works on it next, human or agent. Rewrite this file at the end of every working session; do not append a diary. Keep it under one screen.

Last updated: 2026-12-01

## Status

M0 to M3 are merged across the CoopQuorum repos. M4 (Wave-ready) is on branch `m4-threat-model`: `docs/THREAT_MODEL.md`, plus 26 issues across the three repos (contracts #3 to #11, web #6 to #13, sms-bot #5 to #13), each labelled `wave`, a complexity (trivial 100, medium 150, high 200) and, where it closes a threat-model gap, `security`.

## Done in the last session

- `docs/THREAT_MODEL.md`: assets, actors, trust assumptions, relay compromise, SIM swap and recycled numbers, committee capture, a table of other threats, and ten open problems, each linked to its issue.
- Labels `complexity: trivial|medium|high`, `security` and `wave` in all three repos.
- Issues follow `docs/standards/05-waves-and-issues.md` and the Drips guide on meaningful issues: summary with the why, exact files, steps, testable acceptance criteria, how to test, and a "Before you start" section (assignment first, `Closes #N`).

## In progress

- Nothing. The web and SMS bot repos link the threat model from their READMEs in their own M4 pull requests.

## Next step

Merge the M4 pull request. Then the organization owner applies to Drips Wave (`docs/standards/05-waves-and-issues.md`, "Before applying"). Contract issues #3 (wallet vote replaces an SMS vote) and #5 (stricter rule changes) are the highest-value security work.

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
