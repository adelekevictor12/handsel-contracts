//! Events. Each one carries the id of the mandate it is about.

use soroban_sdk::contractevent;

/// A notice is on the board, or was changed.
#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posted {
    #[topic]
    pub mandate: u32,
    /// The mandate it answers. None if it is public.
    #[topic]
    pub answers: Option<u32>,
    pub place: u32,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakenDown {
    #[topic]
    pub mandate: u32,
}
