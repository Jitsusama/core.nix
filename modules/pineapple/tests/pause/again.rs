//! A stop, resume or end a machine couldn't take, tried again: a minute
//! after any failure there, longer each time for the resumes and ends the
//! machine never ran, which share one wait once each has failed, and
//! never past the minute for a standing stop.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{
    AGAIN_MOST_MS, AGAIN_MS, Carried, Carrier, Gift, Landed, WAITS, unreached,
};

use super::carry::{carry, gave, heard, keep, runs_on_mac};
use super::{Machine, NODE_DOWN, machine, scratch};

#[test]
fn a_machine_that_cant_take_a_stop_is_tried_again_after_a_minute() {
    let state = scratch("carry-again");
    keep(&state, "slack-C1-1.000000", &heard("slack:C1:1.000000"));
    keep(&state, "slack-C2-2.000000", &heard("slack:C2:2.000000"));
    let mut here = Machine {
        refusing: Some("machine=mac"),
        ..machine()
    };
    let mut carrier = Carrier::default();

    let refused = carry(&mut carrier, &state, 0, &mut here);
    assert_eq!(
        refused,
        vec![Carried {
            failed: Some("refused here".to_owned()),
            landed: Landed::MayThis,
            ..gave("slack-C1-1.000000", "mac", Gift::Stop)
        }],
        "the Mac's failure is said, as that of a run that failed once its client \
         started, read as one that may have left the stop there, and it isn't asked \
         again for the other stop"
    );
    assert_eq!(
        unreached(&state, "slack-C1-1.000000"),
        ["mac"],
        "the stop names the machine that couldn't take it, for Joel's row"
    );
    assert_eq!(
        unreached(&state, "slack-C2-2.000000"),
        ["mac"],
        "the other stop names it too, though it waits out its minute untried"
    );
    let early = carry(&mut carrier, &state, AGAIN_MS - 1, &mut here);
    assert!(
        early.is_empty(),
        "it isn't tried within the minute: {early:?}"
    );
    assert_eq!(runs_on_mac(&here), 1, "nor asked: {:?}", here.asked);

    here.refusing = None;
    let later = carry(&mut carrier, &state, AGAIN_MS, &mut here);
    assert_eq!(
        later,
        vec![
            gave("slack-C1-1.000000", "mac", Gift::Stop),
            gave("slack-C2-2.000000", "mac", Gift::Stop),
        ],
        "after a minute it's tried again, and takes both"
    );
    assert!(
        unreached(&state, "slack-C1-1.000000").is_empty()
            && unreached(&state, "slack-C2-2.000000").is_empty(),
        "and neither names it once it has taken both"
    );
}

/// Gives the Mac each stop named at 0 and resumes them all at 5, so the
/// Mac is owed their resumes.
pub(super) fn resumes_owed(
    state: &Path,
    names: &[&str],
    carrier: &mut Carrier,
    here: &mut Machine,
) {
    for name in names {
        let id = name.replacen("slack-", "slack:", 1).replacen('-', ":", 1);
        keep(state, name, &heard(&id));
    }
    let given = carry(carrier, state, 0, here);
    assert_eq!(
        given.len(),
        names.len(),
        "the Mac takes each stop: {given:?}"
    );
    pineapple::resume::resume(&state.join("stops"), "all", 5, "joel").expect("resumed");
}

/// Puts the Mac out of reach from 10 on, as a laptop asleep overnight,
/// until its resume of `C1` has backed off to the hour, and answers when
/// it last failed.
pub(super) fn asleep_an_hour(state: &Path, carrier: &mut Carrier, here: &mut Machine) -> u64 {
    here.unreached = Some("machine=mac");
    let mut at = 10;
    for _ in 0..8 {
        carry(carrier, state, at, here);
        at = carrier
            .again_at(("mac", None), Gift::Resume, C1)
            .expect("it waits to be tried again");
    }
    at - AGAIN_MOST_MS
}

