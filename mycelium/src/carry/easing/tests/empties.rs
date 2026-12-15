//! What the look of a machine told to empty says of its sessions.
//!
//! Each case has the node of skiff, a worker within its limits, look
//! at its sessions and reads what the look's line says under
//! `empties`, or what keeping that line leaves in the folder. Skiff's
//! node names osprey and tern to carry to, and where nothing else is
//! said tern is a worker with room that says it takes carries and
//! that a carried session starts there.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;

use serde_json::{Value, json};

use super::{look_at, looks_in};
use crate::balance;
use crate::carry::ease::tests::{a_made, ago, cell, now, short_realm};
use crate::carry::ease::{Busy, Cell, DAILY, Failed, Here, Moved};
use crate::carry::easing::{DAY_HOLDS, Easing, keep};
use crate::carry::{Arose, START_UNSENT};
use crate::declared::{Effect, StartsCarried, Taint};
use crate::facts::{HeldFor, Machine};
use crate::guarded::Guarded;
use crate::placement::{CORDONED, Loads};
use crate::record::State;

mod ended;
mod nearly_full;
mod set_apart;

/// A worker as a node that holds it lent knows it, at processor
/// pressure `cpu`: saying it takes carries and that a carried session
/// starts there.
fn worker(name: &str, cpu: f64) -> Machine {
    let mut worker = a_made(name, cpu);
    worker.held_for = HeldFor::AsBooked;
    worker.declared.as_mut().expect("declared").takes_carries = true;
    worker
}

/// `machine`, marked under `key` to the `effect`.
fn marked(mut machine: Machine, key: &str, effect: Effect) -> Machine {
    let said = machine.declared.as_mut().expect("declared");
    said.taints.push(Taint {
        key: key.to_owned(),
        effect,
        why: "its maker would have it empty".to_owned(),
    });
    machine
}

/// Skiff, told to empty, and tern as `tern` has it.
fn emptying_beside(tern: Machine) -> [Machine; 2] {
    let skiff = marked(worker("skiff", 4.6), CORDONED, Effect::PreferNot);
    [skiff, tern]
}

/// The line `easing`, skiff's, gives of a look at `cells` in the realm
/// of `machines`, where it gives one.
fn look(easing: &mut Easing, machines: &[Machine], cells: &[Cell]) -> Option<Value> {
    let workers = ["osprey".to_owned(), "tern".to_owned()].into();
    let (loads, guarded) = (Loads::new(), Guarded::of(&[]));
    let here = Here::of("skiff", machines, &loads, &workers, &guarded);
    let reading = balance::read(machines, &[], now());
    easing.look(
        &here,
        reading,
        cells.to_vec(),
        &BTreeMap::new(),
        Ok(0),
        now(),
    )
}

/// The line a first look at `cells` gives.
fn first_look(machines: &[Machine], cells: &[Cell]) -> Value {
    look(&mut Easing::default(), machines, cells).expect("a first look gives a line")
}

/// What `easing`, skiff's, told to empty beside a tern with room, says
/// of S1 and S2, which nothing keeps.
fn said_of_two(easing: &mut Easing) -> Value {
    let realm = emptying_beside(worker("tern", 4.6));
    let line = look(easing, &realm, &[cell("s1"), cell("s2")]);
    line.expect("a look of a machine told to empty gives a line")["empties"].clone()
}

/// The line `easing`, skiff's, gives of a look at S1 with no mark on
/// skiff, beside a tern with room, where it gives one.
fn unmarked_look(easing: &mut Easing) -> Option<Value> {
    let unmarked = [worker("skiff", 4.6), worker("tern", 4.6)];
    look(easing, &unmarked, &[cell("s1")])
}

/// An easing of skiff's with the first line it gives of S1, told to
/// empty beside a tern with room.
fn emptying() -> (Easing, Value) {
    let mut easing = Easing::default();
    let realm = emptying_beside(worker("tern", 4.6));
    let first = look(&mut easing, &realm, &[cell("s1")]).expect("a first look gives a line");
    (easing, first)
}

/// How many lines the day's file in `folder` holds.
fn days_lines(folder: &Path) -> usize {
    let day = fs::read_to_string(folder.join("2026-11-16.jsonl")).expect("the day's file");
    day.lines().count()
}

/// What skiff, told to empty beside `tern`, says of its one session,
/// S1, which nothing keeps.
fn said_of_one_beside(tern: Machine) -> Value {
    let line = first_look(&emptying_beside(tern), &[cell("s1")]);
    line["empties"][0].clone()
}

