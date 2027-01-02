extern crate std;

mod answering;
mod cost;
mod posting;
mod rent;
mod signing;

use handpenny::{Handpenny, Seals, Side, Table};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Bytes, BytesN, Env, String,
};

use crate::{Board, BoardClient, Error, Notice, MAX_REACH, MAX_WORDS};

pub const T0: u64 = 1_800_000_000;
pub const DAY: u64 = 86_400;
pub const WORDS: &str = "40 stacking chairs, black, new. Delivered to the hall in Yaba, Lagos.";
pub const URL: &str = "https://agent.example/seller";

/// Somebody with an agent.
pub struct Person {
    pub owner: Address,
    pub agent: Address,
    pub side: Side,
}

pub struct World {
    pub env: Env,
    /// The real contract, not a stand-in.
    pub handpenny: Address,
    pub id: Address,
    pub token: Address,
    pub buyer: Person,
    pub seller: Person,
}

impl World {
    pub fn new() -> Self {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().set_timestamp(T0);
        // Testnet's own numbers: new entries last 7 days and none can pass 180.
        env.ledger().set_min_persistent_entry_ttl(120_960);
        env.ledger().set_max_entry_ttl(3_110_400);
        let handpenny = env.register(Handpenny, ());
        let id = env.register(Board, (&handpenny,));
        let issuer = Address::generate(&env);
        let token = env.register_stellar_asset_contract_v2(issuer).address();
        let buyer = person(&env, Side::Buy);
        let seller = person(&env, Side::Sell);
        World {
            env,
            handpenny,
            id,
            token,
            buyer,
            seller,
        }
    }

    pub fn c(&self) -> BoardClient<'_> {
        BoardClient::new(&self.env, &self.id)
    }

    pub fn contract(&self) -> handpenny::HandpennyClient<'_> {
        handpenny::HandpennyClient::new(&self.env, &self.handpenny)
    }

    pub fn person(&self, side: Side) -> Person {
        person(&self.env, side)
    }

    pub fn text(&self, text: &str) -> String {
        String::from_str(&self.env, text)
    }

    pub fn table(&self, words: &str) -> Table {
        let words = Bytes::from(self.text(words));
        Table {
            brief: self.env.crypto().sha256(&words).to_bytes(),
            token: self.token.clone(),
            step: 1_000_000,
            inspect_secs: 2 * DAY,
            arbiter: None,
        }
    }

    pub fn open_with(&self, p: &Person, table: &Table, only: Option<Address>, days: u64) -> u32 {
        // Nobody strikes here, so any 32 bytes will do as a seal.
        let any = BytesN::from_array(&self.env, &[7; 32]);
        let seals = Seals {
            price: any.clone(),
            deposit: any.clone(),
            days: any,
        };
        let until = self.env.ledger().timestamp() + days * DAY;
        self.contract()
            .open(&p.owner, &p.agent, &p.side, table, &seals, &only, &until)
    }

    /// A mandate at the usual table, for a week.
    pub fn open(&self, p: &Person) -> u32 {
        self.open_with(p, &self.table(WORDS), None, 7)
    }

    pub fn open_both(&self) -> (u32, u32) {
        (self.open(&self.buyer), self.open(&self.seller))
    }

    pub fn post(&self, id: u32, words: &str, reach: &str) -> Result<u32, Error> {
        match self.c().try_post(&id, &self.text(words), &self.text(reach)) {
            Ok(place) => Ok(place.unwrap()),
            Err(error) => Err(error.unwrap()),
        }
    }

    pub fn answer(&self, id: u32, to: u32, reach: &str) -> Result<u32, Error> {
        match self.c().try_answer(&id, &to, &self.text(reach)) {
            Ok(place) => Ok(place.unwrap()),
            Err(error) => Err(error.unwrap()),
        }
    }

    pub fn wait_days(&self, days: u64) {
        let now = self.env.ledger().timestamp();
        self.env.ledger().set_timestamp(now + days * DAY);
        let ledger = self.env.ledger().sequence();
        self.env
            .ledger()
            .set_sequence_number(ledger + days as u32 * 17_280);
    }
}

fn person(env: &Env, side: Side) -> Person {
    Person {
        owner: Address::generate(env),
        agent: Address::generate(env),
        side,
    }
}