#[test]
fn a_resume_a_machine_never_runs_waits_twice_as_long_each_time_up_to_an_hour() {
    let state = scratch("carry-backoff");
    let mut here = machine();
    let mut carrier = Carrier::default();
    let names = [C1];
    resumes_owed(&state, &names, &mut carrier, &mut here);
    here.unreached = Some("machine=mac");
    let asked = runs_on_mac(&here);
    let mut at = 10;
    let mut waits = Vec::new();

    for _ in 0..8 {
        let tried = carry(&mut carrier, &state, at, &mut here);
        assert_eq!(tried.len(), 1, "it's tried once a look: {tried:?}");
        let until = carrier
            .again_at(("mac", None), Gift::Resume, C1)
            .expect("it waits to be tried again");
        assert_eq!(
            carrier.again_in(("mac", None), Gift::Resume, C1),
            Some(until - at),
            "the journal says the wait from its failure"
        );
        waits.push(until - at);
        let early = carry(&mut carrier, &state, until - 1, &mut here);
        assert!(early.is_empty(), "it's never tried sooner: {early:?}");
        at = until;
    }

    assert_eq!(
        waits,
        [1, 2, 4, 8, 16, 32]
            .map(|times| times * AGAIN_MS)
            .into_iter()
            .chain([AGAIN_MOST_MS, AGAIN_MOST_MS])
            .collect::<Vec<u64>>(),
        "each run that never ran doubles its wait once, up to an hour, so a machine gone \
         costs a run an hour for a resume or an end"
    );
    assert_eq!(
        runs_on_mac(&here) - asked,
        8,
        "it's asked once a wait: {:?}",
        here.asked
    );

    here.unreached = None;
    let taken = carry(&mut carrier, &state, at, &mut here);
    assert_eq!(
        taken,
        vec![gave(C1, "mac", Gift::Resume)],
        "back in reach, it's given the resume at its next try"
    );
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Resume, C1),
        None,
        "and waits on nothing once it takes it"
    );
}

/// Three stops a reader keeps, by their file names.
pub(super) const C1: &str = "slack-C1-1.000000";
pub(super) const C2: &str = "slack-C2-2.000000";
const C3: &str = "slack-C3-3.000000";

#[test]
fn a_gone_machine_owed_many_resumes_costs_a_run_an_hour_for_them_all() {
    let state = scratch("carry-many-owed");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &[C1, C2, C3], &mut carrier, &mut here);
    here.unreached = Some("machine=mac");
    let mut tried_at = Vec::new();
    for minute in 0..=200 {
        let before = runs_on_mac(&here);
        carry(&mut carrier, &state, 10 + minute * AGAIN_MS, &mut here);
        let runs = runs_on_mac(&here) - before;
        assert!(
            runs <= 1,
            "it's asked once a look at most: {runs} at minute {minute}"
        );
        if runs == 1 {
            tried_at.push(minute);
        }
    }
    assert_eq!(
        tried_at,
        [0, 1, 2, 3, 5, 9, 17, 33, 65, 125, 185],
        "each resume is tried once at its minute, then all three share one wait, doubled \
         each time to an hour, so the machine gone costs a run an hour, not three"
    );

    here.unreached = None;
    let due = 10 + 245 * AGAIN_MS;
    assert_eq!(
        [C1, C2, C3].map(|name| carrier.again_at(("mac", None), Gift::Resume, name)),
        [Some(due); 3],
        "every resume it failed waits for the same hour"
    );
    let taken = carry(&mut carrier, &state, due, &mut here);
    assert_eq!(
        taken,
        [C1, C2, C3].map(|name| gave(name, "mac", Gift::Resume)),
        "back in reach, the first is given when the wait ends, and the rest follow it in \
         the same look once it has landed"
    );
}

