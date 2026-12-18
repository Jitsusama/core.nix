//! Why an armed node stops no machine at a look, in cases: what its
//! line says of each machine root armed it for while it is not the
//! one to act, of a machine no look could stop, of one its watch
//! counts one fewer of and of one it doesn't, and how the line that
//! says so is kept.

use std::fs;

use serde_json::{Value, json};
use tokio::time::Instant;

use super::acts::{line, may};
use super::{machine, read};
use crate::balance::{Act, Emptiest, Load, Reading, Verdict};
use crate::facts::Machine;
use crate::node::stops_starts::passes::{self, Passes, Why};
use crate::node::stops_starts::whys::{Said, Weighing};
use crate::node::stops_starts::{DAY_HOLDS, LOOKS_EVERY, Looking};

/// What skiff's node, armed for `armed`, says of them at the last of
/// its looks a minute apart, the first at minute nought: `each`
/// gives, for a look's minute, the machines its store holds then and
/// the realm's balance read of them.
fn at_look(armed: &[&str], last: u64, each: impl Fn(u64) -> (Vec<Machine>, Reading)) -> Value {
    let (mut looking, began, may) = (Looking::default(), Instant::now(), may(armed));
    let mut said = Vec::new();
    for minute in 0..=last {
        let (machines, reading) = each(minute);
        let weighing = Weighing::of(&reading);
        let now = began + LOOKS_EVERY * u32::try_from(minute).expect("a few looks");
        let (line, _) = looking.look("skiff", &machines, reading, now);
        said = looking.whys(&line, &may, &weighing);
    }
    serde_json::to_value(said).expect("what it says of them")
}

/// Skiff's own record, the only one its store holds.
fn alone() -> Vec<Machine> {
    vec![machine("skiff", Some(0))]
}

/// The row of `name`, holding `busy` sessions at a turn and `idle`
/// waiting.
fn row(name: &str, busy: usize, idle: usize) -> Load {
    Load {
        machine: name.to_owned(),
        ready: true,
        busy,
        idle,
        ..Load::default()
    }
}

/// Osprey as the machine that would go first, holding `sessions` and
/// saying `in_hand` heavy runs in hand.
fn osprey_first(sessions: usize, in_hand: Option<u32>) -> Emptiest {
    Emptiest {
        machine: "osprey".to_owned(),
        sessions,
        cores: 96,
        cores_taken: 0.0,
        in_hand,
    }
}

/// The realm's balance read `minute` minutes after three of kestrel,
/// osprey and skiff, each weighed, whose pack says one fewer with
/// `first` to go: kestrel's row holds three sessions and osprey's
/// one.
fn one_fewer(minute: u64, first: Emptiest) -> Reading {
    let mut reading = read(Some(Verdict::OneFewer), minute);
    reading.machines = vec![
        row("kestrel", 1, 2),
        row("osprey", 1, 0),
        row("skiff", 0, 0),
    ];
    let pack = reading.pack.as_mut().expect("a pack");
    pack.machines = 3;
    pack.weighed = ["kestrel", "osprey", "skiff"].map(str::to_owned).to_vec();
    pack.emptiest = Some(first);
    reading
}

// A node inside its first three minutes is the one to act on
// nothing, so that is what keeps each machine up, whatever its
// reading says of it: a reader of the day's file is told the node
// listens before it is told anything of the machine.
#[test]
fn a_node_that_listens_still_says_so_of_every_machine_it_is_armed_for() {
    let said = at_look(&["osprey", "skiff"], 0, |minute| {
        (alone(), one_fewer(minute, osprey_first(0, Some(0))))
    });
    assert_eq!(
        said,
        json!([
            {"machine": "osprey", "sessions": 0, "in_hand": 0, "why": "listening"},
            {"machine": "skiff", "sessions": 0, "why": "listening"},
        ]),
        "a node at its first look"
    );
}

// A node that hears another look whose name is before its own
// stands down to it, and its line names that node beside each
// machine: the reader is sent to the other node's file.
#[test]
fn a_node_that_stands_down_names_the_node_it_stands_down_to() {
    let said = at_look(&["osprey"], 3, |minute| {
        let beside = vec![machine("skiff", Some(0)), machine("heron", Some(minute))];
        (beside, read(None, minute))
    });
    assert_eq!(
        said,
        json!([{"machine": "osprey", "sessions": 0, "why": "stands-down", "of": "heron"}]),
        "a node beside heron, which looks each minute"
    );
}

