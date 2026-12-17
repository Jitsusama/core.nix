//! A sense newly taken under a node that started again, of a change
//! that rested, on the helpers of `again.rs`: what rests of a change
//! was read before the node stopped, however long ago, so a sense
//! that was told nothing of it is told nothing until a receptor says
//! it again, while the sense that was told of it before takes its
//! record up as it stood, and is told nothing by a change said again
//! as it was, whether it was told of that change before or not.

use super::again::{other, resting_tray, sense, started_again};
use super::*;

#[test]
fn a_sense_newly_taken_after_a_start_is_told_nothing_that_rested_until_it_is_read() {
    let (dir, tray) = resting_tray();
    tray.stand(&one(&[&sense()]), 1_000);
    found(
        &tray,
        &[line(12, json!({"state": "open", "checks": "pending"}))],
        2,
    );
    let read_to = read(&tray, 0)[0]["seq"].clone();
    let again = started_again(&dir, &tray, |_| {});
    // The cell that sensed the change says its sense again, and
    // another comes to sense it.
    let both = cells(&[("aaaaaa", cell("AAAAAA", &[&sense()])), other(&sense())]);
    again.stand(&both, 61_000);
    let stood = again.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
    assert_eq!(
        (&stood[0]["seq"], &stood[0]["told"][0]["changed"]),
        (&read_to, &json!(["checks", "state"])),
        "the record that rested is taken up as it stood"
    );
    let anew = again.of("bbbbbb", "BBBBBB", 0, Proof::Alone);
    assert_eq!(
        (&anew[0]["state"], &anew[0]["told"]),
        (&json!("taken"), &json!([])),
        "and a sense that was told nothing of the change is told nothing a node before \
         this one read, however long ago that was"
    );
    found(&again, &[line(12, json!({"checks": "passing"}))], 120);
    let anew = again.of("bbbbbb", "BBBBBB", 0, Proof::Alone);
    assert_eq!(
        (
            &anew[0]["told"][0]["fields"],
            &anew[0]["told"][0]["changed"]
        ),
        (&json!({"state": "open", "checks": "passing"}), &json!([])),
        "once a receptor reads the change it is told how it stands, as no change"
    );
    let stood = again.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
    assert_eq!(
        stood[0]["told"][0]["changed"],
        json!(["checks"]),
        "and the sense that was told of it before is told what moved"
    );
}

// A council's reading of the first fix: after a start every change
// that rested is said again as it was, and a record taken up as it
// stood was told then of each change beneath it that it had never
// been told of, and its cell woken, though nothing had moved.
#[test]
fn a_record_taken_up_after_a_start_is_told_nothing_by_a_change_said_again_as_it_was() {
    let (dir, tray) = resting_tray();
    // A sense of every change of tern whose checks pass, told of a
    // move of its state alone.
    let wide = format!("{TERN} on=state checks=passing");
    tray.stand(&one(&[&wide]), 1_000);
    let opened = json!({"state": "open", "checks": "pending"});
    found(&tray, &[line(12, opened)], 2);
    // Its checks come to pass, which is no move of its state.
    found(&tray, &[line(12, json!({"checks": "passing"}))], 3);
    assert_eq!(
        read(&tray, 0)[0]["told"],
        json!([]),
        "the sense was told nothing of a move its `on` doesn't name"
    );
    let again = started_again(&dir, &tray, |_| {});
    again.stand(&one(&[&wide]), 61_000);
    let stood = read(&again, 0)[0]["seq"].clone();
    let same = found(&again, &[line(12, json!({"checks": "passing"}))], 120);
    assert_eq!(
        (same.same, same.fed.len()),
        (1, 0),
        "the change said as it rested feeds no cell"
    );
    let record = &read(&again, 0)[0];
    assert_eq!(
        (&record["told"], &record["seq"]),
        (&json!([]), &stood),
        "a node's start tells a record that stood nothing it wasn't told before"
    );
    assert_eq!(
        again.moved_after("aaaaaa", 0).len(),
        0,
        "and wakes no cell by it"
    );
}
