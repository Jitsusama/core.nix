//! A hold that outlives the session it was for, on a room: the end
//! of such a hold is no word of a session later than that session
//! itself last said anything in its seat. The node keeps a seat's
//! presence standing after its program went, past a hang-up while
//! the hold lives and as parked where its last word was that it
//! parked, so each case here leaves its seat as the worker socket
//! does: one carried away whose hold ended hours after is kept as
//! having left, by the node that saw it and by one started since,
//! and one that spoke on past its leaving is ended by its hold's end
//! all the same.
//!
//! Long because each case stands a room, a seat and a hold of its
//! own with the same few helpers, which a second file would repeat.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use super::kept::rests;
use super::seated::{line_of, looks, minted, worker_machine_keeping};
use super::{connects, records, runs_below, stands};
use crate::carry::through;
use crate::node::Shared;
use crate::node::ended::every;
use crate::node::tests::{P4242, P4343};
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The hold this process is below, as the worker's stand-in lays it,
/// and the one beside it.
const HOLD: &str = "5e551011";
const OTHER: &str = "b0b0d1ce";

fn mins(minutes: i64) -> jiff::SignedDuration {
    jiff::SignedDuration::from_mins(minutes)
}

/// The time `ago` before now.
fn back(ago: jiff::SignedDuration) -> jiff::Timestamp {
    jiff::Timestamp::now() - ago
}

/// The presence of `session` as it last said anything `ago` before
/// now, in `state`.
fn said(session: &str, ago: jiff::SignedDuration, state: &str) -> Value {
    let mut said = super::super::presence(session, "7WRKR1");
    said["at"] = json!(back(ago).to_string());
    said["state"] = json!(state);
    said
}

/// Keeps, in `room`, a carry of `session` to kestrel ordered `ago`
/// before now.
fn carried(node: &Shared<Memory>, session: &str, ago: jiff::SignedDuration) {
    let carry = json!({"at": back(ago).to_string(), "by": "person", "session": session,
                       "address": "0E98", "quest": "QEST-20261115-HARBOR", "from": "skiff",
                       "to": "kestrel"});
    crate::carry::ordered::keep(&node.carries, &carry).expect("the carry is kept");
}

/// Ends `hold` of `room` as its holder does, `ago` before now: its
/// record goes, how it ended is kept, and the node lets go what
/// stood for it.
fn over(node: &Shared<Memory>, holdings: &Holdings, hold: &str, ago: jiff::SignedDuration) {
    fs::remove_file(node.held.join(format!("{hold}.json"))).expect("its record goes");
    let outcome = json!({"id": hold, "command": ["pi"], "since": "2026-11-28T06:00:00Z",
                         "at": back(ago).to_string(), "code": 0, "asked": true});
    fs::write(node.held.join(format!("{hold}.ended")), outcome.to_string()).expect("kept");
    holdings.let_go_ended(node);
}

/// The line the file of seats in `dir` keeps of `session`, if any.
fn seat_of(dir: &Path, session: &str) -> Option<Value> {
    let kept = fs::read_to_string(dir.join("seats-work.jsonl")).ok()?;
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["session"] == session)
}

/// Whether `kept`, a line of the ends, says its session left.
fn left(kept: Option<&Value>) -> bool {
    kept.is_some_and(|kept| kept["until"].is_string() && kept["why"].is_null())
}

// Our round on the marked holds (000016 F16), and HBZALA's word that
// it is the wrong end still on main (323d7b21): a hold's end was
// read as its seat saying something here then. A seat carried away
// whose program went and whose hold lived on past the hour its
// carry is taken for, the node keeping its presence standing all
// the while, was noted ended as that hold ended, while it ran where
// it went.
#[tokio::test]
async fn a_hold_that_outlives_a_session_that_hung_up_and_left_ends_no_such_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 21);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(150));
    // Its program goes, carried on, and the hold lives.
    present.leave();
    assert!(stands(&machine.store, &seat), "the node keeps its presence");
    looks(&machine);
    assert_eq!(line_of(&file, &seat), None, "it stands, its hold living");
    over(&machine, &holdings, HOLD, mins(10));
    assert!(!stands(&machine.store, &seat), "let go as its hold ended");
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it is kept as having left: {kept:?}");
}