// A node that has met another's word and not yet seen it change
// stands back, and its line names the first such machine beside
// each machine it is armed for.
#[test]
fn a_node_that_stands_back_names_the_first_machine_unknown_still() {
    let said = at_look(&["osprey"], 3, |minute| {
        let mut met = alone();
        if minute >= 2 {
            met.push(machine("kite", Some(0)));
        }
        (met, read(None, minute))
    });
    assert_eq!(
        said,
        json!([{"machine": "osprey", "sessions": 0, "why": "unknown", "of": "kite"}]),
        "a node that met kite a minute ago"
    );
}

// A machine no look could stop is said so by what rules it out, the
// first that does: the node's own, one its way in says is stopped,
// one kept by its own word, one that refuses work and one the
// reading weighs no row of. Each says the sessions its row holds.
#[test]
fn a_machine_no_look_could_stop_is_said_by_what_rules_it_out() {
    let armed = ["kestrel", "osprey", "skiff", "tern", "wren"];
    let said = at_look(&armed, 3, |minute| {
        let mut reading = one_fewer(minute, osprey_first(1, Some(0)));
        reading.machines.push(Load {
            stopped: Some(String::new()),
            ..row("tern", 0, 0)
        });
        let pack = reading.pack.as_mut().expect("a pack");
        pack.kept = vec!["kestrel".to_owned()];
        pack.refusing = vec!["osprey".to_owned()];
        pack.emptiest = None;
        (alone(), reading)
    });
    assert_eq!(
        said,
        json!([
            {"machine": "kestrel", "sessions": 3, "why": "kept"},
            {"machine": "osprey", "sessions": 1, "why": "refuses"},
            {"machine": "skiff", "sessions": 0, "why": "own"},
            {"machine": "tern", "sessions": 0, "why": "stopped"},
            {"machine": "wren", "sessions": 0, "why": "unweighed"},
        ]),
        "five machines, each ruled out"
    );
}

// A machine weighed is said by what the node's watch counts: no one
// fewer before the watch holds it, then how many seconds it has
// counted one fewer of the machine, the other machine it counts it
// of beside any other, and that the machine is due once the count
// is twenty minutes long.
#[test]
fn a_machine_weighed_is_said_by_what_the_watch_counts_of_one_fewer() {
    let empty = |minute| (alone(), one_fewer(minute, osprey_first(0, Some(0))));
    let both = ["kestrel", "osprey"];
    let kestrel = |why: Value| {
        let mut entry = json!({"machine": "kestrel", "sessions": 3});
        entry
            .as_object_mut()
            .expect("an entry")
            .extend(why.as_object().expect("what holds it").clone());
        entry
    };
    let osprey = |why: Value| {
        let mut entry = json!({"machine": "osprey", "sessions": 0, "in_hand": 0});
        entry
            .as_object_mut()
            .expect("an entry")
            .extend(why.as_object().expect("what holds it").clone());
        entry
    };
    assert_eq!(
        at_look(&both, 8, empty),
        json!([
            kestrel(json!({"why": "no-fewer"})),
            osprey(json!({"why": "no-fewer"}))
        ]),
        "the look before the watch holds one fewer"
    );
    assert_eq!(
        at_look(&both, 11, empty),
        json!([
            kestrel(json!({"why": "another", "of": "osprey"})),
            osprey(json!({"why": "quiet", "quiet": 120})),
        ]),
        "two looks after the watch began to count"
    );
    assert_eq!(
        at_look(&both, 29, empty),
        json!([
            kestrel(json!({"why": "another", "of": "osprey"})),
            osprey(json!({"why": "due"})),
        ]),
        "twenty minutes after the watch began to count"
    );
}

// A machine that holds sessions is due as an empty one is, to be
// emptied, and says the sessions the pack counted of it, which its
// row may count fewer of.
#[test]
fn a_machine_its_watch_would_empty_is_due_and_says_the_sessions_the_pack_counted() {
    let said = at_look(&["osprey"], 29, |minute| {
        (alone(), one_fewer(minute, osprey_first(2, Some(0))))
    });
    assert_eq!(
        said,
        json!([{"machine": "osprey", "sessions": 2, "in_hand": 0, "why": "due"}]),
        "osprey, holding two sessions for twenty minutes"
    );
}

