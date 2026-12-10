use std::cell::RefCell;
use std::collections::VecDeque;

use super::*;
use crate::state::Scratch;

const HERE: &str = "net/1111";
const FAR: &str = "far-one";

/// The name of the note of the `nth` commit's run of `vm-far`.
fn name(nth: u64) -> String {
    format!("{nth:040x}-vm-far")
}

/// Keep the note of the `nth` run as `send` leaves one that passed on
/// `machine`, whose own id is `id`.
fn pass_from(state: &Scratch, nth: u64, machine: &str, id: &str) {
    let notes = state.root.join(NOTES);
    fs::create_dir_all(&notes).expect("the notes' folder");
    fs::write(
        notes.join(name(nth)),
        format!("asked {nth}\nlog far-{nth}\nid {id}\nmachine {machine}\n"),
    )
    .expect("a run's note");
}

/// What the note of the `nth` run says of its pass.
fn again_of(state: &Scratch, nth: u64) -> Vec<String> {
    fs::read_to_string(state.root.join(NOTES).join(name(nth)))
        .expect("a run's note")
        .lines()
        .filter_map(|line| line.strip_prefix("again "))
        .map(str::to_owned)
        .collect()
}

/// One look under `state` from the machine `here`, by a net that knows
/// `known`, where the runs made end as `exits` say in turn: the runs
/// made, each by its check, its commit and its log's name, and what was
/// said.
fn looked_from(
    state: &Scratch,
    here: &str,
    known: &mut BTreeSet<String>,
    exits: &[Option<i32>],
) -> (Vec<String>, Vec<String>) {
    let exits = RefCell::new(exits.iter().copied().collect::<VecDeque<_>>());
    let (ran, lines) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    look(
        &state.root,
        known,
        &With {
            here,
            run: &|commit, check, log| {
                let log = log.file_name().expect("a log's name").to_string_lossy();
                ran.borrow_mut().push(format!("{check} {commit} {log}"));
                exits
                    .borrow_mut()
                    .pop_front()
                    .expect("a run nobody expected")
            },
            hash: &|log| Some(format!("hash-of-{}", log.extension()?.to_str()?)),
            say: &|line| lines.borrow_mut().push(line.to_owned()),
        },
    );
    (ran.into_inner(), lines.into_inner())
}

/// One look from `HERE` by a net just started.
fn looked(state: &Scratch, exits: &[Option<i32>]) -> (Vec<String>, Vec<String>) {
    looked_from(state, HERE, &mut BTreeSet::new(), exits)
}

/// Whether a line of `lines` holds `words`.
fn says(lines: &[String], words: &str) -> bool {
    lines.iter().any(|line| line.contains(words))
}

#[test]
fn a_machines_first_pass_is_made_again_and_then_each_tenth() {
    let state = Scratch::named("again-tenth");
    pass_from(&state, 1, FAR, "aaaa");
    let (ran, lines) = looked(&state, &[Some(0)]);
    assert_eq!(
        ran,
        [format!("vm-far {} {}.1.log", &name(1)[..40], name(1))],
        "a machine's first pass wasn't built here whole, at its commit"
    );
    assert!(
        says(&lines, "is made again here, the first from far-one")
            && says(&lines, "passed here too"),
        "what became of a first pass wasn't said: {lines:?}"
    );
    assert_eq!(
        again_of(&state, 1).last().map(String::as_str),
        Some("passed"),
        "the note doesn't keep that its pass was made again"
    );

    // Nine more are counted and the tenth after the first is made again.
    for nth in 2..=10 {
        pass_from(&state, nth, FAR, "aaaa");
    }
    let (ran, lines) = looked(&state, &[]);
    assert!(
        ran.is_empty() && lines.is_empty(),
        "one of nine passes was made again: {ran:?} {lines:?}"
    );
    assert_eq!(again_of(&state, 10), ["counted"], "a pass counted says so");
    pass_from(&state, 11, FAR, "aaaa");
    let (ran, lines) = looked(&state, &[Some(0)]);
    assert_eq!(ran.len(), 1, "the tenth pass wasn't made again: {ran:?}");
    assert!(
        ran[0].contains(&name(11)) && says(&lines, "the 10th counted since one was made again"),
        "the tenth pass made again wasn't the newest, or why wasn't said: {ran:?} {lines:?}"
    );

    // A net that starts later reads what the notes keep, and makes none
    // of them again.
    let (ran, _) = looked(&state, &[]);
    assert!(ran.is_empty(), "a settled pass was made again: {ran:?}");
}

#[test]
fn a_machine_made_anew_under_its_name_is_held_against_this_one_again() {
    let state = Scratch::named("again-anew");
    pass_from(&state, 1, FAR, "aaaa");
    looked(&state, &[Some(0)]);

    pass_from(&state, 2, FAR, "bbbb");
    let (ran, _) = looked(&state, &[Some(0)]);
    assert_eq!(ran.len(), 1, "a far machine with another id wasn't new");

    pass_from(&state, 3, FAR, "bbbb");
    let (ran, _) = looked_from(&state, "net/2222", &mut BTreeSet::new(), &[Some(0)]);
    assert_eq!(ran.len(), 1, "this machine with another id wasn't new");

    pass_from(&state, 4, FAR, "bbbb");
    let (ran, _) = looked_from(&state, "net/2222", &mut BTreeSet::new(), &[]);
    assert!(ran.is_empty(), "two machines held once were held again");
}

