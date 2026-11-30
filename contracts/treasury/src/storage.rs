//! Storage keys and typed accessors. The key table in `SPEC.md` lists every
//! key here. Persistent entries are extended on every write and on reads that
//! a state change depends on, so an active treasury never loses state.

use coopquorum_types::{
    Config, MemberInfo, Proposal, INSTANCE_EXTEND_TO, INSTANCE_THRESHOLD, PERSISTENT_EXTEND_TO,
    PERSISTENT_THRESHOLD,
};
use soroban_sdk::{contracttype, Address, BytesN, Env, Vec};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Asset,
    Config,
    NextProposalId,
    Members,
    Member(Address),
    Proposal(u64),
    Vote(u64, Address),
    Dues(Address),
    Phone(Address),
    PhoneOwner(BytesN<32>),
    SmsNonce(Address),
    Open(Address),
}

pub fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_THRESHOLD, INSTANCE_EXTEND_TO);
}

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey) -> Option<V> {
    let persistent = env.storage().persistent();
    let value = persistent.get(key);
    if value.is_some() {
        persistent.extend_ttl(key, PERSISTENT_THRESHOLD, PERSISTENT_EXTEND_TO);
    }
    value
}

fn set<V: soroban_sdk::IntoVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey, value: &V) {
    let persistent = env.storage().persistent();
    persistent.set(key, value);
    persistent.extend_ttl(key, PERSISTENT_THRESHOLD, PERSISTENT_EXTEND_TO);
}

// ---- instance --------------------------------------------------------------

pub fn asset(env: &Env) -> Address {
    // Set by the constructor, which always runs before any other call.
    env.storage()
        .instance()
        .get(&DataKey::Asset)
        .expect("asset set at construction")
}

pub fn set_asset(env: &Env, asset: &Address) {
    env.storage().instance().set(&DataKey::Asset, asset);
}

pub fn config(env: &Env) -> Config {
    env.storage()
        .instance()
        .get(&DataKey::Config)
        .expect("config set at construction")
}

pub fn set_config(env: &Env, config: &Config) {
    env.storage().instance().set(&DataKey::Config, config);
}

pub fn next_id(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&DataKey::NextProposalId)
        .unwrap_or(0)
}

pub fn set_next_id(env: &Env, id: u64) {
    env.storage().instance().set(&DataKey::NextProposalId, &id);
}

// ---- members ---------------------------------------------------------------

pub fn members(env: &Env) -> Vec<Address> {
    get(env, &DataKey::Members).unwrap_or_else(|| Vec::new(env))
}

pub fn set_members(env: &Env, members: &Vec<Address>) {
    set(env, &DataKey::Members, members);
}

pub fn member(env: &Env, member: &Address) -> Option<MemberInfo> {
    get(env, &DataKey::Member(member.clone()))
}

pub fn set_member(env: &Env, member: &Address, info: &MemberInfo) {
    set(env, &DataKey::Member(member.clone()), info);
}

pub fn remove_member(env: &Env, member: &Address) {
    env.storage()
        .persistent()
        .remove(&DataKey::Member(member.clone()));
}

// ---- proposals and votes ---------------------------------------------------

pub fn proposal(env: &Env, id: u64) -> Option<Proposal> {
    get(env, &DataKey::Proposal(id))
}

pub fn set_proposal(env: &Env, proposal: &Proposal) {
    set(env, &DataKey::Proposal(proposal.id), proposal);
}

pub fn vote(env: &Env, id: u64, member: &Address) -> Option<bool> {
    get(env, &DataKey::Vote(id, member.clone()))
}

pub fn set_vote(env: &Env, id: u64, member: &Address, support: bool) {
    set(env, &DataKey::Vote(id, member.clone()), &support);
}

pub fn open(env: &Env, member: &Address) -> Vec<u64> {
    get(env, &DataKey::Open(member.clone())).unwrap_or_else(|| Vec::new(env))
}

pub fn set_open(env: &Env, member: &Address, open: &Vec<u64>) {
    set(env, &DataKey::Open(member.clone()), open);
}

pub fn remove_open(env: &Env, member: &Address) {
    env.storage()
        .persistent()
        .remove(&DataKey::Open(member.clone()));
}

// ---- dues ------------------------------------------------------------------

pub fn dues(env: &Env, member: &Address) -> i128 {
    get(env, &DataKey::Dues(member.clone())).unwrap_or(0)
}

pub fn set_dues(env: &Env, member: &Address, total: i128) {
    set(env, &DataKey::Dues(member.clone()), &total);
}

// ---- SMS -------------------------------------------------------------------

pub fn phone(env: &Env, member: &Address) -> Option<BytesN<32>> {
    get(env, &DataKey::Phone(member.clone()))
}

pub fn phone_owner(env: &Env, hash: &BytesN<32>) -> Option<Address> {
    get(env, &DataKey::PhoneOwner(hash.clone()))
}

pub fn set_phone(env: &Env, member: &Address, hash: &BytesN<32>) {
    set(env, &DataKey::Phone(member.clone()), hash);
    set(env, &DataKey::PhoneOwner(hash.clone()), member);
}

pub fn remove_phone(env: &Env, member: &Address, hash: &BytesN<32>) {
    let persistent = env.storage().persistent();
    persistent.remove(&DataKey::Phone(member.clone()));
    persistent.remove(&DataKey::PhoneOwner(hash.clone()));
}

pub fn sms_nonce(env: &Env, member: &Address) -> u64 {
    get(env, &DataKey::SmsNonce(member.clone())).unwrap_or(0)
}

pub fn set_sms_nonce(env: &Env, member: &Address, nonce: u64) {
    set(env, &DataKey::SmsNonce(member.clone()), &nonce);
}