// The machine that would go first is counted by no watch while it
// has work in hand, and its line says that and not that no one
// fewer is held: a machine that holds no session and says a heavy
// run in hand.
#[test]
fn the_machine_that_would_go_first_with_work_in_hand_is_said_at_work() {
    let running = at_look(&["osprey"], 12, |minute| {
        (alone(), one_fewer(minute, osprey_first(0, Some(1))))
    });
    assert_eq!(
        running,
        json!([{"machine": "osprey", "sessions": 0, "in_hand": 1, "why": "at-work"}]),
        "osprey with a heavy run in hand"
    );
}

// One look that reads a core taken on a machine that says no run in
// hand is carried by the watch, and its line says both: that it
// read at work, and the count that stands, which the next look
// goes on from.
#[test]
fn one_look_at_work_by_its_cores_alone_says_so_beside_the_count_that_stands() {
    let busy_at_twelve = |minute| {
        let mut first = osprey_first(0, Some(0));
        if minute == 12 {
            first.cores_taken = 1.0;
        }
        (alone(), one_fewer(minute, first))
    };
    assert_eq!(
        at_look(&["osprey"], 12, busy_at_twelve),
        json!([{
            "machine": "osprey", "sessions": 0, "in_hand": 0,
            "why": "at-work", "quiet": 180,
        }]),
        "osprey, counted three minutes, with a core read as taken at this look alone"
    );
    assert_eq!(
        at_look(&["osprey"], 13, busy_at_twelve),
        json!([{
            "machine": "osprey", "sessions": 0, "in_hand": 0,
            "why": "quiet", "quiet": 240,
        }]),
        "the look after it"
    );
}

// An armed look's line carries an entry for each machine root
// names, so a day of them is far more than a day of a node that
// only looks: forty machines, named at the length a maker of
// machines names them, a
// line a minute, each entry at the longest a look says one, a
// machine named beside its reason, and each line saying eight
// machines its reading passed and more counted, are held whole
// in the day's file with half as much again to spare, so no
// line of the day is let go.
#[test]
fn a_day_of_an_armed_nodes_lines_fits_its_days_file() {
    let names = (0..40).map(|one| format!("a-machine-of-a-makers-length-of-name{one:02}"));
    let names: Vec<String> = names.collect();
    let armed: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut found = line(true, Act::Stop, Some(armed[0]));
    found.yields_to = Some(names[1].clone());
    let machines = Looking::default().whys(&found, &may(&armed), &Weighing::default());
    let unarmed = (40..51).map(|one| format!("a-machine-of-a-makers-length-of-name{one:02}"));
    let unarmed: Vec<String> = unarmed.collect();
    let past: Passes = (unarmed.iter())
        .map(|one| (one.clone(), Why::Unarmed))
        .collect();
    let mut reading = read(Some(Verdict::OneFewer), 0);
    reading.pack.as_deref_mut().expect("a pack").passed = unarmed;
    let (passed, more) = passes::said(&past, &reading);
    let said = Said::of(found, machines).past(passed, more);
    let said = serde_json::to_string(&said).expect("a line");
    assert_eq!(
        said.matches(r#""why":"stands-down","of":"#).count(),
        40,
        "each entry names a machine beside its reason: {said}"
    );
    let day = 24 * 60 * (u64::try_from(said.len()).expect("a length") + 1);
    assert!(
        day + day / 2 <= DAY_HOLDS,
        "a day of lines of {} bytes is {day} bytes of {DAY_HOLDS}",
        said.len()
    );
}

// The look's line is kept with what it says of the machines after
// what the look found, in one line, and a line that says no machine,
// as a node that only looks keeps, is the line it always was.
#[test]
fn a_looks_line_is_kept_with_its_machines_and_one_that_says_none_is_as_it_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let found = || line(true, Act::Stop, Some("osprey"));
    let machines = Looking::default().whys(&found(), &may(&["osprey"]), &Weighing::default());
    let kept = Said::of(found(), machines).keep(dir.path());
    assert_eq!(kept.ok(), Some(true), "an armed look's line is kept");
    let plain = Said::of(found(), Vec::new()).keep(dir.path());
    assert_eq!(
        plain.ok(),
        Some(true),
        "a line that says no machine is kept"
    );
    let day = fs::read_to_string(dir.path().join("2026-12-16.jsonl")).expect("the day's file");
    let found = serde_json::to_string(&found()).expect("a look's line");
    let armed = format!(
        "{},\"machines\":[{{\"machine\":\"osprey\",\"sessions\":0,\"why\":\"unweighed\"}}]}}",
        found.strip_suffix('}').expect("a line that closes")
    );
    assert_eq!(day, format!("{armed}\n{found}\n"), "the day's two lines");
}

