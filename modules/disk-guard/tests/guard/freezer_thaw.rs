//! The freezer's part `disk-guard thaw` runs: its dial, waited on a few
//! patiences, and its thaw of every scope the guard made, over the fake
//! manager `freezer.rs` serves.

use crate::freezer::{
    HELD_AT_MOST, HELD_CALL, UNIT, failing, failure, freezer, held_dial, let_go, manager, once,
    refused,
};
use disk_guard::dial::Dialler;
use disk_guard::freezer::{COMMAND_PATIENCES, Freezer, thaw_all, thaw_by};
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Duration;
use test_pace::Timed;

/// The other scope a thaw of two asks after `UNIT`, sorted after it.
pub(crate) const OTHER: &str = "disk-guard-freeze-20.scope";

#[test]
fn thawing_all_thaws_every_scope_the_guard_made_and_says_which() {
    let (freezer, told) = freezer(&[UNIT, OTHER]);
    freezer.freeze(UNIT, &[10], "dd, filling /").unwrap();
    freezer.freeze(OTHER, &[20], "cp, filling /").unwrap();
    assert_eq!(thaw_all(&freezer).unwrap().thawed, [UNIT, OTHER]);
    let calls = told.calls();
    assert!(calls.contains(&format!("thaw {UNIT}")), "{calls:?}");
    assert!(calls.contains(&format!("thaw {OTHER}")), "{calls:?}");
}

#[test]
fn a_thaw_asks_every_scope_past_one_refused_and_says_which() {
    // A refusal by reply is the manager's word on one scope, so those
    // after it are still asked, or each retry would stop there.
    let (freezer, told) = freezer(&[UNIT, OTHER]);
    freezer.freeze(UNIT, &[10], "dd, filling /").unwrap();
    freezer.freeze(OTHER, &[20], "cp, filling /").unwrap();
    *told.thaws_refused.lock().unwrap() = 1;
    let thawing = thaw_all(&freezer).expect("a manager that listed its scopes unasked");
    assert_eq!(thawing.thawed, [OTHER], "the scope after one refused");
    let [(unit, why)] = &thawing.unthawed[..] else {
        panic!("not the one refused said: {:?}", thawing.unthawed);
    };
    assert_eq!(unit, UNIT, "not the scope refused");
    assert!(why.contains("not loaded"), "not why it was refused: {why}");
}

#[test]
fn a_scope_refused_that_is_no_longer_frozen_is_no_miss() {
    // A scope gone, or running, since the list is refused its thaw, but
    // nothing of it is frozen, so the thaw did all there was to do.
    let (freezer, told) = freezer(&[UNIT, OTHER]);
    let units = [(UNIT, "running"), (OTHER, "frozen")];
    for (unit, state) in units {
        told.units.lock().unwrap().insert(unit.to_owned(), state);
    }
    *told.thaws_refused.lock().unwrap() = 1;
    let thawing = thaw_all(&freezer).expect("a manager that listed its scopes unasked");
    assert_eq!(thawing.thawed, [OTHER], "the scope after one refused");
    assert!(thawing.unthawed.is_empty(), "a running scope a miss");
}

#[test]
fn a_thaw_the_manager_leaves_unanswered_ends_as_unasked() {
    // A silence is the manager's, never one scope's, and each ask after
    // it would wait out a patience too, so the thaw ends at it.
    let (freezer, told) = freezer(&[UNIT, OTHER]);
    for unit in [UNIT, OTHER] {
        told.units.lock().unwrap().insert(unit.to_owned(), "frozen");
    }
    let (release, held) = mpsc::channel();
    *told.thaw_held.lock().unwrap() = Some(held);
    let ended = thaw_all(&freezer);
    let why = ended.expect_err("a thaw past its patience read as answered");
    let why = why.to_string();
    assert!(why.contains("timed out"), "not the patience: {why}");
    drop(release);
}

