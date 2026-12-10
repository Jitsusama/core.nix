//! A stop given to a machine whose own node keeps its stops: asked of the
//! node first, as a keep of the record as it is, standing or resumed,
//! and a drop once it is kept here no longer, and run there only where
//! the node says the act isn't for its machine. Joel's own stop on
//! everything takes the same road to each machine it reaches.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, copy, script, unreached};
use pineapple::pause::{self, AT_ONCE, Plan, SAID_MOST, Took, one_line};
use pineapple::resume;
use serde_json::{Value, json};

use super::carry::{gave, heard, keep};
use super::realms::LINK_DOWN;
use super::{Machine, asked_with, json, machine, plan, resumed, scratch};

mod refused;
mod takers;

/// The name the stop of these cases is kept under here.
const NAME: &str = "slack-C1-1.000000";

/// The name a stop heard after it is kept under, given after it.
const LATER: &str = "slack-C2-2.000000";

/// A plan naming each of `machines`, beside the Mac its sessions name.
fn naming(machines: &[&str]) -> Plan {
    Plan {
        machines: machines.iter().map(|one| (*one).to_owned()).collect(),
        ..plan()
    }
}

/// One look of `carrier` under `named` at `at`, and what it gave.
fn look(
    carrier: &mut Carrier,
    named: &Plan,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> Vec<Carried> {
    let (gives, listing) = carrier.carry(named, state, "here", at, here);
    assert!(listing.is_empty(), "every machine was listed: {listing:?}");
    gives
}

/// What `room`'s node keeps of the stop, or nothing.
fn kept_on(here: &Machine, room: &str) -> Option<Value> {
    here.kept.get(&(room.to_owned(), NAME.to_owned())).cloned()
}

/// How many times a run was asked of `machine`.
fn runs_on(here: &Machine, machine: &str) -> usize {
    asked_with(here, &format!("mycelium run --need machine={machine} --")).len()
}

/// When the copy `machine` was first asked to keep says it was sent.
fn sent_to(here: &Machine, machine: &str) -> Option<u64> {
    let asked = asked_with(here, &format!("mycelium stops keep -- {machine} "));
    let (_, copy) = asked.first()?.split_once(&format!(" {machine} "))?;
    serde_json::from_str::<Value>(copy).ok()?["sent"].as_u64()
}

#[test]
fn a_stop_is_kept_by_a_rooms_own_node_and_run_only_where_the_act_isnt_for_the_machine() {
    let state = scratch("node-keep");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room", "bare"]);
    let mut here = machine();
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &named, &state, 0, &mut here);

    assert_eq!(
        gives,
        vec![
            gave(NAME, "room", Gift::Stop),
            gave(NAME, "bare", Gift::Stop),
            gave(NAME, "mac", Gift::Stop),
        ],
        "each takes the stop, by its node or by a run"
    );
    assert_eq!(
        kept_on(&here, "room"),
        Some(json!({
            "id": NAME,
            "shadow": false,
            "said_by": "U0SOMEONE1",
            "where": "https://example.slack.com/archives/C1/p1",
            "words": "<@U0JOEL0001> pineapple override on this PR, it's queued",
            "reaches": ["pr:owner/name#12"],
            "resumed": null,
            "sent": 0,
            "carried_from": "here",
        })),
        "the room's node keeps what a guard reads of it, under the name it is kept by \
         here, with when it was sent"
    );
    assert_eq!(
        here.asked
            .iter()
            .filter(|asked| asked.starts_with("mycelium stops keep "))
            .count(),
        3,
        "each machine is asked the act, once: {:?}",
        here.asked
    );
    let handed = format!("mycelium stops keep -- room {}", copy(NAME, &record, 0));
    assert!(
        here.asked.contains(&handed),
        "the room is asked by its name, with the copy: {:?}",
        here.asked
    );
    assert_eq!(
        (
            runs_on(&here, "room"),
            runs_on(&here, "bare"),
            runs_on(&here, "mac")
        ),
        (0, 1, 1),
        "no run is asked of the room, and one of each machine the act isn't for"
    );
    let run = format!(
        "mycelium run --need machine=bare -- sh -c {}",
        script(NAME, &record, "here")
    );
    assert!(
        here.asked.contains(&run),
        "a machine told no folder runs the script, with the record whole: {:?}",
        here.asked
    );
    assert_eq!(
        here.batches,
        vec![3, 2],
        "the acts go together, then the runs they left"
    );
    let noted = json(&state.join(format!("carried/{NAME}.json")));
    assert_eq!(
        (
            &noted["machines"][0]["machine"],
            &noted["machines"][0]["holds"]
        ),
        (&json!("room"), &record),
        "what the room holds is noted as the record whole, so only a change sends it again"
    );

    let asked = here.asked.len();
    let again = look(&mut carrier, &named, &state, 5_000, &mut here);
    assert!(
        again.is_empty() && asked_with(&here, "mycelium stops").len() == 3,
        "nothing is asked twice: {again:?}, of {asked} asks before"
    );
}

