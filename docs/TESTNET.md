# Testnet

The demo treasury on Stellar testnet, and the smoke run that checked it end to end. The machine-readable record is [`deployments/testnet.json`](../deployments/testnet.json); the web app and the SMS bot read the contract id from there.

Testnet is reset from time to time. When the contract id stops resolving, redeploy with `scripts/deploy-testnet.sh` and update this file and the JSON.

## Deployment (2026-11-30)

| | |
| --- | --- |
| Treasury | [`CD7Q44I7BD4OEF3VL5HI23CD4V54VBESI6Y5FZZ6DRU7QGJ4IPGVSRLU`](https://stellar.expert/explorer/testnet/contract/CD7Q44I7BD4OEF3VL5HI23CD4V54VBESI6Y5FZZ6DRU7QGJ4IPGVSRLU) |
| Wasm sha256 | `57abf26ac30264ab261f31ed0ccd42ca82f8c9236955a41f0615fb66c2126b44` |
| Asset | Native XLM, contract `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` |
| Config | quorum 50%, approval 60%, voting 1 hour (the minimum), no execution delay |
| Built with | soroban-sdk 30.0.0, Rust 1.100.0, Stellar CLI 30.0.1 |

The short voting period and zero delay are for demos, so a proposal can go from created to executed within one sitting. A real co-op would use days.

### Accounts

Testnet-only identities in the deployer's local `stellar keys` store. Their secrets are not in this repo and hold nothing of value.

| Role | Address |
| --- | --- |
| Deployer | `GDZ4VQTEV4M4OTTZPXSS2XAETXB6AYM3NHEG7AGPBAS3D63KPQOC4PE7` |
| Founder 1 | `GDLLELI5ZBQVNO3ITENVHBGSIE45ARXFBLP2GMFBJQUSGJPOQVJJD5ZA` |
| Founder 2 | `GA3R4XGFBB224BGKP64PK6B6WXUYVZVFRHPD7GZFJ2CHZEQJSIW7DCXG` |
| Founder 3 | `GCOLKTCAKFBKYUUR3UCVCZVDWCT56SR3WWMJ4NYMLXCGR4DS3S5P5DKL` |
| SMS relay | `GC7RY4PN452R7CEJE5UIKLZD43IVRVR3CDCBST7XD36QXGTZKXKZY7IG` |

## Smoke run

Each step is a real testnet transaction.

| Step | Result | Transaction |
| --- | --- | --- |
| Upload wasm | | [a32d8c4e…](https://stellar.expert/explorer/testnet/tx/a32d8c4eed9d2e5f57609315521a6eb30163da2cabe4b969ca41cc0a435779ee) |
| Deploy with 3 founders | | [27ae1b68…](https://stellar.expert/explorer/testnet/tx/27ae1b685425afd518271c9fa9b1c62b891ab12633a0aed7da77557f0294fcc9) |
| Founder 1 pays 100 XLM dues | balance 100 XLM | [c281a225…](https://stellar.expert/explorer/testnet/tx/c281a225979224e5fe75fb84cb89376b27959c75bc9cf98f15765344bfa23607) |
| Founder 1 proposes `ChangeConfig` setting the relay | proposal 0 | [31efea64…](https://stellar.expert/explorer/testnet/tx/31efea643cae0669b2ea036b7e07074b006a99e5c89dcca13513f931d6f4f953) |
| Founder 1 votes yes | | [a7cec91f…](https://stellar.expert/explorer/testnet/tx/a7cec91fe1735c44b732949a82445bdd165ad81cc1bd7147be937a6d6120a729) |
| Founder 2 votes yes | 2 of 3 yes, quorum and approval met | [ddecd073…](https://stellar.expert/explorer/testnet/tx/ddecd0738c2f7ab077e549e753f551d2f86674470c75ae2d3e228561faaeb982) |
| Founder 2 registers a phone hash | | [90623c8d…](https://stellar.expert/explorer/testnet/tx/90623c8d3eabbf3ac4c87b88d691d6afe5383060af1252e2b5c432e873f57397) |
| Anyone executes proposal 0 after voting ends | status `Passed`, then executed; config now has the relay | [32dc7934…](https://stellar.expert/explorer/testnet/tx/32dc79348ab753750ff2f29baf57eb96751a313a3aa1d4d8d7ff194cf4cd3b53) |
| Founder 1 proposes paying 5 XLM to founder 1 | proposal 1 | [857871ab…](https://stellar.expert/explorer/testnet/tx/857871abd7feb9b750da6124d9dfd78886693a7f3aa784a4f3c548aae4595e0e) |
| The relay casts founder 2's SMS vote, nonce 1 | `has_voted` true, `sms_nonce` 1, `voted` event with `via_sms: true` | [61f1a112…](https://stellar.expert/explorer/testnet/tx/61f1a112234501f82d936eadba5afadd673d124b18723920e288c80da47b707b) |
| The relay replays nonce 1 | rejected in simulation with `Error(Contract, #10)` (`ReplayedNonce`); the tally stays at 1 yes | none (never submitted) |

Proposal 1's description is `{"body":"Pay 5 XLM back to founder 1 for the seed purchase receipt.","title":"Refund seed purchase"}` (sha256 `f29cdabb6af7ce1b67c681eb8250f4177778b4c07107350b99aeaba951899f54`). Proposal 0's description is `{"body":"Let members without smartphones vote by SMS through the CoopQuorum relay.","title":"Turn on SMS voting"}`, with sha256 `e1c4166fdf58c9796f4d39dd97706bd85fc517f122043ebb1242978f83c27b58`. The phone hash registered for founder 2 is a placeholder (`sha256("coopquorum-testnet-demo")`), not a real number's HMAC.