/// What is said of a session that stays, `why`.
fn stays(id: &str, why: &str) -> Value {
    json!({"session": id, "address": id.to_uppercase(), "stays": why})
}

/// What is said of a session nobody wrote in or joined, off the
/// person's screen, which orchestrates nobody, that would go to `to`.
fn would_go(id: &str, to: &str) -> Value {
    json!({
        "session": id, "address": id.to_uppercase(), "would_carry_to": to,
        "driven": false, "spoken_at": null, "joined": null, "on_screen": false,
        "orchestrates": false,
    })
}

/// S2, in a turn.
fn turning() -> Cell {
    let mut turning = cell("s2");
    turning.session.state = State::Busy;
    turning
}

/// A session part way through `busy`, or through what can't be told.
fn part_way(id: &str, busy: Option<Busy>) -> Cell {
    Cell {
        busy: busy.map(|busy| vec![busy]),
        ..cell(id)
    }
}

#[test]
fn a_machine_told_to_empty_says_where_each_session_would_go_or_why_it_stays() {
    let cells = [
        part_way("s4", None),
        part_way("s3", Some(Busy::Lease)),
        turning(),
        cell("s1"),
    ];
    let line = first_look(&emptying_beside(worker("tern", 4.6)), &cells);
    assert_eq!(
        line["empties"],
        json!([
            would_go("s1", "tern"),
            stays("s2", "S2 is in a turn"),
            stays("s3", "S3 holds a lease"),
            stays("s4", "what S4 is part way through can't be told"),
        ]),
        "each session, by its address"
    );
    assert_eq!(
        line["choice"],
        json!("nothing"),
        "it says, and carries none: skiff is within its limits"
    );
    assert_eq!(
        first_look(&emptying_beside(worker("tern", 4.6)), &[])["empties"],
        json!([]),
        "handed no session it names none"
    );
}

#[test]
fn the_persons_sessions_and_an_orchestrator_would_go_too_each_said_as_it_is() {
    let mut theirs = Cell {
        on_screen: Some(true),
        driven: Some(true),
        orchestrates: Some(true),
        ..cell("s1")
    };
    theirs.session.joined = Some(2);
    theirs.session.presence = json!({"spoken_at": "2026-11-16T09:00:00.000+01:00"}).into();
    let mut untold = Cell {
        on_screen: None,
        driven: None,
        orchestrates: None,
        ..cell("s2")
    };
    untold.session.presence = json!({"spoken_at": "lately"}).into();
    let mut ahead = cell("s3");
    ahead.session.presence = json!({"spoken_at": "2026-11-16T08:00:01Z"}).into();
    let cells = [theirs, untold, ahead];
    let line = first_look(&emptying_beside(worker("tern", 4.6)), &cells);
    assert_eq!(
        line["empties"],
        json!([
            {
                "session": "s1", "address": "S1", "would_carry_to": "tern", "driven": true,
                "spoken_at": "2026-11-16T08:00:00Z", "joined": 2, "on_screen": true,
                "orchestrates": true,
            },
            {
                "session": "s2", "address": "S2", "would_carry_to": "tern", "driven": null,
                "spoken_at": null, "joined": null, "on_screen": null,
                "orchestrates": null,
            },
            would_go("s3", "tern"),
        ]),
        "what keeps a session on a machine that eases itself keeps none here, a time in \
         the look's own second is said as the node writes a time, and one that doesn't \
         read, or lies a second ahead, is none"
    );
}

#[test]
fn only_the_cordons_mark_tells_a_machine_to_empty_whatever_its_effect() {
    let said = |skiff: Machine| {
        let line = first_look(&[skiff, worker("tern", 4.6)], &[cell("s1")]);
        line.get("empties").cloned()
    };
    let told = Some(json!([would_go("s1", "tern")]));
    let skiff = || worker("skiff", 4.6);
    assert_eq!(said(skiff()), None, "marked by nothing");
    let beside = marked(worker("tern", 4.6), CORDONED, Effect::PreferNot);
    let line = first_look(&[skiff(), beside], &[cell("s1")]);
    assert_eq!(line.get("empties"), None, "tern is marked, and skiff isn't");
    assert_eq!(
        said(marked(skiff(), "stepping", Effect::Never)),
        None,
        "marked under another key"
    );
    assert_eq!(said(marked(skiff(), CORDONED, Effect::Never)), told);
    let twice = marked(skiff(), "stepping", Effect::Never);
    assert_eq!(
        said(marked(twice, CORDONED, Effect::PreferNot)),
        told,
        "marked under another key too"
    );
}

