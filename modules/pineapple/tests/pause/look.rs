//! One look of the carrier as the daemon runs it: what it journals, and
//! when, and what it leaves on disk before its lots run and after, with
//! the clock stepped between looks.

use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::Path;

use pineapple::pause::Plan;
use pineapple::pause::carry::{AGAIN_MOST_MS, AGAIN_MS, Carrier, Looking, WAITS};
use serde_json::{Value, json};

use super::again::{C1, C2, asleep_an_hour, resumes_owed};
use super::carry::{heard, keep, runs_on_mac};
use super::realms::NO_LINKS;
use super::{Machine, asked_with, json, machine, plan, resumed, scratch};

mod afresh;
mod landed;
mod unseen;

/// What a look from this machine at `at` journals.
fn look(looking: &mut Looking, state: &Path, at: u64, here: &mut Machine) -> Vec<String> {
    look_under(&plan(), looking, state, at, here)
}

/// What a look from this machine at `at` journals under `plan`.
fn look_under(
    plan: &Plan,
    looking: &mut Looking,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> Vec<String> {
    let mut lines = Vec::new();
    looking.look(plan, state, "here", at, here, &mut |line| {
        lines.push(line);
    });
    lines
}

/// Whether `lines` hold one line, telling that the Mac couldn't take the
/// resume of `C1` and waits its hour.
fn told_resume_failed(lines: &[String]) -> bool {
    lines.len() == 1
        && lines[0].starts_with(&format!("<4>couldn't give mac the resume of {C1}"))
        && lines[0].contains("tried again in an hour")
}

/// How many of `lines` tell that the waits couldn't be kept.
fn unkept(lines: &[String]) -> usize {
    lines
        .iter()
        .filter(|line| line.starts_with("<4>couldn't keep how long each machine waits"))
        .count()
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
    assert_eq!(
        json(&state.join(WAITS))["machines"]["mac"]["backed_from"],
        json!(failed + AGAIN_MOST_MS),
        "the failure the look's lot met is kept once the look ends"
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
    let _ = fs::remove_dir_all(&state);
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
    let _ = fs::remove_dir_all(&state);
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

    let first = look(&mut looking, &state, 5_000, &mut here);
    assert_eq!(
        unkept(&first),
        1,
        "a wait read as now that can't be kept is told once in the look, though it is \
         tried before the carry and after it: {first:?}"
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

    // The clock steps back again, so the waits differ from those kept,
    // and the folder is back in their way.
    fs::create_dir_all(&blocked).expect("a folder in the waits' way again");
    let again = look(&mut looking, &state, 1_000, &mut here);
    assert_eq!(
        unkept(&again),
        1,
        "a failure the same as one told before the waits were kept is told again: {again:?}"
    );
    fs::remove_dir(&blocked).expect("the folder is taken away");
    symlink(state.join("gone").join("new"), &blocked).expect("a link to nowhere");
    let changed = look(&mut looking, &state, 2_000, &mut here);
    assert_eq!(
        unkept(&changed),
        1,
        "and a failure for another reason is told as it changes: {changed:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_wait_that_cant_be_kept_is_told_before_the_lots_which_still_give_their_stops() {
    let state = scratch("look-unkept-first");
    let ahead = 3 * AGAIN_MOST_MS;
    room_failed(&state, ahead);
    let (mut looking, _) = Looking::kept(&state, ahead);
    keep(&state, C2, &heard("slack:C2:2.000000"));
    fs::create_dir_all(state.join(WAITS).with_extension("new")).expect("a folder in the way");
    let journal = state.join("journal");
    let mut here = Machine {
        peek: Some(journal.clone()),
        ..machine()
    };

    let mut lines = Vec::new();
    looking.look(&plan(), &state, "here", 5_000, &mut here, &mut |line| {
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&journal)
            .and_then(|mut file| writeln!(file, "{line}"))
            .expect("the line is journalled");
        lines.push(line);
    });
    assert!(
        lines.len() == 2
            && unkept(&lines[..1]) == 1
            && lines[1] == format!("gave mac the stop {C2}"),
        "the Mac is given the stop though the waits can't be kept, and that is told once: \
         {lines:?}"
    );
    let peeked = here.peeked.clone().unwrap_or_default();
    let journalled: Vec<String> = peeked.lines().map(str::to_owned).collect();
    assert_eq!(
        unkept(&journalled),
        1,
        "why the waits couldn't be kept is journalled before the Mac is asked, so a restart \
         while a lot runs can't lose it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn waits_that_cant_be_read_are_told() {
    let state = scratch("look-torn");
    fs::write(state.join(WAITS), "{").expect("a torn file");
    let (_, torn) = Looking::kept(&state, 0);
    assert!(
        torn.is_some_and(
            |line| line.starts_with("<4>couldn't read how long each machine")
                && line.contains(", so each a look reaches is tried at once: ")
        ),
        "waits that can't be read are told, and that each machine a look reaches is tried"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_wait_a_lot_changes_that_cant_be_kept_is_told_after_the_lots() {
    let state = scratch("look-unkept-last");
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let (mut looking, _) = Looking::kept(&state, 0);
    let mut here = Machine {
        unreached: Some("machine=mac"),
        block: Some(state.join(WAITS).with_extension("new")),
        ..machine()
    };

    let lines = look(&mut looking, &state, 1_000, &mut here);
    assert!(
        lines.len() == 2
            && lines[0].starts_with(&format!("<4>couldn't give mac the stop {C2}"))
            && unkept(&lines[1..]) == 1,
        "the wait the Mac's failure starts can't be kept once the lots answer, and that is \
         told after the failure: {lines:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_waits_a_lot_changes_are_kept_before_any_line_about_the_lots_is_told() {
    let state = scratch("look-kept-before-told");
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let (mut looking, _) = Looking::kept(&state, 0);
    // The listing fails too, so the first line about the lots is the
    // listing's, told ahead of the Mac's failure.
    let mut here = Machine {
        unreached: Some("machine=mac"),
        refusing: Some("sessions"),
        ..machine()
    };
    let waits = state.join(WAITS);
    let mut first = None;
    looking.look(&plan(), &state, "here", 1_000, &mut here, &mut |line| {
        if first.is_none() {
            first = Some((line, fs::read_to_string(&waits)));
        }
    });
    let kept = first.as_ref().is_some_and(|(line, read)| {
        line.starts_with("<4>couldn't list")
            && read.as_ref().is_ok_and(|kept| {
                serde_json::from_str::<Value>(kept)
                    .is_ok_and(|kept| kept["machines"]["mac"].is_object())
            })
    });
    assert!(
        kept,
        "the Mac's wait is on disk by the time the first line about the lots is told, the \
         listing's, so a caller stalled on any of them can't keep it from disk: {first:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The lines of `lines` telling that the machines couldn't all be listed.
fn unlisted(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .filter(|line| line.starts_with("<4>couldn't list"))
        .collect()
}

/// The journal line telling that the sessions couldn't be listed, `realm`
/// saying where, for `why`, the `nth` its realm told within the hour.
fn unlisted_line(realm: &str, nth: usize, why: &str) -> String {
    format!(
        "<4>couldn't list every machine to give a stop, told again hourly while it fails the \
         same way, line {nth} of at most 4 in the last hour for its realm: couldn't list \
         the sessions{realm}: {why}, so the machines running only those may run on"
    )
}

#[test]
fn a_listing_that_fails_is_told_once_ahead_of_the_gives_and_an_hour_from_a_step() {
    let state = scratch("look-unlisted");
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let ahead = 3 * AGAIN_MOST_MS;
    let (mut looking, _) = Looking::kept(&state, ahead);
    let mut here = Machine {
        refusing: Some("sessions"),
        refusal: Some("down"),
        ..machine()
    };

    let first = look(&mut looking, &state, ahead, &mut here);
    assert_eq!(
        first,
        [
            unlisted_line("", 1, "down"),
            format!("gave mac the stop {C2}")
        ],
        "why the machines couldn't be listed is told once, ahead of the gives"
    );
    let same = look(&mut looking, &state, ahead + 5_000, &mut here);
    assert!(
        same.is_empty(),
        "and not again while it fails the same way: {same:?}"
    );

    // The clock steps back past the hour it was told at. The journal's
    // hour is as long as the carrier's longest wait.
    let stepped = look(&mut looking, &state, 5_000, &mut here);
    let early = look(&mut looking, &state, 5_000 + AGAIN_MOST_MS - 1, &mut here);
    assert!(
        stepped.is_empty() && early.is_empty(),
        "nor within the hour from the look that saw the step: {stepped:?} {early:?}"
    );
    let again = look(&mut looking, &state, 5_000 + AGAIN_MOST_MS, &mut here);
    assert_eq!(
        again,
        [unlisted_line("", 1, "down")],
        "a failure that lasts is told again an hour from that look, not an hour from the \
         stamp ahead of the clock, the first of its new hour"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_listing_that_fails_again_after_a_look_that_listed_is_told_again() {
    let state = scratch("look-unlisted-again");
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let (mut looking, _) = Looking::kept(&state, 0);
    let mut here = Machine {
        refusing: Some("sessions"),
        refusal: Some("down"),
        ..machine()
    };

    let first = unlisted(look(&mut looking, &state, 1_000, &mut here));
    here.refusing = None;
    let listed = unlisted(look(&mut looking, &state, 2_000, &mut here));
    here.refusing = Some("sessions");
    let again = unlisted(look(&mut looking, &state, 3_000, &mut here));
    assert!(
        first == [unlisted_line("", 1, "down")]
            && listed.is_empty()
            && again == [unlisted_line("", 2, "down")],
        "a listing that fails in the same words after one that worked is told again, as on \
         main, as the second of its hour: {first:?} {listed:?} {again:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_listing_that_fails_for_a_new_stop_after_none_stood_is_told_again() {
    let state = scratch("look-unlisted-new-stop");
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let (mut looking, _) = Looking::kept(&state, 0);
    let mut here = Machine {
        refusing: Some("sessions"),
        refusal: Some("down"),
        ..machine()
    };

    let first = unlisted(look(&mut looking, &state, 1_000, &mut here));
    resumed(&state, 1_500);
    here.asked.clear();
    let none_stood = unlisted(look(&mut looking, &state, 2_000, &mut here));
    let listings = asked_with(&here, "mycelium sessions");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let new_stop = unlisted(look(&mut looking, &state, 3_000, &mut here));
    assert!(
        first == [unlisted_line("", 1, "down")]
            && none_stood.is_empty()
            && listings.is_empty()
            && new_stop == [unlisted_line("", 2, "down")],
        "a new stop meeting the failure told for the last, with a look between where none \
         stood and none was listed, is told it, as on main: {first:?} {none_stood:?} \
         {listings:?} {new_stop:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realms_listing_is_held_apart_from_another_realms() {
    let state = scratch("look-unlisted-realms");
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let (mut looking, _) = Looking::kept(&state, 0);
    let realms = Plan {
        realms: vec!["a".to_owned(), "b".to_owned()],
        ..plan()
    };
    let mut here = Machine {
        refusing: Some("sessions --realm a"),
        ..machine()
    };
    let mut unlisted_at = |at: u64, here: &mut Machine| -> Vec<String> {
        unlisted(look_under(&realms, &mut looking, &state, at, here))
    };

    let mut told = Vec::new();
    for (at, why) in [
        (1_000, "down 1"),
        (2_000, "down 2"),
        (3_000, "down 3"),
        (4_000, "down 4"),
        (5_000, "down 5"),
    ] {
        here.refusal = Some(why);
        told.extend(unlisted_at(at, &mut here));
    }
    let in_a = |nth: usize, why: &str| unlisted_line(" in a", nth, why);
    assert_eq!(
        told,
        [
            in_a(1, "down 1"),
            in_a(2, "down 2"),
            in_a(3, "down 3"),
            in_a(4, "down 4")
        ],
        "a realm's listing failing in new words at each look is told four times within the \
         hour, not once a look"
    );
    here.refusing = Some("sessions --realm b");
    here.refusal = Some("down");
    let other = unlisted_at(6_000, &mut here);
    assert_eq!(
        other,
        [unlisted_line(" in b", 1, "down")],
        "and another realm's failure is told at once, though the first's four are spent"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The journal's line of `machine`, as it is said, let go without
/// the resume of the stop [`C1`].
fn let_go(machine: &str) -> String {
    format!(
        "let {machine} go without the resume of {C1}: nothing of the stop was \
         ever put there, by what this daemon saw since the stop began"
    )
}

#[test]
fn a_machine_let_go_unasked_at_a_resume_is_told_once_in_the_journal() {
    let state = scratch("look-let-go");
    let named = Plan {
        machines: vec!["room".to_owned(), "room (in work)".to_owned()],
        ..plan()
    };
    let mut here = machine();
    let (mut looking, _) = Looking::kept(&state, 0);
    look_under(&named, &mut looking, &state, 0, &mut here);
    keep(&state, C1, &heard("slack:C1:1.000000"));
    here.unreached = Some(NO_LINKS);
    look_under(&named, &mut looking, &state, 1_000, &mut here);
    resumed(&state, 2_000);
    let let_go_in = |lines: Vec<String>| -> Vec<String> {
        let lets = |line: &String| line.starts_with("let ");
        lines.into_iter().filter(lets).collect()
    };

    let told = let_go_in(look_under(&named, &mut looking, &state, 3_000, &mut here));
    let again = let_go_in(look_under(&named, &mut looking, &state, 4_000, &mut here));

    assert_eq!(
        (told, again),
        (
            vec![let_go("room"), let_go("'room (in work)'"), let_go("mac")],
            Vec::new()
        ),
        "a machine no link carried the stop to is asked no resume of it, and the \
         journal says so once, the only word anywhere that it was let go; one \
         calling itself by a realm's brackets is journalled in quotes, so it \
         reads as no machine found in that realm"
    );
    let _ = fs::remove_dir_all(&state);
}

/// A plan of two realms, the Mac listed in the first and `builder`
/// in the second.
fn two_realms() -> Plan {
    Plan {
        machines: Vec::new(),
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..plan()
    }
}

#[test]
fn a_machine_let_go_unasked_is_journalled_with_the_realm_it_was_found_in() {
    let state = scratch("look-let-go-in-realm");
    let realms = two_realms();
    let mut here = machine();
    let (mut looking, _) = Looking::kept(&state, 0);
    look_under(&realms, &mut looking, &state, 0, &mut here);
    keep(&state, C1, &heard("slack:C1:1.000000"));
    here.unreached = Some(NO_LINKS);
    look_under(&realms, &mut looking, &state, 1_000, &mut here);
    resumed(&state, 2_000);

    let told = look_under(&realms, &mut looking, &state, 3_000, &mut here);

    assert_eq!(
        told,
        [let_go("mac (in work)"), let_go("builder (in personal)")],
        "a machine let go unasked is said with the realm it was found in, as a \
         give is"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_asked_in_a_realm_is_journalled_with_that_realm() {
    let state = scratch("look-in-realm");
    let realms = two_realms();
    let mut here = machine();
    let (mut looking, _) = Looking::kept(&state, 0);
    keep(&state, C1, &heard("slack:C1:1.000000"));

    let given = look_under(&realms, &mut looking, &state, 1_000, &mut here);
    here.unreached = Some("--realm personal --need machine=builder");
    resumed(&state, 2_000);
    let failed = look_under(&realms, &mut looking, &state, 3_000, &mut here);
    here.unreached = None;
    fs::remove_file(state.join("stops").join(format!("{C1}.json"))).expect("kept no longer");
    let ended = look_under(&realms, &mut looking, &state, 3_000 + AGAIN_MS, &mut here);

    assert_eq!(
        given,
        [
            format!("gave mac (in work) the stop {C1}"),
            format!("gave builder (in personal) the stop {C1}")
        ],
        "each give says the realm its machine was asked in, a name being one \
         realm's own"
    );
    assert!(
        failed.len() == 2
            && failed[0] == format!("gave mac (in work) the resume of {C1}")
            && failed[1].starts_with(&format!(
                "<4>couldn't give builder (in personal) the resume of {C1}, tried again"
            )),
        "and so does one that failed, beside the name: {failed:?}"
    );
    assert_eq!(
        ended,
        [
            format!("gave mac (in work) the end of {C1}"),
            format!("gave builder (in personal) the end of {C1}")
        ],
        "as does the end of a stop kept here no longer"
    );
    let _ = fs::remove_dir_all(&state);
}
