//! A session carried from here that came back, past its connection's
//! close. A carry kept here reads as on its way for the hour after it
//! was ordered, whatever is seen of its session on this machine, so a
//! presence that stands for a kept window is let go
//! (`carried.rs`). A session that came back within that hour runs in
//! a hold begun after it left, and the carry that took it says
//! nothing of a close in that hold: it stands through its program's
//! start-again, is kept where it parks, and stands for its last word
//! where it ends, as any session does.

use std::fs;

use serde_json::json;

use super::super::presence;
use super::carried::{carried, carrying_worker_machine};
use super::kept::rests;
use super::restarts::{ended, says_ended};
use super::{connects, records, says, stands};
use crate::carry::through;
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The session, and the quest its carry names.
const SESSION: &str = "05f6";
const QUEST: &str = "QEST-20261106-KP0L6A";

/// What the log says of a presence let go for a carry.
const LET_GO: &str = "is let go as its connection closes";

/// Writes the done file by which `session` says it left for its
/// carry at `at`.
fn left_at(shared: &Shared<Memory>, session: &str, at: jiff::Timestamp) {
    let scratch = shared.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &shared.machine);
    fs::create_dir_all(&handover).expect("its handover");
    let done = json!({"session": session, "at": at.to_string()});
    fs::write(
        handover.join(format!("{session}.done.json")),
        done.to_string(),
    )
    .expect("it left");
}

/// Keeps in `shared` that the session was carried to tern half an
/// hour ago and came back ([`came_back_from`]).
fn came_back(shared: &Shared<Memory>) {
    came_back_from(shared, 30);
}

/// Keeps in `shared` that the session was carried to tern `minutes`
/// ago and left for it a second after, and has the hold 5e551011 say
/// it began half a minute after that order, as the hold a session
/// arrives in on its way back does.
fn came_back_from(shared: &Shared<Memory>, minutes: i64) {
    let ordered = carried(shared, SESSION, minutes);
    left_at(
        shared,
        SESSION,
        ordered + jiff::SignedDuration::from_secs(1),
    );
    let began = ordered + jiff::SignedDuration::from_secs(30);
    let hold = shared.held.join("5e551011.json");
    records(&hold, "since", json!(began.to_string()));
}

// Seen on a worker machine: a session was carried to another machine
// and carried back half a minute later, into a new hold. Half an hour
// on it parked. Its connection closed a quarter of
// a second before its holder wrote the park, so the hold still read as
// living, and the node let the presence go, its log saying the
// session was carried from here: the carry out, ordered before that
// hold began, still read as on its way. No mark was made for the
// parked hold, the node listed the session no more, and no line could
// wake it.
#[tokio::test]
async fn a_session_back_from_its_carry_that_parks_is_kept_for_its_parked_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let wake = shared.held.join("5e551011.wake");
    came_back(&shared);
    let parking = connects(&shared, &holdings, Some(500));
    let mut parked = presence(SESSION, "3WRKR5");
    parked["state"] = json!("parked");
    let answer = parking.be(parked);
    assert!(answer.is_ok(), "it is present, parked: {answer:?}");
    shared.read_sessions();
    let said = says(LET_GO);
    // It hangs up before its holder has written that the hold parked.
    parking.leave();
    assert!(
        stands(&shared.store, SESSION),
        "it stands as its connection closes in the hold it came back in, which lives"
    );
    assert_eq!(
        says(LET_GO) - said,
        0,
        "and the log says nothing of a carry of it"
    );
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    let own = (shared.store.presences().into_iter()).find(|one| one.session == SESSION);
    let own = own.expect("its presence is kept once its hold has parked");
    assert_eq!(own.body["state"], "parked", "kept as the park it said");
    assert_eq!(
        own.body["wake"].as_str(),
        wake.to_str(),
        "and as woken by the hold it parked in"
    );
    let marked = fs::read_to_string(&mark).unwrap_or_default();
    assert_eq!(
        marked.trim(),
        SESSION,
        "the node marks beside the hold whose presence it keeps"
    );
}

// The same session where its program starts again in place: the
// presence stands for the hold it came back in, past the close and
// past a look, as one no carry took does.
#[tokio::test]
async fn a_session_back_from_its_carry_stands_through_its_programs_start_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    let holdings = Holdings::default();
    came_back(&shared);
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence(SESSION, "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    shared.read_sessions();
    present.leave();
    assert!(
        stands(&shared.store, SESSION),
        "it stands past its close in the hold it came back in"
    );
    holdings.let_go_ended(&shared);
    assert!(
        stands(&shared.store, SESSION),
        "and past a look, while that hold lives"
    );
}

// The same session where it ends for good in the hold it came back
// in: its program says its end and hangs up, its hold ends a moment
// after, and the look that finds the hold ended lets the node's hold
// of the session go. Its end stands on for its last word, as any
// session's does, so the machine that made this one lists what the
// session took back before it lists it no more. It does so whether
// the carry it came back from is half an hour old, or so young that
// its done file reads as a leaving too.
#[tokio::test]
async fn a_session_back_from_its_carry_that_ends_stands_for_its_last_word() {
    let cases = [
        ("its carry is half an hour old", 30),
        ("its carry is five minutes old", 5),
    ];
    for (case, minutes) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = carrying_worker_machine(dir.path());
        let holdings = Holdings::default();
        let hold = shared.held.join("5e551011.json");
        records(&hold, "command", json!(["pi", "--session", SESSION]));
        came_back_from(&shared, minutes);
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(SESSION, "3WRKR5"));
        assert!(answer.is_ok(), "it is present, where {case}: {answer:?}");
        shared.read_sessions();
        let answer = present.be(ended(SESSION, "3WRKR5"));
        assert!(answer.is_ok(), "it ends, where {case}: {answer:?}");
        present.leave();
        fs::remove_file(&hold).expect("the hold's record is taken away");
        holdings.let_go_ended(&shared);
        assert!(
            says_ended(&shared.store, SESSION),
            "its end stands for its last word past the look that finds its hold ended, \
             where {case}"
        );
    }
}
