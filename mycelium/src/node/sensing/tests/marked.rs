//! What a sense taken again after a look's wait is told changed,
//! each a case of `super`: the fields that moved while it waited, and
//! those its cell was told moved and never read.

use super::*;

/// How many records `fields` of the change `unit`, said at `now`,
/// moved.
fn said(sensing: &Sensing, unit: &str, fields: &Value, now: i64) -> usize {
    let line = json!({"unit": unit, "fields": fields});
    let found = sensing.tray.found("changes", &[line], now);
    found.map_or(0, |found| found.moved)
}

// A cell left out by a look while it hadn't yet read a move was told
// only what moved during the wait once its sense was taken again: the
// field it was told moved before, and never read, was marked nowhere.
#[test]
fn a_sense_taken_again_keeps_the_moves_its_cell_had_not_read() {
    let three = format!("{SKIFF}/3");
    let (sensing, judged) = two_sensing(&three);
    sensing.keep(judged(&["aaaaaa", "bbbbbb"]), 1_000);
    let fields = |draft: &str, checks: &str| json!({"draft": draft, "checks": checks});
    assert_eq!(said(&sensing, &three, &fields("no", "pending"), 2_000), 1);
    assert_eq!(said(&sensing, &three, &fields("no", "passing"), 2_500), 1);
    sensing.keep(judged(&["bbbbbb"]), 3_000);
    assert_eq!(
        said(&sensing, &three, &fields("yes", "passing"), 4_000),
        1,
        "the other cell's sense holds the unit, so its move is kept"
    );
    sensing.keep(judged(&["aaaaaa", "bbbbbb"]), 15_000);
    let read = sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
    assert_eq!(
        read[0]["told"][0]["changed"],
        json!(["checks", "draft"]),
        "it is told the field that moved while it waited and the one it never read moved"
    );
}
