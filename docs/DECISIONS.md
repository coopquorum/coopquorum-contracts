# Decisions

Architecture and product decisions for this repo, newest first. Add an entry whenever a choice is made that the PRD, SPEC or standards do not already settle. Never edit an old entry; if a decision changes, add a new entry that supersedes it.

## 2026-11-30: Audit exceptions

- Status: accepted
- Context: `cargo audit` reports RUSTSEC-2026-0387 (crypto-bigint 0.5.5) and RUSTSEC-2026-0620 (curve25519-dalek 4.1.3). Both are dependencies of `soroban-env-host` through soroban-sdk 30.0.0, the newest SDK. The patched versions are semver-breaking, so only an SDK release can move to them.
- Options: drop the audit job; ignore every advisory; ignore exactly these two IDs with reasons.
- Decision: Ignore exactly these two IDs in `.cargo/audit.toml`. Any other advisory still fails CI.
- Reason: `cargo tree -p treasury --target wasm32v1-none -e normal` shows neither crate in the contract wasm. They run only in the off-chain test host, so the deployed contract is not affected.
- Consequences: When soroban-sdk upgrades either crate, remove its ignore entry in the same pull request as the SDK bump. The weekly scheduled CI run surfaces any new advisory.

## 2026-11-30: Treasury rules not settled by the project plan

- Status: accepted
- Context: Writing the complete `SPEC.md` at M0 needed choices that the plan left open.
- Decision and reasons:
  - **Approval of at least 5_001 bps.** A strict majority, so a 50/50 tie never passes and two contradictory proposals cannot both pass.
  - **Thresholds are snapshotted on each proposal.** A `ChangeConfig` cannot change the outcome of proposals that are already open.
  - **Eligibility by `since_proposal`.** A member added while a proposal is open cannot vote on it. This keeps turnout honest, because the eligible count is fixed at propose time.
  - **`yes > 0` in the pass rule.** A proposal with no yes votes never passes, whatever the quorum.
  - **14-day execution window.** Without it, a passed payment would stay executable forever and could run months later, once funds arrived, after members had moved on.
  - **Relay set by vote.** `Config.relay` starts as `None` and changes only through `ChangeConfig`, so SMS voting is off until members turn it on, and they can vote out a compromised relay.
  - **At most 100 founders at deploy (`MAX_FOUNDERS`).** The constructor writes one entry per founder, and a test with 500 founders hit the network's limit of 200 write entries per transaction. Larger co-operatives add the rest through `AddMember` proposals. `constructor_with_max_founders_fits_network_limits` guards the cap.
  - **At most 3 open proposals per member.** This bounds per-member storage and spam.
  - **No admin and no upgrade function.** Every change goes through a vote. A new contract version means deploying a new treasury and passing a `Payment` to it.
  - **`Payment(to, amount)` tuple variant.** The Soroban SDK does not support named fields in contract enum variants.
  - **New error codes 16–24.** These cover cases the plan's error list did not name.
- Consequences: The web and SMS bot read `status(id)` rather than computing it themselves. `docs/THREAT_MODEL.md` (M4) must cover the relay and the phone-hash brute-force risk.

## 2026-11-30: Toolchain and dependency pins

- Status: accepted
- Decision: Rust 1.100.0 in `rust-toolchain.toml`, soroban-sdk 30.0.0, Stellar CLI 30.0.1 in CI (soroban-sdk 30 refuses to build under an older CLI). Every GitHub Action is pinned to a full commit SHA. gitleaks runs from its checksum-verified release binary instead of `gitleaks-action`, which needs a paid licence for organization repos.
- Reason: Pinning the exact compiler keeps wasm size budgets and clippy results reproducible.

## 2026-11-30: Licence

- Status: accepted, pending owner confirmation
- Decision: Apache-2.0, the default in the standards.
- Consequences: If the owner chooses another licence, replace `LICENSE` and the `license` field in `Cargo.toml` in one commit.

## 2026-11-28: Project and repo names

- Status: accepted
- Context: The first names proposed were already used on GitHub.
- Options: keep the original names; choose new names that are free.
- Decision: `coopquorum` for the organization and `coopquorum-contracts` for this repo.
- Reason: on 2026-11-28 no GitHub account, organization or repo used the name, and no Stellar Wave repo did.
- Consequences: re-check right before creating the organization; names can be taken at any time.
