//! What a record that rested and was newly taken, a unit beneath its
//! sense having moved while it waited its turn, marks as moved: each
//! field it tells of that unit, since what rested names the fields it
//! was told and not what they held. A cell that waits for a word is
//! told the move as one, never only how the unit stands, so a merge
//! made while its node started again isn't lost to it.

use super::again::{of_all, other, sense, started_again, told_apart, told_twice};
use super::*;

/// The fields `told` marks as moved of the unit `unit` of tern.
fn marked(told: &[Value], unit: u64) -> Vec<Value> {
    let unit = json!(format!("{TERN}/{unit}"));
    let units = told.iter().filter_map(|record| record["told"].as_array());
    let of_it = units.flatten().find(|one| one["unit"] == unit);
    let changed = of_it.and_then(|one| one["changed"].as_array());
    changed.cloned().unwrap_or_default()
}

#[test]
fn a_move_made_while_a_record_waited_its_turn_is_marked_as_moved() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, |_| {});
    let beside = other(&sense());
    again.stand(&cells(std::slice::from_ref(&beside)), 61_000);
    let merged = found(&again, &[line(12, json!({"state": "merged"}))], 62);
    assert_eq!(merged.moved, 1, "the change moved before AAAAAA's turn");
    let aaaaaa = ("aaaaaa", cell("AAAAAA", &[&sense()]));
    again.stand(&cells(&[beside, aaaaaa]), 63_000);
    let told = read(&again, count);
    let moved = marked(&told, 12);
    assert!(
        moved.contains(&json!("state")),
        "the state that moved is marked, so a cell waiting for a word has one: {told:?}"
    );
}

#[test]
fn a_change_first_said_while_a_record_waited_its_turn_is_marked_as_moved() {
    let (dir, tray) = told_apart();
    let count = tray.seq();
    let again = started_again(&dir, &tray, |_| {});
    let beside = other(&format!("{TERN}/14"));
    again.stand(&cells(std::slice::from_ref(&beside)), 61_000);
    let opened = found(&again, &[line(14, json!({"state": "open"}))], 62);
    assert_eq!(opened.moved, 1, "14 was first said before AAAAAA's turn");
    let aaaaaa = ("aaaaaa", cell("AAAAAA", &[&of_all()]));
    again.stand(&cells(&[beside, aaaaaa]), 63_000);
    let told = read(&again, count);
    assert_eq!(
        (marked(&told, 14), marked(&told, 13)),
        (vec![json!("state")], vec![]),
        "the change first said is marked, and one that never moved isn't: {told:?}"
    );
}
