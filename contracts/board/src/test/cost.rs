//! Measures the compiled board against Stellar's per-transaction limits.
//!
//! Needs the Wasm: run `stellar contract build` first, then
//! `cargo test -- --ignored --nocapture`.

use super::*;

const WASM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../target/wasm32v1-none/release/handpenny_board.wasm"
);
/// Mainnet and testnet, read with `stellar network settings` on 2027-01-01.
const TX_INSTRUCTIONS: i64 = 400_000_000;

#[test]
#[ignore = "needs the compiled contract"]
fn the_longest_notice_takes_a_small_part_of_a_transaction() {
    let wasm = std::fs::read(WASM).expect("run `stellar contract build` first");
    let mut w = World::new();
    w.id = w.env.register(wasm.as_slice(), (&w.handpenny,));
    let words = "x".repeat(MAX_WORDS as usize);
    let reach = "y".repeat(MAX_REACH as usize);
    let table = w.table(&words);
    let buy = w.open_with(&w.buyer, &table, None, 90);
    let sell = w.open_with(&w.seller, &table, None, 90);

    w.post(buy, &words, &reach).unwrap();
    report(&w, "post");
    w.answer(sell, buy, &reach).unwrap();
    report(&w, "answer");
}

fn report(w: &World, what: &str) {
    let used = w.env.cost_estimate().resources();
    std::println!(
        "{what}: {} instructions, {} bytes written",
        used.instructions,
        used.write_bytes
    );
    assert!(used.instructions < TX_INSTRUCTIONS / 20);
}
