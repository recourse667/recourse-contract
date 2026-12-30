//! Versioned lifecycle events. Topics are `["recourse", <name>, request_id]`; the data is a
//! map. Bump `EVENT_VERSION` whenever a payload field is added, removed or retyped.

use soroban_sdk::{contractevent, Address, BytesN};

pub const EVENT_VERSION: u32 = 1;

#[contractevent(topics = ["recourse", "opened"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Opened {
    #[topic]
    pub request_id: BytesN<32>,
    pub version: u32,
    pub payer: Address,
    pub seller: Address,
    pub asset: Address,
    pub amount: i128,
    pub deadline: u64,
}

#[contractevent(topics = ["recourse", "released"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Released {
    #[topic]
    pub request_id: BytesN<32>,
    pub version: u32,
    pub seller: Address,
    pub amount: i128,
}

#[contractevent(topics = ["recourse", "refunded"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Refunded {
    #[topic]
    pub request_id: BytesN<32>,
    pub version: u32,
    pub payer: Address,
    pub amount: i128,
}