#[test]
fn a_session_would_go_only_to_a_named_worker_not_full_where_one_carried_starts() {
    let nowhere = stays(
        "s1",
        "no machine skiff's node may carry to has room by facts fresh enough to place by",
    );
    assert_eq!(
        said_of_one_beside(worker("tern", 86.0)),
        nowhere,
        "tern is past its processor limit"
    );
    assert_eq!(
        said_of_one_beside(worker("wren", 4.6)),
        nowhere,
        "skiff's node names no wren"
    );
    let mut stale = worker("tern", 4.6);
    stale.measured_at = ago(3).to_string();
    assert_eq!(
        said_of_one_beside(stale),
        nowhere,
        "tern's facts are three minutes old, though it said its room now"
    );
    let mut wordless = worker("tern", 4.6);
    wordless.declared.as_mut().expect("declared").starts_carried = StartsCarried::No;
    assert_eq!(
        said_of_one_beside(wordless),
        stays(
            "s1",
            "tern is a room or a worker that doesn't start a carried session yet, so nothing \
             is carried there, nor to the person's own machines while that is so"
        )
    );
    let emptying = marked(worker("tern", 4.6), CORDONED, Effect::PreferNot);
    assert_eq!(
        said_of_one_beside(emptying),
        stays(
            "s1",
            "\"tern is cordoned, so being emptied, and a session carried there would move \
             again\""
        )
    );
    // A machine of the person's own in the cloud takes a carry as any
    // peer does, but none while a lent machine is silent.
    let mut own = a_made("osprey", 4.6);
    (own.worker, own.held_for) = (false, HeldFor::AsBooked);
    let mut silent = worker("tern", 4.6);
    silent.declared.as_mut().expect("declared").starts_carried = StartsCarried::No;
    let [skiff, _] = emptying_beside(worker("tern", 4.6));
    let said = |realm: &[Machine]| first_look(realm, &[cell("s1")])["empties"][0].clone();
    assert_eq!(
        said(&[skiff.clone(), own.clone()]),
        would_go("s1", "osprey")
    );
    assert_eq!(
        said(&[skiff, own, silent]),
        stays(
            "s1",
            "tern is a room or a worker that doesn't start a carried session yet, so nothing \
             is carried there, nor to the person's own machines while that is so"
        )
    );
}

#[test]
fn a_session_would_go_to_no_machine_its_nodes_own_carry_refuses_it() {
    let refused = "S1 isn't carried to tern: tern doesn't say an arrival starts a session";
    let from_tern = [("tern".to_owned(), refused.to_owned())].into();
    let said = |realm: &[Machine]| {
        let mut easing = Easing::default();
        easing.kept_from([("s1".to_owned(), BTreeMap::clone(&from_tern))].into());
        let line = look(&mut easing, realm, &[cell("s1"), cell("s2")]);
        line.expect("a first look gives a line")["empties"].clone()
    };
    let mut realm = emptying_beside(worker("tern", 4.6)).to_vec();
    assert_eq!(
        said(&realm),
        json!([
            stays("s1", &format!("S1: {refused:?}")),
            would_go("s2", "tern")
        ]),
        "S1's carry alone is refused there, in the node's words"
    );
    realm.push(worker("osprey", 4.6));
    assert_eq!(
        said(&realm)[0],
        would_go("s1", "osprey"),
        "it would go to the next"
    );
}

