//! The heavy runs the emptiest machine says it has in hand: its
//! node's count, running and waiting summed, and none said as none.
//! A machine whose node says no such count isn't weighed, so it is
//! never the emptiest.

use serde_json::{Value, json};

use super::machines::in_hand;
use super::{Machine, machine, pack};

/// What a reading says the emptiest of four idle machines has in
/// hand, where that one is `skiff`.
fn said(skiff: Machine) -> Option<Value> {
    let pack = pack(&[
        machine("osprey", 0, 0.0, 40, 3),
        skiff,
        machine("tern", 0, 0.0, 40, 5),
        machine("wren", 0, 0.0, 40, 4),
    ]);
    assert_eq!(pack["emptiest"]["machine"], json!("skiff"), "{pack}");
    pack["emptiest"].get("in_hand").cloned()
}

#[test]
fn the_emptiest_says_the_runs_it_has_in_hand_running_and_waiting_summed() {
    let skiff = || machine("skiff", 0, 0.0, 40, 1);
    assert_eq!(
        said(skiff()),
        Some(json!(0)),
        "a machine that says none in hand is said to have none"
    );
    assert_eq!(
        said(in_hand(skiff(), 1, 2)),
        Some(json!(3)),
        "one running and two waiting are three in hand"
    );
}