// The same of a seat that left as a room's session leaves on a
// carry: it says it parked and marks its own hold parked, so the
// node keeps it there, to be woken, until the other machine holds
// it. Where that hold is ended later than one leaving could still
// speak here, its end is no end of that seat.
#[tokio::test]
async fn a_hold_a_carried_session_left_parked_ends_no_such_session_hours_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 22);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let hold = machine.held.join(format!("{HOLD}.json"));
    rests(&hold, false);
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(150));
    (present.be(said(&seat, mins(149), "parked"))).expect("it says it parked");
    rests(&hold, true);
    present.leave();
    assert!(stands(&machine.store, &seat), "the node keeps its park");
    looks(&machine);
    assert_eq!(line_of(&file, &seat), None, "it stands, parked to be woken");
    over(&machine, &holdings, HOLD, mins(10));
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it is kept as having left: {kept:?}");
}

// What a seat last said is kept past the node's life once its
// presence is seen there no more, and a node started after reads
// it: of a seat kept before any node kept that, when it was taken
// as the hold's. Neither node saw a presence of either since.
#[tokio::test]
async fn a_node_started_since_knows_what_a_session_last_said_as_the_one_before_kept_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (spoke, taken) = (minted(mins(400), 23), minted(mins(400), 24));
    let sessions = [
        json!({"session": spoke, "hold": HOLD, "since": back(mins(390)).to_string(),
               "seen": back(mins(390)).to_string(), "spoke": back(mins(180)).to_string()}),
        json!({"session": taken, "hold": HOLD, "since": back(mins(180)).to_string(),
               "seen": back(mins(180)).to_string()}),
    ];
    let laid: Vec<String> = sessions.iter().map(Value::to_string).collect();
    fs::write(dir.path().join("seats-work.jsonl"), laid.join("\n") + "\n").expect("laid");
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    for session in [&spoke, &taken] {
        carried(&machine, session, mins(150));
    }
    over(&machine, &Holdings::default(), HOLD, mins(10));
    looks(&machine);
    for session in [&spoke, &taken] {
        let kept = line_of(&file, session);
        assert!(left(kept.as_ref()), "{session} left: {kept:?}");
    }
}

// What the node started after reads is written as a seat's presence
// is first seen there no more: what it last said, as it said it.
#[tokio::test]
async fn what_a_session_last_said_is_kept_once_its_presence_is_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 25);
    let (machine, _file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    let last = said(&seat, mins(170), "idle");
    present.be(last.clone()).expect("it says more");
    looks(&machine);
    present.leave();
    over(&machine, &holdings, HOLD, mins(10));
    looks(&machine);
    let kept = seat_of(dir.path(), &seat).expect("its seat is kept");
    assert_eq!(kept["spoke"], last["at"], "what it last said: {kept}");
}

// A held program that says a seat whose hold is over keeps that
// hold's end from being judged while it says so. One that left, its
// hold ending hours after, was let stand so, since the end read as
// its own word here, and noted ended once what said it left was
// cleared away and the program said it no more (our round 000020
// F7).
#[tokio::test]
async fn a_session_another_hold_says_is_judged_as_having_left_though_its_hold_ended_late() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 28);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(150));
    present.leave();
    over(&machine, &holdings, HOLD, mins(10));
    // A program of the hold beside it says that session.
    runs_below(dir.path(), P4343);
    let other = connects(&machine, &holdings, Some(500));
    other.be(said(&seat, mins(0), "idle")).expect("present");
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it is kept as having left: {kept:?}");
    fs::remove_file(&machine.carries).expect("its carry is cleared away");
    over(&machine, &holdings, OTHER, mins(0));
    other.leave();
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "and stays so: {kept:?}");
}

// An end keeps the rules its node judged it by, as it is noted: on
// a room, that a hold's end ends only its seat, and no later than
// that seat spoke. What purges on an end reads them (HBZALA,
// 323d7b21), and a line an older node wrote says none.
#[tokio::test]
async fn an_end_a_machine_notes_keeps_the_rules_it_was_judged_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 29);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(20), "idle")).expect("present");
    looks(&machine);
    over(&machine, &holdings, HOLD, mins(10));
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat).expect("it is kept");
    assert_eq!(
        (&kept["why"], &kept["by"]),
        (&json!("ended"), &json!(["seat", "spoke"])),
        "as ended, by a room's rules: {kept}"
    );
}