#[test]
fn a_session_would_go_to_no_machine_a_carry_from_here_lately_failed_to_start_at() {
    let said = |realm: &[Machine]| {
        let mut easing = Easing::default();
        easing.failed(vec![Failed {
            to: "tern".to_owned(),
            step: "start".to_owned(),
            at: ago(5),
            arose: None,
        }]);
        let line = look(&mut easing, realm, &[cell("s1")]);
        line.expect("a first look gives a line")["empties"][0].clone()
    };
    let mut realm = emptying_beside(worker("tern", 4.6)).to_vec();
    assert_eq!(
        said(&realm),
        stays(
            "s1",
            "\"a carry from skiff to tern failed at its start at 2026-11-16T07:55:00Z, so \
             none is carried to tern within 30 minutes of that\""
        )
    );
    realm.push(worker("osprey", 4.6));
    assert_eq!(said(&realm), would_go("s1", "osprey"));
    let mut easing = Easing::default();
    easing.failed(vec![Failed {
        to: "tern".to_owned(),
        step: START_UNSENT.to_owned(),
        at: ago(5),
        arose: Some(Arose::Here),
    }]);
    let line = look(&mut easing, &realm, &[cell("s1"), turning()]);
    assert_eq!(
        line.expect("a first look gives a line")["empties"],
        json!([
            stays(
                "s1",
                "\"a carry from skiff failed at its start at 2026-11-16T07:55:00Z, before \
                 any machine was asked, so none is carried within 30 minutes of that\""
            ),
            stays("s2", "S2 is in a turn"),
        ]),
        "a start skiff's node refused itself holds every carry, and is said of none that \
         stays whatever is remembered"
    );
}

#[test]
fn no_session_would_go_while_its_nodes_own_carry_is_refused_whole() {
    let stopped = "the person stopped agents starting sessions";
    let mut easing = Easing::default();
    easing.carries_none(Some(stopped.to_owned()));
    let realm = emptying_beside(worker("tern", 4.6));
    let line = look(&mut easing, &realm, &[cell("s1")]).expect("a first look gives a line");
    assert_eq!(line["empties"], json!([stays("s1", stopped)]));
}

#[test]
fn what_keeps_a_session_wherever_it_would_go_is_said_alone() {
    let shared = Cell {
        alone: Some(false),
        ..cell("s1")
    };
    let kept = json!([
        stays("s1", "S1's quest runs on other machines too"),
        stays("s2", "S2 is in a turn"),
    ]);
    let mut wordless = worker("tern", 4.6);
    wordless.declared.as_mut().expect("declared").starts_carried = StartsCarried::No;
    assert_eq!(
        first_look(&emptying_beside(wordless), &[shared.clone(), turning()])["empties"],
        kept,
        "tern is set aside as starting no carried session, which bears on neither"
    );
    let emptying = marked(worker("tern", 4.6), CORDONED, Effect::PreferNot);
    assert_eq!(
        first_look(&emptying_beside(emptying), &[shared, turning()])["empties"],
        kept,
        "tern is left out as cordoned, which bears on neither"
    );
}

#[test]
fn a_session_asleep_whose_screen_cant_be_told_stays_and_one_awake_would_go() {
    let parked = |on_screen| {
        let mut parked = Cell {
            on_screen,
            ..cell("s1")
        };
        parked.session.state = State::Ended;
        parked.session.held = Some("h1".to_owned());
        parked
    };
    let awake = Cell {
        on_screen: None,
        ..cell("s2")
    };
    let realm = emptying_beside(worker("tern", 4.6));
    let line = first_look(&realm, &[parked(None), awake]);
    assert_eq!(
        line["empties"][0],
        stays("s1", "whether S1 is on the person's screen can't be told"),
        "its holder may have let it wake"
    );
    assert_eq!(line["empties"][1]["would_carry_to"], json!("tern"));
    let line = first_look(&realm, &[parked(Some(true))]);
    assert_eq!(
        [
            &line["empties"][0]["would_carry_to"],
            &line["empties"][0]["on_screen"]
        ],
        [&json!("tern"), &json!(true)],
        "asleep in a window the person looks at, and said so"
    );
    let mut hosted = parked(None);
    (hosted.session.held, hosted.session.host) = (None, Some("h1".to_owned()));
    let line = first_look(&realm, &[hosted]);
    assert_eq!(
        [
            &line["empties"][0]["would_carry_to"],
            &line["empties"][0]["on_screen"]
        ],
        [&json!("tern"), &json!(null)],
        "asleep in a host, which lets none wake by itself"
    );
}

#[test]
fn the_sessions_are_said_in_the_order_of_their_addresses() {
    let named = |id: &str, address: &str| {
        let mut named = cell(id);
        address.clone_into(&mut named.session.address);
        named
    };
    let cells = [named("s1", "QUAY"), named("s2", "PIER")];
    let line = first_look(&emptying_beside(worker("tern", 4.6)), &cells);
    let said: Vec<&Value> = line["empties"]
        .as_array()
        .expect("each session")
        .iter()
        .map(|one| &one["address"])
        .collect();
    assert_eq!(said, [&json!("PIER"), &json!("QUAY")]);
}

