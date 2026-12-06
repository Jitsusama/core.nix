//! The freezer's part `disk-guard thaw` runs: its dial, waited on a few
//! patiences, and its thaw of every scope the guard made, over the fake
//! manager `freezer.rs` serves.

use crate::freezer::{
    BUSY, HELD_AT_MOST, HELD_CALL, UNIT, failing, failure, freezer, held_dial, let_go, manager,
    once, refused,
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

/// The scopes of a thaw's list, each beside its refusal.
fn units_of(refused: &[(String, String)]) -> Vec<&str> {
    refused.iter().map(|(unit, _)| unit.as_str()).collect()
}

/// A scope listed that the manager no longer has, sorted between `UNIT`
/// and `OTHER`.
const GONE: &str = "disk-guard-freeze-15.scope";

#[test]
fn a_scope_refused_that_is_gone_or_running_is_no_miss_but_kept() {
    // A scope gone, or running, since the list is refused its thaw, but
    // nothing of it is frozen, so the thaw did all there was to do; the
    // refusal is kept, as the only sign a thaw was tried.
    let (freezer, told) = freezer(&[UNIT, OTHER]);
    let units = [(UNIT, "running"), (GONE, "frozen"), (OTHER, "frozen")];
    for (unit, state) in units {
        told.units.lock().unwrap().insert(unit.to_owned(), state);
    }
    *told.thaws_refused.lock().unwrap() = 2;
    let thawing = thaw_all(&freezer).expect("a manager that listed its scopes unasked");
    assert_eq!(thawing.thawed, [OTHER], "the scope after those refused");
    assert!(thawing.unthawed.is_empty(), "a scope not frozen a miss");
    let kept = &thawing.not_frozen;
    assert_eq!(units_of(kept), [UNIT, GONE], "not each not frozen");
    let refusals = kept.iter().all(|(_, why)| why.contains("not loaded"));
    assert!(refusals, "a refusal not kept: {kept:?}");
    assert_eq!(thawing.unanswered, None, "a silence where all answered");
}

#[test]
fn a_scope_refused_is_a_miss_in_every_state_but_running() {
    // Thawing is a thaw under way, or stuck, and a state this code never
    // names may be frozen: each is a miss, which a retry ends once the
    // scope runs, where read as done it would hide a writer stopped.
    let misses = [
        "thawing",
        "freezing",
        "frozen",
        "frozen-by-parent",
        "freezing-by-parent",
        "",
    ];
    for state in misses {
        let (freezer, told) = freezer(&[UNIT]);
        told.units.lock().unwrap().insert(UNIT.to_owned(), state);
        *told.thaws_refused.lock().unwrap() = 1;
        let thawing = thaw_all(&freezer).expect("a manager that listed its scopes unasked");
        let missed = units_of(&thawing.unthawed);
        assert_eq!(missed, [UNIT], "{state:?}: not a miss");
        let none = thawing.not_frozen.is_empty();
        assert!(none, "{state:?}: said not frozen");
    }
}

#[test]
fn a_scope_refused_in_a_state_unnamed_or_unsaid_is_a_miss() {
    // Only a scope known to be running, or gone, is no miss: a state this
    // code never names, or a manager that won't say, may be frozen.
    let (freezer, told) = freezer(&[UNIT]);
    let units = [(UNIT, "frozen-by-parent"), (BUSY, "frozen")];
    for (unit, state) in units {
        told.units.lock().unwrap().insert(unit.to_owned(), state);
    }
    *told.thaws_refused.lock().unwrap() = 2;
    let thawing = thaw_all(&freezer).expect("a manager that listed its scopes unasked");
    let missed = units_of(&thawing.unthawed);
    assert_eq!(missed, [UNIT, BUSY], "not each scope that may be frozen");
    let none = thawing.not_frozen.is_empty();
    assert!(none, "a scope maybe frozen said not");
    assert_eq!(thawing.unanswered, None, "a refusal taken for a silence");
}

#[test]
fn a_lookup_unanswered_after_a_refusal_keeps_the_refusal_and_ends_the_thaw() {
    // The scope after the silent lookup is never asked, but named.
    let (freezer, told) = freezer(&[UNIT, OTHER]);
    for unit in [UNIT, OTHER] {
        told.units.lock().unwrap().insert(unit.to_owned(), "frozen");
    }
    *told.thaws_refused.lock().unwrap() = 1;
    let (release, held) = mpsc::channel();
    *told.lookup_held.lock().unwrap() = Some(held);
    let timed = Timed::start().short_of(TWO_PATIENCES);
    let thawing = thaw_all(&freezer).expect("a manager that listed its scopes unasked");
    let ended = timed.within(HELD_CALL);
    let said = timed.said(HELD_CALL);
    assert!(ended, "asked on past the lookup's silence: {said}");
    assert_eq!(units_of(&thawing.unthawed), [UNIT], "the refusal not kept");
    assert_eq!(thawing.unasked, [OTHER], "not the scope never asked");
    let thawed_after = told.calls().contains(&format!("thaw {OTHER}"));
    assert!(!thawed_after, "asked on past the lookup's silence");
    let none = thawing.thawed.is_empty();
    assert!(none, "thawed past the lookup's silence");
    let silence = thawing.unanswered.unwrap_or_default();
    let named = silence.starts_with(&format!("asking after {UNIT}: "));
    let named = named && silence.contains("timed out");
    assert!(named, "not the silence: {silence}");
    drop(release);
}

/// Two of the guard's patiences of 2 s, which a walk that went on past
/// a silence would wait at least.
const TWO_PATIENCES: Duration = Duration::from_secs(4);

#[test]
fn a_thaw_the_manager_leaves_unanswered_ends_at_the_silence() {
    // Each ask after a silence would wait out a patience too, so the thaw
    // ends at it, naming the ask.
    let (freezer, told) = freezer(&[UNIT, OTHER]);
    for unit in [UNIT, OTHER] {
        told.units.lock().unwrap().insert(unit.to_owned(), "frozen");
    }
    let (release, held) = mpsc::channel();
    *told.thaw_held.lock().unwrap() = Some(held);
    let timed = Timed::start().short_of(TWO_PATIENCES);
    let thawing = thaw_all(&freezer).expect("a manager that listed its scopes unasked");
    let ended = timed.within(HELD_CALL);
    let said = timed.said(HELD_CALL);
    assert!(ended, "asked on past the silence: {said}");
    let silence = thawing.unanswered.clone().unwrap_or_default();
    let named = silence.starts_with(&format!("thawing {UNIT}: "));
    let named = named && silence.contains("timed out");
    assert!(named, "not the silence: {silence}");
    let none = thawing.thawed.is_empty() && thawing.unthawed.is_empty();
    let none = none && thawing.not_frozen.is_empty();
    assert!(none, "asked on past the silence: {thawing:?}");
    assert_eq!(thawing.unasked, [OTHER], "not the scope never asked");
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
