//! Who pays for storage, and for how long. See `SPEC.md` section 10.

use super::*;
use crate::Key;
use soroban_sdk::testutils::storage::{Instance as _, Persistent as _};

const LEDGERS_PER_DAY: u32 = 17_280;

impl World {
    fn days_left(&self, key: Key) -> u32 {
        self.env.as_contract(&self.id, || {
            self.env.storage().persistent().get_ttl(&key) / LEDGERS_PER_DAY
        })
    }

    fn contract_ttl(&self) -> u32 {
        self.env
            .as_contract(&self.id, || self.env.storage().instance().get_ttl())
    }
}

#[test]
fn a_notice_lasts_as_long_as_its_mandate() {
    let w = World::new();
    for (days, lasts) in [(1, 6), (45, 45), (90, 90)] {
        let id = w.open_with(&w.buyer, &w.table(WORDS), None, days);
        let place = w.post(id, WORDS, "").unwrap();
        assert_eq!(w.days_left(Key::Notice(id)), lasts);
        assert_eq!(w.days_left(Key::Place(place)), lasts);
    }
}

#[test]
fn a_list_of_answers_lasts_as_long_as_what_they_answer() {
    let w = World::new();
    let buy = w.open_with(&w.buyer, &w.table(WORDS), None, 60);
    let sell = w.open_with(&w.seller, &w.table(WORDS), None, 20);
    w.answer(sell, buy, URL).unwrap();
    assert_eq!(w.days_left(Key::Answered(buy)), 60);
    assert_eq!(w.days_left(Key::Answer(buy, 1)), 20);
    assert_eq!(w.days_left(Key::Notice(sell)), 20);
}

#[test]
fn no_user_ever_pays_for_the_board_itself() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    w.wait_days(6);
    let before = w.contract_ttl();
    assert_eq!(before, 120_960 - 1 - 6 * LEDGERS_PER_DAY);
    w.post(buy, WORDS, "").unwrap();
    w.answer(sell, buy, URL).unwrap();
    w.c().take_down(&buy);
    assert_eq!(w.contract_ttl(), before);
}