// A seat that spoke on past the hour its carry is taken for never
// left by it: its hold's end is its end, as it was.
#[tokio::test]
async fn a_session_that_spoke_on_past_its_carrys_hour_is_ended_by_its_holds_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(300), 26);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(240), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(180));
    present
        .be(said(&seat, mins(20), "idle"))
        .expect("it says more");
    looks(&machine);
    over(&machine, &holdings, HOLD, mins(10));
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat).expect("it is kept");
    assert_eq!(kept["why"], json!("ended"), "as ended: {kept}");
}

// One with nothing saying it left is ended as its hold ended, by
// when the holder says it did, whatever it last said.
#[tokio::test]
async fn a_session_with_no_word_of_leaving_is_ended_as_its_hold_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(300), 27);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(240), "idle")).expect("present");
    looks(&machine);
    over(&machine, &holdings, HOLD, mins(10));
    let ended = fs::read_to_string(machine.held.join(format!("{HOLD}.ended"))).expect("kept");
    let ended: Value = serde_json::from_str(&ended).expect("an outcome");
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat).expect("it is kept");
    assert_eq!(
        (&kept["why"], &kept["at"]),
        (&json!("ended"), &ended["at"]),
        "as ended when its hold was: {kept}"
    );
}

// A hold's end stays the latest its seat is taken to have spoken:
// one whose presence says a later time than its hold ended, with a
// carry that hold's end falls within, left by it as it did.
#[tokio::test]
async fn a_session_is_taken_to_have_spoken_no_later_than_its_hold_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(300), 30);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(5), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(150));
    over(&machine, &holdings, HOLD, mins(100));
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it is kept as having left: {kept:?}");
}

// A node started since takes what a seat last said as the one
// before kept it, over when the seat was taken: one kept as having
// spoken past its carry's hour is ended by its hold's end.
#[tokio::test]
async fn what_was_kept_of_a_sessions_last_word_is_read_over_when_it_was_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = minted(mins(400), 31);
    let kept = json!({"session": session, "hold": HOLD, "since": back(mins(390)).to_string(),
                      "seen": back(mins(390)).to_string(), "spoke": back(mins(20)).to_string()});
    fs::write(dir.path().join("seats-work.jsonl"), kept.to_string() + "\n").expect("laid");
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    carried(&machine, &session, mins(180));
    over(&machine, &Holdings::default(), HOLD, mins(10));
    looks(&machine);
    let kept = line_of(&file, &session).expect("it is kept");
    assert_eq!(kept["why"], json!("ended"), "as ended: {kept}");
}

// A session a living hold's command names stands past its own
// seat's end, though a presence it left in that seat says it spoke
// past its carry's hour: both readings of one look take the same
// last word (our round 000020 F8, F13).
#[tokio::test]
async fn a_claimed_session_with_an_ended_presence_in_its_session_stands_by_one_reading() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(300), 32);
    let (node, file) = worker_machine_keeping(dir.path(), Some(P4343), &[]);
    let holdings = Holdings::default();
    let present = connects(&node, &holdings, Some(500));
    present.be(said(&seat, mins(20), "idle")).expect("present");
    looks(&node);
    carried(&node, &seat, mins(180));
    let command = json!(["pi", "--session", seat]);
    records(&node.held.join(format!("{HOLD}.json")), "command", command);
    // Its presence is left in its seat, ended, as one a node before
    // this put is, and that seat's hold is over.
    let body = (node.store.presences().into_iter())
        .find(|kept| kept.session == seat)
        .expect("its presence");
    fs::remove_file(node.held.join(format!("{OTHER}.json"))).expect("its record goes");
    let outcome = json!({"id": OTHER, "command": ["pi"], "since": "2026-11-28T06:00:00Z",
                         "at": back(mins(10)).to_string(), "code": 0, "asked": true});
    fs::write(
        node.held.join(format!("{OTHER}.ended")),
        outcome.to_string(),
    )
    .expect("kept");
    node.store.start_here(&seat, (*body.body).clone(), false);
    looks(&node);
    assert_eq!(line_of(&file, &seat), None, "it stands, claimed");
}

