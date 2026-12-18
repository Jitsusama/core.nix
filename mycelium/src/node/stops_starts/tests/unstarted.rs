//! Why an armed node starts no machine that reads stopped at a
//! look, in cases: that what the node asked of the machine is said
//! before all else, which machines a start may ask and in what
//! order, when nothing is wanted, when what is out covers the want,
//! which machines are due, and how the look's line says it.

use std::fs;

use jiff::Timestamp;
use serde_json::{Value, json};
use tokio::time::Instant;

use super::acts::{line, may, osprey, skiff_beside_osprey};
use super::empties::looks;
use super::needs::{at_once, lists};
use super::read;
use super::starts::stopped_since;
use crate::balance::{Act, Load, Verdict};
use crate::node::stops_starts::Looking;
use crate::node::stops_starts::acts::ASKED_AGAIN_AFTER;
use crate::node::stops_starts::empties::Hands;
use crate::node::stops_starts::starts::{SETTLES_WITHIN, STOPPED, keep_stopped};
use crate::node::stops_starts::unstarted::{Held, Start, order};
use crate::node::stops_starts::whys::{Said, Weighing};

/// `names`, each its own.
fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&one| one.to_owned()).collect()
}

/// What a provider says of a machine it stopped.
const TERMINATED: &str = "its place is TERMINATED";

/// What a node that holds `held` says holds the start of each of
/// `machines`, with the machine asked first where it names one, at
/// a look whose watch would start a machine: `order` being those a
/// start may ask, the first to ask first.
fn each(held: &Held, order: &[&str], machines: &[&str]) -> Vec<(Start, Option<String>)> {
    let (order, start) = (names(order), line(true, Act::Start, None));
    (machines.iter())
        .map(|machine| held.holds(machine, &start, &order))
        .collect()
}

// What the node itself asked of a machine is said before anything
// of need: an asking of it under way, a look's or one at need; a
// start at need that ended well, until ten minutes pass; and an
// asking that ended inside twenty minutes, however it ended.
#[test]
fn what_the_node_asked_of_a_stopped_machine_is_said_before_all_else() {
    let (hands, began) = (Hands::default(), Instant::now());
    let short = read(Some(Verdict::OneMore), 0);
    let says = |now: Instant, machine: &str| {
        let held = Held::of(&short, &hands, &[], now);
        let mut said = each(&held, &["osprey", "kestrel", "tern"], &[machine]);
        said.remove(0).0
    };
    assert!(hands.stopping.begin("osprey", began), "a look's asking");
    assert_eq!(says(began, "osprey"), Start::Asking, "its asking under way");
    hands.stopping.end("osprey", began);
    assert_eq!(says(began, "osprey"), Start::JustAsked, "its asking ended");
    let later = began + ASKED_AGAIN_AFTER;
    assert_eq!(says(later, "osprey"), Start::Due, "twenty minutes on");
    assert!(hands.starting.asks.begin("kestrel", began), "one at need");
    assert_eq!(says(began, "kestrel"), Start::Asking, "a start at need");
    hands.starting.asks.end("kestrel", began, true);
    assert_eq!(says(began, "kestrel"), Start::Started, "it ended well");
    let settled = began + SETTLES_WITHIN;
    assert_eq!(says(settled, "kestrel"), Start::Due, "ten minutes on");
    assert!(hands.starting.asks.begin("tern", began), "another at need");
    hands.starting.asks.end("tern", began, false);
    assert_eq!(
        says(began, "tern"),
        Start::JustAsked,
        "its provider refused"
    );
}

// A start may ask the machines the node kept as stopped and those
// its records prove stopped twenty minutes or more, the last
// stopped first: one its provider stopped a minute ago is none of
// them and says nothing proves its stop, as does the node's own
// machine and one it kept that says itself now. One it kept that
// root's file names no longer is none of them either.
#[test]
fn a_machine_nothing_proves_stopped_is_none_a_start_may_ask() {
    let now = Timestamp::now();
    let armed = may(&["heron", "kestrel", "osprey", "skiff", "tern"]);
    let others = [
        stopped_since("kestrel", (now, 60), TERMINATED),
        stopped_since("tern", (now, 1200), TERMINATED),
        osprey(Some(0), 0, 0),
    ];
    let kept = names(&["osprey", "skiff", "heron", "gull"]);

    let asked = order("skiff", &armed, &others, &kept, now);

    assert_eq!(
        asked,
        names(&["heron", "tern"]),
        "wanted heron, kept as stopped, then tern, proved stopped, and no other"
    );
    let said = each(&Held::default(), &["heron", "tern"], &["kestrel", "osprey"]);
    let unproved = (Start::StopUnproved, None);
    assert_eq!(said, vec![unproved.clone(), unproved]);
}