#[test]
fn a_resume_goes_to_a_room_as_a_keep_of_the_stop_resumed_and_never_as_a_drop() {
    let state = scratch("node-resume");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    let mut resumed = record.clone();
    resumed["resumed"] = json!({"at": 7, "by": "joel"});
    keep(&state, NAME, &resumed);

    let gives = look(&mut carrier, &named, &state, 5_000, &mut here);

    assert_eq!(
        gives,
        vec![
            gave(NAME, "room", Gift::Resume),
            gave(NAME, "mac", Gift::Resume)
        ],
        "each holding it takes the resume"
    );
    let held = kept_on(&here, "room").expect("the room holds a copy still");
    assert_eq!(
        (
            &held["resumed"],
            &held["sent"],
            asked_with(&here, "mycelium stops drop").len(),
            runs_on(&here, "room")
        ),
        (&resumed["resumed"], &json!(5_000), 0, 0),
        "the room's node keeps the copy as resumed, sent when its resume was, so a keep \
         of the stop put before it is refused whenever it lands; nothing is dropped, and \
         no run is asked there"
    );
    let run = format!(
        "mycelium run --need machine=mac -- sh -c {}",
        script(NAME, &resumed, "here")
    );
    assert!(
        here.asked.contains(&run),
        "a machine the act isn't for is run the record as resumed: {:?}",
        here.asked
    );

    let mut widened = record.clone();
    widened["reaches"] = json!(["everything"]);
    keep(&state, NAME, &widened);
    let stands = look(&mut carrier, &named, &state, 10_000, &mut here);
    let held = kept_on(&here, "room").expect("the room holds a copy still");
    assert_eq!(
        (
            stands.len(),
            &held["reaches"],
            &held["resumed"],
            &held["sent"]
        ),
        (2, &json!(["everything"]), &Value::Null, &json!(10_000)),
        "standing again, and changed, it is kept over its resume as sent after it: {stands:?}"
    );
}

#[test]
fn a_keep_sent_before_the_copy_a_node_holds_is_refused_alone_and_asked_again_each_minute() {
    let state = scratch("node-clock");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let ahead = 5 * AGAIN_MS;
    look(&mut carrier, &named, &state, ahead, &mut here);
    let mut widened = record.clone();
    widened["reaches"] = json!(["everything"]);
    keep(&state, NAME, &widened);
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    let refused = |sent: u64| {
        let failed = format!(
            "mycelium: refused: the record of that id there was sent at {ahead}, later \
             than this one's {sent} (exit status: 65)"
        );
        Carried {
            failed: Some(failed),
            ..gave(NAME, "room", Gift::Stop)
        }
    };

    // The clock here stepped back between the looks.
    let gives = look(&mut carrier, &named, &state, 5_000, &mut here);

    assert_eq!(
        gives[0],
        refused(5_000),
        "the node holds a copy sent later, so it refuses this one, and that is told"
    );
    assert_eq!(
        kept_on(&here, "room").map(|kept| kept["reaches"].clone()),
        Some(record["reaches"].clone()),
        "and the copy it holds is left as it was"
    );
    let later = ("room".to_owned(), LATER.to_owned());
    assert_eq!(
        here.kept.get(&later).map(|kept| kept["sent"].clone()),
        Some(json!(5_000)),
        "the refusal is that record's alone: a stop heard since, given after it in the \
         same look, is kept by the room all the same"
    );
    let again = look(&mut carrier, &named, &state, 5_000 + AGAIN_MS, &mut here);
    assert_eq!(
        (again.as_slice(), carrier.again_in("room", Gift::Stop, NAME)),
        (&[refused(5_000 + AGAIN_MS)][..], Some(AGAIN_MS)),
        "a minute on, the clock still short of what the node holds, it is asked again, \
         refused again and due in a minute more"
    );
    look(&mut carrier, &named, &state, ahead + AGAIN_MS, &mut here);
    assert_eq!(
        kept_on(&here, "room").map(|kept| (kept["reaches"].clone(), kept["sent"].clone())),
        Some((json!(["everything"]), json!(ahead + AGAIN_MS))),
        "asked once the clock is past what the node held, the stop is kept as it now \
         stands"
    );
}