/// How long a slow bus takes to answer its dial: past the guard's
/// patience, and short of a command's patiences by more than a busy
/// host's lateness.
const SLOW_DIAL: Duration = Duration::from_secs(3);

#[test]
fn a_thaw_waits_on_a_bus_slower_than_one_patience() {
    // Nothing takes up a dial a command gave up on, so a command waits
    // on its one dial a few patiences, and a bus slow to shake hands on a
    // nearly full machine still thaws.
    let (connection, told) = manager(&[UNIT]);
    told.units.lock().unwrap().insert(UNIT.to_owned(), "frozen");
    let answers = once(connection);
    let slow = move || {
        std::thread::sleep(SLOW_DIAL);
        answers()
    };
    let thawing = thaw_by(slow).expect("a bus slower than a patience not waited on");
    assert_eq!(thawing.thawed, [UNIT]);
    assert_eq!(told.calls(), [format!("thaw {UNIT}")]);
}

#[test]
fn a_thaw_whose_dial_fails_at_once_says_why_without_dialling_again() {
    let (dial, dialled) = failing();
    let why = thaw_by(dial).expect_err("a dial that failed connected");
    let said = "the session bus's dial failed: the bus went";
    assert!(why.ends_with(said), "not why it failed: {why}");
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "a failed dial dialled again");
}

#[test]
fn a_thaw_dials_afresh_a_bus_whose_kept_dial_failed() {
    // A kept dial's failure may be past, on a bus since come back, so a
    // command dials afresh as the daemon's next call would. Its dial is
    // held past a patience, rather than slept, so it is kept however late
    // a busy host wakes the test, then let go to fail.
    let (connection, told) = manager(&[UNIT]);
    told.units.lock().unwrap().insert(UNIT.to_owned(), "frozen");
    let (still, stays) = mpsc::channel::<()>();
    let (held, _, answered) = held_dial(stays, Err(failure("the bus went")), once(connection));
    let mut dialler = Dialler::new("the session bus", held);
    assert!(dialler.connect().is_err(), "a held dial connected");
    drop(still);
    let_go(&answered);
    let connected = dialler.connect_within(COMMAND_PATIENCES);
    let connection = connected.expect("a bus back after a slow failure not dialled");
    let thawing = thaw_all(&Freezer::new(connection)).unwrap();
    assert_eq!(thawing.thawed, [UNIT]);
}

#[test]
fn a_command_gives_up_on_a_dial_held_past_its_patiences() {
    let (still, stays) = mpsc::channel();
    let (held, holds, _) = held_dial(stays, Err(failure("still held")), refused);
    let mut dialler = Dialler::new("the session bus", held);
    let Err(why) = dialler.connect_within(2) else {
        panic!("a dial held past its patiences connected");
    };
    let said = "the session bus didn't connect within 2 patiences of 2 s";
    assert_eq!(why, said, "not given up on as held");
    let dials = holds.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "a dial under way dialled again");
    drop(still);
}

/// A thaw's five patiences of two seconds, which a busy host only adds to.
const THAW_PATIENCES: Duration = Duration::from_secs(10);

#[test]
fn a_thaw_gives_up_on_a_dial_held_past_its_five_patiences() {
    let (still, stays) = mpsc::channel();
    let (held, holds, _) = held_dial(stays, Err(failure("still held")), refused);
    let timed = Timed::start().short_of(HELD_AT_MOST);
    let Err(why) = thaw_by(held) else {
        panic!("a thaw over a held dial thawed");
    };
    let said = "the session bus didn't connect within 5 patiences of 2 s";
    assert_eq!(why, said, "not given up on after five patiences");
    let waited = timed.elapsed();
    assert!(waited >= THAW_PATIENCES, "given up early: {waited:?}");
    let room = THAW_PATIENCES + HELD_CALL;
    assert!(timed.within(room), "given up late: {}", timed.said(room));
    let dials = holds.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "a dial under way dialled again");
    drop(still);
}
