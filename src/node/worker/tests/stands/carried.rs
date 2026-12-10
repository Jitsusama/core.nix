//! A seat whose session was carried from here, past its connection's
//! close. A pi its holder runs itself hands its window to the join
//! of its carried session and leaves by a park woken at once, so its
//! hold lives on and runs no session; the presence that stood for
//! that hold was the node's own, and refused the living word of the
//! machine the session went to. So one this node's carries say was
//! carried from here is let go as it closes, and one no carry took
//! stands as it did.

use std::fs;

use serde_json::json;

use super::super::presence;
use super::super::reads;
use super::{connects, says, stands};
use crate::carry::{ordered, through};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The seat, and the quest its presence says.
const SEAT: &str = "05f6";
const QUEST: &str = "QEST-20261106-KP0L6A";

/// Skiff as a room that keeps its carries and shares a scratch, in
/// `dir`.
fn carrying_room(dir: &std::path::Path) -> Shared<Memory> {
    let mut shared = reads::room(dir, None);
    shared.carries = dir.join("carries.jsonl");
    shared.scratch = Some(dir.join("scratch"));
    shared
}

/// Keeps in `shared`'s carries that `session` was told to carry to
/// tern `minutes` and a second ago, as its node keeps the line before
/// any close; when that was.
fn carried(shared: &Shared<Memory>, session: &str, minutes: i64) -> jiff::Timestamp {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(60 * minutes + 1);
    let line = json!({"at": at.to_string(), "by": "3WRKR5", "session": session,
                      "address": "3WRKR5", "quest": QUEST, "from": "skiff", "to": "tern",
                      "why": "skiff is short of memory", "fence": "none"});
    ordered::keep(&shared.carries, &line).expect("the carry is kept");
    at
}

/// Keeps that the carry of `session` begun `at` failed at `step`.
fn failed(shared: &Shared<Memory>, session: &str, at: jiff::Timestamp, step: &str) {
    let failure = json!({"failed": format!("{session}:{at}"), "step": step,
                         "said": jiff::Timestamp::now().to_string()});
    ordered::keep(&shared.carries, &failure).expect("its failure is kept");
}

/// Writes the done file by which `session` says it left for its
/// carry, now.
fn left(shared: &Shared<Memory>, session: &str) {
    let scratch = shared.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &shared.hostname);
    fs::create_dir_all(&handover).expect("its handover");
    let done = json!({"session": session, "at": jiff::Timestamp::now().to_string()});
    fs::write(
        handover.join(format!("{session}.done.json")),
        done.to_string(),
    )
    .expect("it left");
}

/// How many presences of `session` the store of `shared` keeps.
fn seats(shared: &Shared<Memory>, session: &str) -> usize {
    let kept = shared.store.presences();
    kept.iter().filter(|one| one.session == session).count()
}

/// Tern's living word of the seat.
fn on_tern() -> serde_json::Value {
    let mut far = presence(SEAT, "3WRKR5");
    far["machine"] = json!("tern");
    far
}

// What stood before stands still: a seat no carry took from here,
// one whose carry failed before a start was asked where it went, so
// its session runs nowhere else, one beside another session's carry,
// and one whose carry is older than the hour a carried end is read
// for. Each hangs up in a hold that lives, which starts it again.
#[tokio::test]
async fn a_seat_no_carry_took_from_here_stands_past_its_close_as_it_did() {
    type Lays = fn(&Shared<Memory>);
    let cases: [(&str, Lays); 4] = [
        ("no carry of it is kept", |_| {}),
        ("its carry failed at its push", |shared| {
            let at = carried(shared, SEAT, 0);
            failed(shared, SEAT, at, "push");
        }),
        ("the carry kept is another session's", |shared| {
            carried(shared, "01b2", 0);
        }),
        ("its carry is past its hour", |shared| {
            carried(shared, SEAT, 61);
        }),
    ];
    for (case, lays) in cases {
        let room = tempfile::tempdir().expect("a temporary folder");
        let shared = carrying_room(room.path());
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(SEAT, "3WRKR5"));
        assert!(answer.is_ok(), "it is present: {answer:?}");
        lays(&shared);
        shared.read_sessions();
        present.leave();
        assert!(stands(&shared.store, SEAT), "it stands where {case}");
        holdings.let_go_ended(&shared);
        assert!(stands(&shared.store, SEAT), "and past a look, where {case}");
    }
}
