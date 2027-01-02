//! Storage. The keys are a part of the interface: clients read whole lists with
//! them. See `SPEC.md` section 6.
//!
//! Users pay rent for their own entries and never for the contract itself.

use soroban_sdk::{contracttype, Address, Env, IntoVal, String, Val};

/// Ledgers close every five to six seconds. Counting five buys a little extra.
const SECS_PER_LEDGER: u64 = 5;

#[contracttype]
#[derive(Clone)]
pub enum Key {
    /// The Handpenny contract this board reads.
    Handpenny,
    /// How many places the public list has.
    Posted,
    /// The mandate at a place of the public list.
    Place(u32),
    /// How many places the answers to a mandate have.
    Answered(u32),
    /// The mandate that answered this one, at this place.
    Answer(u32, u32),
    /// The notice of a mandate.
    Notice(u32),
}

/// What the agent of one mandate put on the board.
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub mandate: u32,
    /// The mandate it answers. None if it is public.
    pub answers: Option<u32>,
    /// What the mandate is about. Empty in an answer.
    pub words: String,
    /// How to go on: the address of an agent, or an offer it signed.
    pub reach: String,
    pub place: u32,
    /// Unix seconds. When it was last changed.
    pub posted_at: u64,
}

pub fn handpenny(env: &Env) -> Option<Address> {
    env.storage().instance().get(&Key::Handpenny)
}

pub fn set_handpenny(env: &Env, address: &Address) {
    env.storage().instance().set(&Key::Handpenny, address);
}

pub fn posted(env: &Env) -> u32 {
    env.storage().instance().get(&Key::Posted).unwrap_or(0)
}

pub fn answered(env: &Env, to: u32) -> u32 {
    env.storage()
        .persistent()
        .get(&Key::Answered(to))
        .unwrap_or(0)
}

/// Give a mandate the next place of the public list.
pub fn add_public(env: &Env, mandate: u32, until: u64) -> u32 {
    let place = posted(env) + 1;
    env.storage().instance().set(&Key::Posted, &place);
    keep(env, &Key::Place(place), &mandate, until);
    place
}

/// Give a mandate the next place among the answers to another one.
pub fn add_answer(env: &Env, mandate: u32, until: u64, to: u32, to_until: u64) -> u32 {
    let place = answered(env, to) + 1;
    keep(env, &Key::Answered(to), &place, to_until);
    keep(env, &Key::Answer(to, place), &mandate, until);
    place
}

pub fn notice(env: &Env, mandate: u32) -> Option<Notice> {
    env.storage().persistent().get(&Key::Notice(mandate))
}

pub fn set_notice(env: &Env, notice: &Notice, until: u64) {
    keep(env, &Key::Notice(notice.mandate), notice, until);
}

/// Remove a notice and empty its place.
pub fn remove(env: &Env, notice: &Notice) {
    let place = match notice.answers {
        Some(to) => Key::Answer(to, notice.place),
        None => Key::Place(notice.place),
    };
    env.storage().persistent().remove(&place);
    env.storage()
        .persistent()
        .remove(&Key::Notice(notice.mandate));
}

/// Store something and pay its rent until `time`, or for as long as the network
/// allows. Costs no more rent if it already lasts that long.
fn keep(env: &Env, key: &Key, value: &impl IntoVal<Env, Val>, time: u64) {
    env.storage().persistent().set(key, value);
    let secs = time.saturating_sub(env.ledger().timestamp());
    let ledgers = u32::try_from(secs / SECS_PER_LEDGER)
        .unwrap_or(u32::MAX)
        .min(env.storage().max_ttl());
    env.storage().persistent().extend_ttl(key, ledgers, ledgers);
}