// Our round on the rules an end is judged by (000021 F2, F5, F10,
// F14): they are the noting's, never the keeper's. An end a node
// before this one noted of a seat, with no rules or with others
// than this node's, is kept as it was noted for as long as its
// hold's end is what says it, look after look.
#[tokio::test]
async fn an_end_a_node_before_noted_keeps_the_rules_it_was_noted_by() {
    for (case, by) in [("none", json!(null)), ("others", json!(["own"]))] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let session = minted(mins(400), 31);
        let taken = back(mins(390)).to_string();
        let laid = json!({"session": session, "hold": HOLD, "since": taken, "seen": taken,
                          "spoke": back(mins(180)).to_string()});
        fs::write(dir.path().join("seats-work.jsonl"), format!("{laid}\n")).expect("laid");
        let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
        over(&machine, &Holdings::default(), HOLD, mins(10));
        let ended = fs::read(machine.held.join(format!("{HOLD}.ended"))).expect("how it ended");
        let ended: Value = serde_json::from_slice(&ended).expect("an outcome");
        let mut noted = json!({"session": session, "since": back(mins(5)).to_string(),
                               "at": ended["at"], "why": "ended"});
        if !by.is_null() {
            noted["by"] = by.clone();
        }
        let began = json!({"began": back(mins(9 * 24 * 60)).to_string()});
        fs::write(&file, format!("{began}\n{noted}\n")).expect("the ends are laid");
        machine.ends = Arc::new(every::kept_in(&file));
        // Its seat's hold ended as asked, which its end is told once,
        // the rest as it was noted.
        let mut told = noted.clone();
        told["how"] = json!("asked");
        told["how_from"] = json!("seat");
        for look in 1..=2 {
            looks(&machine);
            let kept = line_of(&file, &session);
            assert_eq!(kept.as_ref(), Some(&told), "{case}, look {look}");
        }
    }
}

/// The quest the worker's stand-in presence says it works on.
const QUEST: &str = "QEST-20261106-KP0L6A";

/// Gives `machine` a scratch of quests under `dir`, and answers where
/// its sessions of [`QUEST`] hand over.
fn handing(machine: &mut Shared<Memory>, dir: &Path) -> std::path::PathBuf {
    let scratch = dir.join("scratch");
    machine.scratch = Some(scratch.clone());
    through::handover(&scratch, QUEST, &machine.hostname)
}

/// Lays in `handover` the done file `session` writes as it leaves
/// for a carry, said `ago` before now.
fn done(handover: &Path, session: &str, ago: jiff::SignedDuration) {
    fs::create_dir_all(handover).expect("the handover");
    let said = json!({"session": session, "at": back(ago).to_string()});
    let file = handover.join(format!("{session}{}", through::DONE));
    fs::write(file, said.to_string()).expect("its done file");
}

/// Has `session` refuse the carry kept of it, as it writes so in
/// the handover of the quest that carry names, under `dir`.
fn refuses(machine: &Shared<Memory>, dir: &Path, session: &str) {
    let scratch = dir.join("scratch");
    let handover = through::handover(&scratch, "QEST-20261115-HARBOR", &machine.hostname);
    fs::create_dir_all(&handover).expect("the handover");
    let refusal = json!({"session": session, "why": "it holds a lease",
                         "at": jiff::Timestamp::now().to_string()});
    let file = handover.join(format!("{session}.refused.json"));
    fs::write(file, refusal.to_string()).expect("a refusal");
}

/// Lays in `handover` the mark that `session` started on `to`, as
/// the machine it was carried to writes it, now.
fn started(handover: &Path, session: &str, to: &str) {
    fs::create_dir_all(handover).expect("the handover");
    let file = handover.join(format!("{session}.started"));
    fs::write(file, format!("{session}\n{to}\n")).expect("its start's mark");
}

// HBZALA's row on the rules an end is judged by (ea8a8850 (b)): a
// seat that left with no carry kept here is known to have left by
// what it wrote in its quest's handover alone, and the node finds
// that only through the quest its presence names. It kept nothing
// of the leaving while that presence stood, so once the hold ended,
// the presence let go with it, such a seat was noted ended, the
// done file standing or cleared away with its quest's scratch.
#[tokio::test]
async fn a_leaving_seen_while_a_session_stood_is_kept_once_what_said_it_is_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 41);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    done(&handover, &seat, mins(175));
    // Its program goes, carried on, and the hold lives.
    present.leave();
    looks(&machine);
    assert_eq!(line_of(&file, &seat), None, "it stands, its hold living");
    fs::remove_dir_all(dir.path().join("scratch")).expect("its scratch is cleared");
    over(&machine, &holdings, HOLD, mins(10));
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it is kept as having left: {kept:?}");
}