#[test]
fn a_failure_here_is_made_once_more_and_a_pass_then_keeps_the_plan() {
    let state = Scratch::named("again-second");
    fs::write(state.root.join(PLAN), "{}").expect("a plan");
    pass_from(&state, 1, FAR, "aaaa");
    let (ran, lines) = looked(&state, &[Some(1), Some(0)]);
    assert_eq!(ran.len(), 2, "a failure here wasn't made once more");
    assert!(
        ran[1].ends_with(".2.log"),
        "the second run's log took the first's place: {ran:?}"
    );
    assert!(
        says(&lines, "failed here with exit 1")
            && says(
                &lines,
                "passed here on a second run, so tests go on being sent"
            ),
        "a second-run pass wasn't said as one: {lines:?}"
    );
    assert!(
        state.root.join(PLAN).exists(),
        "a pass on a second run took the plan away"
    );
    assert_eq!(
        again_of(&state, 1).last().map(String::as_str),
        Some("passed on a second run"),
        "the note doesn't keep the second-run pass"
    );
}

#[test]
fn two_failures_here_take_the_plan_away_and_say_the_three_logs() {
    let state = Scratch::named("again-differs");
    fs::write(state.root.join(PLAN), "{}").expect("a plan");
    pass_from(&state, 1, FAR, "aaaa");
    let (_, lines) = looked(&state, &[Some(1), Some(2)]);
    assert!(
        says(
            &lines,
            "(its log far-1) failed here twice, with exits 1 and 2 (logs hash-of-log and \
             hash-of-log), so THE MACHINES BUILD APART: elsewhere.json is taken away"
        ),
        "two failures here weren't said with the three logs: {lines:?}"
    );
    assert!(
        !state.root.join(PLAN).exists() && state.root.join(TAKEN).exists(),
        "the plan wasn't taken away and kept under its other name"
    );
    assert!(
        super::super::plan_in(&state.root).is_none(),
        "a plan taken away still reads as one"
    );

    // What differed isn't built a third time by the net that follows.
    let (ran, _) = looked(&state, &[]);
    assert!(
        ran.is_empty(),
        "a pass that differed was made again: {ran:?}"
    );
}

#[test]
fn a_run_that_never_ends_stays_owed_for_three_tries() {
    let state = Scratch::named("again-unended");
    pass_from(&state, 1, FAR, "aaaa");
    let mut known = BTreeSet::new();
    for tried in 1..=2 {
        let (ran, lines) = looked_from(&state, HERE, &mut known, &[None]);
        assert_eq!(ran.len(), 1, "an owed pass wasn't tried again");
        assert!(
            says(&lines, &format!("try {tried} of 3; it stays owed")),
            "a run that never ended wasn't said as owed still: {lines:?}"
        );
    }
    // A failure whose second run never ends is a try too, and the next
    // starts from the first run.
    let (ran, lines) = looked_from(&state, HERE, &mut known, &[Some(1), None]);
    assert_eq!(
        ran.len(),
        2,
        "the third try didn't start from its first run"
    );
    assert!(
        says(
            &lines,
            "had no run here that ended in 3 tries, and is left as counted"
        ),
        "a pass given up wasn't said: {lines:?}"
    );
    let (ran, _) = looked_from(&state, HERE, &mut known, &[]);
    assert!(ran.is_empty(), "a pass given up was tried a fourth time");
    assert_eq!(
        again_of(&state, 1).last().map(String::as_str),
        Some("given up"),
        "the note doesn't keep that the pass was given up"
    );
}

#[test]
fn only_a_pass_this_build_counted_is_looked_at() {
    let state = Scratch::named("again-only");
    let notes = state.root.join(NOTES);
    fs::create_dir_all(&notes).expect("the notes' folder");
    // A run still out, one kept by a build that named no log, one that
    // wasn't back in time, and a note whose name is no commit's.
    fs::write(notes.join(name(1)), "asked 1\n").expect("a note");
    fs::write(notes.join(name(2)), "asked 2\nmachine far-one\n").expect("a note");
    fs::write(notes.join("late"), "1796858000\n").expect("a note");
    fs::write(notes.join("short-vm-far"), "log x\nid y\nmachine far-one\n").expect("a note");
    let mut known = BTreeSet::new();
    let (ran, lines) = looked_from(&state, HERE, &mut known, &[]);
    assert!(
        ran.is_empty() && lines.is_empty(),
        "something other than a counted pass was made again: {ran:?} {lines:?}"
    );
    assert!(
        known.contains(&name(2)) && !known.contains(&name(1)),
        "a run still out is looked at again, and an older build's isn't: {known:?}"
    );

    // The run still out comes back, and is this machine's first.
    pass_from(&state, 1, FAR, "aaaa");
    let (ran, _) = looked_from(&state, HERE, &mut known, &[Some(0)]);
    assert_eq!(ran.len(), 1, "a run that came back later wasn't counted");
}

#[test]
fn passes_are_counted_oldest_first() {
    let state = Scratch::named("again-order");
    for nth in [3, 1, 2] {
        pass_from(&state, nth, FAR, "aaaa");
    }
    let (ran, _) = looked(&state, &[Some(0)]);
    assert!(
        ran.len() == 1 && ran[0].contains(&name(1)),
        "the pass made again wasn't the oldest: {ran:?}"
    );
}
