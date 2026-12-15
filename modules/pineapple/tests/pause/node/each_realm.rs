//! The press's later road realm by realm: a machine that holds the
//! stop in one realm asked in its others for as long as the stop
//! stands, what one realm's ask keeps from another's, how Joel's row
//! and the journal name the realm, and a machine the press itself
//! asked and missed taken up by a later look.

use std::fs;

use pineapple::pause::carry::{AGAIN_MOST_MS, AGAIN_MS, Carrier, Gift, Looking, WAITS, unreached};
use pineapple::pause::{self, Plan};
use serde_json::Value;

use super::super::carry::{gave, gave_in};
use super::super::{Machine, asked_with, json, machine, plan, resumed, scratch};
use super::every::ALL;
use super::later::{holding, pressed, pressed_alone, record};
use super::pressing::journalled;
use super::until::entry;
use super::{look, naming};

/// A plan that names `builder`, so it is asked in the first realm,
/// with a session of its own listing it in the other.
pub(super) fn in_two_realms() -> Plan {
    Plan {
        machines: vec!["builder".to_owned()],
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..plan()
    }
}

/// The same plan while this machine joins `work` alone.
fn in_work() -> Plan {
    Plan {
        realms: vec!["work".to_owned()],
        ..in_two_realms()
    }
}

/// How many runs `here` was asked on `builder` in `realm`.
pub(super) fn runs_in(here: &Machine, realm: &str) -> usize {
    let run = format!("mycelium run --realm {realm} --need machine=builder --");
    asked_with(here, &run).len()
}

/// How many acts `here` was asked of `builder`'s node in `realm`.
pub(super) fn acts_in(here: &Machine, realm: &str) -> usize {
    let act = format!("mycelium stops keep --realm {realm} -- builder ");
    asked_with(here, &act).len()
}

