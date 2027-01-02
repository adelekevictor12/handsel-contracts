#![no_std]
//! A board where owners who want to bargain find each other.
//!
//! An agent puts up what its mandate is about, and agents from the other side
//! answer. The board holds no money and strikes nothing. It only reads the
//! Handpenny contract. `SPEC.md` is the source of truth.

use soroban_sdk::{contract, contractimpl, Address, Bytes, Env, String};

mod error;
mod event;
mod handpenny;
mod store;

#[cfg(test)]
mod test;

pub use error::Error;
pub use event::{Posted, TakenDown};
pub use store::{Key, Notice};

use handpenny::{HandpennyClient, Mandate, MandateState};

/// Longest description, in bytes.
pub const MAX_WORDS: u32 = 1_000;
/// Longest address or offer, in bytes. Offers take a little under 800.
pub const MAX_REACH: u32 = 1_000;

#[contract]
pub struct Board;

#[contractimpl]
impl Board {
    /// `handpenny` is the contract whose mandates this board is for.
    pub fn __constructor(env: Env, handpenny: Address) {
        store::set_handpenny(&env, &handpenny);
    }

    /// Tell everybody what a mandate is about, and perhaps how to reach its agent.
    pub fn post(env: Env, id: u32, words: String, reach: String) -> Result<u32, Error> {
        let mine = mandate(&env, id)?;
        mine.agent.require_auth();
        check_open(&env, &mine)?;
        if mine.only_with.is_some() {
            return Err(Error::NotInvited);
        }
        if words.is_empty() || words.len() > MAX_WORDS {
            return Err(Error::BadWords);
        }
        if env.crypto().sha256(&Bytes::from(&words)).to_bytes() != mine.table.brief {
            return Err(Error::BadWords);
        }
        if reach.len() > MAX_REACH {
            return Err(Error::BadReach);
        }

        let until = mine.expires_at;
        let place = match place_of(&env, id, None)? {
            Some(place) => place,
            None => store::add_public(&env, id, until),
        };
        put(&env, id, None, words, reach, place, until);
        Ok(place)
    }

    /// Tell the owner of mandate `to` how to go on with mandate `id`.
    pub fn answer(env: Env, id: u32, to: u32, reach: String) -> Result<u32, Error> {
        let mine = mandate(&env, id)?;
        mine.agent.require_auth();
        let theirs = mandate(&env, to)?;
        check_open(&env, &mine)?;
        check_open(&env, &theirs)?;
        check_pair(&mine, &theirs)?;
        if reach.is_empty() || reach.len() > MAX_REACH {
            return Err(Error::BadReach);
        }

        let until = mine.expires_at;
        let place = match place_of(&env, id, Some(to))? {
            Some(place) => place,
            None => store::add_answer(&env, id, until, to, theirs.expires_at),
        };
        let words = String::from_str(&env, "");
        put(&env, id, Some(to), words, reach, place, until);
        Ok(place)
    }

    /// Remove a notice, whatever became of its mandate.
    pub fn take_down(env: Env, id: u32) -> Result<(), Error> {
        mandate(&env, id)?.agent.require_auth();
        let notice = store::notice(&env, id).ok_or(Error::NoSuchNotice)?;
        store::remove(&env, &notice);
        TakenDown { mandate: id }.publish(&env);
        Ok(())
    }

    // ---- reading ----

    pub fn notice(env: Env, id: u32) -> Result<Notice, Error> {
        store::notice(&env, id).ok_or(Error::NoSuchNotice)
    }

    /// How many places the public list has.
    pub fn posted(env: Env) -> u32 {
        store::posted(&env)
    }

    /// How many places the answers to a mandate have.
    pub fn answered(env: Env, to: u32) -> u32 {
        store::answered(&env, to)
    }
}

fn mandate(env: &Env, id: u32) -> Result<Mandate, Error> {
    let handpenny = store::handpenny(env).ok_or(Error::NoSuchMandate)?;
    match HandpennyClient::new(env, &handpenny).try_mandate(&id) {
        Ok(Ok(mandate)) => Ok(mandate),
        _ => Err(Error::NoSuchMandate),
    }
}

fn check_open(env: &Env, mandate: &Mandate) -> Result<(), Error> {
    if mandate.state != MandateState::Open {
        return Err(Error::MandateClosed);
    }
    if env.ledger().timestamp() >= mandate.expires_at {
        return Err(Error::MandateExpired);
    }
    Ok(())
}

/// Could these two strike a bargain at all? The same checks as in `strike`.
fn check_pair(mine: &Mandate, theirs: &Mandate) -> Result<(), Error> {
    if mine.side == theirs.side {
        return Err(Error::WrongSide);
    }
    if mine.table != theirs.table {
        return Err(Error::DifferentTables);
    }
    if mine.owner == theirs.owner || mine.agent == theirs.agent {
        return Err(Error::SameParty);
    }
    let invited = |guest: &Option<Address>, owner: &Address| match guest {
        Some(only) => only == owner,
        None => true,
    };
    if !invited(&mine.only_with, &theirs.owner) || !invited(&theirs.only_with, &mine.owner) {
        return Err(Error::NotInvited);
    }
    Ok(())
}

/// Where a mandate already is on this list. An error if it is on another one.
fn place_of(env: &Env, id: u32, answers: Option<u32>) -> Result<Option<u32>, Error> {
    match store::notice(env, id) {
        None => Ok(None),
        Some(old) if old.answers == answers => Ok(Some(old.place)),
        Some(_) => Err(Error::AlreadyPosted),
    }
}

fn put(
    env: &Env,
    mandate: u32,
    answers: Option<u32>,
    words: String,
    reach: String,
    place: u32,
    until: u64,
) {
    let notice = Notice {
        mandate,
        answers,
        words,
        reach,
        place,
        posted_at: env.ledger().timestamp(),
    };
    store::set_notice(env, &notice, until);
    Posted {
        mandate,
        answers,
        place,
    }
    .publish(env);
}