/// Skiff's own record and `other`'s, a link having spoken of it,
/// each node saying at `minute` that root armed it, and that it
/// empties machines where `empties` says so: skiff's first, then
/// the other's, which is on a machine skiff made.
fn beside(other: &str, minute: u64, empties: (bool, bool)) -> Vec<Machine> {
    let word = |empties: bool| {
        let mut word = json!({"looked": super::at(minute), "armed": true});
        if empties {
            word["empties"] = json!([]);
        }
        Some(word)
    };
    let mut made = super::saying(other, word(empties.1));
    made.heard = crate::facts::Heard::ThisRun;
    made.made_by = Some("skiff".to_owned());
    vec![super::saying("skiff", word(empties.0)), made]
}

// A machine the node's watch would empty, where another node is the
// one to empty, is said to stand down to that node: the reader is
// sent to the file of the node that moves its sessions, and is not
// told the machine is due by a node that will not empty it.
#[test]
fn a_machine_another_node_is_to_empty_names_that_node() {
    let said = at_look(&["osprey"], 29, |minute| {
        let reading = one_fewer(minute, osprey_first(2, Some(0)));
        (beside("wren", minute, (true, true)), reading)
    });
    assert_eq!(
        said,
        json!([{
            "machine": "osprey", "sessions": 2, "in_hand": 0,
            "why": "stands-down", "of": "wren"
        }]),
        "wanted osprey, due to be emptied, said to wait on wren, which empties"
    );
}

// A node that stands down from stops and is the one to empty says
// the machine it is to empty is due, and of every other machine
// that it stands down: it stops none of them.
#[test]
fn a_node_that_stands_down_from_stops_says_the_machine_it_is_to_empty_is_due() {
    let said = at_look(&["kestrel", "osprey"], 29, |minute| {
        let reading = one_fewer(minute, osprey_first(2, Some(0)));
        (beside("heron", minute, (true, false)), reading)
    });
    assert_eq!(
        said,
        json!([
            {"machine": "kestrel", "sessions": 3, "why": "stands-down", "of": "heron"},
            {"machine": "osprey", "sessions": 2, "in_hand": 0, "why": "due"},
        ]),
        "wanted skiff, which heron stops and starts before, to say osprey is due to it"
    );
}

// A machine the look read past for its placer's list, or for its
// boot, says that: read by the count alone it said that the watch
// counts no one fewer, or counts one of another machine, and a
// reader of the day's file was told nothing of what kept it.
#[test]
fn a_machine_the_look_read_past_as_listed_or_booted_says_so() {
    let whys = |last: u64, past: &Passes| {
        let (mut looking, began) = (Looking::default(), Instant::now());
        let armed = may(&["kestrel", "osprey"]);
        let mut said = Vec::new();
        for minute in 0..=last {
            let reading = one_fewer(minute, osprey_first(0, Some(0)));
            let weighing = Weighing::of(&reading).past(past);
            let now = began + LOOKS_EVERY * u32::try_from(minute).expect("a few looks");
            let (line, _) = looking.look("skiff", &alone(), reading, now);
            said = looking.whys(&line, &armed, &weighing);
        }
        let said = serde_json::to_value(said).expect("what it says of them");
        said[0].clone()
    };
    let passed = |why: Why| -> Passes {
        let own = ("skiff".to_owned(), Why::Own);
        [("kestrel".to_owned(), why), own].into_iter().collect()
    };
    for (last, counted) in [(8, "no one fewer"), (11, "one fewer of osprey")] {
        assert_eq!(
            whys(last, &passed(Why::Listed)),
            json!({"machine": "kestrel", "sessions": 3, "why": "listed"}),
            "a placer lists kestrel while the watch counts {counted}"
        );
        assert_eq!(
            whys(last, &passed(Why::Booted)),
            json!({"machine": "kestrel", "sessions": 3, "why": "booted"}),
            "kestrel booted lately while the watch counts {counted}"
        );
    }
    assert_eq!(
        whys(11, &passed(Why::Unarmed)),
        json!({"machine": "kestrel", "sessions": 3, "why": "another", "of": "osprey"}),
        "one passed for another reason says what it said"
    );
}
