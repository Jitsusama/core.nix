//! The time a session names as it asks its hold marked parked: kept
//! by its node beside the hold, written anew by each park and taken
//! away by one that names none, and never the park's to lose.

use std::fs;

use serde_json::json;

use super::super::asker::asked;
use super::super::reads::{client_with, worker_machine};
use crate::node::worker::Holdings;

#[tokio::test]
async fn a_time_that_cant_be_read_costs_the_park_nothing() {
    for unread in [
        json!("the day after tomorrow"),
        json!(1_797_466_372_416_i64),
        json!({"at": "2026-12-18T00:12:52Z"}),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), None);
        let held = dir.path().join("held");
        let naming = json!({"ParkOwn": {"wakes_at": unread}});
        let (_, parked) = asked(client_with(&machine, &Holdings::default()), naming).await;
        assert_eq!(parked, json!({"Ok": "Parked"}), "{unread} still parks");
        assert!(
            crate::hold::parked(&held, "5e551011").exists(),
            "{unread}: the hold is marked"
        );
        assert!(
            !held.join("5e551011.wakes").exists(),
            "{unread}: and no time is kept"
        );
    }
}

// A hold that can't be marked keeps no time either: the two are
// written together or not at all.
#[tokio::test]
async fn a_park_that_is_refused_keeps_no_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    fs::create_dir(crate::hold::parked(&held, "5e551011")).expect("a folder in the mark's place");
    let naming = json!({"ParkOwn": {"wakes_at": "2026-12-18T00:12:52Z"}});
    let (_, refused) = asked(client_with(&machine, &Holdings::default()), naming).await;
    assert!(
        refused.get("Err").is_some(),
        "the park is refused: {refused}"
    );
    assert!(!held.join("5e551011.wakes").exists(), "and no time stands");
}
