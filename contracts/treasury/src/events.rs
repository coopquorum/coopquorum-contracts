//! Events, exactly as listed in the events table in `SPEC.md`. Indexers and
//! the SMS bot decode these, so a field is never renamed or reordered once a
//! version is tagged.

use coopquorum_types::{Config, ProposalKind};
use soroban_sdk::{contractevent, Address, Env};

#[contractevent(topics = ["dues_paid"])]
pub struct DuesPaid {
    #[topic]
    pub member: Address,
    pub amount: i128,
}

#[contractevent(topics = ["proposed"])]
pub struct Proposed {
    #[topic]
    pub id: u64,
    #[topic]
    pub proposer: Address,
    pub kind: ProposalKind,
}

#[contractevent(topics = ["voted"])]
pub struct Voted {
    #[topic]
    pub id: u64,
    #[topic]
    pub member: Address,
    pub support: bool,
    pub via_sms: bool,
}

#[contractevent(topics = ["executed"])]
pub struct Executed {
    #[topic]
    pub id: u64,
}

#[contractevent(topics = ["paid"])]
pub struct Paid {
    #[topic]
    pub to: Address,
    pub id: u64,
    pub amount: i128,
}

#[contractevent(topics = ["member_added"])]
pub struct MemberAdded {
    #[topic]
    pub member: Address,
    pub id: u64,
}

#[contractevent(topics = ["member_removed"])]
pub struct MemberRemoved {
    #[topic]
    pub member: Address,
    pub id: u64,
}

#[contractevent(topics = ["config_changed"])]
pub struct ConfigChanged {
    pub id: u64,
    pub config: Config,
}

#[contractevent(topics = ["cancelled"])]
pub struct Cancelled {
    #[topic]
    pub id: u64,
}

#[contractevent(topics = ["phone_registered"])]
pub struct PhoneRegistered {
    #[topic]
    pub member: Address,
}

#[contractevent(topics = ["phone_unregistered"])]
pub struct PhoneUnregistered {
    #[topic]
    pub member: Address,
}

pub fn dues_paid(env: &Env, member: Address, amount: i128) {
    DuesPaid { member, amount }.publish(env);
}

pub fn proposed(env: &Env, id: u64, proposer: Address, kind: ProposalKind) {
    Proposed { id, proposer, kind }.publish(env);
}

pub fn voted(env: &Env, id: u64, member: Address, support: bool, via_sms: bool) {
    Voted {
        id,
        member,
        support,
        via_sms,
    }
    .publish(env);
}

pub fn executed(env: &Env, id: u64) {
    Executed { id }.publish(env);
}

pub fn paid(env: &Env, to: Address, id: u64, amount: i128) {
    Paid { to, id, amount }.publish(env);
}

pub fn member_added(env: &Env, member: Address, id: u64) {
    MemberAdded { member, id }.publish(env);
}

pub fn member_removed(env: &Env, member: Address, id: u64) {
    MemberRemoved { member, id }.publish(env);
}

pub fn config_changed(env: &Env, id: u64, config: Config) {
    ConfigChanged { id, config }.publish(env);
}

pub fn cancelled(env: &Env, id: u64) {
    Cancelled { id }.publish(env);
}

pub fn phone_registered(env: &Env, member: Address) {
    PhoneRegistered { member }.publish(env);
}

pub fn phone_unregistered(env: &Env, member: Address) {
    PhoneUnregistered { member }.publish(env);
}
