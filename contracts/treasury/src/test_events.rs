//! Event snapshots (a unit-test module rather than an integration test, so the
//! host never links the contract as a cdylib). Each scenario drives the treasury through a sequence of
//! calls and records every event the treasury emits, call by call, in
//! `tests/events/<scenario>.json`. The test fails when the events differ from
//! the committed file, so a renamed topic, a reordered field or a missing
//! event is caught before an indexer or the SMS bot is surprised by it.
//!
//! After an intended change to the events table in `SPEC.md`, regenerate:
//!
//! ```sh
//! UPDATE_EVENT_SNAPSHOTS=1 cargo test -p treasury test_events
//! ```
//!
//! and review the diff of the JSON files like any other code change.
//!
//! Values are written in a stable, readable form: addresses as `@label`,
//! integers wider than 32 bits as `"<type>:<value>"`, bytes as hex, symbols
//! as plain strings, maps as objects and `Option::None` as `null`.

extern crate std;

use crate::{Treasury, TreasuryClient};
use coopquorum_types::{Config, ProposalKind};
use serde_json::{json, Map, Value};
use soroban_sdk::{
    testutils::{Address as _, Events as _, Ledger as _},
    token::StellarAssetClient,
    xdr::{ContractEventBody, ScAddress, ScVal},
    Address, BytesN, Env, Vec,
};
use std::{
    format,
    path::PathBuf,
    string::{String, ToString},
};

const T0: u64 = 1_700_000_000;
const VOTING: u64 = 2 * 86_400;
const DELAY: u64 = 86_400;
const UNIT: i128 = 10_000_000;

struct Recorder {
    env: Env,
    treasury: TreasuryClient<'static>,
    members: std::vec::Vec<Address>,
    labels: std::vec::Vec<(ScAddress, String)>,
    steps: std::vec::Vec<Value>,
}

impl Recorder {
    /// A treasury with `n` founders (quorum 50%, approval 60%), each holding
    /// 1_000 units of the asset. The constructor's events are the first step.
    fn new(n: usize) -> Self {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().set_timestamp(T0);
        let issuer = Address::generate(&env);
        let asset = env.register_stellar_asset_contract_v2(issuer);
        let sac = StellarAssetClient::new(&env, &asset.address());
        let members: std::vec::Vec<Address> = (0..n).map(|_| Address::generate(&env)).collect();
        let mut founders = Vec::new(&env);
        for m in &members {
            founders.push_back(m.clone());
            sac.mint(m, &(1_000 * UNIT));
        }
        let id = env.register(
            Treasury,
            (asset.address(), founders, 5_000u32, 6_000u32, VOTING, DELAY),
        );
        let treasury = TreasuryClient::new(&env, &id);
        let mut r = Recorder {
            env,
            treasury,
            members: members.clone(),
            labels: std::vec::Vec::new(),
            steps: std::vec::Vec::new(),
        };
        r.label(&id, "treasury");
        r.label(&asset.address(), "asset");
        for (i, m) in members.iter().enumerate() {
            r.label(m, &format!("member{i}"));
        }
        r.record("__constructor");
        r
    }

    fn m(&self, i: usize) -> Address {
        self.members[i].clone()
    }

    fn label(&mut self, a: &Address, name: &str) {
        self.labels.push((ScAddress::from(a), name.to_string()));
    }

    fn new_address(&mut self, name: &str) -> Address {
        let a = Address::generate(&self.env);
        self.label(&a, name);
        a
    }

    fn advance(&self, secs: u64) {
        let now = self.env.ledger().timestamp();
        self.env.ledger().set_timestamp(now + secs);
    }

    /// Records the treasury's events from the last top-level call.
    fn record(&mut self, call: &str) {
        let treasury = self.treasury.address.clone();
        let events: std::vec::Vec<Value> = self
            .env
            .events()
            .all()
            .filter_by_contract(&treasury)
            .events()
            .iter()
            .map(|e| {
                let ContractEventBody::V0(body) = &e.body;
                json!({
                    "topics": body.topics.iter().map(|t| self.render(t)).collect::<std::vec::Vec<_>>(),
                    "data": self.render(&body.data),
                })
            })
            .collect();
        self.steps.push(json!({ "call": call, "events": events }));
    }