/// A carry of `session` from skiff to `to`, `mins` minutes ago.
fn carry_of(session: &str, to: &str, mins: i64) -> Moved {
    Moved {
        session: session.to_owned(),
        from: "skiff".to_owned(),
        to: to.to_owned(),
        at: ago(mins),
        eases: true,
    }
}

#[test]
fn what_paces_a_machine_that_eases_itself_keeps_no_session_on_one_told_to_empty() {
    let mut easing = Easing::default();
    for _ in 0..DAILY {
        easing.history.moved(carry_of("s1", "tern", 2));
    }
    easing.history.unkept("s2", ago(10), ago(10));
    assert_eq!(
        said_of_two(&mut easing),
        json!([would_go("s1", "tern"), would_go("s2", "tern")]),
        "S1 was carried two minutes ago, as often as a day lets a machine ease itself, \
         and a carry of S2 refused ten minutes ago"
    );
}

#[test]
fn a_session_whose_carry_is_on_its_way_stays_until_it_lands() {
    let mut easing = Easing::default();
    easing.on_way(Ok(vec![carry_of("s1", "osprey", 2)]), now());
    assert_eq!(
        said_of_two(&mut easing),
        json!([
            stays(
                "s1",
                "S1's carry to osprey at 2026-11-16T07:58:00Z hasn't landed yet"
            ),
            would_go("s2", "tern"),
        ])
    );
    let mut both = [cell("s1"), turning()];
    both[1].session.presence = json!({"session": "its-own"}).into();
    easing.on_way(Ok(vec![carry_of("its-own", "osprey", 2)]), now());
    let line = look(&mut easing, &emptying_beside(worker("tern", 4.6)), &both);
    assert_eq!(
        line.expect("a line each look")["empties"][1],
        stays(
            "s2",
            "S2's carry to osprey at 2026-11-16T07:58:00Z hasn't landed yet"
        ),
        "its carry, kept by the id its presence says, is said before the turn it is in"
    );
    let unread = "the carries kept here can't be read";
    easing.on_way(Err(unread.to_owned()), now());
    let line = look(&mut easing, &emptying_beside(worker("tern", 4.6)), &both);
    assert_eq!(
        line.expect("a line each look")["empties"],
        json!([stays("s1", unread), stays("s2", "S2 is in a turn")]),
        "which carries are on their way can't be told, so none goes that might be"
    );
}

#[test]
fn a_session_the_look_passes_over_as_chosen_is_said_while_it_is_still_here() {
    let mut easing = Easing {
        carries: true,
        ..Easing::default()
    };
    easing.gone.insert("s1".to_owned(), ago(60));
    assert_eq!(
        said_of_two(&mut easing),
        json!([would_go("s1", "tern"), would_go("s2", "tern")])
    );
}

#[test]
fn each_look_of_a_machine_told_to_empty_gives_a_line_and_one_more_as_its_mark_lifts() {
    let mut easing = Easing::default();
    let unmarked = unmarked_look(&mut easing).expect("a first look gives a line");
    assert_eq!(unmarked.get("empties"), None);
    assert_eq!(unmarked_look(&mut easing), None);
    let realm = emptying_beside(worker("tern", 4.6));
    let first = look(&mut easing, &realm, &[cell("s1")]).expect("a line as it is marked");
    assert_eq!(
        [&first["choice"], &first["empties"]],
        [&json!("nothing"), &json!([would_go("s1", "tern")])],
        "skiff is within its limits, and says so again with who would go"
    );
    let again = look(&mut easing, &realm, &[cell("s1"), turning()]);
    assert_eq!(
        again,
        Some(json!({
            "at": now().to_string(), "would": true,
            "empties": [would_go("s1", "tern"), stays("s2", "S2 is in a turn")],
        })),
        "doing nothing for the reason it last said, it says only who would go now"
    );
    let lifted = unmarked_look(&mut easing).expect("a line as its mark lifts");
    assert_eq!(
        [lifted.get("empties"), lifted.get("choice")],
        [None, Some(&json!("nothing"))],
        "a line of the look's choice, saying nothing of emptying"
    );
    assert_eq!(unmarked_look(&mut easing), None);
}

