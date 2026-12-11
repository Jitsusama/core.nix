//! The press's later road asking a machine until it answers that it
//! holds the stop: what an ask that failed leaves in the press's
//! record, how long each failure waits, a machine listed in two
//! realms, and what Joel's row names meanwhile.

use std::fs;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, unreached};
use pineapple::pause::{self, Plan};
use serde_json::{Value, json};

use super::super::carry::{gave, heard, keep};
use super::super::{asked_with, json, machine, plan, resumed, scratch};
use super::every::{ALL, keeps_at};
use super::later::{holding, pressed, pressed_alone, record};
use super::{NAME, look, naming, runs_on};

/// What the press's record keeps of `machine` in `realm`: whether it
/// is asked and whether it holds the stop there.
fn entry(state: &std::path::Path, machine: &str, realm: &str) -> Option<(bool, bool)> {
    let named = record(state)["machines"].as_array()?.clone();
    let one = named
        .iter()
        .find(|one| one["machine"] == machine && one["realm"] == realm)?;
    Some((one["asked"].as_bool()?, one["holds"].as_bool()?))
}

#[test]
fn a_machine_asked_later_that_may_hold_the_stop_stays_asked_through_an_ask_that_never_ran() {
    let state = scratch("node-until-sticky");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    here.dropped = Some("machine=bare");
    look(&mut carrier, &named, &state, 1_000, &mut here);
    here.dropped = None;
    here.unreached = Some("machine=bare");

    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (
            gives
                .iter()
                .map(|one| one.failed.as_deref().map(|why| why.contains("too old")))
                .collect::<Vec<_>>(),
            runs_on(&here, "bare"),
            pressed(&state, "bare"),
        ),
        (vec![Some(true)], 2, Some(true)),
        "a run that never ran says nothing of the one before it, whose link \
         dropped once it began and which may have landed: the machine stays \
         named as asked, so its resume is owed there"
    );
    resumed(&state, 200_000);

    pause::settle(&named, &state, "here", 200_000, &mut here).expect("settles");

    let kept = record(&state);
    assert_eq!(
        (pressed(&state, "bare"), &kept["undone"]),
        (Some(true), &Value::Null),
        "and a resume that can't reach it keeps it to try again, the pause not \
         yet undone, where one named as not asked would be let go: {kept}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_listed_in_two_realms_is_asked_later_in_each_until_it_holds_the_stop_there() {
    let state = scratch("node-until-two-realms");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    // Named by the plan, and so asked in its first realm, and listed
    // by a session of its own in the other.
    let realms = Plan {
        machines: vec!["builder".to_owned()],
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..plan()
    };
    here.refusing = Some("run --realm personal --need machine=builder");
    let runs_in = |here: &super::super::Machine, realm: &str| {
        let run = format!("mycelium run --realm {realm} --need machine=builder --");
        asked_with(here, &run).len()
    };

    let gives = look(&mut carrier, &realms, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives
                .iter()
                .map(|one| (one.machine.as_str(), one.failed.is_some()))
                .collect::<Vec<_>>(),
            (runs_in(&here, "work"), runs_in(&here, "personal")),
            (
                entry(&state, "builder", "work"),
                entry(&state, "builder", "personal")
            ),
            holding(&state).contains(&"builder".to_owned()),
        ),
        (
            vec![("builder", false), ("builder", true)],
            (1, 1),
            (Some((true, true)), Some((true, false))),
            true
        ),
        "the machine is run once in each realm it is listed in, a run refusing \
         agents' starts in its own realm alone: the one that failed doesn't \
         keep the other from its ask, and the record says which realm holds: {:?}",
        here.asked
    );

    let again = look(&mut carrier, &realms, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (
            again.len(),
            (runs_in(&here, "work"), runs_in(&here, "personal"))
        ),
        (1, (1, 2)),
        "a minute on only the realm that doesn't hold the stop is asked again, \
         though the machine is named as holding it"
    );
    here.refusing = None;

    let last = look(
        &mut carrier,
        &realms,
        &state,
        1_000 + 3 * AGAIN_MS,
        &mut here,
    );
    let after = look(
        &mut carrier,
        &realms,
        &state,
        1_000 + 4 * AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (
            last,
            after,
            (runs_in(&here, "work"), runs_in(&here, "personal")),
            entry(&state, "builder", "personal"),
        ),
        (
            vec![gave(ALL, "builder", Gift::Stop)],
            vec![],
            (1, 3),
            Some((true, true))
        ),
        "and once it answers there too, nothing more is asked of it in either"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_node_answers_and_whose_run_keeps_failing_is_asked_later_less_often() {
    let state = scratch("node-until-slow");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["odd"]);
    here.refusing = Some("run --need machine=odd");
    let mut asked_at = Vec::new();
    let mut waits = Vec::new();

    for minute in 0..8 {
        let before = runs_on(&here, "odd");
        let at = 1_000 + minute * AGAIN_MS;
        look(&mut carrier, &named, &state, at, &mut here);
        if runs_on(&here, "odd") > before {
            asked_at.push(minute);
            waits.push(carrier.again_in("odd", Gift::Stop, ALL));
        }
    }

    assert_eq!(
        (asked_at, waits, keeps_at(&here, "odd")),
        (
            vec![0, 1, 3, 7],
            vec![
                Some(AGAIN_MS),
                Some(2 * AGAIN_MS),
                Some(4 * AGAIN_MS),
                Some(8 * AGAIN_MS)
            ],
            5
        ),
        "a room another machine made answers that the act isn't for it and \
         fails every run, as one of Joel's own whose run is broken does: it is \
         asked a minute on, and then twice as long after each time, rather than \
         an act and a run each minute for as long as the stop stands"
    );
    assert_eq!(
        (pressed(&state, "odd"), unreached(&state, ALL)),
        (Some(true), vec!["odd".to_owned()]),
        "its resume is owed, the run having failed where it may have landed, \
         and Joel's row names it as lacking the stop while it is asked"
    );
    assert_eq!(
        (
            carrier.again_at("odd", Gift::Stop, ALL),
            carrier.again_at("odd", Gift::Resume, ALL),
        ),
        (Some(1_000 + 15 * AGAIN_MS), Some(1_000 + 8 * AGAIN_MS)),
        "the longer wait is the road's alone: a resume or an end the carrier \
         owes the machine waits the minute as after any failure"
    );
    here.refusing = None;

    let gives = look(
        &mut carrier,
        &named,
        &state,
        1_000 + 15 * AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (
            gives,
            carrier.again_at("odd", Gift::Stop, ALL),
            unreached(&state, ALL)
        ),
        (
            vec![gave(ALL, "odd", Gift::Stop)],
            None,
            Vec::<String>::new()
        ),
        "once a run there lands it waits on nothing, and the row names it no \
         longer"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_run_that_lands_for_another_stop_ends_the_longer_wait_of_the_stop_on_everything() {
    let state = scratch("node-until-landed");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["odd", "oddest"]);
    // Both machines' runs, the one's name opening the other's.
    here.refusing = Some("run --need machine=odd");
    for minute in [0, 1, 3] {
        look(
            &mut carrier,
            &named,
            &state,
            1_000 + minute * AGAIN_MS,
            &mut here,
        );
    }
    let slowed = carrier.again_at("odd", Gift::Stop, ALL);
    here.refusing = Some("run --need machine=oddest");
    keep(&state, NAME, &heard("slack:C1:1.000000"));

    let mut gives = look(
        &mut carrier,
        &named,
        &state,
        1_000 + 4 * AGAIN_MS,
        &mut here,
    );
    gives.extend(look(
        &mut carrier,
        &named,
        &state,
        2_000 + 4 * AGAIN_MS,
        &mut here,
    ));

    let to_odd: Vec<Carried> = gives
        .into_iter()
        .filter(|one| one.machine == "odd")
        .collect();
    assert_eq!(
        (
            slowed,
            to_odd,
            carrier.again_at("odd", Gift::Stop, ALL),
            carrier.again_at("oddest", Gift::Stop, ALL)
        ),
        (
            Some(1_000 + 7 * AGAIN_MS),
            vec![gave(NAME, "odd", Gift::Stop), gave(ALL, "odd", Gift::Stop)],
            None,
            Some(1_000 + 7 * AGAIN_MS)
        ),
        "a heard stop the machine takes by a run shows its runs land again, so \
         the stop on everything waits out no grown wait: it is asked by the \
         next look at the latest, three minutes before its wait would end. \
         A machine whose runs fail still keeps its own"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_node_couldnt_be_asked_is_asked_later_a_minute_on_whatever_its_runs_did() {
    let state = scratch("node-until-act-failed");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    here.refusing = Some("run --need machine=bare");
    let mut asked_at = Vec::new();

    for minute in 0..5 {
        here.dropped = (minute == 1).then_some("stops keep -- bare");
        let before = keeps_at(&here, "bare");
        let at = 1_000 + minute * AGAIN_MS;
        look(&mut carrier, &named, &state, at, &mut here);
        if keeps_at(&here, "bare") > before {
            asked_at.push(minute);
        }
    }

    assert_eq!(
        (asked_at, runs_on(&here, "bare")),
        (vec![0, 1, 2, 4], 3),
        "an ask whose act fails before any run says nothing of the machine's \
         runs, so it grows no wait: the machine is asked a minute on, where \
         the run that failed again then waits twice as long"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_that_cant_be_noted_as_asked_later_is_kept_from_no_other_stop() {
    let state = scratch("node-until-alone");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["bare"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    pause::stop(&naming(&[]), &state, ALL, "here", 2_000, &mut here).expect("stops");
    let staged = state.join(format!("paused/{ALL}.new"));
    fs::create_dir(&staged).expect("a folder where the record is staged");
    let said = state.join(format!("stops/{NAME}.json"));
    let mut ended = json(&said);
    ended["resumed"] = json!({"at": 2_500, "by": "joel"});
    fs::write(&said, ended.to_string()).expect("the heard stop kept as resumed");

    let gives = look(&mut carrier, &named, &state, 3_000, &mut here);

    let to_bare: Vec<(&str, Gift, bool)> = gives
        .iter()
        .filter(|one| one.machine == "bare")
        .map(|one| (one.name.as_str(), one.gift, one.failed.is_some()))
        .collect();
    assert_eq!(
        to_bare,
        vec![(ALL, Gift::Stop, true), (NAME, Gift::Resume, false)],
        "a stop on everything the press's record can't name the machine as \
         asked sent it nothing, so that stop alone waits the minute, and the \
         resume of a heard stop the machine holds is given it in the same \
         look: {gives:?}"
    );
    fs::remove_dir(&staged).expect("the folder in the record's way gone");

    let soon = look(&mut carrier, &named, &state, 4_000, &mut here);
    let later = look(&mut carrier, &named, &state, 3_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (soon, later),
        (vec![], vec![gave(ALL, "bare", Gift::Stop)]),
        "the stop waits its minute out, though the record could be written a \
         second on, and is asked of the machine once it has"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_copy_asked_later_under_a_later_clock_moves_the_records_stamp_to_when_it_was_sent() {
    let state = scratch("node-until-sent");
    let mut here = machine();
    here.clock = Some(9_000);
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    here.clock = Some(20_000);

    look(
        &mut Carrier::default(),
        &naming(&["bare"]),
        &state,
        20_000,
        &mut here,
    );

    let asks = asked_with(&here, "mycelium stops keep -- bare ");
    let sent = asks.last().and_then(|ask| {
        let (_, copy) = ask.split_once(" bare ")?;
        serde_json::from_str::<Value>(copy).ok()?["sent"].as_u64()
    });
    assert_eq!(
        (sent, record(&state)["sent"].as_u64()),
        (Some(20_000), Some(20_000)),
        "the road's copy says it was sent as the clock reads, and the record \
         notes that before the machine is asked, so the stop's resume is \
         stamped after it: {asks:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
