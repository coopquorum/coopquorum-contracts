# Handoff

The state of this repo for whoever works on it next, human or agent. Rewrite this file at the end of every working session; do not append a diary. Keep it under one screen.

Last updated: 2026-12-06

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

Repo upkeep, spread out so the history grows steadily: security checks (Dependabot, dependency review, ClamAV scan) were added on 2026-12-17. Week of 2026-12-21: add a release workflow and tag `v0.1.0` (branch `chore/release-workflow`). Week of 2026-12-28: add `roadmap.md` (branch `docs/roadmap`). The release branch is prepared locally; before tagging, rename `## [Unreleased]` in CHANGELOG.md to `## [0.1.0] - <date>`, because the release workflow takes its notes from that section. The roadmap is written that week from the open issues.

Launch (Part B of `docs/standards/11-wave-launch.md`) is done as of 2026-12-06:

- **B1 identity:** pass. Rewritten history force-pushed on 2026-12-06 (all four repos, every commit EthTobi, no AI attribution lines). Backups stay in `../history-backup-2026-12-04/*.bundle`.
- **B2 branches:** pass (only `main` on GitHub).
- **B3 testnet:** pass. Treasury `CD7Q44I7…SRLU` answers read calls; README has the deployment table.
- **B4 live site:** pass, on GitHub Pages instead of Vercel (owner's choice, see coopquorum-web `docs/DECISIONS.md`): https://coopquorum.github.io/coopquorum-web/. `pages.yml` in coopquorum-web redeploys on every push to `main`.
- **B5 live check:** pass on 2026-12-06: overview, members, proposal 3 and the wallet chooser load live testnet data with no console errors. Descriptions and SMS sign-up show "unavailable" there because the SMS bot is not hosted.
- **B6 threat model:** pass (linked from README and SECURITY.md in all three repos).
- **B7 metadata:** pass; the GitHub homepage of all three repos is the live site.
- **B8 readiness:** READY at 100% on 2026-12-04; its only warning (homepage) is now fixed.
- **B9 issues:** 15 open per repo.
- **B11 answers:** `../drips-application-answers.txt`, complete (no [PENDING] lines).
- **B12:** next, the owner (EthTobi) applies at https://drips.network/wave: sign in as EthTobi, install the Drips GitHub App on the coopquorum organization, apply the three repos and paste the answers file, then set each issue's complexity after approval.

Still open after launch: host the SMS bot (needs Postgres; not Vercel or Pages) and point `NEXT_PUBLIC_API_URL` in `pages.yml` at it; Lighthouse performance below the 90 budget on some pages.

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
