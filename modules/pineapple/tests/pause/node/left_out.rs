//! A machine left out of Joel's stop on everything, its node having
//! answered that the act isn't for it: its node asked nothing more of
//! the stop for an hour, noted as holding nothing, run nowhere by the
//! carrier, and kept for the journal to tell, with whether it was
//! noted as holding a copy it took from here, which nothing here then
//! resumes or ends. A stop pressed here is asked of such a machine by
//! the press's own road (tests/pause/node/later.rs).

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::carry::{
    AGAIN_MOST_MS, AGAIN_MS, Carrier, Gift, LeftOut, Looking, WAITS, unreached,
};
use pineapple::pause::{self, Plan};
use serde_json::{Value, json};

use super::super::carry::{gave, heard, keep};
use super::super::realms::NO_LINKS;
use super::super::standing::tended;
use super::super::{asked_with, json as read, machine, resumed, scratch};
use super::every::{ALL, keeps_at};
use super::pressing::{ONLY_HERE, journalled};
use super::{NAME, look, naming, runs_on};

/// What the node of the machine that keeps no stops says of the act.
const NO_FOLDER: &str = "its node, asked first, said mycelium: no-folder: bare's node keeps \
                         no stops folder (exit status: 78)";

/// `machine` as left out of `gift` of the stop on everything, its node
/// having said `said`, noted as holding a copy from here where `held`.
fn left_out(machine: &str, gift: Gift, said: Option<&str>, held: bool) -> LeftOut {
    LeftOut {
        name: ALL.to_owned(),
        machine: machine.to_owned(),
        realm: None,
        gift,
        said: said.map(str::to_owned),
        held,
        road: false,
    }
}

/// A note under `state` of a stop on everything that `machine` holds
/// a copy of, taken from here.
fn noted_as_holding(state: &Path, machine: &str) -> PathBuf {
    noted(state, machine, &json!({"id": ALL}))
}

/// A note under `state` of a stop on everything that names `machine`
/// as holding `holds`.
fn noted(state: &Path, machine: &str, holds: &Value) -> PathBuf {
    let note = state.join(format!("carried/{ALL}.json"));
    fs::create_dir_all(state.join("carried")).expect("a folder for the note");
    let held = json!({"machines": [
        {"machine": machine, "realm": null, "asked": false, "holds": holds},
    ], "sent": 5});
    fs::write(&note, held.to_string()).expect("a note of the stop");
    note
}

