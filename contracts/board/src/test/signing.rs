//! Who has to sign. The other tests let every signature pass.

use super::*;
use soroban_sdk::{
    testutils::{AuthorizedFunction, AuthorizedInvocation},
    IntoVal, Symbol, Val, Vec,
};

/// The one signature that the last call asked for: whose, and on what.
fn signed(w: &World) -> (Address, Symbol, Vec<Val>) {
    let all = w.env.auths();
    assert_eq!(all.len(), 1);
    let (who, AuthorizedInvocation { function, .. }) = all[0].clone();
    let AuthorizedFunction::Contract((contract, name, args)) = function else {
        panic!("not a call");
    };
    assert_eq!(contract, w.id);
    (who, name, args)
}

#[test]
fn the_agent_signs_for_its_own_mandate_and_nobody_else_does() {
    let w = World::new();
    let env = &w.env;
    let (buy, sell) = w.open_both();
    let name = |name| Symbol::new(env, name);
    let (words, none, url) = (w.text(WORDS), w.text(""), w.text(URL));

    w.c().post(&buy, &words, &none);
    let args = (buy, words, none).into_val(env);
    assert_eq!(signed(&w), (w.buyer.agent.clone(), name("post"), args));

    w.c().answer(&sell, &buy, &url);
    let args = (sell, buy, url).into_val(env);
    assert_eq!(signed(&w), (w.seller.agent.clone(), name("answer"), args));

    w.c().take_down(&sell);
    let args = (sell,).into_val(env);
    assert_eq!(
        signed(&w),
        (w.seller.agent.clone(), name("take_down"), args)
    );
}

#[test]
fn nothing_works_without_a_signature() {
    let w = World::new();
    let (buy, sell) = w.open_both();
    w.post(buy, WORDS, "").unwrap();
    w.env.set_auths(&[]);
    let (words, url) = (w.text(WORDS), w.text(URL));
    assert!(w.c().try_post(&buy, &words, &url).is_err());
    assert!(w.c().try_answer(&sell, &buy, &url).is_err());
    assert!(w.c().try_take_down(&buy).is_err());
    assert_eq!(w.c().notice(&buy).reach, w.text(""));
    assert_eq!(w.c().answered(&buy), 0);
}
