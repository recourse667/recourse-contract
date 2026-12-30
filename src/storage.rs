//! Escrow records and TTL management.
//!
//! Every escrow lives in its own `persistent` entry keyed by the opaque request ID. The
//! record is never deleted, even in a terminal state, so the entry doubles as the request
//! uniqueness marker. Archived persistent entries are restored by the network (CAP-0066)
//! and keep their contents, so a restored request ID is still rejected as a duplicate.

use crate::Error;
use soroban_sdk::{contracttype, panic_with_error, Address, BytesN, Env};

/// Ledgers in a day at roughly five seconds per ledger.
pub const DAY_IN_LEDGERS: u32 = 17_280;
/// Extend an entry when fewer than this many ledgers remain.
pub const TTL_THRESHOLD: u32 = 7 * DAY_IN_LEDGERS;
/// Extend an entry up to this many ledgers from now (30 days).
pub const TTL_EXTEND_TO: u32 = 30 * DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Status {
    Funded = 0,
    Released = 1,
    Refunded = 2,
}

/// Immutable terms plus the lifecycle status of one escrow.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Escrow {
    pub request_id: BytesN<32>,
    pub payer: Address,
    pub seller: Address,
    pub asset: Address,
    pub amount: i128,
    pub deadline: u64,
    pub status: Status,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Instance storage: the single SEP-41 asset this deployment accepts.
    Asset,
    /// Persistent storage: one escrow per request ID.
    Escrow(BytesN<32>),
}

pub fn read_asset(env: &Env) -> Address {
    env.storage()
        .instance()
        .get(&DataKey::Asset)
        .unwrap_or_else(|| panic_with_error!(env, Error::NotInitialized))
}

pub fn write_asset(env: &Env, asset: &Address) {
    env.storage().instance().set(&DataKey::Asset, asset);
}

pub fn has_escrow(env: &Env, id: &BytesN<32>) -> bool {
    env.storage().persistent().has(&DataKey::Escrow(id.clone()))
}

pub fn read_escrow(env: &Env, id: &BytesN<32>) -> Option<Escrow> {
    env.storage().persistent().get(&DataKey::Escrow(id.clone()))
}

pub fn write_escrow(env: &Env, escrow: &Escrow) {
    let key = DataKey::Escrow(escrow.request_id.clone());
    env.storage().persistent().set(&key, escrow);
    extend_escrow(env, &escrow.request_id);
}

pub fn extend_escrow(env: &Env, id: &BytesN<32>) {
    env.storage().persistent().extend_ttl(
        &DataKey::Escrow(id.clone()),
        TTL_THRESHOLD,
        TTL_EXTEND_TO,
    );
}

pub fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}