#[test]
fn a_restart_takes_up_each_machines_wait_where_it_stood() {
    let state = scratch("carry-kept-waits");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &[C1], &mut carrier, &mut here);
    let failed = asleep_an_hour(&state, &mut carrier, &mut here);
    carrier.keep(&state).expect("the waits are kept");
    let due = Some(failed + AGAIN_MOST_MS);

    let mut restarted = Carrier::kept(&state, failed + 5_000).expect("the waits are read");
    assert_eq!(
        restarted.again_at(("mac", None), Gift::Resume, C1),
        due,
        "a restart waits out the hour the machine stood at, not a minute"
    );
    let asked = runs_on_mac(&here);
    let early = carry(&mut restarted, &state, failed + AGAIN_MS, &mut here);
    assert!(
        early.is_empty() && runs_on_mac(&here) == asked,
        "so it isn't tried a minute on: {early:?}"
    );

    let mut stepped_back = Carrier::kept(&state, failed - 1).expect("the waits are read");
    assert_eq!(
        stepped_back.again_at(("mac", None), Gift::Resume, C1),
        Some(failed - 1 + AGAIN_MOST_MS),
        "a wait kept from later than the clock reads now, as after it stepped back, counts \
         from now and keeps its hour"
    );
    stepped_back.keep(&state).expect("the waits are kept");
    assert_eq!(
        Carrier::kept(&state, failed + 5_000)
            .expect("the waits are read")
            .again_at(("mac", None), Gift::Resume, C1),
        Some(failed - 1 + AGAIN_MOST_MS),
        "and is kept as read, so a second restart takes it up where it stood rather than \
         beginning the hour again"
    );
    fs::write(state.join(WAITS), "kept already").expect("a mark over the file");
    stepped_back.keep(&state).expect("the waits are kept");
    assert_eq!(
        fs::read_to_string(state.join(WAITS)).expect("the file is read"),
        "kept already",
        "and only once: with nothing changed since, the file is left as it is"
    );
    assert_eq!(
        Carrier::kept(&scratch("carry-no-waits"), failed)
            .expect("none kept is none waiting")
            .again_at(("mac", None), Gift::Resume, C1),
        None,
        "with nothing kept, nothing waits"
    );
    fs::write(state.join(WAITS), "{").expect("a torn file");
    assert!(
        Carrier::kept(&state, failed).is_err(),
        "a torn file is said, not read as nothing kept"
    );
}

#[test]
fn a_resume_said_now_goes_at_the_minute_though_an_older_one_waits_its_hour() {
    let state = scratch("carry-fresh-resume");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    assert_eq!(carry(&mut carrier, &state, 0, &mut here).len(), 2);
    pineapple::resume::resume(&state.join("stops"), "slack:C1:1.000000", 5, "joel")
        .expect("resumed");
    let failed = asleep_an_hour(&state, &mut carrier, &mut here);

    // It wakes, and Joel resumes the other stop it holds.
    here.unreached = None;
    pineapple::resume::resume(
        &state.join("stops"),
        "slack:C2:2.000000",
        failed + 5_000,
        "joel",
    )
    .expect("resumed");
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Resume, C2),
        Some(failed + AGAIN_MS),
        "the new resume waits only the minute after the machine's last failure"
    );
    let fresh = carry(&mut carrier, &state, failed + AGAIN_MS, &mut here);
    assert_eq!(
        fresh,
        vec![gave(C2, "mac", Gift::Resume)],
        "so it's given at the minute, not at the older resume's hour"
    );
    let old = carry(&mut carrier, &state, failed + AGAIN_MS + 1, &mut here);
    assert_eq!(
        old,
        vec![gave(C1, "mac", Gift::Resume)],
        "and once it took that, it's in reach, so the older follows at the next look"
    );
}

