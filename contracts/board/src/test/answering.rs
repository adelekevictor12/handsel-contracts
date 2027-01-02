use super::*;
use handpenny::{Slips, Terms};
use handpenny_seal::{seal, slip, Bound};
use soroban_sdk::token::{StellarAssetClient, TokenClient};

#[test]
fn an_answer_says_how_to_reach_the_agent() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    assert_eq!(w.c().answered(&buy), 0);
    assert_eq!(w.answer(sell, buy, URL), Ok(1));
    assert_eq!(w.c().answered(&buy), 1);
    assert_eq!(
        w.c().notice(&sell),
        Notice {
            mandate: sell,
            answers: Some(buy),
            words: w.text(""),
            reach: w.text(URL),
            place: 1,
            posted_at: T0,
        }
    );
    // It is not on the public list.
    assert_eq!(w.c().posted(), 0);
}

#[test]
fn each_mandate_has_a_list_of_answers_of_its_own() {
    let w = World::new();
    let others = [w.person(Side::Sell), w.person(Side::Sell)];
    let (buy, sell) = w.open_both();
    let second = w.open(&w.person(Side::Buy));
    assert_eq!(w.answer(sell, buy, URL), Ok(1));
    assert_eq!(w.answer(w.open(&others[0]), buy, URL), Ok(2));
    assert_eq!(w.answer(w.open(&others[1]), second, URL), Ok(1));
    assert_eq!((w.c().answered(&buy), w.c().answered(&second)), (2, 1));
}

#[test]
fn answering_again_changes_the_answer_and_keeps_its_place() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    w.answer(sell, buy, URL).unwrap();
    assert_eq!(w.answer(sell, buy, "https://new.example"), Ok(1));
    assert_eq!(w.c().answered(&buy), 1);
    assert_eq!(w.c().notice(&sell).reach, w.text("https://new.example"));
}

#[test]
fn a_mandate_is_in_one_place_at_a_time() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    let other = w.open(&w.person(Side::Buy));
    w.answer(sell, buy, URL).unwrap();
    assert_eq!(w.answer(sell, other, URL), Err(Error::AlreadyPosted));
    assert_eq!(w.post(sell, WORDS, URL), Err(Error::AlreadyPosted));
    w.c().take_down(&sell);
    assert_eq!(w.post(sell, WORDS, URL), Ok(1));
    assert_eq!(w.answer(sell, buy, URL), Err(Error::AlreadyPosted));
}

#[test]
fn an_answer_needs_a_way_to_go_on() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    let longest = "y".repeat(MAX_REACH as usize);
    assert_eq!(w.answer(sell, buy, ""), Err(Error::BadReach));
    let longer = "y".repeat(MAX_REACH as usize + 1);
    assert_eq!(w.answer(sell, buy, &longer), Err(Error::BadReach));
    assert_eq!(w.answer(sell, buy, &longest), Ok(1));
}

#[test]
fn only_somebody_who_could_strike_a_bargain_can_answer() {
    let w = World::new();
    let buy = w.open(&w.buyer);
    let usual = w.table(WORDS);
    let answer = |p: &Person, table: &Table, only: Option<Address>| {
        w.answer(w.open_with(p, table, only, 7), buy, URL)
    };
    let Person { owner, agent, .. } = &w.buyer;

    let same_side = w.person(Side::Buy);
    assert_eq!(answer(&same_side, &usual, None), Err(Error::WrongSide));

    for other in [
        w.table("39 stacking chairs"),
        Table {
            step: 1,
            ..usual.clone()
        },
        Table {
            token: Address::generate(&w.env),
            ..usual.clone()
        },
        Table {
            inspect_secs: DAY,
            ..usual.clone()
        },
        Table {
            arbiter: Some(Address::generate(&w.env)),
            ..usual.clone()
        },
    ] {
        assert_eq!(answer(&w.seller, &other, None), Err(Error::DifferentTables));
    }

    let same_owner = Person {
        owner: owner.clone(),
        ..w.person(Side::Sell)
    };
    assert_eq!(answer(&same_owner, &usual, None), Err(Error::SameParty));
    let same_agent = Person {
        agent: agent.clone(),
        ..w.person(Side::Sell)
    };
    assert_eq!(answer(&same_agent, &usual, None), Err(Error::SameParty));

    let someone = Some(Address::generate(&w.env));
    assert_eq!(answer(&w.seller, &usual, someone), Err(Error::NotInvited));
    let you = Some(owner.clone());
    assert_eq!(answer(&w.seller, &usual, you), Ok(1));
}

#[test]
fn a_mandate_for_one_owner_only_hears_from_nobody_else() {
    let w = World::new();
    let only = Some(w.seller.owner.clone());
    let buy = w.open_with(&w.buyer, &w.table(WORDS), only, 7);
    let stranger = w.open(&w.person(Side::Sell));
    assert_eq!(w.answer(stranger, buy, URL), Err(Error::NotInvited));
    assert_eq!(w.answer(w.open(&w.seller), buy, URL), Ok(1));
}

#[test]
fn both_mandates_have_to_be_open() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    assert_eq!(w.answer(99, buy, URL), Err(Error::NoSuchMandate));
    assert_eq!(w.answer(sell, 99, URL), Err(Error::NoSuchMandate));
    w.contract().revoke(&buy);
    assert_eq!(w.answer(sell, buy, URL), Err(Error::MandateClosed));

    let short = w.open_with(&w.buyer, &w.table(WORDS), None, 1);
    w.env.ledger().set_timestamp(T0 + DAY - 1);
    assert_eq!(w.answer(sell, short, URL), Ok(1));
    w.env.ledger().set_timestamp(T0 + DAY);
    assert_eq!(w.answer(sell, short, URL), Err(Error::MandateExpired));
}

/// The board reads mandates with types of its own, so this takes one through
/// every state that the real contract can give it.
#[test]
fn a_mandate_that_struck_a_bargain_is_closed() {
    let w = World::new();
    let env = &w.env;
    env.cost_estimate().budget().reset_unlimited();
    let seed = BytesN::from_array(env, &[3; 32]);
    let sealed = |bound| Seals {
        price: seal(env, bound, 50, 10_000, &seed).unwrap(),
        deposit: seal(env, bound, 50, 100, &seed).unwrap(),
        days: seal(env, bound, 50, 365, &seed).unwrap(),
    };
    let proved = |bound| Slips {
        price: slip(env, bound, 50, 50, 10_000, &seed).unwrap(),
        deposit: slip(env, bound, 50, 50, 100, &seed).unwrap(),
        days: slip(env, bound, 50, 50, 365, &seed).unwrap(),
    };
    let open = |p: &Person, bound| {
        let (table, until) = (w.table(WORDS), T0 + DAY);
        let seals = sealed(bound);
        w.contract()
            .open(&p.owner, &p.agent, &p.side, &table, &seals, &None, &until)
    };
    let buy = open(&w.buyer, Bound::AtMost);
    let sell = open(&w.seller, Bound::AtLeast);
    let money = 50 * w.table(WORDS).step;
    StellarAssetClient::new(env, &w.token).mint(&w.buyer.owner, &money);
    TokenClient::new(env, &w.token).approve(&w.buyer.owner, &w.handpenny, &money, &1_000);
    let terms = Terms {
        buy,
        sell,
        price: 50,
        deposit: 50,
        days: 50,
    };
    w.contract()
        .strike(&terms, &proved(Bound::AtMost), &proved(Bound::AtLeast));

    assert_eq!(w.post(buy, WORDS, ""), Err(Error::MandateClosed));
    assert_eq!(w.answer(sell, buy, URL), Err(Error::MandateClosed));
}