// The same of a seat that left parked, as a room's session leaves
// on a carry, and of a node started after the one that saw it
// leave: the leaving is kept with the seat, in its file.
#[tokio::test]
async fn a_leaving_kept_with_a_parked_session_is_read_by_a_node_started_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 42);
    let (mut machine, _file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let hold = machine.held.join(format!("{HOLD}.json"));
    rests(&hold, false);
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    done(&handover, &seat, mins(175));
    (present.be(said(&seat, mins(176), "parked"))).expect("it says it parked");
    rests(&hold, true);
    present.leave();
    assert!(stands(&machine.store, &seat), "the node keeps its park");
    looks(&machine);
    fs::remove_dir_all(dir.path().join("scratch")).expect("its scratch is cleared");
    // A node started since reads the seats that one kept, and sees
    // the hold end.
    let since = tempfile::tempdir().expect("a temporary folder");
    let sessions = "seats-work.jsonl";
    fs::copy(dir.path().join(sessions), since.path().join(sessions)).expect("the seats it kept");
    let (after, file) = worker_machine_keeping(since.path(), Some(P4242), &[]);
    over(&after, &Holdings::default(), HOLD, mins(10));
    looks(&after);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it is kept as having left: {kept:?}");
}

// What is kept of a seat's leaving is kept once: what says it left
// may say so later at each look, as another machine's word of it
// does each minute, and is no cause to write while what is kept
// covers what the seat last said.
#[tokio::test]
async fn a_leaving_kept_of_a_session_is_kept_once_though_what_says_it_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 46);
    let (mut machine, _file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    done(&handover, &seat, mins(175));
    looks(&machine);
    let first = seat_of(dir.path(), &seat).expect("its seat")["left"].clone();
    assert!(first["until"].is_string(), "kept with it: {first}");
    done(&handover, &seat, mins(170));
    looks(&machine);
    let kept = seat_of(dir.path(), &seat).expect("its seat");
    assert_eq!(kept["left"], first, "what was kept covers it still");
}

// What says a seat left is a file any program of the room's
// account can lay, timed as it likes. What the node keeps of one
// says no later than such a sign seen at that look could: a quarter
// of an hour on.
#[tokio::test]
async fn a_leaving_kept_says_no_later_than_a_quarter_hour_past_its_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 52);
    let (mut machine, _file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    // A done file that says nothing read, timed thirty days on.
    fs::create_dir_all(&handover).expect("the handover");
    let file = handover.join(format!("{seat}{}", through::DONE));
    let ahead = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(720);
    (fs::File::create(&file))
        .and_then(|done| done.set_modified(ahead.into()))
        .expect("a done file timed ahead");
    looks(&machine);
    let kept = seat_of(dir.path(), &seat).expect("its seat is kept");
    let until: jiff::Timestamp = (kept["left"]["until"].as_str())
        .and_then(|until| until.parse().ok())
        .expect("a leaving is kept with it");
    let most = jiff::Timestamp::now() + jiff::SignedDuration::from_mins(15);
    assert!(until <= most, "no later than a quarter hour on: {until}");
}

// A leaving something beside a carry's order said, as the done
// file a session writes, is not taken back by a carry it refused:
// a session refuses a carry, and nothing else that says it left.
#[tokio::test]
async fn a_leaving_a_done_file_said_outlives_the_refusal_of_a_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 55);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    done(&handover, &seat, mins(175));
    carried(&machine, &seat, mins(170));
    looks(&machine);
    refuses(&machine, dir.path(), &seat);
    fs::remove_dir_all(&handover).expect("what it wrote is cleared");
    looks(&machine);
    let kept = seat_of(dir.path(), &seat).expect("its seat");
    assert!(kept["left"]["until"].is_string(), "kept still: {kept}");
    over(&machine, &holdings, HOLD, mins(10));
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it is kept as having left: {kept:?}");
}

// A seat that came back, spoke, and left again is kept by its
// later leaving: one kept that no longer covers what the seat last
// said gives way to one seen that does.
#[tokio::test]
async fn a_leaving_seen_after_a_session_spoke_past_the_one_kept_takes_its_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 56);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    done(&handover, &seat, mins(175));
    looks(&machine);
    present
        .be(said(&seat, mins(100), "idle"))
        .expect("it says more");
    done(&handover, &seat, mins(95));
    looks(&machine);
    present.leave();
    fs::remove_dir_all(dir.path().join("scratch")).expect("its scratch is cleared");
    over(&machine, &holdings, HOLD, mins(10));
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(
        left(kept.as_ref()),
        "it left again, and is kept so: {kept:?}"
    );
}