#[test]
fn a_run_killed_late_in_a_look_holds_what_follows_a_minute_from_its_answer() {
    let state = scratch("carry-killed-late");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    // The look begins at 10, and the stop's run there answers a minute
    // into it, killed at its limit behind another lot.
    let mut here = Machine {
        unreached: Some("machine=mac"),
        clock: Some(10 + AGAIN_MS),
        ..machine()
    };
    let mut carrier = Carrier::default();
    let tried = carry(&mut carrier, &state, 10, &mut here);
    assert_eq!(tried.len(), 1, "the stop is tried and fails: {tried:?}");
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Stop, C1),
        Some(10 + 2 * AGAIN_MS),
        "its minute counts from when its run answered, not from the look's start"
    );
    assert_eq!(
        carrier.again_in(("mac", None), Gift::Stop, C1),
        Some(AGAIN_MS),
        "and the journal says a minute"
    );

    pineapple::resume::resume(&state.join("stops"), "all", 10 + AGAIN_MS + 2_000, "joel")
        .expect("resumed");
    here.unreached = None;
    here.clock = None;
    let next = carry(&mut carrier, &state, 10 + AGAIN_MS + 5_000, &mut here);
    assert!(
        next.is_empty(),
        "its resume isn't given the look after the run was killed: {next:?}"
    );
    let later = carry(&mut carrier, &state, 10 + 2 * AGAIN_MS, &mut here);
    assert_eq!(
        later,
        vec![gave(C1, "mac", Gift::Resume)],
        "it's given a minute after the run answered"
    );
}

#[test]
fn an_end_is_held_the_minute_after_a_stop_failed_there() {
    let state = scratch("carry-end-after-stop");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    assert_eq!(carry(&mut carrier, &state, 0, &mut here).len(), 1);
    keep(&state, C2, &heard("slack:C2:2.000000"));
    here.unreached = Some("machine=mac");
    let failed = carry(&mut carrier, &state, 10, &mut here);
    assert_eq!(failed.len(), 1, "the new stop fails there: {failed:?}");

    // The first stop, which it holds, is forgotten here just after.
    fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("forgotten here");
    here.unreached = None;
    let held = carry(&mut carrier, &state, 10_010, &mut here);
    assert!(
        held.is_empty(),
        "its end isn't given within the minute after the stop failed: {held:?}"
    );
    let taken = carry(&mut carrier, &state, 10 + AGAIN_MS, &mut here);
    assert_eq!(
        taken,
        vec![gave(C2, "mac", Gift::Stop), gave(C1, "mac", Gift::Removal)],
        "at the minute it's given the standing stop, then the end"
    );
}

#[test]
fn a_stop_a_machine_cant_take_leaves_a_grown_resume_wait_as_it_was() {
    let state = scratch("carry-stop-keeps-wait");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &[C1], &mut carrier, &mut here);
    here.unreached = Some("machine=mac");
    let mut at = 10;
    for _ in 0..4 {
        carry(&mut carrier, &state, at, &mut here);
        at = carrier
            .again_at(("mac", None), Gift::Resume, C1)
            .expect("it waits to be tried again");
    }
    let due = at;
    let last = due - 8 * AGAIN_MS;

    // A stop said while it waits, which it can't take either.
    keep(&state, C2, &heard("slack:C2:2.000000"));
    for minute in 1..=2 {
        let tried = carry(&mut carrier, &state, last + minute * AGAIN_MS, &mut here);
        assert_eq!(
            tried
                .iter()
                .map(|one| (one.name.as_str(), one.gift))
                .collect::<Vec<_>>(),
            [(C2, Gift::Stop)],
            "the stop is tried each minute: {tried:?}"
        );
        assert_eq!(
            carrier.again_at(("mac", None), Gift::Resume, C1),
            Some(due),
            "and leaves the resume's eight minutes as they were, neither grown nor cut"
        );
    }

    // Resumed, the stop's own resume is tried at the minute, not after
    // the eight: a run that never ran may still have begun there, its
    // word that it did lost with its link.
    let stopped = last + 2 * AGAIN_MS;
    pineapple::resume::resume(
        &state.join("stops"),
        "slack:C2:2.000000",
        stopped + 1_000,
        "joel",
    )
    .expect("resumed");
    let tried = carry(&mut carrier, &state, stopped + AGAIN_MS, &mut here);
    assert_eq!(
        tried
            .iter()
            .map(|one| (one.name.as_str(), one.gift))
            .collect::<Vec<_>>(),
        [(C2, Gift::Resume)],
        "its resume is tried at the minute: {tried:?}"
    );
    assert_eq!(
        (
            carrier.again_at(("mac", None), Gift::Resume, C2),
            carrier.again_at(("mac", None), Gift::Resume, C1)
        ),
        (Some(stopped + 9 * AGAIN_MS), Some(stopped + 9 * AGAIN_MS)),
        "and, never run, joins the machine's one wait, which keeps its eight minutes and \
         counts them from this failure"
    );
}

