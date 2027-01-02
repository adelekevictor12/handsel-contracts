//! Error codes. Those that the Handpenny contract has too keep its numbers. See
//! `SPEC.md` section 11.

use soroban_sdk::contracterror;

#[contracterror]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    // The same as in the Handpenny contract.
    NoSuchMandate = 1,
    SameParty = 6,
    WrongSide = 7,
    MandateClosed = 8,
    MandateExpired = 9,
    DifferentTables = 10,
    NotInvited = 11,

    // The board's own.
    NoSuchNotice = 40,
    BadWords = 41,
    BadReach = 42,
    AlreadyPosted = 43,
}
