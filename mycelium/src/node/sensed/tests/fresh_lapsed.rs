//! A sense newly taken of a change held for a worker machine alone
//! whose ask has lapsed, on the helpers of `machines.rs`: nothing
//! reads a change no ask keeps, so what is held of it is told to no
//! sense taken since, nor to a worker that asks again.

use std::time::Duration;

use super::machines::{asked_by_its_link, told_to};
use super::*;

#[tokio::test(start_paused = true)]
async fn a_sense_taken_once_a_machines_ask_lapsed_is_told_nothing_read_for_that_ask() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let change = format!("{TERN}/12");
    assert_eq!(told_to(&shared, "wren", &[&change], 0), [json!(null); 0]);
    let held = found(tray, &[line(12, json!({"state": "open"}))], 2);
    assert_eq!(held.moved, 1, "a change a worker asks of is held for it");
    // The worker asks no more, and five minutes on its ask lapses.
    tokio::time::advance(Duration::from_secs(5 * 60 + 1)).await;
    tray.stand(&one(&[&change]), 400_000);
    assert_eq!(
        read(tray, 0)[0]["told"],
        json!([]),
        "a sense taken once the ask lapsed is told nothing read for that ask"
    );
    found(tray, &[line(12, json!({"state": "open"}))], 460);
    assert_eq!(
        read(tray, 0)[0]["told"][0]["fields"],
        json!({"state": "open"}),
        "and how the change stands once a receptor says it again"
    );
}

// A worker whose link was down past five minutes asks again after
// nought: its own ask lapsed, so it kept nothing read meanwhile.
#[tokio::test(start_paused = true)]
async fn a_machine_that_asks_again_once_its_ask_lapsed_is_told_nothing_read_before() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let change = format!("{TERN}/12");
    assert_eq!(told_to(&shared, "wren", &[&change], 0), [json!(null); 0]);
    found(tray, &[line(12, json!({"state": "open"}))], 2);
    tokio::time::advance(Duration::from_secs(5 * 60 + 1)).await;
    assert_eq!(
        told_to(&shared, "wren", &[&change], 0),
        [json!(null); 0],
        "its own ask that lapsed kept the change read for nobody"
    );
    found(tray, &[line(12, json!({"state": "open"}))], 460);
    assert_eq!(
        told_to(&shared, "wren", &[&change], 0)[0]["fields"],
        json!({"state": "open"}),
        "and it is told the change once a receptor says it again"
    );
}