#[test]
fn a_stop_kept_here_no_longer_is_dropped_by_a_rooms_node() {
    let state = scratch("node-gone");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    assert!(kept_on(&here, "room").is_some(), "the room holds it first");
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("forgotten here");

    let gives = look(&mut carrier, &named, &state, 5_000, &mut here);

    assert_eq!(
        gives,
        vec![
            gave(NAME, "room", Gift::Removal),
            gave(NAME, "mac", Gift::Removal)
        ],
        "its end reaches each machine given it"
    );
    assert_eq!(
        (kept_on(&here, "room"), runs_on(&here, "room")),
        (None, 0),
        "the room's node dropped it, and nothing was run there"
    );
    assert!(
        !state.join(format!("carried/{NAME}.json")).exists(),
        "and what each held is forgotten"
    );
}

#[test]
fn a_room_that_refuses_a_stop_or_is_out_of_reach_is_asked_no_run_and_again_in_a_minute() {
    let state = scratch("node-failed");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["full", "away"]);
    let mut here = machine();
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &named, &state, 0, &mut here);

    assert_eq!(
        gives,
        vec![
            Carried {
                failed: Some(
                    "mycelium: refused: full holds 256 stops already (exit status: 65)".to_owned()
                ),
                ..gave(NAME, "full", Gift::Stop)
            },
            Carried {
                failed: Some(
                    "mycelium: unreached: no link reaches away now (exit status: 69)".to_owned()
                ),
                ..gave(NAME, "away", Gift::Stop)
            },
            gave(NAME, "mac", Gift::Stop),
        ],
        "each failure is said as mycelium said it, and holds no other machine up"
    );
    assert_eq!(
        (runs_on(&here, "full"), runs_on(&here, "away")),
        (0, 0),
        "a room that keeps its own stops is never run on: {:?}",
        here.asked
    );
    assert_eq!(
        unreached(&state, NAME),
        ["away", "full"],
        "the stop names each machine lacking it, for Joel's row"
    );
    let early = look(&mut carrier, &named, &state, AGAIN_MS - 1, &mut here);
    assert!(
        early.is_empty() && asked_with(&here, "mycelium stops keep -- full").len() == 1,
        "neither is asked again within the minute: {early:?}"
    );
    let later = look(&mut carrier, &named, &state, AGAIN_MS, &mut here);
    assert_eq!(
        (
            later.len(),
            asked_with(&here, "mycelium stops keep -- full").len(),
            asked_with(&here, "mycelium stops keep -- away").len()
        ),
        (2, 2, 2),
        "a standing stop is asked of each again once the minute is out: {later:?}"
    );
}

