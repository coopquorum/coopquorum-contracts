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

## Relay compromise

**The attack.** Someone gets the relay key: they break into the bot's server, read its environment, or are the operator. They can then call `vote_by_relay` for any member with a registered phone. `phone_hash(member)` is public, so they know which members those are. `sms_nonce(member)` is public, so they know which nonce to use.

**What it can do:**
- Cast a vote, yes or no, for every phone-registered member who has not yet voted, on every proposal in its voting period.
- Do it the moment a proposal opens, before the members themselves vote. A vote cannot be changed (`AlreadyVoted`), so a member whose vote was forged first cannot override it, not even from their wallet.
- Vote NO, for every SMS member, on the `ChangeConfig` proposal that would remove it.

**What it cannot do:**
- Move funds, propose, cancel, execute or change the rules. No function accepts the relay for any of these.
- Vote for members without a registered phone, vote twice for one member on one proposal, or vote on proposals made before a member joined.
- Change votes members have already cast.

**What limits the damage:**
- Only phone-registered members can be impersonated. In a co-op where most members use wallets, forged votes cannot reach quorum or approval alone.
- Every forged vote is public: a `voted` event with `via_sms: true`. The web app marks SMS votes on each proposal, so members can see votes they did not send.
- `delay_secs` puts time between the end of voting and execution. A co-op that sets a delay gets time to notice before a payment leaves.
- Members can unregister their own phones (`unregister_phone`), which stops further forged votes for them. Members can replace the relay with a `ChangeConfig` proposal.

**What is missing.** Nothing stops a proposal that passed on forged votes once its delay has elapsed. Only its proposer can cancel it, and only while voting is open. Removing the relay takes at least one full voting period, during which it keeps voting. Members who vote only by SMS often have no wallet access to unregister themselves. See "Open problems" below.

**Operating the relay safely:**
- Keep the relay key only in the bot's secret store, never in files or logs (the bot never logs it).
- Fund the relay account with only enough for fees.
- Watch for `voted` events with `via_sms: true` that the bot's own `relay_votes` table has no record of: those were not cast by the bot.

## SIM swap, stolen phones and recycled numbers

**The attack.** Someone else controls a member's registered number, in one of three ways:
- They talk the carrier into moving the number to their SIM (a SIM swap).
- They take or borrow the member's phone.
- The member stops using the number, and the carrier gives it to a new customer. Carriers recycle inactive numbers, often after a few months.

The bot identifies a member only by the sender's number. Anyone with the number can therefore text `YES 12` or `NO 12` as that member.

**What it can do:**
- Cast that one member's vote on any open proposal they have not voted on yet.
- Read `BALANCE` and `LIST` (public information anyway).

**What it cannot do:**
- Vote for anyone else, vote twice, or change a vote the member already cast.
- Move funds or propose. Every action other than voting needs the member's wallet key, which the number does not give.
- Learn the phone number of any other member. The bot replies only to the sender, and on-chain hashes need the pepper to reverse.

**What limits the damage:**
- The bot accepts at most 10 messages an hour from one number, and stays silent after the 11th.
- The vote confirmation names the proposal and the choice, but it goes to whoever holds the number, so it does not warn the real member. The member usually finds out when they vote and are told "you already voted", or by seeing an SMS vote they did not send in the web app.
- **Recovery:**
  - The member, from their wallet, calls `unregister_phone`, which stops further votes from that number.
  - The member then registers a new number at an onboarding day. Re-registering replaces the old hash, so the old number stops working.
  - A forged vote that was already cast stays counted.

**What is missing.** The bot has no second factor: the number alone is the credential. Nothing expires an old registration, so a recycled number keeps a vote until someone unregisters it. See "Open problems".

## Committee capture

The committee has no special power in the contract, but it runs onboarding and often the relay too, and it is usually the most organised group in the co-op. "Capture" means the committee, or any coalition, using that position against the other members.