#[test]
fn a_machine_that_failed_while_the_clock_ran_ahead_is_given_a_stop_a_minute_on() {
    let state = scratch("carry-clock-ahead");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    // The Mac is out of reach as the clock reads ten minutes ahead; then
    // the clock is stepped back and the Mac comes back.
    let mut here = Machine {
        unreached: Some("machine=mac"),
        clock: Some(10 * AGAIN_MS),
        ..machine()
    };
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    here.unreached = None;
    here.clock = None;

    let asked = runs_on_mac(&here);
    carry(&mut carrier, &state, 5_000, &mut here);
    assert_eq!(
        (
            runs_on_mac(&here),
            carrier.again_at(("mac", None), Gift::Stop, C1)
        ),
        (asked, Some(5_000 + AGAIN_MS)),
        "its failure is read as failing at the look after, so it waits the minute from then"
    );
    let given = carry(&mut carrier, &state, 5_000 + AGAIN_MS, &mut here);
    assert_eq!(
        given,
        vec![gave(C1, "mac", Gift::Stop)],
        "and is given the stop a minute on, not ten"
    );
}

#[test]
fn a_machine_that_fails_as_the_clock_steps_back_in_a_look_is_given_nothing_more_in_it() {
    let state = scratch("carry-clock-back-in-a-look");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    keep(&state, C2, &heard("slack:C2:2.000000"));
    // The look begins two minutes on, and the clock is stepped back to
    // nought while the first stop's run is out.
    let mut here = Machine {
        unreached: Some("machine=mac"),
        clock: Some(0),
        ..machine()
    };
    let mut carrier = Carrier::default();
    let at = 2 * AGAIN_MS;

    let tried = carry(&mut carrier, &state, at, &mut here);
    assert_eq!(
        (runs_on_mac(&here), tried.len()),
        (1, 1),
        "the Mac fails the first stop, and isn't tried with the second: {tried:?}"
    );
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Stop, C2),
        Some(at + AGAIN_MS),
        "its failure is stamped no earlier than the look, so the minute holds within it"
    );
}

#[test]
fn an_end_killed_late_holds_what_follows_a_minute_from_its_answer() {
    let state = scratch("carry-end-killed-late");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    assert_eq!(carry(&mut carrier, &state, 0, &mut here).len(), 1);
    fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("forgotten here");
    // The look begins at 10, and the end's run answers a minute into it,
    // after every stop's lots.
    here.unreached = Some("machine=mac");
    here.clock = Some(10 + AGAIN_MS);
    let tried = carry(&mut carrier, &state, 10, &mut here);
    assert_eq!(tried.len(), 1, "its end is tried and fails: {tried:?}");
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Removal, C1),
        Some(10 + 2 * AGAIN_MS),
        "its minute counts from when its run answered, not from the look's start"
    );

    // The clock read as the next one answers is earlier than the last
    // failure, and than the look. On a machine the next look's clock
    // would read as early and bring the stamp back to it; what this shows
    // is the hold for the rest of this look.
    here.clock = Some(5);
    let again = carry(&mut carrier, &state, 10 + 2 * AGAIN_MS, &mut here);
    assert_eq!(again.len(), 1, "it's tried again and fails: {again:?}");
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Removal, C1),
        Some(10 + 4 * AGAIN_MS),
        "a clock read earlier than the look moves no wait back, and the doubled one \
         counts from the look it was tried in"
    );
}

