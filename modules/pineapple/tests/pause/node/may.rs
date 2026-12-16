//! Which ask a machine may hold Joel's stop on everything from,
//! where the press's later road couldn't give it: the one that
//! failed, one before it that the press's record names, or either.

use std::fs;

use pineapple::pause::carry::{AGAIN_MS, Landed, Looking};

use super::super::scratch;
use super::every::ALL;
use super::later::{landed, pressed, pressed_alone, shut};
use super::pressing::journalled;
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
fn a_first_ask_that_never_ran_and_went_unnoted_is_told_flat_and_as_one_that_may_hold_it_after() {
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

    let again = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    let unsent: Vec<bool> = again
        .iter()
        .map(|one| {
            let why = one.failed.as_deref().unwrap_or_default();
            why.starts_with("couldn't note that it is asked, so it wasn't asked to stop: ")
        })
        .collect();
    assert_eq!(
        (unsent, landed(&again), runs_on(&here, "macbook")),
        (vec![true], vec![Landed::MayBefore], 1),
        "the look after goes by that record: the machine, sent nothing this time, \
         is told as one that may hold the stop from an ask before, though the only \
         ask before is read as one that can't have landed. The record errs toward \
         naming a machine, and its line with it: {again:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_asked_before_whose_ask_fails_once_begun_may_hold_the_stop_from_either() {
    let state = scratch("node-may-either");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    here.dropped = Some("machine=bare");

    let asks = [0, 1].map(|minutes| {
        let at = 1_000 + minutes * AGAIN_MS;
        let gives = look(&mut carrier, &named, &state, at, &mut here);
        (landed(&gives), pressed(&state, "bare"))
    });

    assert_eq!(
        asks,
        [
            (vec![Landed::MayThis], Some(true)),
            (vec![Landed::MayEither], Some(true)),
        ],
        "a machine whose run drops once it began may hold the stop from that ask; \
         one the record names as asked already, whose run drops so again, may hold \
         it from that ask or one before"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn two_machines_behind_a_lock_that_cant_be_opened_are_each_journalled_once_within_the_hour() {
    let state = scratch("node-may-shut-journalled");
    let (mut here, _) = pressed_alone(&state, 1);
    let named = naming(&["alpha", "bare"]);
    let mut looking = Looking::default();
    here.unreached = Some("machine=alpha");
    here.dropped = Some("machine=bare");
    journalled(&mut looking, &named, &state, 1_000, &mut here);
    shut(&state);

    let unopened = journalled(&mut looking, &named, &state, 1_000 + AGAIN_MS, &mut here);
    let after = journalled(
        &mut looking,
        &named,
        &state,
        1_000 + 2 * AGAIN_MS,
        &mut here,
    );

    let stop = format!("the stop {ALL}");
    let told: Vec<(String, bool)> = unopened
        .iter()
        .map(|line| {
            let (opens, rest) = line.split_once(", tried again in ").unwrap_or_default();
            let shut = rest.contains(": couldn't hold the pause's folder to ask it to stop: ");
            (opens.to_owned(), shut)
        })
        .collect();
    assert_eq!(
        (
            told,
            after,
            (runs_on(&here, "alpha"), runs_on(&here, "bare"))
        ),
        (
            vec![
                (format!("<4>couldn't give alpha {stop}"), true),
                (
                    format!("<4>couldn't give bare {stop}, which it may hold from an ask before"),
                    true
                ),
            ],
            Vec::<String>::new(),
            (1, 1),
        ),
        "a lock that can't be opened is journalled once for each machine owed, none \
         of them asked, each with what the record says of it alone, though the two \
         fail in the same words: the one no ask reached flat, and the one an ask may \
         have reached as a machine that may hold the stop from it. A machine's lines \
         are rationed apart from another's, and the look a minute on tells neither \
         more within its hour"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_out_of_reach_again_after_an_ask_that_may_have_landed_is_held_back_as_told() {
    let state = scratch("node-may-rationed");
    let (mut here, _) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let mut looking = Looking::default();
    here.unreached = Some("machine=bare");
    let first = journalled(&mut looking, &named, &state, 1_000, &mut here);
    here.unreached = None;
    here.dropped = Some("machine=bare");
    let second = journalled(&mut looking, &named, &state, 1_000 + AGAIN_MS, &mut here);
    here.dropped = None;
    here.unreached = Some("machine=bare");
    let third = journalled(
        &mut looking,
        &named,
        &state,
        1_000 + 3 * AGAIN_MS,
        &mut here,
    );

    let stop = format!("<4>couldn't give bare the stop {ALL}");
    let opens = |lines: &[String]| {
        let line = lines.last().cloned().unwrap_or_default();
        let (opens, _) = line.split_once(", tried again in ").unwrap_or_default();
        opens.to_owned()
    };
    assert_eq!(
        (opens(&first), opens(&second), third, runs_on(&here, "bare")),
        (
            stop.clone(),
            format!("{stop}, which it may hold from this ask"),
            Vec::<String>::new(),
            3,
        ),
        "a machine no run reaches is told flat; one whose run dropped once it began \
         as one that may hold the stop from that ask; and one no run reaches again \
         is told nothing more within the hour, its reason being the first line's: \
         a failure's lines are rationed by its reason alone, and the line before \
         already said the machine may hold the stop. Each look sent its run, so it \
         is the third's line that was held back and not its ask"
    );
    let _ = fs::remove_dir_all(&state);
}
