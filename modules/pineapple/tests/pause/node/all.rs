//! Joel's own stop on everything on the road a heard stop takes to
//! each machine it reaches: asked of the machine's node first, and run
//! there only where the node says the act isn't for its machine.

use std::fs;

use pineapple::pause::{self, Took};
use serde_json::{Value, json};

use super::super::ahead::Peeking;
use super::super::{Machine, asked_with, json, machine, plan, resumed, scratch};
use super::{OLDER_HERE, naming, runs_on};

/// How each machine but this one took what was asked: its name, whether
/// it did all of it, whether what was asked landed there or may have,
/// and what it couldn't do.
fn took_by(took: &[Took]) -> Vec<(&str, bool, bool, &[String])> {
    took.iter()
        .filter(|one| one.machine != "here")
        .map(|one| {
            (
                one.machine.as_str(),
                one.recorded,
                one.reached,
                one.failed.as_slice(),
            )
        })
        .collect()
}

/// Each machine but the Mac the stop's `record` here notes, and whether
/// as asked, so that its resume is owed.
fn rooms(record: &Value) -> Vec<(String, bool)> {
    record["machines"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| {
            (
                one["machine"].as_str().unwrap_or_default().to_owned(),
                one["asked"] == true,
            )
        })
        .filter(|(machine, _)| machine != "mac")
        .collect()
}

/// How a client here that couldn't start says so.
pub(super) const UNSTARTED: &str = "mycelium can't run: Argument list too long (os error 7)";