**Through operations:**
- **Holding members' keys.** Members without smartphones may have wallets that someone else set up and keeps. Whoever holds a member's key casts that member's votes and controls their dues. The contract cannot tell the difference. CoopQuorum assumes every member controls their own key; a co-op that keeps keys for members has given those votes to the keeper.
- **Linking the wrong phone.** `register_phone` needs the member's own signature, so the committee cannot link a phone without the member's wallet. At an onboarding day, though, the member signs on whatever device is in front of them. The web onboarding screen has the committee read the last four digits back to the member before they sign, so the member can check that it is their number.
- **Abusing the onboarding token.** Anyone with the token can turn any phone number into its phone hash, and `member_by_phone` then tells them whether that number belongs to a member, and to which address. That reveals members' identities. The bot limits phone-hash requests to 30 a minute per IP address and never logs numbers. The token is still one shared secret with no expiry.
- **Running the relay.** A committee that also operates the bot has the relay key: see "Relay compromise".

**Through votes.** A coalition that can meet quorum and approval decides, which is the point of voting. It can also use its majority to entrench itself:
- **Pay itself** with `Payment` proposals.
- **Change the membership.** It can remove dissenters with `RemoveMember`, or add allies with `AddMember`. New members cannot vote on proposals made before they joined (`NotEligible`), so adding members cannot change an open vote, but they vote on every later one.
- **Weaken the rules** with `ChangeConfig`, down to the floors in `SPEC.md`:
  - quorum 0.01%;
  - approval just over 50%;
  - voting for 1 hour;
  - no delay.

  Members far from a phone signal or a meeting cannot react within an hour.

**What limits it:**
- **It's all public.** Every proposal, vote, membership change and rule change is an event, and the web app shows them.
- **Open proposals keep their rules.** Each proposal stores the quorum and approval in force when it was made, so a rule change cannot alter how proposals that are already open are decided.
- **Delays help members.** `delay_secs`, when set, leaves time between a payment passing and leaving.
- **Members can leave with their own money.** Dues already paid are the treasury's, but a member's wallet balance is theirs.

**What is missing.** A rule change needs the same majority as a payment, with the same short minimum voting period. See "Open problems".

## Other threats

| Threat | What prevents or limits it | Gap |
| --- | --- | --- |
| Forged webhook: someone posts fake SMS to the bot | Twilio requests are signed (HMAC-SHA1 over the URL and fields); Africa's Talking requests must carry the callback token. Both are checked before anything is parsed. | The Africa's Talking token sits in a URL, so it is only as secret as that URL; it must be HTTPS only. |
| The same SMS delivered twice, or replayed | The provider's message id is stored once (unique per provider); a repeat is ignored. | |
| A relay transaction replayed | `sms_nonce` must increase for each member (`ReplayedNonce`); the bot takes nonces under a row lock and never reuses one. Checked on testnet (`coopquorum-sms-bot/docs/TESTNET.md`). | |
| Swapped description: the store serves different text for a proposal | The description is addressed by its sha256, which is on chain. The store refuses a write that does not hash to its address, and the web app re-hashes every description and refuses to show one that does not match. | |
| Filling the description store | Titles are at most 120 characters and bodies 20,000. | `PUT /descriptions` has no authentication and no rate limit, so anyone can fill the database with valid descriptions. |
| A compromised web host serves a malicious app | Every write is signed in the member's wallet, which shows the contract call before signing. | Few members read a contract call in a wallet. A malicious app could ask for a vote or payment the screen does not describe. Releases are not yet reproducible or pinned. |
| A dishonest RPC server | It cannot forge signatures, so it cannot cast votes or move funds. | It can show the web app or the bot false state, for example a wrong balance or status. Both trust one configured RPC URL. |
| Proposal spam | At most 3 open proposals per member (`MAX_OPEN_PROPOSALS`), and only members can propose. | |
| Archived state | Every write extends an entry's TTL to 90 days, and reads by `vote`, `execute` and `members` extend it too. | An entry untouched for 90 days, such as a quiet member's `Dues`, is archived and must be restored before it can be used. Nothing monitors TTLs. |
| The pepper leaks | It never leaves the bot and is never logged. | With the pepper and the public hashes, anyone can recover every member's phone number by trying all numbers. The pepper cannot be rotated without every member registering again. |
| The bot's database leaks | It holds phone hashes, member addresses, nonces and descriptions; no numbers and no message text. | Phone hashes tied to members are the same information as on chain, so the leak adds little unless the pepper leaks too. |
| The bot is down | Members can still vote in the web app. | Members who only have SMS cannot vote until it is back. |
| Vote privacy | | Votes are public on chain, including each member's choice. In a small co-op that can expose members to pressure. Secret ballots are out of scope for this version. |
| The asset issuer freezes or claws back | | Out of the treasury's control. Choose an asset whose issuer cannot do this, or accept the risk. |
| A contract bug | Tests cover every function and error (`contracts/treasury/src/test*.rs`), with event snapshots. | No external audit yet. There is no upgrade path; recovery is a new treasury and a `Payment` proposal moving the funds, which itself needs the members' votes. |

