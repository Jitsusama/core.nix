//! How a session this node keeps for a parked hold stands in the node's own
//! records of sessions, which a launcher sorts them by: parked, by what the
//! node itself kept, since the marker a session's harness leaves is in the
//! session's account and the node reads its own.

use serde_json::{Value, json};

use super::super::presence;
use super::connects;
use super::kept::{parks, rests, said_as};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// How the node of `shared` says `session` stands, its sessions
/// judged anew: null where its record says nothing of it.
pub(super) fn stands_as(shared: &Shared<Memory>, session: &str) -> Value {
    shared.read_sessions();
    let records = crate::daemon::Holds::records(shared, "session").unwrap_or_default();
    let record = records.get(&format!("session:{session}"));
    record
        .and_then(|record| serde_json::from_str::<Value>(record.as_str()).ok())
        .map_or(Value::Null, |record| record["standing"].clone())
}

// The rooms' read of a wake on a proof room, 7 December 2026: a seat
// parked through its node and woken by it stood as ended everywhere
// while it slept. A node said a session parked only where its own
// account held the harness's marker of the park; a room's seat marks
// it in the seat's account, so its node stood it closed, as one that
// quit, and would tell its quest's orchestrator it had ended. The
// node keeps that seat's presence for the hold it parked in and
// marks which it kept: its own word, and enough to say it is parked.
#[tokio::test]
async fn a_session_kept_for_a_parked_hold_stands_parked_by_what_its_node_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    assert!(
        crate::node::standing::parked(&shared.parked).is_empty(),
        "the node's account holds no marker of any park"
    );
    // One that says it parked which the node kept for no hold: a
    // session's own word, and no park without its marker.
    let mut napper = presence("0n4p", "4NAPR1");
    napper["state"] = json!("parked");
    shared.store.start_here("0n4p", napper, false);

    parks(&shared, &holdings, &hold);
    holdings.let_go_ended(&shared);
    holdings.let_go_ended(&shared);
    assert_eq!(
        stands_as(&shared, "05f6"),
        json!("parked"),
        "kept for its parked hold, it is parked"
    );
    assert_ne!(
        stands_as(&shared, "0n4p"),
        json!("parked"),
        "one the node kept for no hold is parked on its marker alone"
    );

    // Woken, the program its hold starts is that session, running.
    rests(&hold, false);
    let program = connects(&shared, &holdings, Some(500));
    said_as(&program, "idle").expect("woken, it is that session");
    assert_eq!(stands_as(&shared, "05f6"), json!("running"), "woken");
}

// Our council 000093 (F1, F21): a seat says it parked while its
// program still runs, so those watching the sessions read it closed
// then. The node's mark is made after, as its connection closes, and
// changes no session, so nothing told them: a launcher watching a
// quiet room kept the seat closed while it slept, though a plain
// read said parked.
#[tokio::test]
async fn those_watching_the_sessions_are_told_as_a_session_is_kept_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    rests(&hold, false);
    let parking = connects(&shared, &holdings, Some(500));
    said_as(&parking, "parked").expect("it is present, parked");
    assert_ne!(
        stands_as(&shared, "05f6"),
        json!("parked"),
        "its word alone, before its hold parks, is no park"
    );
    let told = *shared.said.sessions.borrow();

    rests(&hold, true);
    parking.leave();
    holdings.let_go_ended(&shared);
    let after = *shared.said.sessions.borrow();
    assert!(
        after > told,
        "told as the node kept it: {told} then {after}"
    );
    assert_eq!(stands_as(&shared, "05f6"), json!("parked"), "and parked");
}