    fn render(&self, v: &ScVal) -> Value {
        match v {
            ScVal::Bool(b) => json!(b),
            ScVal::Void => Value::Null,
            ScVal::U32(n) => json!(n),
            ScVal::I32(n) => json!(n),
            ScVal::U64(n) => json!(format!("u64:{n}")),
            ScVal::I64(n) => json!(format!("i64:{n}")),
            ScVal::U128(p) => json!(format!(
                "u128:{}",
                (u128::from(p.hi) << 64) | u128::from(p.lo)
            )),
            ScVal::I128(p) => {
                let n = ((i128::from(p.hi)) << 64) | i128::from(p.lo);
                json!(format!("i128:{n}"))
            }
            ScVal::Bytes(b) => {
                json!(format!(
                    "0x{}",
                    b.iter().map(|x| format!("{x:02x}")).collect::<String>()
                ))
            }
            ScVal::String(s) => json!(s.to_utf8_string_lossy()),
            ScVal::Symbol(s) => json!(s.to_utf8_string_lossy()),
            ScVal::Vec(Some(items)) => Value::Array(items.iter().map(|i| self.render(i)).collect()),
            ScVal::Vec(None) => Value::Array(std::vec::Vec::new()),
            ScVal::Map(entries) => {
                let mut out = Map::new();
                for e in entries.iter().flat_map(|m| m.iter()) {
                    let key = match self.render(&e.key) {
                        Value::String(s) => s,
                        other => other.to_string(),
                    };
                    out.insert(key, self.render(&e.val));
                }
                Value::Object(out)
            }
            ScVal::Address(a) => {
                let name = self
                    .labels
                    .iter()
                    .find(|(k, _)| k == a)
                    .map(|(_, n)| n.clone())
                    .unwrap_or_else(|| a.to_string());
                json!(format!("@{name}"))
            }
            other => panic!("event value type not handled by the snapshot renderer: {other:?}"),
        }
    }

    /// Compares the recorded steps with `tests/events/<scenario>.json`, or
    /// rewrites that file when `UPDATE_EVENT_SNAPSHOTS` is set.
    fn check(self, scenario: &str) {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/events")
            .join(format!("{scenario}.json"));
        let actual = serde_json::to_string_pretty(&json!({
            "scenario": scenario,
            "steps": self.steps,
        }))
        .unwrap()
            + "\n";
        if std::env::var_os("UPDATE_EVENT_SNAPSHOTS").is_some() {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &actual).unwrap();
            return;
        }
        let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
            panic!(
                "{} is missing; run with UPDATE_EVENT_SNAPSHOTS=1 to create it",
                path.display()
            )
        });
        // Normalize line endings so a Windows checkout compares equal.
        let expected = expected.replace("\r\n", "\n");
        assert!(
            expected == actual,
            "events differ from {}.\nIf the change is intended, update SPEC.md, rerun with \
             UPDATE_EVENT_SNAPSHOTS=1 and review the diff.\n--- expected\n{expected}\n--- actual\n{actual}",
            path.display()
        );
    }
}

/// Dues, a payment proposal voted through and executed, plus a cancelled
/// proposal: `dues_paid`, `proposed`, `voted`, `executed`, `paid`, `cancelled`.
#[test]
fn payment_lifecycle() {
    let mut r = Recorder::new(3);
    let supplier = r.new_address("supplier");

    r.treasury.pay_dues(&r.m(0), &(100 * UNIT));
    r.record("pay_dues");
    r.treasury.pay_dues(&r.m(1), &(50 * UNIT));
    r.record("pay_dues");

    let hash = BytesN::from_array(&r.env, &[1; 32]);
    let id = r.treasury.propose(
        &r.m(0),
        &ProposalKind::Payment(supplier.clone(), 120 * UNIT),
        &hash,
    );
    r.record("propose");
    r.treasury.vote(&r.m(0), &id, &true);
    r.record("vote");
    r.treasury.vote(&r.m(1), &id, &true);
    r.record("vote");
    r.treasury.vote(&r.m(2), &id, &false);
    r.record("vote");

    r.advance(VOTING + DELAY);
    r.treasury.execute(&id);
    r.record("execute");

    let other = r
        .treasury
        .propose(&r.m(1), &ProposalKind::Payment(supplier, UNIT), &hash);
    r.record("propose");
    r.treasury.cancel(&r.m(1), &other);
    r.record("cancel");

    r.check("payment_lifecycle");
}