## Open problems

Gaps this model found, in rough order of risk. Each has an issue, linked at the end of its line.

1. **A wallet vote cannot override a forged SMS vote.** A member should be able to replace a vote cast for them by the relay with their own wallet vote while voting is open. (Contract and spec change.) [contracts#3](https://github.com/coopquorum/coopquorum-contracts/issues/3)
2. **Nothing can stop a compromised relay quickly.** Removing it takes a full voting period, during which it keeps voting. Members need a faster way to suspend SMS voting that a single member cannot abuse. (Contract design.) [contracts#4](https://github.com/coopquorum/coopquorum-contracts/issues/4)
3. **Rule changes are as easy as payments.** `ChangeConfig` should need a higher approval and a longer minimum voting period than a payment, so a coalition cannot quietly weaken the rules. (Contract and spec change.) [contracts#5](https://github.com/coopquorum/coopquorum-contracts/issues/5); the web app showing each rule change as old and new values: [web#7](https://github.com/coopquorum/coopquorum-web/issues/7)
4. **The phone number is the only SMS credential.** An optional per-member PIN would stop SIM swaps and recycled numbers from voting. (Bot and spec change.) [sms-bot#5](https://github.com/coopquorum/coopquorum-sms-bot/issues/5)
5. **Registrations never expire.** A number recycled by the carrier keeps its vote until someone unregisters it. The bot should require members to reconfirm after a long silence. (Bot.) [sms-bot#6](https://github.com/coopquorum/coopquorum-sms-bot/issues/6)
6. **Anyone can fill the description store.** `PUT /descriptions` needs a rate limit. (Bot.) [sms-bot#7](https://github.com/coopquorum/coopquorum-sms-bot/issues/7)
7. **One shared onboarding token with no expiry.** Per-person tokens that expire would limit what a leaked token reveals. (Bot.) [sms-bot#8](https://github.com/coopquorum/coopquorum-sms-bot/issues/8)
8. **Forged relay votes go unnoticed.** Something should compare on-chain `voted` events that have `via_sms: true` against the bot's own record and raise an alarm. (Bot.) [sms-bot#9](https://github.com/coopquorum/coopquorum-sms-bot/issues/9)
9. **Members do not see SMS votes cast in their name.** The web app should show a connected member any SMS votes cast for them, with what to do if it was not them. (Web.) [web#6](https://github.com/coopquorum/coopquorum-web/issues/6)
10. **Archived entries go unnoticed.** A check that reports entries close to archival would let the co-op extend them in time. (Tooling.) [contracts#11](https://github.com/coopquorum/coopquorum-contracts/issues/11); [contracts#9](https://github.com/coopquorum/coopquorum-contracts/issues/9) proves the extensions the spec promises.