// Our council 000025 (F4, F8): nothing laid the mark of a start,
// so the machine a seat went to was kept and given back by no test.
// The mark alone names that machine, and is cleared away with the
// rest of its quest's scratch.
#[tokio::test]
async fn the_machine_a_session_started_on_is_kept_with_it_where_it_is_a_machines_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (seat, other) = (minted(mins(200), 57), minted(mins(200), 58));
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    started(&handover, &seat, "tern");
    looks(&machine);
    present.leave();
    fs::remove_dir_all(dir.path().join("scratch")).expect("its scratch is cleared");
    over(&machine, &holdings, HOLD, mins(10));
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it is kept as having left: {kept:?}");
    assert_eq!(
        kept.expect("its line")["to"],
        "tern",
        "for the machine its mark named"
    );

    // A mark is a file any program of the seat's account writes: a
    // word of it that is no machine's name is kept with no seat.
    let beside = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, _file) = worker_machine_keeping(beside.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, beside.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present
        .be(said(&other, mins(180), "idle"))
        .expect("present");
    looks(&machine);
    started(&handover, &other, &"../tern ".repeat(40));
    looks(&machine);
    let kept = seat_of(beside.path(), &other).expect("its seat");
    assert!(
        kept["left"]["until"].is_string() && kept["left"]["to"].is_null(),
        "its leaving is kept, and no such word of where: {kept}"
    );
}

// A seat that spoke on past the leaving kept of it never left by
// it: its hold's end is its end, what said it left cleared away or
// not.
#[tokio::test]
async fn a_session_that_spoke_on_past_what_said_it_left_is_ended_by_its_holds_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 47);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let handover = handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    done(&handover, &seat, mins(175));
    looks(&machine);
    present
        .be(said(&seat, mins(100), "idle"))
        .expect("it says more");
    looks(&machine);
    present.leave();
    fs::remove_dir_all(dir.path().join("scratch")).expect("its scratch is cleared");
    over(&machine, &holdings, HOLD, mins(10));
    looks(&machine);
    let kept = line_of(&file, &seat).expect("it is kept");
    assert_eq!(kept["why"], "ended", "it spoke on, and ended here: {kept}");
}

// A seat that refused its carry and ended before the node looked
// again is ended: the carry it refused says no leaving, whatever a
// look before the refusal saw of it.
#[tokio::test]
async fn a_session_that_refused_its_carry_and_ended_within_a_look_is_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 48);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(150));
    looks(&machine);
    refuses(&machine, dir.path(), &seat);
    over(&machine, &holdings, HOLD, mins(10));
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat).expect("it is kept");
    assert_eq!(kept["why"], "ended", "having refused: {kept}");
}

// A seat that runs on while a carry of it is in its hour stands:
// what is seen of a leaving unseats none that speaks.
#[tokio::test]
async fn a_session_that_runs_on_through_its_carrys_hour_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(20), 49);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(5), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(3));
    for _ in 0..2 {
        present
            .be(said(&seat, mins(0), "idle"))
            .expect("it says more");
        looks(&machine);
        assert!(stands(&machine.store, &seat), "it runs here");
        assert_eq!(line_of(&file, &seat), None, "and stands, noted nowhere");
    }
}

// What a carry's order alone said of a seat goes as the session
// refuses its newest carry, though the order kept is an older one:
// the person orders again, and the session refuses that.
#[tokio::test]
async fn a_session_that_refused_a_later_carry_than_the_one_kept_of_it_is_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 53);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(150));
    looks(&machine);
    carried(&machine, &seat, mins(140));
    looks(&machine);
    refuses(&machine, dir.path(), &seat);
    looks(&machine);
    over(&machine, &holdings, HOLD, mins(10));
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat).expect("it is kept");
    assert_eq!(kept["why"], "ended", "having refused the later: {kept}");
}

