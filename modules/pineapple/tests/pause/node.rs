//! A stop given to a machine whose own node keeps its stops: asked of the
//! node first, as a keep of the record as it is, standing or resumed,
//! and of a bare resumed copy once it is kept here no longer, and run
//! there only where the node says the act isn't for its machine, or at
//! once where the machine is known to take a run (`takers.rs`). Joel's
//! own stop on everything asks each machine's node first too, at every
//! ask, and knows none; a machine that takes it by a run is asked by
//! its press's road (`later.rs`).

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, Landed, copy, script, unreached};
use pineapple::pause::{AT_ONCE, Plan, SAID_MOST, one_line};
use pineapple::resume;
use serde_json::{Value, json};

use super::carry::{gave, heard, keep};
use super::realms::LINK_DOWN;
use super::{FORKS, Machine, asked_with, json, machine, plan, scratch};

mod all;
mod counted;
mod each_realm;
mod ended;
mod every;
mod far;
mod in_realm;
mod lacking;
mod later;
mod left_out;
mod may;
mod meanwhile;
mod pressing;
mod refused;
mod sent;
mod shared;
mod takers;
mod torn;
mod twice;
mod unlisted;
mod unread;
mod until;
mod vouched;

/// The name the stop of these cases is kept under here.
const NAME: &str = "slack-C1-1.000000";

/// What a mycelium here from before the act says of it, as the one
/// core locks says it of a word it doesn't know: ending as its table
/// of ends has a wrong ask, not as clap does.
const OLDER_HERE: &str = "\u{2715} unrecognized subcommand 'stops' tip: a similar subcommand \
                          exists: 'starts'\n  try  mycelium --help (exit status: 64)";

/// What a refused resume or end tells ahead of what the node said, up
/// to the words a person types after mycelium's name and any realm.
const HOLDS: &str = "a copy of the stop standing there, if one is, holds while this is \
                     refused, and should that last, a person ends it by mycelium ";

/// What it tells after those words.
const BY_HAND: &str = ", typed on the machine that made it, whose word alone its node takes";

/// The name a stop heard after it is kept under, given after it.
const LATER: &str = "slack-C2-2.000000";

/// A plan naming each of `machines`, beside the Mac its sessions name.
pub(super) fn naming(machines: &[&str]) -> Plan {
    Plan {
        machines: machines.iter().map(|one| (*one).to_owned()).collect(),
        ..plan()
    }
}

/// One look of `carrier` under `named` at `at`, and what it gave. No
/// case starts a program meanwhile: a look asks the pause folder's
/// lock, which a child holds a copy of until it runs its program.
pub(super) fn look(
    carrier: &mut Carrier,
    named: &Plan,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> Vec<Carried> {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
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

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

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
            "sent": 1_000,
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
    let handed = format!("mycelium stops keep -- room {}", copy(NAME, &record, 1_000));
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
        script(NAME, &record, "here", None)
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
        script(NAME, &resumed, "here", None)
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
fn a_stop_kept_here_no_longer_is_kept_as_resumed_by_a_rooms_node_and_never_dropped() {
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
        (
            kept_on(&here, "room"),
            asked_with(&here, "mycelium stops drop").len(),
            runs_on(&here, "room"),
        ),
        (
            Some(json!({
                "id": NAME,
                "resumed": {"at": 5_000, "by": "pineapple, which keeps it no longer on here"},
                "sent": 5_000,
                "carried_from": "here",
            })),
            0,
            0
        ),
        "the room's node keeps a bare copy that says the stop was resumed, sent after \
         the one it held, so a keep of the stop still on its way is refused whenever \
         it lands; nothing is dropped or run there"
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
        refusal: Some(OLDER_HERE),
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
    assert_eq!(
        json(&state.join(format!("carried/{NAME}.json")))["sent"].as_u64(),
        sent_to(&here, "away"),
        "and what is noted of the stop is when the last of them says it was"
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
            landed: Landed::MayThis,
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
                .again_at((machine, None), Gift::Resume, NAME)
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