#[test]
fn a_machine_that_holds_the_stop_in_one_realm_is_asked_in_its_other_past_the_hour_and_a_restart() {
    let state = scratch("node-each-realm-held");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let realms = in_two_realms();
    here.refusing = Some("run --realm personal --need machine=builder");

    let first = look(&mut carrier, &realms, &state, 1_000, &mut here);

    let told: Vec<(Option<&str>, &str)> = first
        .iter()
        .filter_map(|one| Some((one.realm.as_deref(), one.failed.as_deref()?)))
        .collect();
    assert_eq!(
        (
            told.len(),
            told[0].0 == Some("personal") && told[0].1.starts_with("couldn't stop there"),
            unreached(&state, ALL),
            holding(&state).contains(&"builder".to_owned()),
        ),
        (1, true, vec!["builder (in personal)".to_owned()], true),
        "the realm a machine lacks the stop in is said where its give failed, \
         and in Joel's row, where the machine holds the stop in another: agents' \
         starts are refused realm by realm: {told:?}"
    );

    let restarted = look(
        &mut Carrier::default(),
        &realms,
        &state,
        1_000 + AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (
            restarted.len(),
            (runs_in(&here, "work"), runs_in(&here, "personal"))
        ),
        (1, (1, 2)),
        "a carrier that has seen nothing of the machine, as after a restart, \
         asks it in the realm it lacks the stop in: the press's record names it \
         as holding the stop, so the carrier's own give asks its node nothing \
         and would never learn that it takes a run"
    );

    let late = look(
        &mut carrier,
        &realms,
        &state,
        1_000 + AGAIN_MOST_MS + AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (late.len(), runs_in(&here, "personal")),
        (1, 3),
        "and the carrier that asked it first asks it still past the hour its \
         node's answer is gone by"
    );
    here.refusing = None;

    let last = look(
        &mut carrier,
        &realms,
        &state,
        1_000 + AGAIN_MOST_MS + 3 * AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (
            last,
            entry(&state, "builder", "personal"),
            unreached(&state, ALL)
        ),
        (
            vec![gave_in(ALL, "builder", "personal", Gift::Stop)],
            Some((true, true)),
            Vec::<String>::new()
        ),
        "until it answers there that it holds the stop, when the row names it \
         no longer"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_a_machines_run_fails_in_keeps_its_other_realm_from_no_ask_in_that_look() {
    let state = scratch("node-each-realm-first-fails");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    here.refusing = Some("run --realm work --need machine=builder");

    let gives = look(&mut carrier, &in_two_realms(), &state, 1_000, &mut here);

    assert_eq!(
        (
            gives
                .iter()
                .filter(|one| one.machine == "builder")
                .map(|one| one.failed.is_some())
                .collect::<Vec<_>>(),
            (runs_in(&here, "work"), runs_in(&here, "personal")),
            (
                entry(&state, "builder", "work"),
                entry(&state, "builder", "personal")
            ),
            unreached(&state, ALL),
        ),
        (
            vec![true, false],
            (1, 1),
            (Some((true, false)), Some((true, true))),
            vec!["builder (in work)".to_owned()]
        ),
        "which realms are asked is settled before any is, so a run that fails \
         in the realm asked first, which holds the machine back a minute, \
         doesn't keep the realm after it from its ask: {:?}",
        here.asked
    );

    let soon = look(&mut carrier, &in_two_realms(), &state, 2_000, &mut here);
    let due = look(
        &mut carrier,
        &in_two_realms(),
        &state,
        1_000 + AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (
            soon,
            due.len(),
            (runs_in(&here, "work"), runs_in(&here, "personal"))
        ),
        (vec![], 1, (2, 1)),
        "and the realm that took the stop after it leaves the minute that \
         failure set, so the realm that failed is asked again a minute on, as \
         its line said, and no sooner"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_failing_in_one_realm_and_taking_the_stop_in_its_other_is_journalled_apart() {
    let state = scratch("node-each-realm-told");
    let (mut here, _) = pressed_alone(&state, 1);
    let (mut looking, _) = Looking::kept(&state, 0);
    here.refusing = Some("run --realm work --need machine=builder");
    let of_builder = |lines: Vec<String>| -> Vec<String> {
        let builder = |line: &String| line.contains(" builder ");
        lines.into_iter().filter(builder).collect()
    };

    let realms = in_two_realms();
    let first = of_builder(journalled(&mut looking, &realms, &state, 1_000, &mut here));
    let soon = of_builder(journalled(&mut looking, &realms, &state, 2_000, &mut here));
    let waited = runs_in(&here, "work");
    let due = 1_000 + AGAIN_MS;
    let again = of_builder(journalled(&mut looking, &realms, &state, due, &mut here));

    assert!(
        first.len() == 4
            && first[0].starts_with(&format!("left builder (in work) out of the stop {ALL}: "))
            && first[1].starts_with(&format!(
                "left builder (in personal) out of the stop {ALL}: "
            ))
            && first[2].starts_with(&format!(
                "<4>couldn't give builder (in work) the stop {ALL}, which it may hold from \
                 this ask, tried again in a minute"
            ))
            && !first[2].contains("in work: ")
            && first[3] == format!("gave builder (in personal) the stop {ALL}"),
        "one machine the press's road asks in two realms is journalled in each: \
         its node, asked in each, left it out in each, and where its run then \
         failed says that realm beside its name and not in why, and that it may \
         hold the stop, the run having failed once it began, and where it took \
         the stop says the other: {first:#?}"
    );
    assert_eq!(
        (soon, waited),
        (Vec::new(), 1),
        "the minute its line says is one the failed realm waits, though its other \
         realm took the stop after it failed: a look before the minute is out \
         runs nothing more there, and has no line of the machine in either realm"
    );
    assert_eq!(
        (again, runs_in(&here, "work")),
        (Vec::new(), 2),
        "and the realm that failed, asked again a minute on and failing the same \
         way, is told nothing more within its hour: the give its other realm took \
         between didn't start that hour afresh"
    );
    let mut later = Vec::new();
    for minute in 2..=63 {
        let at = 1_000 + minute * AGAIN_MS;
        later.extend(of_builder(journalled(
            &mut looking,
            &realms,
            &state,
            at,
            &mut here,
        )));
    }
    let hourly = format!(
        "<4>couldn't give builder (in work) the stop {ALL}, which it may hold from this \
         ask or one before, tried again in an hour"
    );
    assert!(
        later.len() == 1 && later[0].starts_with(&hourly),
        "past that hour it is told again, with the wait its failures in that \
         realm have grown to since, and as a machine that may hold the stop \
         from that ask or one before: {later:#?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_no_link_reaches_in_one_realm_is_asked_in_its_other_that_look() {
    let state = scratch("node-each-realm-away");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let realms = in_two_realms();
    here.refusing = Some("--need machine=builder");
    look(&mut carrier, &realms, &state, 1_000, &mut here);
    let before = (
        (acts_in(&here, "work"), acts_in(&here, "personal")),
        (runs_in(&here, "work"), runs_in(&here, "personal")),
    );
    here.refusing = Some("stops keep --realm work -- builder");
    here.refusal = Some("mycelium: unreached: no link reaches builder now (exit status: 69)");

    let gives = look(&mut carrier, &realms, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (
            gives
                .iter()
                .map(|one| one.failed.is_some())
                .collect::<Vec<_>>(),
            (acts_in(&here, "work"), acts_in(&here, "personal")),
            (runs_in(&here, "work"), runs_in(&here, "personal")),
            (
                entry(&state, "builder", "work"),
                entry(&state, "builder", "personal")
            ),
            unreached(&state, ALL),
        ),
        (
            vec![true, false],
            (before.0.0 + 1, before.0.1 + 1),
            (before.1.0, before.1.1 + 1),
            (Some((true, false)), Some((true, true))),
            vec!["builder (in work)".to_owned()]
        ),
        "an act mycelium never put to the machine's node in one realm says \
         nothing of its node in another, so it is asked there in the same \
         look and takes the stop; no run is tried where no link reached it, \
         which stays named as asked since its run before: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_the_press_asked_and_missed_is_stopped_by_a_later_look_and_resumed_by_its_resume() {
    let state = scratch("node-each-realm-replay");
    let named = naming(&["bare"]);
    let mut here = machine();
    here.unreached = Some("machine=bare");
    pause::stop(&named, &state, ALL, "here", 1, &mut here).expect("stops");
    assert_eq!(
        (pressed(&state, "bare"), unreached(&state, ALL)),
        (Some(false), vec!["bare".to_owned()]),
        "a machine asleep as Joel pressed, whose run never ran, is kept as not \
         asked and named in his row as lacking the stop"
    );
    here.unreached = None;

    let gives = look(&mut Carrier::default(), &named, &state, 1_000, &mut here);

    let kept = record(&state);
    let of_bare: Vec<&Value> = kept["machines"]
        .as_array()
        .expect("the machines the press kept")
        .iter()
        .filter(|one| one["machine"] == "bare")
        .collect();
    assert_eq!(
        (
            gives,
            of_bare.len(),
            of_bare[0]["asked"].as_bool(),
            of_bare[0]["holds"].as_bool(),
            unreached(&state, ALL),
        ),
        (
            vec![gave(ALL, "bare", Gift::Stop)],
            1,
            Some(true),
            Some(true),
            Vec::<String>::new()
        ),
        "the first look that finds it listed stops it by the press's road, its \
         one entry in the press's record saying so in place of the press's own, \
         and the row names it no longer: {kept}"
    );
    resumed(&state, 200_000);

    pause::settle(&named, &state, "here", 200_000, &mut here).expect("settles");

    let runs = asked_with(&here, "mycelium run --need machine=bare --");
    assert_eq!(
        (
            runs.last().map(|run| run.contains("act='resume'\n")),
            record(&state)["undone"].as_u64()
        ),
        (Some(true), Some(200_000)),
        "and the press's resume undoes it there as on a machine the press \
         reached: {runs:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stops_record_that_gives_no_id_is_asked_later_under_the_stops_own() {
    let state = scratch("node-each-realm-no-id");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let said = state.join(format!("stops/{ALL}.json"));
    let mut kept = json(&said);
    kept.as_object_mut()
        .expect("the stop's record")
        .remove("id");
    fs::write(&said, kept.to_string()).expect("the record with no id");

    let gives = look(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    let runs = asked_with(&here, "mycelium run --need machine=bare --");
    assert_eq!(
        (
            gives,
            runs.first()
                .map(|run| run.contains(&format!("file='{ALL}'\n")))
        ),
        (vec![gave(ALL, "bare", Gift::Stop)], Some(true)),
        "a record that gives no id is the stop its file is named for, as its \
         resume reads it, and is sent under that id, so the run keeps it where \
         its resume finds it: {runs:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_a_cut_off_press_left_unsaid_is_asked_once_the_machine_holds_the_stop_in_another() {
    let state = scratch("node-each-realm-cut-off");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let mut cut_off = record(&state);
    let fields = cut_off.as_object_mut().expect("the press's record");
    fields
        .remove("held")
        .expect("the machines it named as held");
    fields.insert(
        "machines".to_owned(),
        serde_json::json!([
            {"machine": "builder", "realm": "work", "asked": true},
            {"machine": "builder", "realm": "personal", "asked": true},
        ]),
    );
    fs::write(
        state.join(format!("paused/{ALL}.json")),
        cut_off.to_string(),
    )
    .expect("the record as a press cut off leaves it");

    look(&mut carrier, &in_work(), &state, 1_000, &mut here);
    let between = (
        entry(&state, "builder", "personal"),
        holding(&state),
        unreached(&state, ALL),
    );
    look(&mut carrier, &in_two_realms(), &state, 2_000, &mut here);

    assert_eq!(
        (
            between,
            (runs_in(&here, "work"), runs_in(&here, "personal")),
            (
                entry(&state, "builder", "work"),
                entry(&state, "builder", "personal")
            ),
            unreached(&state, ALL),
        ),
        (
            (
                Some((true, false)),
                vec!["builder".to_owned(), "mac".to_owned()],
                vec!["builder (in personal)".to_owned()]
            ),
            (1, 1),
            (Some((true, true)), Some((true, true))),
            Vec::<String>::new()
        ),
        "a press cut off leaves entries that don't say whether the machine holds \
         the stop: once it holds it in the realm it is listed in, as the Mac the \
         record no longer names does in its own, its other realm is said not to, \
         named in Joel's row, and asked when it is listed there, where it takes \
         the stop"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realms_wait_is_its_own_and_a_restart_takes_it_up_in_that_realm() {
    let state = scratch("node-each-realm-waits");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    here.refusing = Some("run --realm work --need machine=builder");
    look(&mut carrier, &in_two_realms(), &state, 1_000, &mut here);
    let waits = |carrier: &Carrier| {
        [Some("work"), Some("personal"), None]
            .map(|realm| carrier.again_in(("builder", realm), Gift::Stop, ALL))
    };

    assert_eq!(
        waits(&carrier),
        [Some(AGAIN_MS), None, None],
        "a machine waits in the realm its give failed in alone: its name in \
         another realm, or in none, may be another machine's"
    );
    carrier.keep(&state).expect("the waits are kept");
    let kept = json(&state.join(WAITS));

    assert_eq!(
        (
            kept["realms"]["work"]["builder"].is_object(),
            kept["machines"]["builder"].is_null(),
            waits(&Carrier::kept(&state, 2_000).expect("the waits are read")),
        ),
        (true, true, [Some(AGAIN_MS), None, None]),
        "and the file keeps the wait under its realm, where a restart takes \
         it up: {kept}"
    );
    let before = serde_json::json!({
        "machines": { "builder": kept["realms"]["work"]["builder"] }
    });
    fs::write(state.join(WAITS), before.to_string()).expect("a file as it was kept before");

    assert_eq!(
        waits(&Carrier::kept(&state, 2_000).expect("the waits are read")),
        [None, None, Some(AGAIN_MS)],
        "a wait kept before any was kept by realm reads as one of no realm, so \
         the machine is tried at once in the realm it is listed in"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_listed_after_a_machines_other_failed_is_asked_at_once() {
    let state = scratch("node-each-realm-listed-after");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    here.refusing = Some("run --realm work --need machine=builder");
    look(&mut carrier, &in_work(), &state, 1_000, &mut here);

    let gives = look(&mut carrier, &in_two_realms(), &state, 2_000, &mut here);

    assert_eq!(
        (gives, (runs_in(&here, "work"), runs_in(&here, "personal"))),
        (
            vec![gave_in(ALL, "builder", "personal", Gift::Stop)],
            (1, 1)
        ),
        "the minute a failure set in one realm holds nothing back in another: \
         the machine is asked where it is newly listed within that minute, and \
         where it failed not before it is out: {:?}",
        here.asked
    );
    let within = look(&mut carrier, &in_two_realms(), &state, 3_000, &mut here);
    let asked = runs_in(&here, "work");
    look(
        &mut carrier,
        &in_two_realms(),
        &state,
        1_000 + AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (within, asked, runs_in(&here, "work")),
        (Vec::new(), 1, 2),
        "and the stop it took in the other realm ends no wait where it \
         failed: it is asked there no sooner than its minute is out, and \
         then"
    );
    let _ = fs::remove_dir_all(&state);
}