#[test]
fn a_stop_said_again_under_a_name_whose_resume_waits_goes_at_the_minute() {
    let state = scratch("carry-said-again");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &[C1], &mut carrier, &mut here);
    here.unreached = Some("machine=mac");
    for at in [10, 10 + AGAIN_MS, 10 + 3 * AGAIN_MS] {
        carry(&mut carrier, &state, at, &mut here);
    }
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Resume, C1),
        Some(10 + 7 * AGAIN_MS),
        "its resume waits four minutes"
    );

    keep(&state, C1, &heard("slack:C1:1.000000"));
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Stop, C1),
        Some(10 + 4 * AGAIN_MS),
        "said again, the stop waits only the minute"
    );
    here.unreached = None;
    let given = carry(&mut carrier, &state, 10 + 4 * AGAIN_MS, &mut here);
    assert_eq!(
        given,
        vec![gave(C1, "mac", Gift::Stop)],
        "and is given then, never held by the wait its own resume built up"
    );
}

#[test]
fn a_machine_backed_off_for_an_hour_is_given_a_standing_stop_within_a_minute() {
    let state = scratch("carry-stop-within");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &["slack-C1-1.000000"], &mut carrier, &mut here);
    let failed = asleep_an_hour(&state, &mut carrier, &mut here);

    // Back in reach a minute into its hour, with a stop said there.
    here.unreached = None;
    keep(&state, "slack-C2-2.000000", &heard("slack:C2:2.000000"));
    let early = carry(&mut carrier, &state, failed + AGAIN_MS - 1, &mut here);
    assert!(early.is_empty(), "not within the minute: {early:?}");
    assert_eq!(
        unreached(&state, "slack-C2-2.000000"),
        ["mac"],
        "the new stop names it as not yet there, for Joel's row"
    );
    let stopped = carry(&mut carrier, &state, failed + AGAIN_MS, &mut here);
    assert_eq!(
        stopped,
        vec![
            gave("slack-C2-2.000000", "mac", Gift::Stop),
            gave("slack-C1-1.000000", "mac", Gift::Resume),
        ],
        "a minute after it last failed, it's given the standing stop first, not an hour \
         after, and the resume it's owed follows in the same look, as it took the stop"
    );
    let again = carry(&mut carrier, &state, failed + AGAIN_MS + 1, &mut here);
    assert!(again.is_empty(), "nothing is left to give: {again:?}");
}

#[test]
fn a_standing_stop_a_machine_cant_take_goes_first_and_grows_no_resumes_wait() {
    let state = scratch("carry-stop-first");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &["slack-C1-1.000000"], &mut carrier, &mut here);
    // A stop that stands, named after the resume so name order alone would
    // try the resume first.
    keep(&state, "slack-C2-2.000000", &heard("slack:C2:2.000000"));
    here.unreached = Some("machine=mac");

    for look in 0..7 {
        let at = 10 + look * AGAIN_MS;
        let tried = carry(&mut carrier, &state, at, &mut here);
        assert_eq!(
            tried
                .iter()
                .map(|one| (one.name.as_str(), one.gift, one.failed.is_some()))
                .collect::<Vec<_>>(),
            [("slack-C2-2.000000", Gift::Stop, true)],
            "each minute its one try goes to the standing stop, not the resume"
        );
        assert_eq!(
            carrier.again_at(("mac", None), Gift::Stop, C2),
            Some(at + AGAIN_MS),
            "the stop is due a minute after its own last failure"
        );
        assert_eq!(
            carrier.again_in(("mac", None), Gift::Stop, C2),
            Some(AGAIN_MS),
            "as the journal says"
        );
        let asked = runs_on_mac(&here);
        let between = carry(&mut carrier, &state, at + 5_000, &mut here);
        assert!(
            between.is_empty(),
            "nothing is given in the look after it fails: {between:?}"
        );
        assert_eq!(runs_on_mac(&here), asked, "nor asked: {:?}", here.asked);
    }
    let failed = 10 + 6 * AGAIN_MS;
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Resume, C1),
        Some(failed + AGAIN_MS),
        "a stop's failures a minute apart don't double the wait for a resume, which \
         is held only to the minute after the last of them"
    );

    // The stop is resumed just after its last run failed there, a
    // run that may have begun all the same.
    pineapple::resume::resume(&state.join("stops"), "all", failed + 6_000, "joel")
        .expect("resumed");
    here.unreached = None;
    let held = carry(&mut carrier, &state, failed + 10_000, &mut here);
    assert!(
        held.is_empty(),
        "its resume isn't given within the minute after the stop failed: {held:?}"
    );
    let taken = carry(&mut carrier, &state, failed + AGAIN_MS, &mut here);
    assert_eq!(
        taken,
        vec![
            gave("slack-C1-1.000000", "mac", Gift::Resume),
            gave("slack-C2-2.000000", "mac", Gift::Resume),
        ],
        "back in reach once the minute is out, it's given both resumes at once"
    );
}