// Nothing is wanted until the look's watch would start a machine or
// the readings between two looks said one more together: one
// reading that says the realm is short asks nothing by itself.
#[test]
fn with_no_one_more_wanted_a_stopped_machine_says_no_need() {
    let stops = line(true, Act::Stop, Some("kestrel"));
    let asked = names(&["osprey"]);
    let short = Held {
        more: 3,
        ..Held::default()
    };
    assert_eq!(
        short.holds("osprey", &stops, &asked),
        (Start::NoNeed, None),
        "one reading alone"
    );
    let together = Held {
        together: true,
        ..Held::default()
    };
    assert_eq!(
        together.holds("osprey", &stops, &asked),
        (Start::Due, None),
        "two readings together"
    );
    assert_eq!(
        each(&Held::default(), &["osprey"], &["osprey"]),
        vec![(Start::Due, None)],
        "a watch that would start one"
    );
}

// The starts that are out count against what is wanted, and a
// look's own start that ended well holds every other for ten
// minutes: a machine neither leaves a start for is settling. The
// machines whose starts are out, and one asked lately, are passed
// over for the next to ask.
#[test]
fn starts_that_are_out_or_one_just_ended_well_cover_the_want() {
    let out = |more: usize| Held {
        need: names(&["kestrel"]),
        started: names(&["tern"]),
        together: true,
        more,
        ..Held::default()
    };
    let asked = ["osprey", "kestrel", "tern"];
    assert_eq!(
        each(&out(2), &asked, &["osprey"]),
        vec![(Start::Settling, None)],
        "two wanted and two out"
    );
    assert_eq!(
        each(&out(3), &asked, &["osprey"]),
        vec![(Start::Due, None)],
        "three wanted and two out"
    );
    let passed = Held {
        just_asked: names(&["heron"]),
        ..out(3)
    };
    assert_eq!(
        each(
            &passed,
            &["kestrel", "tern", "heron", "osprey"],
            &["osprey"]
        ),
        vec![(Start::Due, None)],
        "those out and the one asked lately are passed over"
    );
    let (hands, began) = (Hands::default(), Instant::now());
    let short = read(Some(Verdict::OneMore), 0);
    hands.starting.started.at(began);
    let held = Held::of(&short, &hands, &[], began);
    assert_eq!(
        each(&held, &asked, &["osprey"]),
        vec![(Start::Settling, None)],
        "a look's start that ended well this second"
    );
    let held = Held::of(&short, &hands, &[], began + SETTLES_WITHIN);
    assert_eq!(
        each(&held, &asked, &["osprey"]),
        vec![(Start::Due, None)],
        "ten minutes on"
    );
}

// As many machines are due as are wanted and not out, the last
// stopped first, and each machine behind them names the one asked
// first: the want read from the node's own count of the readings
// between its looks and from how many its reading says are short,
// at a look whose watch would start none.
#[test]
fn as_many_are_due_as_are_wanted_and_the_rest_name_the_first() {
    let mut hands = Hands::default();
    let mut short = read(Some(Verdict::OneMore), 0);
    short.pack.as_deref_mut().expect("a pack").more = Some(2);
    let need = &mut hands.starting.need;
    assert_eq!(need.read(short.pack.as_deref()), 0, "one reading alone");
    assert_eq!(need.read(short.pack.as_deref()), 2, "two together");
    let held = Held::of(&short, &hands, &[], Instant::now());
    let stops = line(true, Act::Stop, Some("kestrel"));
    let order = names(&["osprey", "heron", "wren"]);
    let said: Vec<_> = (order.iter())
        .map(|machine| held.holds(machine, &stops, &order))
        .collect();
    assert_eq!(
        said,
        vec![
            (Start::Due, None),
            (Start::Due, None),
            (Start::Another, Some("osprey".to_owned())),
        ]
    );
}