#[test]
fn what_a_look_says_of_emptying_is_kept_whole_in_a_file_of_its_own_until_it_says_none() {
    let state = tempfile::tempdir().expect("the node's state");
    let folder = state.path().join("eases");
    let said = folder.join("emptying.json");
    let kept_said = || -> Option<Value> {
        let text = fs::read_to_string(&said).ok()?;
        Some(serde_json::from_str(&text).expect("what a look said, whole"))
    };
    let (mut easing, first) = emptying();
    let realm = emptying_beside(worker("tern", 4.6));
    assert_eq!(keep(&folder, now(), &first, DAY_HOLDS).ok(), Some(true));
    let at = now().to_string();
    assert_eq!(
        kept_said(),
        Some(json!({"at": at, "empties": [would_go("s1", "tern")]}))
    );
    assert_eq!(
        days_lines(&folder),
        1,
        "the look's choice, with who would go"
    );
    // What a writing stopped part way left is in no later one's way.
    fs::write(folder.join("emptying.json.new"), "{\"at\"").expect("half a file");
    let first_file = fs::metadata(&said).expect("the file").ino();
    let again = look(&mut easing, &realm, &[cell("s1"), turning()]).expect("a line each look");
    assert_eq!(
        keep(&folder, now(), &again, DAY_HOLDS).ok(),
        Some(false),
        "a line saying only who would go joins no day's file"
    );
    assert_eq!(days_lines(&folder), 1);
    assert_eq!(
        kept_said(),
        Some(json!({
            "at": at, "empties": [would_go("s1", "tern"), stays("s2", "S2 is in a turn")],
        })),
        "in the place of what the look before said"
    );
    assert!(
        !folder.join("emptying.json.new").exists(),
        "written beside and moved in"
    );
    let moved_in = fs::metadata(&said).expect("the file");
    assert_ne!(
        moved_in.ino(),
        first_file,
        "another file than the one a reader may hold open, made while that one stood"
    );
    assert_eq!(
        moved_in.permissions().mode() & 0o777,
        0o600,
        "its owner's alone"
    );
    let mut later = again.clone();
    later["at"] = json!(ago(-1).to_string());
    assert_eq!(keep(&folder, ago(-1), &later, DAY_HOLDS).ok(), Some(false));
    assert_eq!(
        kept_said(),
        Some(json!({"at": ago(-1).to_string(), "empties": again["empties"]})),
        "a look that says what the last said moves the file's `at` on"
    );
    let none = json!({"at": at, "would": true, "empties": []});
    assert_eq!(keep(&folder, now(), &none, DAY_HOLDS).ok(), Some(false));
    assert_eq!(
        kept_said(),
        Some(json!({"at": at, "empties": []})),
        "a look that names none is kept as any, and the file stands"
    );
    let lifted = unmarked_look(&mut easing).expect("a line as its mark lifts");
    assert_eq!(keep(&folder, now(), &lifted, DAY_HOLDS).ok(), Some(true));
    assert_eq!(kept_said(), None, "told to empty no more, the file is gone");
    assert_eq!(days_lines(&folder), 2);
    assert_eq!(
        keep(&folder, now(), &lifted, DAY_HOLDS).ok(),
        Some(true),
        "with no file to take away"
    );
    assert_eq!(keep(&folder, now(), &first, DAY_HOLDS).ok(), Some(true));
    let unbegun = json!({
        "at": now().to_string(), "would": true, "choice": "nothing",
        "why": "the carries kept here can't be read",
    });
    assert_eq!(keep(&folder, now(), &unbegun, DAY_HOLDS).ok(), Some(true));
    assert_eq!(
        kept_said(),
        None,
        "a node that can't begin its looks says how nothing stands now"
    );
}

#[test]
fn what_a_look_says_of_emptying_is_kept_and_taken_away_though_its_days_file_is_full() {
    let state = tempfile::tempdir().expect("the node's state");
    let folder = state.path().join("eases");
    let (mut easing, first) = emptying();
    assert_eq!(
        keep(&folder, now(), &first, 0).ok(),
        Some(false),
        "the line is let go"
    );
    let said = fs::read_to_string(folder.join("emptying.json")).expect("what it said");
    assert_eq!(
        serde_json::from_str::<Value>(&said).ok(),
        Some(json!({"at": now().to_string(), "empties": [would_go("s1", "tern")]}))
    );
    let lifted = unmarked_look(&mut easing).expect("a line as its mark lifts");
    assert_eq!(keep(&folder, now(), &lifted, 0).ok(), Some(false));
    assert!(
        !folder.join("emptying.json").exists(),
        "the file is taken away though the line that says so is let go"
    );
}

