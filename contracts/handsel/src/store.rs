//! Storage. Counts live in the instance entry; each mandate and bargain has its own.

use soroban_sdk::{contracttype, Env};

use crate::{
    error::Error,
    types::{Bargain, Counts, Mandate},
};

/// Ledgers in a day at one ledger every five seconds.
const DAY: u32 = 17_280;
/// Extend an entry's life when it has less than this left.
const LOW: u32 = 30 * DAY;
/// Extend it to this.
const HIGH: u32 = 120 * DAY;

#[contracttype]
#[derive(Clone)]
enum Key {
    Counts,
    Mandate(u32),
    Bargain(u32),
}

pub fn counts(env: &Env) -> Counts {
    env.storage()
        .instance()
        .get(&Key::Counts)
        .unwrap_or_default()
}

fn set_counts(env: &Env, counts: &Counts) {
    env.storage().instance().set(&Key::Counts, counts);
    env.storage().instance().extend_ttl(LOW, HIGH);
}

pub fn mandate(env: &Env, id: u32) -> Result<Mandate, Error> {
    env.storage()
        .persistent()
        .get(&Key::Mandate(id))
        .ok_or(Error::NoSuchMandate)
}

pub fn set_mandate(env: &Env, id: u32, mandate: &Mandate) {
    let key = Key::Mandate(id);
    env.storage().persistent().set(&key, mandate);
    env.storage().persistent().extend_ttl(&key, LOW, HIGH);
}

pub fn add_mandate(env: &Env, mandate: &Mandate) -> u32 {
    let mut counts = counts(env);
    counts.mandates += 1;
    set_counts(env, &counts);
    set_mandate(env, counts.mandates, mandate);
    counts.mandates
}

pub fn bargain(env: &Env, id: u32) -> Result<Bargain, Error> {
    env.storage()
        .persistent()
        .get(&Key::Bargain(id))
        .ok_or(Error::NoSuchBargain)
}

pub fn set_bargain(env: &Env, id: u32, bargain: &Bargain) {
    let key = Key::Bargain(id);
    env.storage().persistent().set(&key, bargain);
    env.storage().persistent().extend_ttl(&key, LOW, HIGH);
}

pub fn add_bargain(env: &Env, bargain: &Bargain) -> u32 {
    let mut counts = counts(env);
    counts.bargains += 1;
    set_counts(env, &counts);
    set_bargain(env, counts.bargains, bargain);
    counts.bargains
}