// A look's line says what holds the start of each machine that
// reads stopped beside why it isn't stopped, read from the node's
// own file of those it stopped, with the machine asked first where
// that is another, and says it of no other machine. Where that
// file can't be read, it says nothing of any start.
#[tokio::test]
async fn a_looks_line_says_what_holds_the_start_of_a_machine_that_reads_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    keep_stopped(&folder, "kestrel").expect("kestrel is kept as stopped");
    let armed = may(&["heron", "kestrel", "osprey"]);
    let start = line(true, Act::Start, None);
    let mut reading = read(Some(Verdict::OneMore), 0);
    let stopped = || Some(TERMINATED.to_owned());
    let row = |machine: &str, stopped: Option<String>| Load {
        machine: machine.to_owned(),
        stopped,
        ..Load::default()
    };
    reading.machines = vec![
        row("heron", None),
        row("kestrel", stopped()),
        row("osprey", stopped()),
    ];
    let weighing = Weighing::of(&reading);
    let held = Held::of(&reading, &Hands::default(), &[], Instant::now());
    let mut machines = Looking::default().whys(&start, &armed, &weighing);

    (skiff.unstarted(&start, &armed, &held, &folder, &mut machines)).await;

    let kept = Said::of(line(true, Act::Start, None), machines).keep(&folder);
    assert_eq!(kept.ok(), Some(true), "the look's line is kept");
    let day = fs::read_to_string(folder.join("2026-12-16.jsonl")).expect("the day's file");
    let kept: Value = serde_json::from_str(day.trim_end()).expect("its one line");
    assert_eq!(
        kept["machines"],
        json!([
            {"machine": "heron", "sessions": 0, "why": "unweighed"},
            {"machine": "kestrel", "sessions": 0, "why": "stopped", "start": "due"},
            {"machine": "osprey", "sessions": 0, "why": "stopped", "start": "another",
             "of": "kestrel"},
        ])
    );
    fs::remove_file(folder.join(STOPPED)).expect("the file goes");
    fs::create_dir(folder.join(STOPPED)).expect("a folder in its place");
    let mut machines = Looking::default().whys(&start, &armed, &weighing);

    (skiff.unstarted(&start, &armed, &held, &folder, &mut machines)).await;

    assert_eq!(
        serde_json::to_value(&machines).expect("what it says of them"),
        json!([
            {"machine": "heron", "sessions": 0, "why": "unweighed"},
            {"machine": "kestrel", "sessions": 0, "why": "stopped"},
            {"machine": "osprey", "sessions": 0, "why": "stopped"},
        ]),
        "a file that can't be read"
    );
}

// Only a machine that reads stopped says where its start stands:
// the node's own machine, which no look could stop, says nothing
// of a start beside a machine that does.
#[tokio::test]
async fn a_machine_kept_up_for_another_reason_says_nothing_of_a_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let armed = may(&["osprey", "skiff"]);
    let start = line(true, Act::Start, None);
    let mut reading = read(Some(Verdict::OneMore), 0);
    reading.machines = vec![Load {
        machine: "osprey".to_owned(),
        stopped: Some(TERMINATED.to_owned()),
        ..Load::default()
    }];
    let weighing = Weighing::of(&reading);
    let held = Held::of(&reading, &Hands::default(), &[], Instant::now());
    let mut machines = Looking::default().whys(&start, &armed, &weighing);

    (skiff.unstarted(&start, &armed, &held, &folder, &mut machines)).await;

    assert_eq!(
        serde_json::to_value(&machines).expect("what it says of them"),
        json!([
            {"machine": "osprey", "sessions": 0, "why": "stopped", "start": "due"},
            {"machine": "skiff", "sessions": 0, "why": "own"},
        ])
    );
}

// A listing that takes no machine up would have had the node start
// every stopped machine it may for nothing: of twenty-four listed,
// three it started that no list names are all that may stand so,
// and a start they hold back says so in the look's line.
#[test]
fn a_start_the_unlisted_hold_back_says_so() {
    let mut hands = Hands::default();
    hands.starting.lists = Some(8);
    let mut short = read(Some(Verdict::OneMore), 0);
    short.pack = Some(Box::new(at_once(6, 24)));
    let need = &mut hands.starting.need;
    assert_eq!(need.read(short.pack.as_deref()), 0, "one reading alone");
    assert_eq!(need.read(short.pack.as_deref()), 6, "two together");
    let began = Instant::now();
    let starts = |machine: &str| {
        let asks = &hands.starting.asks;
        assert!(asks.begin(machine, began), "{machine} is asked");
        asks.for_lists(machine);
        asks.end(machine, began, true);
    };
    let stops = line(true, Act::Stop, Some("gull"));
    let order = names(&["osprey", "heron", "wren"]);
    let says = |others: &[crate::facts::Machine]| -> Vec<_> {
        let held = Held::of(&short, &hands, others, began + SETTLES_WITHIN);
        (order.iter())
            .map(|machine| held.holds(machine, &stops, &order))
            .collect()
    };
    starts("kestrel");
    starts("tern");
    assert_eq!(
        says(&[]),
        vec![
            (Start::Due, None),
            (Start::Another, Some("osprey".to_owned())),
            (Start::Another, Some("osprey".to_owned())),
        ],
        "six wanted and two unlisted of twenty-four: one more may stand so"
    );
    starts("plover");
    assert_eq!(
        says(&[]),
        vec![(Start::Unlisted, None); 3],
        "three unlisted: none more, ten minutes on and for an hour"
    );
    assert_eq!(
        says(&[lists(&["kestrel", "plover", "tern"])]),
        vec![(Start::Due, None); 3],
        "a list names the three: three more may stand unlisted"
    );
    assert_eq!(
        serde_json::to_value(Start::Unlisted).ok(),
        Some(json!("unlisted")),
        "as the look's line words it"
    );
}

