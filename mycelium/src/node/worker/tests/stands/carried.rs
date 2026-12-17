//! A seat whose session was carried from here, past its connection's
//! close. A pi its holder runs itself hands its window to the join
//! of its carried session and leaves by a park woken at once, so its
//! hold lives on and runs no session; the presence that stood for
//! that hold was the node's own, and refused the living word of the
//! machine the session went to. So one this node's carries say was
//! carried from here is let go as it closes, and one no carry took
//! stands as it did.

use std::fs;
use std::time::Duration;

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
const SESSION: &str = "05f6";
const QUEST: &str = "QEST-20261106-KP0L6A";

/// Skiff as a room that keeps its carries and shares a scratch, in
/// `dir`.
pub(super) fn carrying_worker_machine(dir: &std::path::Path) -> Shared<Memory> {
    let mut shared = reads::worker_machine(dir, None);
    shared.carries = dir.join("carries.jsonl");
    shared.scratch = Some(dir.join("scratch"));
    shared
}

/// Keeps in `shared`'s carries that `session` was told to carry to
/// tern `minutes` and a second ago, as its node keeps the line before
/// any close; when that was.
pub(super) fn carried(shared: &Shared<Memory>, session: &str, minutes: i64) -> jiff::Timestamp {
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
fn presences_of(shared: &Shared<Memory>, session: &str) -> usize {
    let kept = shared.store.presences();
    kept.iter().filter(|one| one.session == session).count()
}

/// Tern's living word of the seat.
fn on_tern() -> serde_json::Value {
    let mut far = presence(SESSION, "3WRKR5");
    far["machine"] = json!("tern");
    far
}

// What stood before stands still: a seat no carry took from here,
// one whose carry failed before a start was asked where it went, so
// its session runs nowhere else, one beside another session's carry,
// and one whose carry is older than the hour a carried end is read
// for. Each hangs up in a hold that lives, which starts it again.
#[tokio::test]
async fn a_session_no_carry_took_from_here_stands_past_its_close_as_it_did() {
    type Lays = fn(&Shared<Memory>);
    let cases: [(&str, Lays); 4] = [
        ("no carry of it is kept", |_| {}),
        ("its carry failed at its push", |shared| {
            let at = carried(shared, SESSION, 0);
            failed(shared, SESSION, at, "push");
        }),
        ("the carry kept is another session's", |shared| {
            carried(shared, "01b2", 0);
        }),
        ("its carry is past its hour", |shared| {
            carried(shared, SESSION, 61);
        }),
    ];
    for (case, lays) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = carrying_worker_machine(dir.path());
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(SESSION, "3WRKR5"));
        assert!(answer.is_ok(), "it is present: {answer:?}");
        lays(&shared);
        shared.read_sessions();
        present.leave();
        assert!(stands(&shared.store, SESSION), "it stands where {case}");
        holdings.let_go_ended(&shared);
        assert!(
            stands(&shared.store, SESSION),
            "and past a look, where {case}"
        );
    }
}

// A row of 10 December 2026, read in source and seen on no room that
// day: a pi its holder runs itself names the join of its carried
// session as its hold's next command and leaves by a park woken at
// once, so the hold lives and the presence stood. It is the node's
// own, living while the node does, so the word of the machine the
// session went to was refused for as long as the window was kept.
// The node's reading of carried ends can't be asked as it is: seen
// here, its done file written, the carry reads as back.
#[tokio::test]
async fn a_session_carried_from_here_is_let_go_as_it_closes_in_a_hold_that_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence(SESSION, "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    carried(&shared, SESSION, 0);
    left(&shared, SESSION);
    shared.read_sessions();
    assert!(
        !(shared.carried_away().expect("the carries read")).contains(SESSION),
        "seen here with its done file written, its carry reads as back"
    );
    let said = says("is let go as its connection closes");
    present.leave();
    assert!(
        !stands(&shared.store, SESSION),
        "its presence is let go, though the hold it ran in lives"
    );
    (shared.store.put_presence(SESSION, "tern", &on_tern()))
        .expect("the living word of the machine it went to is kept");
    assert_eq!(
        says("is let go as its connection closes") - said,
        1,
        "and the log says so"
    );
}

