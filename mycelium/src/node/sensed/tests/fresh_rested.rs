//! A sense newly taken under a node that started again, of a change
//! that rested, on the helpers of `again.rs`: what rests of a change
//! was read before the node stopped, however long ago, so a sense
//! that was told nothing of it is told nothing until a receptor says
//! it again, while the sense that was told of it before takes its
//! record up as it stood.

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