#[test]
fn a_machine_a_stop_on_everythings_act_isnt_for_is_asked_once_and_never_run() {
    let state = scratch("node-every-unkept");
    let mut here = machine();
    here.says.insert("sessions", vec![ONLY_HERE.to_owned()]);
    // Pressed on another machine, whose press's road is what runs the
    // stop where a node takes none: a stop pressed here is asked of
    // such a machine by this press's road (tests/pause/node/later.rs).
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let named = naming(&["bare", "odd"]);
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives,
            keeps_at(&here, "bare"),
            keeps_at(&here, "odd"),
            runs_on(&here, "bare"),
            runs_on(&here, "odd"),
            state.join(format!("carried/{ALL}.json")).exists(),
            unreached(&state, ALL),
        ),
        (vec![], 1, 1, 0, 0, false, Vec::<String>::new()),
        "a machine whose node keeps no stops, and one that takes no word of this \
         machine's, are each asked once and run nothing: the run is the press's \
         own, on the machine it was pressed on, so neither is noted, told of as \
         given or named as lacking the stop"
    );
    assert_eq!(
        carrier.take_left_out(),
        vec![
            left_out("bare", Gift::Stop, Some(NO_FOLDER), false),
            left_out("odd", Gift::Stop, None, false),
        ],
        "each is kept for the journal as left out, the one whose node said why \
         with its words"
    );

    let again = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (again, keeps_at(&here, "bare"), keeps_at(&here, "odd")),
        (vec![], 1, 1),
        "and neither is asked again a minute on"
    );
    let within = 1_000 + AGAIN_MOST_MS - 1;
    look(&mut carrier, &named, &state, within, &mut here);
    assert_eq!(
        (keeps_at(&here, "bare"), carrier.take_left_out()),
        (1, vec![]),
        "nor within the hour, and nothing more is kept for the journal"
    );

    look(&mut carrier, &named, &state, within + 1, &mut here);

    assert_eq!(
        (keeps_at(&here, "bare"), keeps_at(&here, "odd")),
        (2, 2),
        "an hour after each was left out it is asked once more, since a name can \
         be made again as a machine for agents"
    );
    assert_eq!(
        carrier.take_left_out().len(),
        2,
        "and is kept for the journal again when it answers the same"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_noted_machine_whose_node_takes_no_act_at_a_stop_on_everythings_end_is_forgotten() {
    let state = scratch("node-every-end-unkept");
    let note = noted_as_holding(&state, "bare");
    let (mut here, unnamed) = (machine(), naming(&[]));
    let mut carrier = Carrier::default();

    let told = look(&mut carrier, &unnamed, &state, 9_000, &mut here);

    assert_eq!(
        (
            told,
            keeps_at(&here, "bare"),
            runs_on(&here, "bare"),
            note.exists()
        ),
        (vec![], 1, 0, false),
        "its node is asked the end once and nothing is run there: the machine itself \
         now says the act isn't for it, as one made anew under the name does, so it \
         is forgotten with nothing told as given or failed"
    );
    assert_eq!(
        carrier.take_left_out(),
        vec![left_out("bare", Gift::Removal, Some(NO_FOLDER), true)],
        "and is kept for the journal as one noted as holding a copy from here, \
         which may stand there with nothing left here to end it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_out_of_reach_that_then_says_the_act_isnt_for_it_waits_on_nothing() {
    let state = scratch("node-every-woke");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["odd"]);
    let mut carrier = Carrier::default();
    here.unreached = Some(NO_LINKS);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    carrier.keep(&state).expect("keeps who waits");
    let waits = || fs::read_to_string(state.join(WAITS)).unwrap_or_default();
    assert_eq!(
        (unreached(&state, ALL), waits().contains("\"odd\"")),
        (vec!["odd".to_owned()], true),
        "with no link, the machine is named as lacking the stop and waits a minute"
    );
    here.unreached = None;

    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);
    carrier.keep(&state).expect("keeps who waits");

    assert_eq!(
        (
            gives,
            unreached(&state, ALL),
            state.join(format!("carried/{ALL}.json")).exists(),
            waits().contains("\"odd\""),
        ),
        (vec![gave(ALL, "odd", Gift::Stop)], vec![], false, false),
        "once it answers that the act isn't for it, it is left out of the carrier's \
         copies and, having answered, waits on nothing; the press's own road asks \
         it at that look, so it is named as lacking the stop no longer: {}",
        waits()
    );
    assert_eq!(
        carrier.take_left_out(),
        vec![LeftOut {
            road: true,
            ..left_out("odd", Gift::Stop, None, false)
        }],
        "which the journal is told in its place, with that the press's road asks it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_noted_machine_out_of_reach_at_its_end_that_then_says_the_act_isnt_for_it_waits_on_nothing() {
    let state = scratch("node-every-end-woke");
    let note = noted_as_holding(&state, "odd");
    let (mut here, unnamed) = (machine(), naming(&[]));
    let mut carrier = Carrier::default();
    here.unreached = Some(NO_LINKS);
    look(&mut carrier, &unnamed, &state, 1_000, &mut here);
    carrier.keep(&state).expect("keeps who waits");
    let waits = || fs::read_to_string(state.join(WAITS)).unwrap_or_default();
    assert_eq!(
        (note.exists(), waits().contains("\"odd\"")),
        (true, true),
        "with no link its end stays owed and the machine waits"
    );
    here.unreached = None;

    let told = look(&mut carrier, &unnamed, &state, 1_000 + AGAIN_MS, &mut here);
    carrier.keep(&state).expect("keeps who waits");

    assert_eq!(
        (told, note.exists(), waits().contains("\"odd\"")),
        (vec![], false, false),
        "once it answers that the act isn't for it, it is forgotten and, having \
         answered, waits on nothing: {}",
        waits()
    );
    assert_eq!(
        carrier.take_left_out(),
        vec![left_out("odd", Gift::Removal, None, true)],
        "an end no link carried left it noted as holding the copy, so it is kept \
         for the journal as one whose copy may stand"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_noted_machine_whose_node_takes_no_act_at_a_stop_on_everythings_resume_is_forgotten() {
    let state = scratch("node-left-out-resume");
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    resumed(&state, 2_000);
    let note = noted_as_holding(&state, "bare");
    let (mut here, unnamed) = (machine(), naming(&[]));
    let mut carrier = Carrier::default();

    let told = look(&mut carrier, &unnamed, &state, 9_000, &mut here);

    assert_eq!(
        (
            told,
            carrier.take_left_out(),
            keeps_at(&here, "bare"),
            runs_on(&here, "bare"),
            note.exists()
        ),
        (
            vec![],
            vec![left_out("bare", Gift::Resume, Some(NO_FOLDER), true)],
            1,
            0,
            false
        ),
        "a machine noted as holding the stop that says, at its resume, that the act \
         isn't for it is asked once, run nothing and forgotten, and is kept for the \
         journal as one whose copy may stand"
    );

    look(
        &mut carrier,
        &unnamed,
        &state,
        9_000 + AGAIN_MOST_MS,
        &mut here,
    );

    assert_eq!(
        (keeps_at(&here, "bare"), carrier.take_left_out()),
        (1, vec![]),
        "and it is asked no more of the resume, the note naming it no longer"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_noted_machine_out_of_reach_at_its_resume_that_then_says_the_act_isnt_for_it_is_warned_of() {
    let state = scratch("node-left-out-resume-woke");
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    resumed(&state, 2_000);
    let note = noted_as_holding(&state, "bare");
    let (mut here, unnamed) = (machine(), naming(&[]));
    let mut carrier = Carrier::default();
    here.unreached = Some(NO_LINKS);
    look(&mut carrier, &unnamed, &state, 9_000, &mut here);
    assert_eq!(
        (carrier.take_left_out(), note.exists()),
        (vec![], true),
        "with no link its resume stays owed and it is noted still"
    );
    here.unreached = None;

    look(&mut carrier, &unnamed, &state, 9_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (carrier.take_left_out(), note.exists()),
        (
            vec![left_out("bare", Gift::Resume, Some(NO_FOLDER), true)],
            false
        ),
        "a resume that failed at a machine noted as holding a copy leaves it noted \
         as holding one, so once it answers that the act isn't for it, it is kept \
         for the journal as one whose copy may stand"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_left_out_in_a_realm_is_kept_with_the_realm_it_was_asked_in() {
    let state = scratch("node-left-out-realm");
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let joined = Plan {
        realms: vec!["personal".to_owned()],
        ..naming(&[])
    };
    let mut here = machine();
    let mut carrier = Carrier::default();

    look(&mut carrier, &joined, &state, 1_000, &mut here);

    let builder: Vec<LeftOut> = carrier
        .take_left_out()
        .into_iter()
        .filter(|left| left.machine == "builder")
        .collect();
    assert_eq!(
        builder,
        vec![LeftOut {
            realm: Some("personal".to_owned()),
            ..left_out("builder", Gift::Stop, None, false)
        }],
        "a machine listed in a realm and left out is kept with that realm, which \
         the drop its line names is typed in"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn what_a_machine_is_noted_as_holding_at_the_end_says_whether_its_copy_may_stand() {
    let notes = [
        (
            "node-left-out-failed",
            Value::Null,
            false,
            "nothing known, its give having failed",
        ),
        (
            "node-left-out-asked",
            json!("asking"),
            false,
            "nothing known, its give having been cut off",
        ),
        (
            "node-left-out-copy",
            json!({}),
            true,
            "a copy no record equals, as after an end that failed where it may have landed",
        ),
    ];
    for (name, holds, held, how) in notes {
        let state = scratch(name);
        let note = noted(&state, "odd", &holds);
        let (mut here, unnamed) = (machine(), naming(&[]));
        let mut carrier = Carrier::default();

        look(&mut carrier, &unnamed, &state, 9_000, &mut here);

        assert_eq!(
            (carrier.take_left_out(), note.exists()),
            (vec![left_out("odd", Gift::Removal, None, held)], false),
            "a machine the note names as holding {how}, is forgotten at the end as \
             any, and is kept as one whose copy may stand only where a copy is noted"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn an_end_that_may_have_landed_where_no_copy_was_noted_leaves_none_noted() {
    let notes = [
        ("node-left-out-end-failed", Value::Null),
        ("node-left-out-end-asked", json!("asking")),
    ];
    for (name, holds) in notes {
        let state = scratch(name);
        let note = noted(&state, "slow", &holds);
        let (mut here, unnamed) = (machine(), naming(&[]));
        let mut carrier = Carrier::default();

        let gives = look(&mut carrier, &unnamed, &state, 9_000, &mut here);

        let failed: Vec<bool> = gives.iter().map(|gave| gave.failed.is_some()).collect();
        assert_eq!(
            (failed, read(&note)["machines"][0]["holds"].clone()),
            (vec![true], Value::Null),
            "an end that may have landed at a machine noted as holding {holds}, no \
             copy, leaves it noted as holding none, so an answer after it that the \
             act isn't for it warns of no copy that may stand"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_stop_that_failed_where_a_copy_was_held_still_warns_once_the_machine_says_it_isnt_for_it() {
    let state = scratch("node-left-out-stop-copy");
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let note = noted_as_holding(&state, "odd");
    let named = naming(&["odd"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    here.unreached = Some(NO_LINKS);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    let failed = (
        carrier.take_left_out(),
        unreached(&state, ALL).contains(&"odd".to_owned()),
    );
    here.unreached = None;

    look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    let mut left = carrier.take_left_out();
    left.retain(|left| left.machine == "odd");
    assert_eq!(
        (failed, left, note.exists()),
        (
            (vec![], true),
            vec![left_out("odd", Gift::Stop, None, true)],
            false
        ),
        "a machine noted as holding a copy that isn't the stop as it stands, whose \
         give of the stop failed, is named as lacking it and is still noted as \
         holding a copy, so its answer a minute on that the act isn't for it is \
         kept as one whose copy may stand"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_left_out_while_the_clock_ran_ahead_is_asked_again_an_hour_from_the_step() {
    let state = scratch("node-left-out-ahead");
    let mut here = machine();
    here.says.insert("sessions", vec![ONLY_HERE.to_owned()]);
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let named = naming(&["odd"]);
    let mut carrier = Carrier::default();
    let ahead = 10 * AGAIN_MOST_MS;
    look(&mut carrier, &named, &state, ahead, &mut here);

    // The clock steps back.
    look(&mut carrier, &named, &state, 1_000, &mut here);
    look(&mut carrier, &named, &state, 999 + AGAIN_MOST_MS, &mut here);
    assert_eq!(
        keeps_at(&here, "odd"),
        1,
        "a machine left out by a clock that then stepped back is asked nothing \
         within the hour after the step"
    );

    look(
        &mut carrier,
        &named,
        &state,
        1_000 + AGAIN_MOST_MS,
        &mut here,
    );

    assert_eq!(
        keeps_at(&here, "odd"),
        2,
        "and is asked again an hour from the first look after it, not an hour \
         from a time yet to come"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_kept_again_under_its_name_is_asked_of_each_machine_afresh() {
    let state = scratch("node-left-out-again");
    let record = pause::record(ALL, "mac", 1);
    keep(&state, ALL, &record);
    let named = naming(&["odd"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    fs::remove_file(state.join(format!("stops/{ALL}.json"))).expect("kept here no longer");
    look(&mut carrier, &named, &state, 2_000, &mut here);
    assert_eq!(
        keeps_at(&here, "odd"),
        1,
        "a machine left out of a stop is asked nothing of its end"
    );
    keep(&state, ALL, &record);

    look(&mut carrier, &named, &state, 3_000, &mut here);

    assert_eq!(
        keeps_at(&here, "odd"),
        2,
        "a stop kept here no longer is forgotten with whom it left out, so one \
         kept again under its name is asked of the machine within the hour"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn each_machine_left_out_is_journalled_in_one_line_when_it_is_left_out() {
    let state = scratch("node-left-out-told");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["bare", "odd"]);
    let mut looking = Looking::default();
    let lines = journalled(&mut looking, &named, &state, 1_000, &mut here);

    let then = "so no copy is given it from here: it is the press's own road that asks it \
                the stop, while it is listed and until it holds it";
    assert_eq!(
        lines,
        vec![
            format!("<4>left bare out of the stop {ALL}: {NO_FOLDER}, {then}"),
            format!(
                "left odd out of the stop {ALL}: its node takes no word of this \
                 machine's, {then}"
            ),
            format!("gave bare the stop {ALL}"),
            format!("gave odd the stop {ALL}"),
        ],
        "a look journals each machine it left out: as a warning the one that \
         takes this machine's word and keeps no stop, plainly the one that takes \
         no word of this machine's, and after them what the press's road, which \
         asked each at that look, gave"
    );

    let lines = journalled(&mut looking, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        lines,
        Vec::<String>::new(),
        "and says nothing more of either while it is asked nothing"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_left_out_of_a_stop_whose_press_kept_no_record_here_is_told_nothing_asks_it() {
    let left = |machine: &str| {
        format!(
            "left {machine} out of the stop {ALL}: its node takes no word of this \
             machine's, so no copy is given it from here, and nothing here asks it \
             the stop, no press's record that stands being kept here to ask it by: \
             a look keeps one afresh only for a stop said on this machine with \
             nothing kept of what it paused, and only once one is kept does the \
             press's own road ask it; until one is, its node is asked again in an \
             hour while the stop stands"
        )
    };
    // One whose press couldn't write it, and one pressed elsewhere.
    for (name, said_on, afresh) in [
        ("node-left-out-no-road", "here", 1),
        ("node-left-out-elsewhere", "far", 0),
    ] {
        let state = scratch(name);
        keep(&state, ALL, &pause::record(ALL, said_on, 1));
        let mut here = machine();
        let named = naming(&["odd"]);
        let mut looking = Looking::default();

        let lines = journalled(&mut looking, &named, &state, 1_000, &mut here);

        assert_eq!(
            (lines, (runs_on(&here, "odd"), runs_on(&here, "mac"))),
            (vec![left("odd"), left("mac")], (0, 0)),
            "a stop said on {said_on} whose press kept no record of what it paused \
             here is asked of no machine by the press's road, and the line of a \
             machine left out says so"
        );
        assert_eq!(
            tended(&named, &state, 2_000, &mut here).afresh.len(),
            afresh,
            "and a look keeps what it paused afresh, for the press's road to ask by, \
             only where the stop was said on this machine: {said_on}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_stop_whose_pause_a_look_kept_afresh_is_asked_of_each_machine_by_its_press_road() {
    let state = scratch("node-left-out-afresh");
    keep(&state, ALL, &pause::record(ALL, "here", 1));
    let mut here = machine();
    let named = naming(&["odd"]);
    let kept = tended(&named, &state, 2, &mut here);
    let mut looking = Looking::default();

    let lines = journalled(&mut looking, &named, &state, 1_000, &mut here);

    let left = |machine: &str| {
        format!(
            "left {machine} out of the stop {ALL}: its node takes no word of this \
             machine's, so no copy is given it from here: it is the press's own road \
             that asks it the stop, while it is listed and until it holds it"
        )
    };
    let gave = |machine: &str| format!("gave {machine} the stop {ALL}");
    let paused = read(&state.join(format!("paused/{ALL}.json")));
    let noted = |one: &Value| (one["machine"].clone(), one["asked"].clone());
    let machines = paused["machines"].as_array().expect("the machines noted");
    assert_eq!(
        (
            kept.afresh.len(),
            lines,
            (runs_on(&here, "odd"), runs_on(&here, "mac")),
            machines.iter().map(noted).collect::<Vec<_>>(),
            &paused["held"]
        ),
        (
            1,
            vec![left("odd"), left("mac"), gave("odd"), gave("mac")],
            (1, 1),
            vec![(json!("odd"), json!(true)), (json!("mac"), json!(true))],
            &json!(["odd", "mac"])
        ),
        "a stop said here whose pause a look kept afresh has a press's record \
         standing again, so the press's road asks each machine the stop, as that \
         look said, and notes each in it for the stop's resume to undo"
    );
    resumed(&state, 2_000);
    tended(&named, &state, 2_001, &mut here);
    let undone = |machine: &str| {
        let runs = asked_with(&here, &format!("mycelium run --need machine={machine} --"));
        runs.last().map(|run| run.contains("act='resume'\n"))
    };
    assert_eq!(
        (undone("odd"), undone("mac")),
        (Some(true), Some(true)),
        "and the stop's resume asks each machine so noted to resume"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_left_out_before_a_look_kept_the_pause_afresh_is_asked_by_the_press_road_after() {
    let state = scratch("node-left-out-then-afresh");
    keep(&state, ALL, &pause::record(ALL, "here", 1));
    let mut here = machine();
    let named = naming(&["odd"]);
    let mut looking = Looking::default();
    let before = journalled(&mut looking, &named, &state, 1_000, &mut here);
    let kept = tended(&named, &state, 2_000, &mut here);

    let after = journalled(&mut looking, &named, &state, 6_000, &mut here);

    let gave = |machine: &str| format!("gave {machine} the stop {ALL}");
    assert_eq!(
        (
            before.len(),
            kept.afresh.len(),
            after,
            (runs_on(&here, "odd"), runs_on(&here, "mac"))
        ),
        (2, 1, vec![gave("odd"), gave("mac")], (1, 1)),
        "the carrier's look that comes first leaves each machine out, no press's \
         record standing; once a look keeps one afresh the carrier's next look has \
         the press's road ask each, as the line of each left out said, within the \
         hour its node waits"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_known_to_take_a_run_is_told_as_left_out_of_a_stop_no_road_asks_it() {
    a_taker_no_road_asks(&scratch("node-left-out-taker"), None);
}

#[test]
fn a_machine_known_to_take_a_run_is_told_as_left_out_of_a_stop_whose_pause_is_undone() {
    let undone = json!({"id": ALL, "undone": 5});
    a_taker_no_road_asks(&scratch("node-left-out-taker-undone"), Some(&undone));
}

#[test]
fn a_machine_an_undone_pause_names_as_held_is_told_as_left_out_of_a_stop_that_stands() {
    let undone = json!({"id": ALL, "undone": 5, "held": ["mac"]});
    a_taker_no_road_asks(&scratch("node-left-out-undone-held"), Some(&undone));
}

/// Looks under `state` at a stop on everything whose press's record
/// is `paused`, none where it kept none, with the Mac known to take a
/// run by a heard stop that ran there: the road asks nothing of such
/// a stop, so the Mac's node is asked and the Mac told as left out.
fn a_taker_no_road_asks(state: &Path, paused: Option<&Value>) {
    keep(state, NAME, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let named = naming(&[]);
    let mut looking = Looking::default();
    journalled(&mut looking, &named, state, 1_000, &mut here);
    let before = runs_on(&here, "mac");
    keep(state, ALL, &pause::record(ALL, "here", 1));
    if let Some(paused) = paused {
        fs::create_dir_all(state.join("paused")).expect("the pause's folder");
        fs::write(state.join(format!("paused/{ALL}.json")), paused.to_string())
            .expect("a pause kept as undone");
    }

    let lines = journalled(&mut looking, &named, state, 2_000, &mut here);

    assert_eq!(
        (before, lines, runs_on(&here, "mac") - before),
        (
            1,
            vec![format!(
                "left mac out of the stop {ALL}: its node takes no word of this \
                 machine's, so no copy is given it from here, and nothing here asks it \
                 the stop, no press's record that stands being kept here to ask it by: \
                 a look keeps one afresh only for a stop said on this machine with \
                 nothing kept of what it paused, and only once one is kept does the \
                 press's own road ask it; until one is, its node is asked again in \
                 an hour while the stop stands"
            )],
            0
        ),
        "a machine known to take a run, by a heard stop's run there, is the press's \
         road's to ask a stop on everything; where no press's record stands here \
         that road asks nothing, so its node is asked as any other's and it is told \
         as left out, not passed over in silence: {paused:?}"
    );
    let _ = fs::remove_dir_all(state);
}