#[test]
fn a_mycelium_here_from_before_the_act_gives_every_machine_its_stop_by_a_run() {
    let state = scratch("node-older-here");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["bare"]);
    let mut here = Machine {
        refusing: Some("mycelium stops "),
        // As the mycelium core locks says it of a word it doesn't know,
        // ending as its table of ends has a wrong ask, not as clap does.
        refusal: Some(
            "\u{2715} unrecognized subcommand 'stops' tip: a similar subcommand exists: \
             'starts'\n  try  mycelium --help (exit status: 64)",
        ),
        ..machine()
    };

    let gives = look(&mut Carrier::default(), &named, &state, 0, &mut here);

    assert_eq!(
        gives,
        vec![
            gave(NAME, "bare", Gift::Stop),
            gave(NAME, "mac", Gift::Stop)
        ],
        "each is given the stop all the same"
    );
    assert_eq!(
        (runs_on(&here, "bare"), runs_on(&here, "mac")),
        (1, 1),
        "by the run, as before the act: {:?}",
        here.asked
    );
}

#[test]
fn machines_are_asked_a_lot_at_a_time_each_lots_runs_following_its_acts() {
    let state = scratch("node-lots");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let lot: Vec<String> = std::iter::once("full".to_owned())
        .chain((1..AT_ONCE).map(|at| format!("m{at}")))
        .chain(std::iter::once("away".to_owned()))
        .collect();
    let named = naming(&lot.iter().map(String::as_str).collect::<Vec<_>>());
    let mut here = Machine {
        clock: Some(1_000),
        tick: 10,
        ..machine()
    };

    let gives = look(&mut Carrier::default(), &named, &state, 0, &mut here);

    let failed: Vec<(usize, &str, &str)> = gives
        .iter()
        .enumerate()
        .filter_map(|(at, one)| Some((at, one.machine.as_str(), one.failed.as_deref()?)))
        .collect();
    assert_eq!(
        (gives.len(), failed),
        (
            AT_ONCE + 2,
            vec![
                (
                    0,
                    "full",
                    "mycelium: refused: full holds 256 stops already (exit status: 65)"
                ),
                (
                    AT_ONCE,
                    "away",
                    "mycelium: unreached: no link reaches away now (exit status: 69)"
                ),
            ]
        ),
        "each machine is answered as itself, the first of each lot failing its own way \
         and every other taking the run"
    );
    assert_eq!(
        here.batches,
        vec![AT_ONCE, AT_ONCE - 1, 2, 1],
        "a lot's machines that take a run are run before the next lot is asked the act, \
         so none waits on every lot's acts"
    );
    let between = u64::try_from(2 * AT_ONCE - 1).expect("a count of runs fits");
    assert_eq!(
        sent_to(&here, "away")
            .zip(sent_to(&here, "full"))
            .map(|(second, first)| second - first),
        Some(10 * between),
        "each lot's copies say they were sent as that lot was put, after every ask before it"
    );
}

#[test]
fn a_run_that_fails_after_the_act_is_told_with_what_the_node_said_of_the_act() {
    let state = scratch("node-run-failed");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let mut here = Machine {
        refusing: Some("run --need machine=bare"),
        ..machine()
    };

    let gives = look(
        &mut Carrier::default(),
        &naming(&["bare"]),
        &state,
        0,
        &mut here,
    );

    assert_eq!(
        gives[0],
        Carried {
            failed: Some(
                "refused here\nits node, asked first, said mycelium: no-folder: bare's node \
                 keeps no stops folder (exit status: 78)"
                    .to_owned()
            ),
            ..gave(NAME, "bare", Gift::Stop)
        },
        "why the run failed, and then why the node left it to a run"
    );

    let ended = "(exit status: 255)";
    let wordy = format!("{}\n{ended}", "x".repeat(SAID_MOST));
    here.refusal = Some(Box::leak(wordy.into_boxed_str()));
    let gives = look(
        &mut Carrier::default(),
        &naming(&["bare"]),
        &state,
        0,
        &mut here,
    );
    let told = one_line(gives[0].failed.as_deref().expect("it failed again"), "; ");
    let kept = format!(
        "x; {ended}; its node, asked first, said mycelium: no-folder: bare's node keeps \
         no stops folder (exit status: 78)"
    );
    assert!(
        told.ends_with(&kept) && told.chars().count() == SAID_MOST,
        "a run that said much is cut on its own, so the journal's line keeps how it \
         ended and who said what follows: {told}"
    );
}