/// Membership and configuration changes: `member_added`, `member_removed`,
/// `config_changed`, each preceded by `executed`.
#[test]
fn governance_changes() {
    let mut r = Recorder::new(2);
    let newcomer = r.new_address("newcomer");
    let relay = r.new_address("relay");
    let hash = BytesN::from_array(&r.env, &[2; 32]);

    let pass = |r: &mut Recorder, kind: ProposalKind| {
        let id = r.treasury.propose(&r.m(0), &kind, &hash);
        r.record("propose");
        for i in 0..2 {
            r.treasury.vote(&r.m(i), &id, &true);
            r.record("vote");
        }
        r.advance(VOTING + DELAY);
        r.treasury.execute(&id);
        r.record("execute");
    };

    pass(&mut r, ProposalKind::AddMember(newcomer.clone()));
    pass(&mut r, ProposalKind::RemoveMember(newcomer));
    let config = Config {
        relay: Some(relay),
        ..r.treasury.config()
    };
    pass(&mut r, ProposalKind::ChangeConfig(config));

    r.check("governance_changes");
}

/// Phone registration and SMS relay voting: `phone_registered`,
/// `phone_unregistered` and `voted` with `via_sms: true`.
#[test]
fn sms_voting() {
    let mut r = Recorder::new(2);
    let relay = r.new_address("relay");
    let hash = BytesN::from_array(&r.env, &[3; 32]);

    let id = r.treasury.propose(
        &r.m(0),
        &ProposalKind::ChangeConfig(Config {
            relay: Some(relay.clone()),
            ..r.treasury.config()
        }),
        &hash,
    );
    r.record("propose");
    for i in 0..2 {
        r.treasury.vote(&r.m(i), &id, &true);
        r.record("vote");
    }
    r.advance(VOTING + DELAY);
    r.treasury.execute(&id);
    r.record("execute");

    r.treasury
        .register_phone(&r.m(1), &BytesN::from_array(&r.env, &[0xab; 32]));
    r.record("register_phone");

    let id = r
        .treasury
        .propose(&r.m(0), &ProposalKind::Payment(r.m(0), UNIT), &hash);
    r.record("propose");
    r.treasury.vote_by_relay(&relay, &r.m(1), &id, &true, &1);
    r.record("vote_by_relay");

    r.treasury.unregister_phone(&r.m(1));
    r.record("unregister_phone");

    r.check("sms_voting");
}

/// Every event in the `SPEC.md` events table appears in at least one
/// snapshot, so a new event cannot ship without one.
#[test]
fn every_spec_event_is_snapshotted() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let spec = std::fs::read_to_string(root.join("../../SPEC.md")).unwrap();
    let table = spec
        .split("### Events")
        .nth(1)
        .and_then(|rest| rest.split("\n### ").next())
        .expect("SPEC.md has an Events section");
    let names: std::vec::Vec<&str> = table
        .lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .filter_map(|l| l.split('`').next())
        .collect();
    assert_eq!(names.len(), 11, "events table in SPEC.md: {names:?}");

    let mut seen = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(root.join("tests/events")).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let doc: Value = serde_json::from_str(&text).unwrap();
        for step in doc["steps"].as_array().unwrap() {
            for event in step["events"].as_array().unwrap() {
                seen.insert(event["topics"][0].as_str().unwrap().to_string());
            }
        }
    }
    for name in &names {
        assert!(seen.contains(*name), "no snapshot emits `{name}`");
    }
    assert_eq!(
        seen.len(),
        names.len(),
        "snapshots emit events not in SPEC.md: {seen:?}"
    );
}