#[test]
fn a_stop_on_everything_is_kept_by_a_rooms_node_and_kept_as_resumed_at_its_resume() {
    let state = scratch("node-all");
    let named = naming(&["room", "mac"]);
    let mut here = machine();
    let all = ("room".to_owned(), "stop-all-1".to_owned());

    let took = pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    assert_eq!(
        took_by(&took),
        [("room", true, true, &[][..]), ("mac", true, true, &[][..])],
        "the room's node keeps the stop and the Mac runs it, each with its record standing"
    );
    assert_eq!(
        here.kept.get(&all),
        Some(&json!({
            "id": "stop-all-1", "shadow": false, "said_by": "joel",
            "where": "pineapple stop all on here", "words": "pineapple stop all",
            "reaches": ["everything"], "resumed": null, "sent": 1, "carried_from": "here",
        })),
        "the room's node holds what a guard reads of Joel's stop, under its id, with \
         when it was sent"
    );
    let asks =
        |here: &Machine, words: &str| here.asked.iter().position(|asked| asked.starts_with(words));
    let (act, run) = (
        asks(&here, "mycelium stops keep -- mac "),
        asks(&here, "mycelium run --need machine=mac --"),
    );
    assert!(
        runs_on(&here, "room") == 0 && runs_on(&here, "mac") == 1 && act.is_some() && act < run,
        "a room is never run on, and the Mac, one of Joel's own that takes no word \
         of this machine's, only once its node has said so: {:?}",
        here.asked
    );

    resumed(&state, 5);
    // The clock here reads past the moment the resume began.
    here.clock = Some(9);
    let undone = pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    assert_eq!(
        took_by(&undone),
        [("room", true, true, &[][..]), ("mac", true, true, &[][..])],
        "each machine takes the resume, with nothing left to do there"
    );
    let held = here.kept.get(&all).expect("the room holds a copy still");
    assert_eq!(
        (
            held["resumed"].is_null(),
            &held["sent"],
            asked_with(&here, "mycelium stops keep -- room ").len(),
            asked_with(&here, "mycelium stops drop").len(),
            runs_on(&here, "room"),
            runs_on(&here, "mac"),
            &json(&state.join("paused/stop-all-1.json"))["undone"],
        ),
        (false, &json!(9), 2, 0, 0, 2, &json!(6)),
        "the room's node keeps the copy as resumed, sent as the clock here read and so \
         after the stop, so a keep of the stop put before it is refused whenever it \
         lands; nothing is dropped or run \
         there, the Mac runs its resume, and the stop is undone whole"
    );
    assert_eq!(
        asked_with(&here, "mycelium stops keep -- mac ").len(),
        2,
        "and the Mac's node was asked first at the resume as at the stop: Joel's \
         own stop knows no machine to take a run"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_that_holds_no_stop_on_everything_is_let_go_and_one_that_may_is_asked_again() {
    let state = scratch("node-all-failed");
    let named = naming(&["away", "full", "slow"]);
    let mut here = machine();

    let took = pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let said = |act: &str, why: &str| [format!("couldn't {act} there: mycelium: {why}")];
    let unknown = "unknown: slow didn't answer within 30 s (exit status: 75)";
    let (away, full, slow) = (
        said(
            "reach it to stop",
            "unreached: no link reaches away now (exit status: 69)",
        ),
        said(
            "stop",
            "refused: full holds 256 stops already (exit status: 65)",
        ),
        said("stop", unknown),
    );
    assert_eq!(
        took_by(&took)[..3],
        [
            ("away", false, false, &away[..]),
            ("full", false, false, &full[..]),
            ("slow", false, true, &slow[..]),
        ],
        "a room no link reaches holds no stop, nor does one whose node refused it, \
         which answers only once it has written the copy or hasn't; one that didn't \
         answer may; none is run on: {:?}",
        here.asked
    );
    let paused = state.join("paused/stop-all-1.json");
    let runs = |here: &Machine| ["away", "full", "slow"].map(|room| runs_on(here, room));
    let keeps = |here: &Machine| {
        ["away", "full", "slow"]
            .map(|room| asked_with(here, &format!("mycelium stops keep -- {room} ")).len())
    };
    assert_eq!(
        (rooms(&json(&paused)), runs(&here)),
        (
            vec![
                ("away".to_owned(), false),
                ("full".to_owned(), false),
                ("slow".to_owned(), true)
            ],
            [0, 0, 0]
        ),
        "the stop notes which of them its resume is owed to for certain"
    );

    resumed(&state, 5);
    let undone = pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    let unanswered = said("resume", unknown);
    let record = json(&paused);
    assert_eq!(
        (
            took_by(&undone)[..1].to_vec(),
            rooms(&record),
            keeps(&here),
            runs(&here),
            &record["undone"],
        ),
        (
            vec![("slow", false, true, &unanswered[..])],
            vec![("slow".to_owned(), true)],
            [2, 2, 2],
            [0, 0, 0],
            &Value::Null
        ),
        "each room that held no stop is asked to keep it as resumed once, after the \
         stop itself, and let go, failing again; the one that may hold it is kept to \
         be asked again, the undo not yet whole"
    );

    let looks = [60_005, 60_006].map(|at| {
        super::super::standing::tended(&named, &state, at, &mut here);
        keeps(&here)
    });
    assert_eq!(
        looks,
        [[0, 0, 0], [0, 0, 1]],
        "a look short of a minute on asks no room, and the look at the minute asks \
         the room that may hold the stop, alone"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_that_kept_a_stop_on_everything_and_refuses_its_resume_is_asked_until_it_takes_it() {
    let state = scratch("node-all-resume-refused");
    let named = naming(&["room"]);
    // The room's copy says it was sent as the clock here read then.
    let mut here = Machine {
        clock: Some(100),
        ..machine()
    };
    pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // The pause notes no moment its copies were sent, as one kept by a
    // pineapple from before that note doesn't: only then does the
    // clock alone say when a resume is sent.
    let paused = state.join("paused/stop-all-1.json");
    let mut unnoted = json(&paused);
    unnoted["sent"] = Value::Null;
    fs::write(&paused, unnoted.to_string()).expect("the note is lost");

    resumed(&state, 5);
    // The clock here has stepped back since, so each copy kept as resumed
    // says it was sent before the one the room holds, the second a
    // moment after the first, which is noted.
    here.clock = Some(50);
    for (at, keeps, sent) in [(6, 2, 50), (7, 3, 51)] {
        let refused = [format!(
            "couldn't resume there: mycelium: refused: the record of that id there was \
             sent at 100, later than this one's {sent} (exit status: 65)"
        )];
        let undone = pause::settle(&named, &state, "here", at, &mut here).expect("settles");
        let record = json(&paused);
        assert_eq!(
            (
                took_by(&undone)[..1].to_vec(),
                rooms(&record),
                asked_with(&here, "mycelium stops keep -- room ").len(),
                &record["undone"],
            ),
            (
                vec![("room", false, false, &refused[..])],
                vec![("room".to_owned(), true)],
                keeps,
                &Value::Null
            ),
            "a room whose node kept the stop is owed its resume however its node \
             answers it: refused, it is told, kept as asked and asked again, the undo \
             not whole, at {at}"
        );
    }
    let held = &here.kept[&("room".to_owned(), "stop-all-1".to_owned())];
    assert!(
        held["resumed"].is_null(),
        "the room holds the stop standing still, as Joel is told: {held}"
    );

    // The clock here passes what the room holds, so its node takes the
    // next copy.
    here.clock = Some(200);
    let undone = pause::settle(&named, &state, "here", 8, &mut here).expect("settles");
    let record = json(&paused);
    let held = &here.kept[&("room".to_owned(), "stop-all-1".to_owned())];
    assert_eq!(
        (
            took_by(&undone),
            held["resumed"].is_null(),
            &record["undone"],
        ),
        (vec![("room", true, true, &[][..])], false, &json!(8)),
        "once its node takes the resume the room holds the stop as resumed and \
         the undo is whole, with nothing left to ask: {held}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_whose_run_the_client_here_couldnt_start_is_owed_no_resume() {
    let state = scratch("node-all-run-unstarted");
    let named = naming(&["mac"]);
    let mut here = Machine {
        refusing: Some("run --need machine=mac"),
        refusal: Some(UNSTARTED),
        ..machine()
    };

    let took = pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let unsent = [format!("couldn't stop there: {UNSTARTED}")];
    let paused = state.join("paused/stop-all-1.json");
    assert_eq!(
        (
            took_by(&took)[..1].to_vec(),
            &json(&paused)["machines"][0]["asked"],
        ),
        (vec![("mac", false, false, &unsent[..])], &json!(false)),
        "a run the client here couldn't start sent nothing, as an act it couldn't \
         start, so the stop can't have landed on the Mac, which is noted so"
    );

    resumed(&state, 5);
    let undone = pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    assert_eq!(
        (
            took_by(&undone).len(),
            runs_on(&here, "mac"),
            &json(&paused)["undone"],
        ),
        (0, 2, &json!(6)),
        "its resume is tried once and let go where that couldn't start either, \
         the undo whole"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_whose_run_printed_an_unstarted_clients_words_is_owed_its_resume() {
    let state = scratch("node-all-run-printed");
    let named = naming(&["mac"]);
    let printed = "mycelium can't run: Argument list too long (os error 7) (exit status: 1)";
    let mut here = Machine {
        refusing: Some("run --need machine=mac"),
        refusal: Some(printed),
        ..machine()
    };

    let took = pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let failed = [format!("couldn't stop there: {printed}")];
    let paused = state.join("paused/stop-all-1.json");
    assert_eq!(
        (
            took_by(&took)[..1].to_vec(),
            &json(&paused)["machines"][0]["asked"],
        ),
        (vec![("mac", false, true, &failed[..])], &json!(true)),
        "a client that ended with a status started, whatever its run printed \
         first: the stop may have landed on the Mac, which is noted as asked"
    );

    resumed(&state, 5);
    let undone = pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    assert_eq!(
        (took_by(&undone).len(), &json(&paused)["undone"]),
        (1, &Value::Null),
        "its resume, failing there as the stop did, is owed it still, and the \
         undo isn't whole"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_the_client_here_couldnt_start_is_owed_no_resume() {
    let state = scratch("node-all-unstarted");
    let named = naming(&["room"]);
    let mut here = Machine {
        refusing: Some("mycelium stops "),
        refusal: Some(UNSTARTED),
        ..machine()
    };

    let took = pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let unsent = [format!("couldn't stop there: {UNSTARTED}")];
    let paused = state.join("paused/stop-all-1.json");
    assert_eq!(
        (
            took_by(&took)[..1].to_vec(),
            rooms(&json(&paused)),
            runs_on(&here, "room"),
        ),
        (
            vec![("room", false, false, &unsent[..])],
            vec![("room".to_owned(), false)],
            0
        ),
        "a client that couldn't start here sent nothing, so the stop can't have \
         landed on the room, which is noted so and not run on"
    );

    resumed(&state, 5);
    let undone = pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    assert_eq!(
        (
            took_by(&undone).len(),
            asked_with(&here, "mycelium stops keep -- room ").len(),
            &json(&paused)["undone"],
        ),
        (0, 2, &json!(6)),
        "its resume is tried once and let go where that couldn't start either, \
         the undo whole"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn each_machine_is_kept_as_asked_before_any_node_is_asked() {
    let state = scratch("node-all-asked-first");
    let mut here = Peeking {
        machine: machine(),
        record: state.join("paused/stop-all-1.json"),
        held: Vec::new(),
        blocked_at: None,
        cleared_at: None,
    };
    let named = naming(&["room", "mac"]);

    pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    // The record as it stood when the first machine's node was asked,
    // ahead of any run.
    let asks = &here.machine.asked;
    let first = asks
        .iter()
        .position(|ask| ask.starts_with("mycelium stops "));
    let peeked = first.map(|at| &here.held[at]);
    let noted = |one: &Value| one["asked"] == true;
    let asked = peeked.and_then(|record| record["machines"].as_array());
    // Each record kept with the machines, at whatever was asked since.
    let unstamped = |record: &&Value| record["machines"][0].is_object() && record["sent"] != 1;
    assert_eq!(
        (
            asked.map(|machines| machines.iter().map(noted).collect()),
            here.held.iter().filter(unstamped).count(),
        ),
        (Some(vec![true, true]), 0),
        "a stop cut off as it asks the first machine's node still owes each \
         machine its resume, a room as the Mac, and no record names the machines \
         without when the stop's copies say they were sent, so its resume is sent \
         after: {:?}",
        here.held
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_whose_run_fails_is_told_with_what_the_node_said_of_the_act() {
    let state = scratch("node-all-run-failed");
    let mut here = Machine {
        refusing: Some("run --need machine=bare"),
        ..machine()
    };

    let took = pause::stop(
        &naming(&["bare"]),
        &state,
        "stop-all-1",
        "here",
        1,
        &mut here,
    )
    .expect("stops");

    let failed = [
        "couldn't stop there: refused here; its node, asked first, said mycelium: \
         no-folder: bare's node keeps no stops folder (exit status: 78)"
            .to_owned(),
    ];
    assert_eq!(
        took_by(&took)[0],
        ("bare", false, true, &failed[..]),
        "why the run failed, and then why the node left it to a run, on the one line"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_through_a_mycelium_here_from_before_the_act_is_run_as_before() {
    let state = scratch("node-all-older-here");
    let mut here = Machine {
        refusing: Some("mycelium stops "),
        refusal: Some(OLDER_HERE),
        unreached: Some("run --need machine=mac"),
        ..machine()
    };

    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let failed = [
        "couldn't stop there: mycelium: mac's mycelium is too old to run commands \
         (exit status: 255); mycelium here, asked the act first, said \u{2715} unrecognized \
         subcommand 'stops' tip: a similar subcommand exists: 'starts'   t ..."
            .to_owned(),
    ];
    assert_eq!(
        (took_by(&took)[0], runs_on(&here, "mac")),
        (("mac", false, false, &failed[..]), 1),
        "the Mac is run on once all the same, and a run that never ran there is told \
         with its own cause first and then the start of what the client here said \
         of the act"
    );
    let _ = fs::remove_dir_all(&state);
}
