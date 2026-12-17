//! A worker machine that comes to ask of a change nothing here
//! sensed since a receptor last said it, on the helpers of
//! `machines.rs`: the finding these cases replay, where a worker's
//! cell wanted a change at 12:14:33Z and was told at 12:15:24Z the
//! head an earlier asker's reading held, of 10:39:47Z, which the
//! branch had left at 11:21:08Z. The worker is told nothing of the
//! change until this node's receptor has read it for the ask.

use super::machines::{asked_by_its_link, told_to};
use super::*;

/// The head a reader said while an earlier asker sensed the change.
const BEFORE: &str = "5ff7e2a1ad7e0add97545b5087c2b610996ae540";

/// The head its branch moved to while nothing sensed the change.
const SINCE: &str = "35a4570ec8ab98cd7468d7ca6ac4477e9bfc789d";

#[tokio::test]
async fn a_machine_asking_anew_is_told_no_head_read_before_anything_sensed_its_change() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let change = format!("{TERN}/12");
    // A cell here senses the change, is told its head, and goes.
    tray.stand(&one(&[&change]), 1_000);
    let read_then = json!({"state": "open", "head": BEFORE, "updated": "2026-12-16T10:39:47Z"});
    found(tray, &[line(12, read_then)], 2);
    tray.stand(&BTreeMap::new(), 3_000);
    // Its branch moves on, and nothing reads it; then a worker asks.
    assert_eq!(
        told_to(&shared, "wren", &[&change], 0),
        [json!(null); 0],
        "a worker that comes to ask of a change nothing sensed is told nothing an earlier \
         asker's reading held"
    );
    let read_now = json!({"state": "open", "head": SINCE, "updated": "2026-12-16T11:21:08Z"});
    let moved = found(tray, &[line(12, read_now.clone())], 60);
    assert_eq!(moved.moved, 1, "its ask has the change read, which moved");
    let mut told = line(12, read_now);
    told["ends"] = json!(false);
    assert_eq!(
        told_to(&shared, "wren", &[&change], 0),
        [told],
        "and is told the head read for it"
    );
}
