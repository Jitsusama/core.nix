//! One look of the carrier as the daemon runs it: what it journals, and
//! what it leaves on disk before its lots run, with the clock stepped
//! between looks.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MOST_MS, Carrier, Looking, WAITS};
use serde_json::{Value, json};

use super::again::{C1, C2, asleep_an_hour, resumes_owed};
use super::carry::{heard, keep, runs_on_mac};
use super::{Machine, json, machine, plan, scratch};

/// What a look from this machine at `at` journals.
fn look(looking: &mut Looking, state: &Path, at: u64, here: &mut Machine) -> Vec<String> {
    looking.look(&plan(), state, "here", at, here)
}

/// Whether `lines` hold one line, telling that the Mac couldn't take the
/// resume of `C1`.
fn told_resume_failed(lines: &[String]) -> bool {
    lines.len() == 1 && lines[0].starts_with(&format!("<4>couldn't give mac the resume of {C1}"))
}

#[test]
fn a_failure_told_ahead_of_the_clock_is_told_an_hour_from_the_look_after_the_step() {
    let state = scratch("look-told-ahead");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &[C1], &mut carrier, &mut here);
    let failed = asleep_an_hour(&state, &mut carrier, &mut here);
    carrier.keep(&state).expect("the waits are kept");

    let (mut looking, unread) = Looking::kept(&state, failed);
    assert_eq!(unread, None, "the waits are read");
    let told = look(&mut looking, &state, failed + AGAIN_MOST_MS, &mut here);
    assert!(
        told_resume_failed(&told),
        "the resume fails at its hour and is told: {told:?}"
    );

    // The clock steps back past the hour it was told at, and a look sees
    // it with nothing failing in it.
    let stepped = look(&mut looking, &state, 5_000, &mut here);
    assert!(
        stepped.is_empty(),
        "nothing is tried in the look after the step, so nothing is told: {stepped:?}"
    );
    let asked = runs_on_mac(&here);
    let early = look(&mut looking, &state, 5_000 + AGAIN_MOST_MS - 1, &mut here);
    assert!(
        early.is_empty() && runs_on_mac(&here) == asked,
        "the resume waits out its hour from the step: {early:?}"
    );
    let again = look(&mut looking, &state, 5_000 + AGAIN_MOST_MS, &mut here);
    assert!(
        told_resume_failed(&again),
        "at its hour it fails and is told, since the look after the step read the line as \
         told then, not as told an hour before this try: {again:?}"
    );
}

/// Keeps under `state` a wait for a room gone, whose resume of `C1` last
/// failed at `at`, as a carrier would have.
fn room_failed(state: &Path, at: u64) {
    let room = json!({"failed_at": at, "backed_from": at, "wait": AGAIN_MOST_MS, "tried": [C1]});
    let waits = json!({ "machines": { "room": room } });
    fs::write(state.join(WAITS), waits.to_string()).expect("the waits are kept");
}

/// When the room's wait under `waits` last failed and backed off from.
fn room_stamps(waits: &Value) -> [Value; 2] {
    let room = &waits["machines"]["room"];
    [room["failed_at"].clone(), room["backed_from"].clone()]
}

#[test]
fn a_wait_read_as_now_is_kept_before_any_lot_runs() {
    let state = scratch("look-kept-first");
    let ahead = 3 * AGAIN_MOST_MS;
    room_failed(&state, ahead);
    let (mut looking, _) = Looking::kept(&state, ahead);
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let mut here = Machine {
        peek: Some(state.join(WAITS)),
        ..machine()
    };

    let lines = look(&mut looking, &state, 5_000, &mut here);
    assert_eq!(
        lines,
        [format!("gave mac the stop {C2}")],
        "the Mac is given the stop in the look after the clock steps back"
    );
    let peeked: Value = serde_json::from_str(here.peeked.as_deref().unwrap_or_default())
        .expect("the waits were on disk as the Mac was asked");
    assert_eq!(
        room_stamps(&peeked),
        [json!(5_000), json!(5_000)],
        "the room's wait, read as now by a carrier running, is on disk before the Mac is \
         asked, so a restart while a lot runs takes it up where it stood"
    );
}

#[test]
fn a_wait_that_cant_be_kept_is_told_once_while_it_fails_the_same_way() {
    let state = scratch("look-unkept");
    let ahead = 3 * AGAIN_MOST_MS;
    room_failed(&state, ahead);
    let (mut looking, unread) = Looking::kept(&state, ahead);
    assert_eq!(unread, None, "the waits are read");
    let blocked = state.join(WAITS).with_extension("new");
    fs::create_dir_all(&blocked).expect("a folder in the waits' way");
    let mut here = machine();
    let unkept = |lines: &[String]| {
        lines
            .iter()
            .filter(|line| line.starts_with("<4>couldn't keep how long each machine waits"))
            .count()
    };

    let first = look(&mut looking, &state, 5_000, &mut here);
    assert_eq!(
        unkept(&first),
        1,
        "a wait read as now that can't be kept is told once in the look, though it is \
         tried before the lots and after them: {first:?}"
    );
    let second = look(&mut looking, &state, 10_000, &mut here);
    assert!(
        second.is_empty(),
        "and not again while it fails the same way: {second:?}"
    );

    fs::remove_dir(&blocked).expect("the folder is taken away");
    let kept = look(&mut looking, &state, 15_000, &mut here);
    assert!(
        kept.is_empty(),
        "once it can be kept, nothing is told: {kept:?}"
    );
    assert_eq!(
        room_stamps(&json(&state.join(WAITS))),
        [json!(5_000), json!(5_000)],
        "and the wait is kept as read at the step"
    );

    fs::write(state.join(WAITS), "{").expect("a torn file");
    let (_, torn) = Looking::kept(&state, 0);
    assert!(
        torn.is_some_and(|line| line.starts_with("<4>couldn't read how long each machine")),
        "waits that can't be read are told, and each machine is tried at once"
    );
}