// A machine started for the lists that a look stopped again, no
// list having named it, is the mark of a listing that takes no
// machine up. Let go as it stops, it would make way for the next
// start, and the node would hold a tenth of those listed up idle
// for as long as the word stayed short: it is held its hour.
#[test]
fn a_machine_started_for_the_lists_and_stopped_again_is_held_its_hour() {
    let mut hands = Hands::default();
    hands.starting.lists = Some(8);
    let mut short = read(Some(Verdict::OneMore), 0);
    short.pack = Some(Box::new(at_once(6, 4)));
    let need = &mut hands.starting.need;
    assert_eq!(need.read(short.pack.as_deref()), 0, "one reading alone");
    assert_eq!(need.read(short.pack.as_deref()), 6, "two together");
    let began = Instant::now();
    let asks = &hands.starting.asks;
    assert!(asks.begin("kestrel", began), "kestrel is asked");
    asks.for_lists("kestrel");
    asks.end("kestrel", began, true);
    let mut stopped = osprey(Some(0), 0, 0);
    "kestrel".clone_into(&mut stopped.name);
    stopped.state = crate::facts::Readiness::Stopped;
    let held = Held::of(&short, &hands, &[stopped], began + SETTLES_WITHIN);
    let stops = line(true, Act::Stop, Some("gull"));
    assert_eq!(
        held.holds("osprey", &stops, &names(&["osprey"])),
        (Start::Unlisted, None),
        "of four listed one may stand unlisted, and kestrel, stopped again, is that one still"
    );
}

// Root's file says how many machines may stand started for the
// lists at a time, the brake inside that: one started for them
// counts until it reads stopped again, listed or not, and a start
// that most holds back says so in the look's line.
#[test]
fn a_start_roots_most_for_the_lists_holds_back_says_so() {
    let mut hands = Hands::default();
    hands.starting.lists = Some(2);
    let mut short = read(Some(Verdict::OneMore), 0);
    short.pack = Some(Box::new(at_once(6, 40)));
    let need = &mut hands.starting.need;
    assert_eq!(need.read(short.pack.as_deref()), 0, "one reading alone");
    assert_eq!(need.read(short.pack.as_deref()), 6, "two together");
    let began = Instant::now();
    for machine in ["kestrel", "tern"] {
        let asks = &hands.starting.asks;
        assert!(asks.begin(machine, began), "{machine} is asked");
        asks.for_lists(machine);
        asks.end(machine, began, true);
    }
    let stops = line(true, Act::Stop, Some("gull"));
    let says = |others: &[crate::facts::Machine]| {
        let held = Held::of(&short, &hands, others, began + SETTLES_WITHIN);
        held.holds("osprey", &stops, &names(&["osprey"]))
    };
    let listed = lists(&["kestrel", "tern"]);
    assert_eq!(
        says(std::slice::from_ref(&listed)),
        (Start::ListsMost, None),
        "the two root lets stand are up, each named by a list: none more"
    );
    let mut stopped = osprey(Some(0), 0, 0);
    "tern".clone_into(&mut stopped.name);
    stopped.state = crate::facts::Readiness::Stopped;
    assert_eq!(
        says(&[listed, stopped]),
        (Start::Due, None),
        "tern reads stopped again: one more may stand"
    );
    assert_eq!(
        serde_json::to_value(Start::ListsMost).ok(),
        Some(json!("lists-most")),
        "as the look's line words it"
    );
}