// A seat a carry was ordered of that left later by a done file
// left by the later of the two, as its ends line says until when:
// what one sign says never hides what a later one does.
#[tokio::test]
async fn a_session_that_left_later_than_the_leaving_kept_of_it_left_by_the_later() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 54);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    handing(&mut machine, dir.path());
    let scratch = dir.path().join("scratch");
    let handover = through::handover(&scratch, "QEST-20261115-HARBOR", &machine.hostname);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(150));
    looks(&machine);
    // It speaks past its carry's hour, and leaves by a done file,
    // with no look between.
    present
        .be(said(&seat, mins(80), "idle"))
        .expect("it says more");
    done(&handover, &seat, mins(75));
    over(&machine, &holdings, HOLD, mins(10));
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat);
    assert!(left(kept.as_ref()), "it left: {kept:?}");
    // By the done file, a quarter hour past it, and not by its
    // carry's hour, which ended half an hour sooner.
    let until: jiff::Timestamp = (kept.expect("its line")["until"].as_str())
        .and_then(|until| until.parse().ok())
        .expect("until when it could have spoken");
    let about = back(mins(60));
    let apart = until.duration_since(about).abs();
    assert!(
        apart < jiff::SignedDuration::from_mins(5),
        "by the later of the two: {until}, about {about}"
    );
}

// A carry's order is kept with the carries, which give it back at
// the hold's end, and a carry refused says no leaving: so nothing of
// a carry's order is kept with the seat, and a refusal has nothing
// kept to take back (our council 000025, F1, F6, F11, F17).
#[tokio::test]
async fn a_carrys_order_alone_keeps_nothing_with_its_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 45);
    let (mut machine, _file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    handing(&mut machine, dir.path());
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(150));
    looks(&machine);
    let kept = seat_of(dir.path(), &seat).expect("its seat");
    assert!(
        kept["left"].is_null(),
        "nothing is kept of it there: {kept}"
    );
}

// The trace our council 000025 found (F1): a seat ordered carried
// that wrote a done file, refused the carry, and spoke on past the
// quarter hour its done file is taken for but inside the hour its
// carry was, ended as its hold ended. The carry's hour, kept beside
// the done file, outlived the refusal in the head before this one.
#[tokio::test]
async fn a_session_that_refused_and_spoke_past_its_done_file_is_ended_by_its_holds_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 59);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    handing(&mut machine, dir.path());
    let scratch = dir.path().join("scratch");
    let handover = through::handover(&scratch, "QEST-20261115-HARBOR", &machine.hostname);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    carried(&machine, &seat, mins(170));
    done(&handover, &seat, mins(169));
    looks(&machine);
    refuses(&machine, dir.path(), &seat);
    present
        .be(said(&seat, mins(120), "idle"))
        .expect("it says more");
    looks(&machine);
    over(&machine, &holdings, HOLD, mins(10));
    present.leave();
    looks(&machine);
    let kept = line_of(&file, &seat).expect("it is kept");
    assert_eq!(kept["why"], "ended", "having refused and spoken on: {kept}");
}

// Our council 000025 (F21): a seat is its hold's whatever else its
// line says. A word of its leaving that doesn't read costs that
// word and never the seat, so its hold's end is still its end.
#[tokio::test]
async fn a_session_whose_kept_leaving_doesnt_read_is_a_session_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = minted(mins(200), 60);
    let (machine, _file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let holdings = Holdings::default();
    let present = connects(&machine, &holdings, Some(500));
    present.be(said(&seat, mins(180), "idle")).expect("present");
    looks(&machine);
    present.leave();
    looks(&machine);
    // A node started since reads the seats that one kept, one of
    // them saying of its leaving what no node wrote.
    let since = tempfile::tempdir().expect("a temporary folder");
    let sessions = "seats-work.jsonl";
    let kept = fs::read_to_string(dir.path().join(sessions)).expect("the seats it kept");
    let marred: Vec<String> = (kept.lines())
        .map(|line| {
            let mut line: Value = serde_json::from_str(line).expect("a line of JSON");
            if line["session"] == seat.as_str() {
                line["left"] = json!({"until": 7, "to": ["tern"]});
            }
            line.to_string()
        })
        .collect();
    fs::write(since.path().join(sessions), marred.join("\n") + "\n").expect("the seats, marred");
    let (after, file) = worker_machine_keeping(since.path(), Some(P4242), &[]);
    over(&after, &Holdings::default(), HOLD, mins(10));
    looks(&after);
    let kept = line_of(&file, &seat).expect("its seat was read, and its end is noted");
    assert_eq!(kept["why"], "ended", "{kept}");
}
