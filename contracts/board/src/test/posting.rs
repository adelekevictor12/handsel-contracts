use super::*;

#[test]
fn a_notice_says_what_the_mandate_is_about() {
    let w = World::new();
    let id = w.open(&w.buyer);
    assert_eq!(w.c().posted(), 0);
    assert_eq!(w.post(id, WORDS, ""), Ok(1));
    assert_eq!(w.c().posted(), 1);
    assert_eq!(
        w.c().notice(&id),
        Notice {
            mandate: id,
            answers: None,
            words: w.text(WORDS),
            reach: w.text(""),
            place: 1,
            posted_at: T0,
        }
    );
}

#[test]
fn only_the_words_behind_the_hash_can_be_posted() {
    let w = World::new();
    let id = w.open(&w.buyer);
    for wrong in ["", "40 stacking chairs", &WORDS.to_uppercase()] {
        assert_eq!(w.post(id, wrong, ""), Err(Error::BadWords));
    }
    assert_eq!(w.c().posted(), 0);
}

#[test]
fn words_and_reach_can_be_a_thousand_bytes_and_not_one_more() {
    let w = World::new();
    let longest = "x".repeat(MAX_WORDS as usize);
    let longer = "x".repeat(MAX_WORDS as usize + 1);
    let id = w.open_with(&w.buyer, &w.table(&longest), None, 7);
    assert_eq!(
        w.post(id, &longest, &"y".repeat(MAX_REACH as usize + 1)),
        Err(Error::BadReach)
    );
    assert_eq!(w.post(id, &longest, &"y".repeat(MAX_REACH as usize)), Ok(1));
    let id = w.open_with(&w.buyer, &w.table(&longer), None, 7);
    assert_eq!(w.post(id, &longer, ""), Err(Error::BadWords));
}

#[test]
fn posting_again_changes_the_notice_and_keeps_its_place() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    assert_eq!(w.post(buy, WORDS, ""), Ok(1));
    assert_eq!(w.post(sell, WORDS, ""), Ok(2));
    w.wait_days(1);
    assert_eq!(w.post(buy, WORDS, URL), Ok(1));
    assert_eq!(w.c().posted(), 2);
    let notice = w.c().notice(&buy);
    assert_eq!(notice.reach, w.text(URL));
    assert_eq!(notice.posted_at, T0 + DAY);
}

#[test]
fn a_mandate_for_one_owner_only_has_no_public_notice() {
    let w = World::new();
    let only = Some(w.buyer.owner.clone());
    let id = w.open_with(&w.seller, &w.table(WORDS), only, 7);
    assert_eq!(w.post(id, WORDS, URL), Err(Error::NotInvited));
}

#[test]
fn only_an_open_mandate_can_be_posted() {
    let w = World::new();
    assert_eq!(w.post(1, WORDS, ""), Err(Error::NoSuchMandate));
    let (buy, sell) = w.open_both();
    w.contract().revoke(&buy);
    assert_eq!(w.post(buy, WORDS, ""), Err(Error::MandateClosed));

    // The last second is fine, and the one after it is not.
    w.env.ledger().set_timestamp(T0 + 7 * DAY - 1);
    assert_eq!(w.post(sell, WORDS, ""), Ok(1));
    w.env.ledger().set_timestamp(T0 + 7 * DAY);
    assert_eq!(w.post(sell, WORDS, ""), Err(Error::MandateExpired));
}

#[test]
fn a_notice_can_be_taken_down_and_its_place_stays_empty() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    w.post(buy, WORDS, "").unwrap();
    w.c().take_down(&buy);
    assert_eq!(w.c().try_notice(&buy), Err(Ok(Error::NoSuchNotice)));
    assert_eq!(w.c().try_take_down(&buy), Err(Ok(Error::NoSuchNotice)));
    assert_eq!(w.post(sell, WORDS, ""), Ok(2));
    assert_eq!(w.post(buy, WORDS, ""), Ok(3));
}

#[test]
fn a_notice_can_be_taken_down_after_its_mandate_closed() {
    let w = World::new();
    let id = w.open(&w.buyer);
    w.post(id, WORDS, "").unwrap();
    w.contract().revoke(&id);
    w.c().take_down(&id);
    assert_eq!(w.c().try_notice(&id), Err(Ok(Error::NoSuchNotice)));
}