#[test]
fn an_end_a_machine_never_runs_waits_twice_as_long_each_time() {
    let state = scratch("carry-removal-backoff");
    let name = "slack-C1-1.000000";
    keep(&state, name, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    fs::remove_file(state.join(format!("stops/{name}.json"))).expect("forgotten here");
    here.unreached = Some("machine=mac");

    for at in [10, 10 + AGAIN_MS] {
        let tried = carry(&mut carrier, &state, at, &mut here);
        assert_eq!(
            tried
                .iter()
                .map(|one| (one.machine.as_str(), one.gift, one.failed.is_some()))
                .collect::<Vec<_>>(),
            [("mac", Gift::Removal, true)],
            "its end is tried, and never runs there"
        );
    }
    let asked = runs_on_mac(&here);
    let early = carry(&mut carrier, &state, 10 + 2 * AGAIN_MS, &mut here);
    assert!(early.is_empty(), "it isn't tried a minute later: {early:?}");
    assert_eq!(runs_on_mac(&here), asked, "nor asked: {:?}", here.asked);
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Removal, name),
        Some(10 + 3 * AGAIN_MS),
        "it waits twice as long after its second failure, as a resume does"
    );
}

#[test]
fn a_run_that_failed_here_or_once_it_began_waits_a_minute_each_time() {
    let state = scratch("carry-no-backoff");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &["slack-C1-1.000000"], &mut carrier, &mut here);
    let mut at = 10;

    for (failing, how) in [
        ("refusing", "failed here"),
        ("node_down", "found this machine's node down"),
        ("dropped", "began there"),
    ] {
        // Backed off out of reach first, so each kind has a wait to cut, and
        // out of reach no longer, since the fake answers a run out of reach
        // before a link that dropped.
        here.refusing = None;
        here.refusal = None;
        here.dropped = None;
        here.unreached = Some("machine=mac");
        let mut waits = Vec::new();
        for _ in 0..3 {
            carry(&mut carrier, &state, at, &mut here);
            let until = carrier
                .again_at(("mac", None), Gift::Resume, C1)
                .expect("it waits to be tried again");
            waits.push(until - at);
            at = until;
        }
        assert!(
            waits.last() >= Some(&(4 * AGAIN_MS)),
            "a machine out of reach has backed off four minutes or more: {waits:?}"
        );
        here.unreached = None;
        // Mycelium's own words when this machine's node is down, read as
        // neither a run that never ran nor one that couldn't start here.
        here.refusing = (failing != "dropped").then_some("machine=mac");
        here.refusal = (failing == "node_down").then_some(NODE_DOWN);
        here.dropped = (failing == "dropped").then_some("machine=mac");
        for _ in 0..3 {
            let tried = carry(&mut carrier, &state, at, &mut here);
            assert_eq!(tried.len(), 1, "it's tried each minute: {tried:?}");
            assert!(tried[0].failed.is_some(), "and fails: {tried:?}");
            assert_eq!(
                tried[0].landed,
                Landed::MayThis,
                "a run that {how} is told as one that may have landed. Of this \
                 machine's node found down that is a reading and no certainty, \
                 nothing having left here: mycelium ends each error of its own \
                 alike, so the line errs toward a machine that may have taken it"
            );
            let until = carrier
                .again_at(("mac", None), Gift::Resume, C1)
                .expect("it waits to be tried again");
            assert_eq!(
                until - at,
                AGAIN_MS,
                "a run that {how} waits a minute, its grown wait cut back, so an \
                 outage here holds no machine back an hour once it ends"
            );
            at = until;
        }
    }
}
