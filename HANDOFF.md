# Handoff

The state of this repo for whoever works on it next, human or agent. Rewrite this file at the end of every working session; do not append a diary. Keep it under one screen.

Last updated: 2026-12-04

## Status

Owner account: EthTobi (`294755310+EthTobi@users.noreply.github.com`). Every commit uses this identity, with no AI co-author lines, and merges are done locally (`docs/standards/11-wave-launch.md`, Part A).

M0 to M4 are merged across the CoopQuorum repos: the roadmap in `docs/PROJECT_PLAN.md` is complete on testnet. This repo has 15 open Wave issues (#3 to #11 and #13 to #18), each labelled `wave` and a complexity (trivial 100, medium 150, high 200); about 40% are 100-point issues for newcomers.

## Done in the last session

- `docs/THREAT_MODEL.md`: assets, actors, trust assumptions, relay compromise, SIM swap and recycled numbers, committee capture, a table of other threats, and ten open problems, each linked to its issue.
- Labels `complexity: trivial|medium|high`, `security` and `wave` in all three repos.
- Issues follow `docs/standards/05-waves-and-issues.md` and the Drips guide on meaningful issues: summary with the why, exact files, steps, testable acceptance criteria, how to test, and a "Before you start" section (assignment first, `Closes #N`).

## In progress

- Nothing uncommitted.

## Next step

Launch (Part B of `docs/standards/11-wave-launch.md`), in progress on 2026-12-04:

- **B1 identity: rewritten locally, waiting for the owner.** History rewritten with `git filter-repo` (every commit EthTobi <294755310+EthTobi@users.noreply.github.com>, no Co-Authored-By or Generated-with lines; file contents identical to before). Backups: `../history-backup-2026-12-04/*.bundle`. The owner runs `../push-rewritten-history.ps1` (force-with-lease against the old `main`). Afterwards check the contributors page shows only EthTobi. Pull request descriptions were cleaned of attribution lines (done).
- **B2 branches:** pass (only `main` on GitHub).
- **B3 testnet:** pass. Treasury `CD7Q44I7…SRLU` answers read calls; README has the deployment table.
- **B4 Vercel:** waiting for the owner to run `npx vercel login`.
- **B5 live check:** after B4.
- **B6 threat model:** pass (linked from README and SECURITY.md in all three repos).
- **B7 metadata:** pass except the GitHub homepage, which is set to the live site after B4. Descriptions, topics, manifest links and `.gitignore` done.
- **B8 readiness:** READY, every check passing (score 100%), one warning: homepage pending B4.
- **B9 issues:** 15 open (05 asks for 15+; 11 says 8 to 12; kept at 15).
- **B11 answers:** `../drips-application-answers.txt`, live-site line pending B4.
- **B12:** after B4 and B5.

The local commits on `main` since the rewrite (README, SECURITY, metadata, this file) go up with the force push; do not push before it.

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