#[test]
fn a_line_is_kept_in_its_days_file_though_what_it_says_of_emptying_cant_be() {
    let state = tempfile::tempdir().expect("the node's state");
    let folder = state.path().join("eases");
    let (mut easing, first) = emptying();
    assert_eq!(keep(&folder, now(), &first, DAY_HOLDS).ok(), Some(true));
    // A folder no file can be made in the place of, nor taken away as one.
    fs::create_dir(folder.join("emptying.json.new")).expect("a folder in the way");
    let unwritten = keep(&folder, now(), &first, DAY_HOLDS);
    let why = unwritten.expect_err("what can't be written beside the last is answered");
    let names = |name: &str, cause: &std::io::Error| {
        let written = "where what a look says of emptying is written";
        format!("{name}, {written}, can't be written or taken away ({cause})")
    };
    let cause = fs::remove_file(folder.join("emptying.json.new")).expect_err("it is a folder");
    let beside = names("emptying.json.new", &cause);
    assert_eq!(
        why.to_string(),
        beside,
        "what is in the way is named, with why, as the line itself is kept"
    );
    assert_eq!(days_lines(&folder), 2, "the line is kept all the same");
    let realm = emptying_beside(worker("tern", 4.6));
    let again = look(&mut easing, &realm, &[cell("s1")]).expect("a line each look");
    assert_eq!(
        keep(&folder, now(), &again, DAY_HOLDS).ok(),
        None,
        "and answered of a line that joins no day's file"
    );
    assert_eq!(days_lines(&folder), 2);
    let lifted = unmarked_look(&mut easing).expect("a line as its mark lifts");
    assert_eq!(
        keep(&folder, now(), &lifted, DAY_HOLDS).map_err(|why| why.to_string()),
        Err(beside),
        "what can't be taken away is named too"
    );
    assert_eq!(days_lines(&folder), 3);
    assert!(
        !folder.join("emptying.json").exists(),
        "the file is taken away, though what stands beside it can't be"
    );
    // A folder where the file itself stands, which nothing moves in over.
    let folder = state.path().join("others");
    fs::create_dir_all(folder.join("emptying.json")).expect("a folder in the file's place");
    fs::write(state.path().join("moved"), "").expect("a file to move in");
    let cause = fs::rename(state.path().join("moved"), folder.join("emptying.json"));
    assert_eq!(
        keep(&folder, now(), &first, DAY_HOLDS).map_err(|why| why.to_string()),
        Err(names("emptying.json", &cause.expect_err("it is a folder"))),
        "the file is named where it is what can't be moved in over"
    );
    let cause = fs::remove_file(folder.join("emptying.json")).expect_err("it is a folder");
    assert_eq!(
        keep(&folder, now(), &lifted, DAY_HOLDS).map_err(|why| why.to_string()),
        Err(names("emptying.json", &cause)),
        "and where it is what can't be taken away"
    );
    assert!(
        !folder.join("emptying.json.new").exists(),
        "what was written beside it is taken away all the same"
    );
}

// A sleep's line says it too, and the look after it, doing nothing
// for the reason the sleep said, says only that. The sleep says why no
// carry went, the record of carries unread, which keeps each session.
#[test]
fn a_sleeps_line_says_of_emptying_too_and_the_look_after_it_says_only_that() {
    let mut realm = short_realm();
    realm[0] = marked(realm[0].clone(), CORDONED, Effect::PreferNot);
    let why = "the record of carries can't be read";
    let unread = Err(why.to_owned());
    let waiting = |id: &str| Cell {
        asleep: false,
        ..cell(id)
    };
    let mut easing = Easing::default();
    looks_in(&realm, &mut easing, &[waiting("s1")], &unread);
    let both = [waiting("s1"), waiting("s2")];
    let slept = look_at(&realm, &mut easing, &both, &unread, ago(-1)).expect("a sleep's line");
    assert_eq!(
        [&slept["choice"], &slept["sessions"], &slept["why"]],
        [&json!("sleep"), &json!(["s2"]), &json!(why)],
        "S2, waiting anew, sleeps, and the line says why S1 isn't carried"
    );
    let go = json!([stays("s1", why), stays("s2", why)]);
    assert_eq!(slept["empties"], go);
    let after = look_at(&realm, &mut easing, &both, &unread, ago(-2)).expect("a line each look");
    assert_eq!(
        [after.get("choice"), after.get("empties")],
        [None, Some(&go)],
        "a minute on nothing is done for that reason"
    );
}