// One that stood because the carries couldn't be read as it closed
// is let go at the look that reads them.
#[tokio::test]
async fn a_carried_session_that_stood_while_the_carries_were_unread_goes_at_the_look_that_reads_them()
 {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence(SESSION, "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    fs::create_dir(&shared.carries).expect("a folder where the carries are kept");
    shared.read_sessions();
    present.leave();
    assert!(
        stands(&shared.store, SESSION),
        "it stands while what took it can't be read"
    );
    fs::remove_dir(&shared.carries).expect("the folder goes");
    carried(&shared, SESSION, 0);
    left(&shared, SESSION);
    holdings.let_go_ended(&shared);
    assert!(
        !stands(&shared.store, SESSION),
        "the look that reads its carry lets it go"
    );
}

// A lead's term of that day, the gap this opens: a seat whose
// program starts again in place while its own carry is in flight is
// let go at that close and present again as it presents. Across the
// gap nobody is told anything of it, past the five minutes at which
// a seat nothing said again is told of; its carry still reads as on
// its way, so nothing here reopens it; and back, it is the one seat.
#[tokio::test(start_paused = true)]
async fn a_session_started_again_in_place_while_its_carry_is_in_flight_is_told_of_to_nobody_and_is_one_session()
 {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence(SESSION, "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    carried(&shared, SESSION, 0);
    shared.read_sessions();
    present.leave();
    assert!(
        !stands(&shared.store, SESSION),
        "it is let go at that close"
    );
    tokio::time::advance(Duration::from_secs(360)).await;
    holdings.let_go_ended(&shared);
    shared.read_sessions();
    let sessions = shared.lock().state.sessions();
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_mins(10);
    shared.tell_lost(&sessions, later);
    assert!(
        shared.store.message_ids(0).is_empty(),
        "nobody is told of it: no loss, and no seat nothing said again"
    );
    assert!(
        (shared.carried_away().expect("the carries read")).contains(SESSION),
        "its carry reads as on its way, so nothing here opens it again"
    );
    let again = connects(&shared, &holdings, Some(500));
    let answer = again.be(presence(SESSION, "3WRKR5"));
    assert!(answer.is_ok(), "it presents as itself: {answer:?}");
    assert_eq!(presences_of(&shared, SESSION), 1, "and is the one seat");
    shared.read_sessions();
    let seen = shared.lock().state.sessions();
    let seen: Vec<_> = seen.iter().filter(|one| one.id == SESSION).collect();
    assert!(
        matches!(seen.as_slice(), [one] if one.machine == "skiff"),
        "which every read of this node's sessions sees once, here: {seen:?}"
    );
}

// The same term's other half: where that carry then fails before a
// start was asked where it went, the session is brought back and
// presents as itself. Its peers' word of it is the one seat: tern's
// is refused again, and a close in its hold stands as before, its
// carry no end of it any more.
#[tokio::test]
async fn a_session_brought_back_after_its_carry_failed_before_a_start_is_the_one_session_and_stands()
 {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence(SESSION, "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let at = carried(&shared, SESSION, 0);
    left(&shared, SESSION);
    shared.read_sessions();
    present.leave();
    assert!(!stands(&shared.store, SESSION), "it is let go as it closes");
    failed(&shared, SESSION, at, "push");
    let back = connects(&shared, &holdings, Some(500));
    let answer = back.be(presence(SESSION, "3WRKR5"));
    assert!(answer.is_ok(), "it presents as itself: {answer:?}");
    assert_eq!(presences_of(&shared, SESSION), 1, "the one seat");
    let refused = shared.store.put_presence(SESSION, "tern", &on_tern());
    assert!(refused.is_err(), "and no word of tern's stands beside it");
    shared.read_sessions();
    back.leave();
    assert!(
        stands(&shared.store, SESSION),
        "a close in its hold stands again, its carry failed with nothing started"
    );
    assert_eq!(presences_of(&shared, SESSION), 1, "still the one seat");
}
