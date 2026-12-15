//! Which ask a machine may hold Joel's stop on everything from,
//! where the press's later road couldn't give it: the one that
//! failed, one before it that the press's record names, or either.

use std::fs;

use pineapple::pause::carry::{AGAIN_MS, Landed};

use super::super::scratch;
use super::every::ALL;
use super::later::{landed, pressed, pressed_alone, shut};
use super::{look, naming, runs_on};

#[test]
fn a_machine_asked_before_and_then_out_of_reach_may_hold_the_stop_from_the_ask_before() {
    let state = scratch("node-may-before");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    here.dropped = Some("machine=bare");
    let dropped = look(&mut carrier, &named, &state, 1_000, &mut here);
    here.dropped = None;
    here.unreached = Some("machine=bare");

    let after = [1, 3].map(|minutes| {
        let at = 1_000 + minutes * AGAIN_MS;
        let gives = look(&mut carrier, &named, &state, at, &mut here);
        (landed(&gives), pressed(&state, "bare"))
    });

    let before = (vec![Landed::MayBefore], Some(true));
    assert_eq!(
        (landed(&dropped), after),
        (vec![Landed::MayThis], [before.clone(), before]),
        "a machine whose run dropped once it began, and that no run reaches \
         after, is told at each ask that never runs as one that may hold the stop \
         from an ask before, never as one nothing says holds it, and stays named \
         as asked, so a resume is owed there"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_first_ask_that_never_ran_and_went_unnoted_says_nothing_of_the_machine_holding_the_stop() {
    let state = scratch("node-may-first-unnoted");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["macbook"]);
    // Its run never runs, and the fake puts a folder in the record's
    // way as it is asked.
    here.unreached = Some("machine=macbook");
    here.block = Some(state.join(format!("paused/{ALL}.new")));

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        gives.len(),
        1,
        "the one machine asked is told of: {gives:?}"
    );
    let why = gives[0].failed.clone().unwrap_or_default();
    assert_eq!(
        (
            why.contains("; couldn't note how it took the stop, so it stays named as asked"),
            gives[0].landed,
            pressed(&state, "macbook"),
        ),
        (true, Landed::No, Some(true)),
        "the record names a machine as asked ahead of its ask, and keeps it so \
         where the note after takes no write; what is told of that ask goes by \
         the record as it read before it, so a first ask that never ran is told \
         flat, though the record names the machine as asked from then on: {gives:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_lock_that_cant_be_opened_is_told_of_each_machine_with_what_the_record_says_of_it() {
    let state = scratch("node-may-shut-each");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["alpha", "bare"]);
    // The first is asked by a run that never runs, and the other by
    // one whose link drops once it began.
    here.unreached = Some("machine=alpha");
    here.dropped = Some("machine=bare");
    let asked = look(&mut carrier, &named, &state, 1_000, &mut here);
    shut(&state);

    let unopened = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    let told: Vec<(&str, bool)> = unopened
        .iter()
        .map(|one| {
            let why = one.failed.as_deref().unwrap_or_default();
            let shut = why.starts_with("couldn't hold the pause's folder to ask it to stop: ");
            (one.machine.as_str(), shut)
        })
        .collect();
    assert_eq!(
        (
            landed(&asked),
            told,
            landed(&unopened),
            (runs_on(&here, "alpha"), runs_on(&here, "bare")),
        ),
        (
            vec![Landed::No, Landed::MayThis],
            vec![("alpha", true), ("bare", true)],
            vec![Landed::No, Landed::MayBefore],
            (1, 1),
        ),
        "a lock that can't be opened is told of each machine owed the stop, none \
         of them asked, and each with what the record says of it alone: the one \
         no ask reached flat, and the one an ask may have reached as a machine \
         that may hold the stop from it"
    );
    let _ = fs::remove_dir_all(&state);
}
