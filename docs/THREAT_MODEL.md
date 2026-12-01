# Threat model: CoopQuorum

What can go wrong with a co-operative's money and votes, who could make it go wrong, and what stops them or limits the damage. It covers the whole system: the `treasury` contract (this repo), `coopquorum-sms-bot` and `coopquorum-web`. It is the one threat model for the project; the other repos link here.

Written at M4 (2026-12-01) against `SPEC.md` 0.1.0, `coopquorum-sms-bot/docs/API.md` and `coopquorum-web/docs/SCREENS.md`. Unaudited. Testnet only.

## Assets

| Asset | Where it lives | Why it matters |
| --- | --- | --- |
| The treasury balance | the treasury contract's balance of `asset` | The co-op's savings. Losing it is the worst outcome. |
| Votes and their outcome | `Proposal` and `Vote` entries | Votes decide payments, membership and the rules. A forged vote is as bad as a stolen payment if it tips the result. |
| Membership | `Members`, `Member(Address)` | Who may vote. Adding fake members or removing real ones changes every later vote. |
| The rules | `Config` | Quorum, approval, delays and the relay. Weakening them makes every other attack easier. |
| The relay key | `RELAY_SECRET_KEY` in the bot | Lets its holder vote for every member with a registered phone. |
| The phone-hash pepper | `PHONE_HASH_PEPPER` in the bot | Keeps members' phone numbers private. With it, anyone can recover numbers from on-chain hashes. |
| The onboarding token | `ONBOARDING_TOKEN`, held by the committee | Lets its holder compute phone hashes through the bot. |
| Members' wallet keys | members' wallets | Each key is one vote and that member's dues. |
| Proposal descriptions | the bot's description store | What members believe they are voting for. |

## Actors

| Actor | What they can do legitimately |
| --- | --- |
| Member | Pay dues, propose, vote (in the web app or by SMS), cancel their own open proposals, register or unregister their phone. |
| Committee | Runs onboarding days: holds the onboarding token and may sponsor members' registration transactions. Has no special power in the contract. |
| Relay operator | Runs the SMS bot and holds the relay key, the pepper and the database. |
| Anyone | Read everything on chain, execute a passed proposal, send funds to the treasury, read and add descriptions. |
| SMS gateway | Delivers members' SMS to the bot and the bot's replies to members. |
| Outside attacker | No access to start with. |

## Trust assumptions

1. **The contract code is correct.** There is no admin and no upgrade function, so a bug cannot be patched in place. Recovery means deploying a new treasury and moving the funds with a `Payment` proposal.
2. **A majority of active members is honest.** CoopQuorum is a voting system: a coalition that meets the quorum and approval thresholds decides, by design. It can slow a hostile majority down and make it visible, but it cannot stop one.
3. **The relay is trusted only to vote as members ask.** It is trusted with votes, never with funds: no function lets it propose, cancel, execute, pay or change the rules.
4. **The asset contract behaves.** The treasury holds a Stellar Asset Contract token. An issuer that can freeze or claw back (some stablecoins can) can take or lock the balance whatever the treasury does.
5. **Stellar and its RPC are available and honest.** A dishonest RPC can lie to the web app or the bot about state. It cannot forge signatures or change what the network accepts.