#[test]
fn a_resume_no_link_carries_to_a_room_backs_off_and_one_that_may_have_landed_waits_a_minute() {
    let state = scratch("node-backoff");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["room", "full", "slow"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    resume::resume(&state.join("stops"), "all", 5, "joel").expect("resumed");
    here.unreached = Some(LINK_DOWN);

    let mut at = AGAIN_MS;
    let mut waits = Vec::new();
    for _ in 0..3 {
        look(&mut carrier, &named, &state, at, &mut here);
        let due = |machine: &str| {
            carrier
                .again_at(machine, Gift::Resume, NAME)
                .expect("it waits to be tried again")
        };
        waits.push((due("room") - at, due("full") - at, due("slow") - at));
        at = due("room");
    }

    assert_eq!(
        waits,
        [1, 2, 4].map(|times| (times * AGAIN_MS, AGAIN_MS, AGAIN_MS)),
        "a resume no link carried never reached the room, so its wait doubles as a run's \
         that never ran; one a node refused was answered, and one put and not answered \
         may have landed, so each of those is asked again a minute on"
    );
    let standing = |here: &Machine| kept_on(here, "room").map(|kept| kept["resumed"].is_null());
    assert_eq!(
        (standing(&here), runs_on(&here, "room")),
        (Some(true), 0),
        "the room holds its copy standing all the while, and is never run on"
    );
    here.unreached = None;
    look(&mut carrier, &named, &state, at, &mut here);
    assert_eq!(
        standing(&here),
        Some(false),
        "its link up again, the room's node keeps the copy as resumed"
    );
}

/// How each machine but this one took what was asked: its name, whether
/// it did all of it, whether the ask reached it or may have, and what
/// it couldn't do.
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
        "a room is never run on, and the Mac, from before the act, only once its \
         node has said so: {:?}",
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
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_a_stop_on_everything_didnt_reach_is_let_go_and_one_that_refused_is_asked_again() {
    let state = scratch("node-all-failed");
    let named = naming(&["away", "full"]);
    let mut here = machine();

    let took = pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let away = [
        "couldn't stop there: mycelium: unreached: no link reaches away now \
                 (exit status: 69)"
            .to_owned(),
    ];
    let full = [
        "couldn't stop there: mycelium: refused: full holds 256 stops already \
                 (exit status: 65)"
            .to_owned(),
    ];
    assert_eq!(
        took_by(&took)[..2],
        [
            ("away", false, false, &away[..]),
            ("full", false, true, &full[..])
        ],
        "a room no link reaches certainly holds no stop, and one that refused may; \
         neither is run on: {:?}",
        here.asked
    );
    let paused = state.join("paused/stop-all-1.json");
    let asked_of = |record: &Value| -> Vec<(String, bool)> {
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
            .collect()
    };
    assert_eq!(
        (
            asked_of(&json(&paused))[..2].to_vec(),
            runs_on(&here, "away") + runs_on(&here, "full")
        ),
        (
            vec![("away".to_owned(), false), ("full".to_owned(), true)],
            0
        ),
        "the stop notes which of them its resume is owed to for certain"
    );

    resumed(&state, 5);
    let undone = pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    let refused = [
        "couldn't resume there: mycelium: refused: full holds 256 stops already \
                    (exit status: 65)"
            .to_owned(),
    ];
    let record = json(&paused);
    assert_eq!(
        (
            took_by(&undone)[..1].to_vec(),
            asked_of(&record)
                .into_iter()
                .filter(|(machine, _)| machine != "mac")
                .collect::<Vec<_>>(),
            asked_with(&here, "mycelium stops keep -- away ").len(),
            runs_on(&here, "away") + runs_on(&here, "full"),
            &record["undone"],
        ),
        (
            vec![("full", false, true, &refused[..])],
            vec![("full".to_owned(), true)],
            2,
            0,
            &Value::Null
        ),
        "the room never reached is asked to keep the stop as resumed once, after the \
         stop itself, and let go, unreached again; the one that refused is kept to be \
         asked again, the undo not yet whole"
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
