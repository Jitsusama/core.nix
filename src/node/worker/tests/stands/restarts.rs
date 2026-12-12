//! A session that says its end where no hold starts it again, or
//! once its done file says it left for a carry: the end is written
//! as it is said.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::super::super::Holdings;
use super::super::{presence, reads};
use super::{connects, records};
use crate::carry::through;
use crate::node::Shared;
use crate::node::tests::P4242;
use crate::store::Store;
use crate::store::memory::Memory;

/// A presence of `session` that says it ended, as a harness says
/// one before it hangs up.
fn ended(session: &str, address: &str) -> Value {
    let mut said = presence(session, address);
    said["ended"] = json!("2026-11-24T07:05:00Z");
    said
}

/// Whether `store` keeps a presence of `session` that says it
/// ended.
fn says_ended(store: &impl Store, session: &str) -> bool {
    let ended = |body: &Value| body.get("ended").is_some_and(|ended| !ended.is_null());
    (store.presences().iter()).any(|kept| kept.session == session && ended(&kept.body))
}

/// Has the hold whose record is at `hold` keep a command that
/// starts `session` again.
fn names(hold: &Path, session: &str) {
    records(hold, "command", json!(["pi", "--session", session]));
}

/// What becomes of a hold between two looks, done to its record.
type Becomes<'a> = &'a dyn Fn(&Path);

// An end is written as it is said where no hold starts its session
// again. A record whose holder has gone vouches for nothing; nor
// does a hold whose command names no session, or another; nor one
// parked, or asked to end; and an end that is a connection's first
// word is of no session it holds.
#[tokio::test]
async fn an_end_said_where_no_hold_starts_its_session_again_is_written_as_it_is_said() {
    let gone_holder = |hold: &Path| records(hold, "holder", json!(2_000_000_000));
    let unnamed = |hold: &Path| records(hold, "command", json!(["pi"]));
    let anothers = |hold: &Path| names(hold, "0another");
    let parked = |hold: &Path| records(hold, "parked", json!(true));
    let ending = |hold: &Path| {
        fs::write(hold.with_extension("ending"), P4242.to_string()).expect("an end asked for");
    };
    let ways: [(&str, Becomes); 5] = [
        ("09e1", &gone_holder),
        ("09e2", &unnamed),
        ("09e3", &anothers),
        ("09e4", &parked),
        ("09e5", &ending),
    ];
    for (session, vouches_for_nothing) in ways {
        let room = tempfile::tempdir().expect("a temporary folder");
        let shared = reads::room(room.path(), None);
        let hold = shared.held.join("5e551011.json");
        names(&hold, session);
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(session, "3WRKR5"));
        assert!(answer.is_ok(), "{session} is present: {answer:?}");
        vouches_for_nothing(&hold);
        let answer = present.be(ended(session, "3WRKR5"));
        assert!(answer.is_ok(), "{session} says its end: {answer:?}");
        assert!(
            says_ended(&shared.store, session),
            "{session}: the end is written as it is said"
        );
    }

    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::room(room.path(), None);
    names(&shared.held.join("5e551011.json"), "09e6");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(ended("09e6", "3WRKR5"));
    assert!(answer.is_ok(), "an end is its first word: {answer:?}");
    assert!(
        says_ended(&shared.store, "09e6"),
        "an end of a session the connection held none of is written"
    );
}

/// A room in `dir` that shares a scratch, where its sessions hand
/// over what a carry takes.
fn carrying_room(dir: &Path) -> Shared<Memory> {
    let mut shared = reads::room(dir, None);
    shared.scratch = Some(dir.join("scratch"));
    shared
}

/// Writes the done file by which `session`, of the quest its
/// presence names, says it left for a carry `minutes` ago, as a
/// session told to carry does before it ends.
fn left_for_a_carry(shared: &Shared<Memory>, session: &str, minutes: i64) {
    let scratch = shared.scratch.as_ref().expect("it shares a scratch");
    let quest = presence(session, "3WRKR5")["quest"]
        .as_str()
        .map(str::to_owned);
    let handover = through::handover(scratch, &quest.expect("its quest"), &shared.hostname);
    fs::create_dir_all(&handover).expect("its handover");
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let done = json!({"session": session, "at": at.to_string()});
    fs::write(
        handover.join(format!("{session}.done.json")),
        done.to_string(),
    )
    .expect("it left");
}

// A session told to carry puts down what it holds, writes its done
// file and ends by itself, and whoever carries it waits on that end
// before anything is started where it goes. So the end a session
// says once its done file says it left is written as it is said,
// though the hold it ran in lives and names it: a carry's close
// waits on nothing it did not wait on before.
#[tokio::test]
async fn an_end_said_by_a_session_that_left_for_a_carry_is_written_as_it_is_said() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_room(room.path());
    names(&shared.held.join("5e551011.json"), "09f1");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09f1", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    left_for_a_carry(&shared, "09f1", 0);
    let answer = present.be(ended("09f1", "3WRKR5"));
    assert!(answer.is_ok(), "it says its end: {answer:?}");
    assert!(
        says_ended(&shared.store, "09f1"),
        "the end of a session that left for a carry is written as it is said"
    );
}
