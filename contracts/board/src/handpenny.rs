//! The one thing the board asks the Handpenny contract, and what it answers.
//!
//! These types repeat the ones in `contracts/handpenny/src/types.rs`. Depending
//! on that crate would put all of its functions into the board's wasm as well.
//! The deployed contract cannot change, so neither can they, and the tests read
//! mandates from the real one.

use soroban_sdk::{contractclient, contracttype, Address, BytesN, Env};

#[contractclient(name = "HandpennyClient")]
#[allow(dead_code)] // Only the client that is made from it is used.
pub trait Handpenny {
    fn mandate(env: Env, id: u32) -> Mandate;
}

#[contracttype]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub brief: BytesN<32>,
    pub token: Address,
    pub step: i128,
    pub inspect_secs: u64,
    pub arbiter: Option<Address>,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seals {
    pub price: BytesN<32>,
    pub deposit: BytesN<32>,
    pub days: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mandate {
    pub owner: Address,
    pub agent: Address,
    pub side: Side,
    pub table: Table,
    pub seals: Seals,
    pub only_with: Option<Address>,
    pub expires_at: u64,
    pub state: MandateState,
}

#[contracttype]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MandateState {
    Open,
    Struck(u32),
    Revoked,
}
