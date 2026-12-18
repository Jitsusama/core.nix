//! What an armed node believes of what the machines say, in cases:
//! a list only of a placer root's file names, and of that list only
//! the machines the node holds and no more than the placer's line
//! lets; how many machines a list lacks only of a placer; a boot
//! only of a machine the node itself read stopped; its own
//! machine's list as any placer's; and what its log is told.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::acts::{may, osprey, outside, skiff_beside_osprey};
use super::empties::looks;
use super::listed_by::placers;
use super::needs::at_once;
use super::starts::stopped_since;
use super::{machine, read, when};
use crate::balance::Verdict;
use crate::facts::{Booted, Machine, RunsListed};
use crate::node::ToldQueue;
use crate::node::stops_starts::acts::Acting;
use crate::node::stops_starts::armed::May;
use crate::node::stops_starts::believes::{BORNE_WITHIN, Believes};
use crate::node::stops_starts::passes::{self, Why};
use crate::node::stops_starts::starts::{Starting, keep_stopped};
use crate::store::Store as _;

/// What a node armed for `armed`, whose book holds `booked` and
/// whose root names the placers `named`, believes.
fn believing(armed: &May, booked: &[&str], named: &[(&str, usize)]) -> Believes {
    let booked = booked.iter().map(|one| (*one).to_owned());
    let holds: BTreeSet<String> = armed.keys().cloned().chain(booked).collect();
    let mut believes = Believes::default();
    let _told = believes.armed(placers(named), holds);
    believes
}

/// `machine` saying that its placer lists `listed` and lets `go`
/// go.
fn listing(mut machine: Machine, listed: &[&str], go: Option<&str>) -> Machine {
    machine.runs_listed = Some(Box::new(RunsListed {
        machines: listed.iter().map(|name| (*name).to_owned()).collect(),
        lets_go: go.map(str::to_owned),
    }));
    machine
}

/// `machine` saying its placer holds runs unplaced and that its
/// list is `short` machines short, or says no such count.
fn short_of(mut machine: Machine, short: Option<u32>) -> Machine {
    let held = json!({
        "said_at": Timestamp::now().to_string(), "runs": 2, "cores": 8,
        "longest_seconds": 30, "machines_short": short
    });
    machine.unplaced = Some(serde_json::from_value(held).expect("what it holds unplaced"));
    machine
}

/// The machines of `machines` a look of skiff's node, armed for
/// `armed`, passes as listed.
fn listed(machines: &[Machine], armed: &May) -> Vec<String> {
    let past = passes::of("skiff", machines, armed, when(10));
    let listed = past.into_iter().filter(|(_, why)| *why == Why::Listed);
    listed.map(|(name, _)| name).collect()
}

// A list keeps a machine from a stop only where root's file names
// the machine that says it a placer's: any session on any machine
// a link reaches could lay a list, and one root didn't name is no
// word at all. So where root names no placer no list is believed,
// and where it names another machine than the one that says the
// list, that list keeps none.
#[test]
fn a_list_is_believed_only_of_a_placer_roots_file_names() {
    let armed = may(&["osprey", "wren", "kestrel"]);
    let said = || {
        let mut machines: Vec<Machine> = ["osprey", "wren", "kestrel"]
            .iter()
            .map(|name| machine(name, None))
            .collect();
        machines.push(listing(machine("gull", None), &["osprey", "wren"], None));
        machines
    };
    let now = Instant::now();
    let passed = |named: &[(&str, usize)]| {
        let believed = believing(&armed, &[], named).of(said(), now);
        listed(&believed, &armed)
    };
    assert_eq!(
        passed(&[]),
        Vec::<String>::new(),
        "root names no placer: the list of gull keeps none"
    );
    assert_eq!(
        passed(&[("heron", 12)]),
        Vec::<String>::new(),
        "root names another machine: the list of gull keeps none"
    );
    assert_eq!(
        passed(&[("gull", 12)]),
        ["osprey", "wren"],
        "root names gull: its list keeps the two it names"
    );
    let unarmed = Believes::default().of(said(), now);
    assert_eq!(
        listed(&unarmed, &armed),
        ["osprey", "wren"],
        "a node that isn't armed reads every machine as it says itself"
    );
}

// A list keeps no more machines than its placer's line lets, the
// first it names: a list is its machine's worker account's word,
// and nothing else bounds how many machines one holds up. A name
// said twice is one machine, and the one a list lets go is let go
// only where it is one of those kept.
#[test]
fn a_list_keeps_no_more_machines_than_its_placers_line_lets() {
    let armed = may(&["osprey", "wren", "kestrel", "tern"]);
    let names = ["osprey", "osprey", "wren", "kestrel", "tern"];
    let believed = |most: usize, go: Option<&str>| {
        let gull = listing(machine("gull", None), &names, go);
        let believes = believing(&armed, &[], &[("gull", most)]);
        let read = believes.of(vec![gull], Instant::now());
        let list = read.into_iter().next().and_then(|gull| gull.runs_listed);
        let list = list.expect("a placer's list");
        (list.machines, list.lets_go)
    };
    let all = ["osprey", "wren", "kestrel", "tern"].map(str::to_owned);
    assert_eq!(believed(4, None), (all.to_vec(), None), "four, all four");
    assert_eq!(
        believed(2, None),
        (all[..2].to_vec(), None),
        "two: the first two it names, a name said twice being one"
    );
    assert_eq!(
        believed(2, Some("wren")),
        (all[..2].to_vec(), Some("wren".to_owned())),
        "one of those kept is let go as the list says"
    );
    assert_eq!(
        believed(2, Some("tern")),
        (all[..2].to_vec(), None),
        "one past what the line lets is none the list lets go"
    );
}

// Only the names root's arming file or the node's book holds are
// believed of a list: a name that is no machine of the node's
// keeps nothing, takes no machine's place among those a line lets
// and counts as none listed, so a list of such names widens no
// brake. What the realm's balance says is listed is the count of
// those.
#[test]
fn only_the_machines_the_node_holds_are_believed_of_a_list() {
    let armed = may(&["osprey", "wren"]);
    let names = ["heron1", "heron2", "osprey", "heron3", "tern", "wren"];
    let mut gull = short_of(listing(osprey(Some(0), 0, 0), &names, None), Some(3));
    gull.declared.get_or_insert_default().costs_money = true;
    let believes = believing(&armed, &["tern"], &[("osprey", 3)]);
    let now = Instant::now();
    let read = believes.of(vec![gull.clone()], now);
    let list = read[0].runs_listed.as_deref().expect("a placer's list");
    assert_eq!(
        list.machines,
        ["osprey", "tern", "wren"],
        "the two root's file names and the one the book holds, in the order said"
    );
    let listed = |machines: &[Machine]| {
        let reading = crate::balance::read(machines, &[], Timestamp::now());
        let held = reading.pack.and_then(|pack| pack.unplaced);
        held.and_then(|held| held.listed)
    };
    assert_eq!(listed(&read), Some(3), "three are listed");
    assert_eq!(
        listed(&[gull]),
        Some(6),
        "where the reading counted every name the list holds"
    );
}

// How many machines a list lacks is believed only of a placer's
// machine: the same word of another starts paid machines at once
// on no root's say. Another machine's count is believed where it
// is nought, which asks for nothing, and else is no count at all,
// so its runs ask for one more as runs that name no list do.
#[test]
fn what_a_list_lacks_is_believed_only_of_a_placers_machine() {
    let armed = may(&["osprey"]);
    let believes = believing(&armed, &[], &[("gull", 12)]);
    let short = |name: &str, said: Option<u32>| {
        let one = short_of(machine(name, None), said);
        let read = believes.of(vec![one], Instant::now());
        read[0]
            .unplaced
            .as_ref()
            .and_then(|held| held.machines_short)
    };
    assert_eq!(short("gull", Some(6)), Some(6), "the placer root names");
    assert_eq!(short("heron", Some(6)), None, "a machine root doesn't name");
    assert_eq!(
        short("heron", Some(0)),
        Some(0),
        "which is believed where it asks for nothing"
    );
    assert_eq!(short("heron", None), None, "and where it says no count");
}

// A boot is believed only of a machine the node itself read
// stopped, on its provider's word, inside twenty-two minutes: a
// machine passed for a boot on its own word alone could say one
// for good and never be stopped. A machine that only reads
// stopped while it runs still, its link at rest, was not stopped,
// and bears out none.
#[test]
fn a_boot_is_believed_only_of_a_machine_the_node_read_stopped() {
    let armed = may(&["osprey"]);
    let booted = || {
        let at = Timestamp::from_second(when(10).as_second() - 60).expect("a time");
        let mut one = machine("osprey", None);
        one.booted = Some(Booted {
            at: at.to_string(),
            received: None,
            sent: None,
        });
        one
    };
    let stopped = |by: &str| stopped_since("osprey", (Timestamp::now(), 3_000), by);
    let began = Instant::now();
    let passed = |believes: &mut Believes, after: Duration| {
        let read = believes.read(vec![booted()], began + after);
        let past = passes::of("skiff", &read, &armed, when(10));
        past.get("osprey").copied()
    };
    let mut believes = believing(&armed, &[], &[]);
    assert_eq!(
        passed(&mut believes, Duration::ZERO),
        None,
        "a machine the node never read stopped says a boot on its own word"
    );
    let _read = believes.read(vec![stopped("its place is TERMINATED")], began);
    assert_eq!(
        passed(&mut believes, Duration::from_secs(300)),
        Some(Why::Booted),
        "five minutes after the node read it stopped"
    );
    assert_eq!(
        passed(
            &mut believes,
            BORNE_WITHIN.saturating_sub(Duration::from_secs(1))
        ),
        Some(Why::Booted),
        "and inside twenty-two minutes of that"
    );
    assert_eq!(
        passed(&mut believes, BORNE_WITHIN),
        None,
        "a machine that says a boot a minute old for good is believed no longer"
    );
    let mut believes = believing(&armed, &[], &[]);
    let at_rest = stopped(crate::link::at_rest::SAID);
    let _read = believes.read(vec![at_rest], began);
    assert_eq!(
        passed(&mut believes, Duration::from_secs(300)),
        None,
        "one whose link was let rest ran still"
    );
    let mut unarmed = Believes::default();
    assert_eq!(
        passed(&mut unarmed, Duration::ZERO),
        Some(Why::Booted),
        "a node that isn't armed reads every machine as it says itself"
    );
}

// The node's log is told which placers' lists it believes once,
// and again only as root's file changes: each placer with how many
// its list keeps at the most, or that the file names none.
#[test]
fn its_log_is_told_once_which_placers_lists_it_believes() {
    let mut believes = Believes::default();
    let holds = BTreeSet::new;
    assert_eq!(
        believes.armed(placers(&[]), holds()).as_deref(),
        Some("believes no placer's list: no file at /etc/mycelium/listed-by names a placer"),
        "a file that names none, or no file"
    );
    assert_eq!(believes.armed(placers(&[]), holds()), None, "told once");
    let two = placers(&[("heron", 12), ("skiff", 4)]);
    assert_eq!(
        believes.armed(two.clone(), holds()).as_deref(),
        Some(
            "believes the lists of the placers root's file at /etc/mycelium/listed-by names: \
             heron (12 at the most), skiff (4 at the most)"
        ),
        "the placers root names, each with what its list keeps"
    );
    assert_eq!(believes.armed(two.clone(), holds()), None, "told once");
    believes.unarmed();
    assert!(
        believes.armed(two, holds()).is_some(),
        "and again once the node is armed anew"
    );
}

/// What a node whose looks are kept under `dir` holds of its
/// starts, osprey being kept as stopped and kestrel started for
/// the placers' lists and named by no list yet, root letting eight
/// stand started for the lists.
fn with_kestrel_unlisted(dir: &Path) -> Starting {
    keep_stopped(&looks(dir), "osprey").expect("osprey is kept as stopped");
    let (mut starting, now) = (Starting::default(), Instant::now());
    starting.lists = Some(8);
    assert!(
        starting.asks.begin("kestrel", now),
        "kestrel's start begins"
    );
    starting.asks.for_lists("kestrel");
    starting.asks.end("kestrel", now, true);
    starting
}

/// Whether osprey is asked started by two readings of `skiff`,
/// whose looks are kept under `dir`, that ask at once for three
/// machines the lists lack, two being listed: one machine may
/// stand started and named by no list.
async fn osprey_is_asked(
    skiff: &crate::node::Shared<crate::store::memory::Memory>,
    dir: &Path,
    mut starting: Starting,
) -> bool {
    let folder = dir.join("stops-and-starts");
    let armed: May = [("osprey".to_owned(), Some(outside()))]
        .into_iter()
        .collect();
    let stopping = Acting::default();
    let mut reading = read(Some(Verdict::OneMore), 0);
    reading.pack = Some(Box::new(at_once(3, 2)));
    for _ in 0..2 {
        let held = (&stopping, &mut starting);
        skiff.starts_at_need(&reading, &armed, held, &folder).await;
    }
    let out = starting.asks.held(Instant::now());
    let asked = out.asking.iter().chain(&out.started);
    asked.into_iter().any(|one| one == "osprey")
}

// A machine started for the lists is held against them until a
// list names it, and a list names it only where root's file names
// the machine that says the list a placer's: the list of another
// machine lets none go, so the one that may stand unlisted still
// does and no more is started.
#[tokio::test]
async fn a_list_of_a_machine_root_names_no_placer_lets_no_started_machine_go() {
    let named = |placers: &'static [(&'static str, usize)]| async move {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
        let mut heron = listing(osprey(Some(0), 0, 0), &["kestrel"], None);
        "heron".clone_into(&mut heron.name);
        skiff.store.put_machine(&heron).expect("heron is kept");
        let mut starting = with_kestrel_unlisted(dir.path());
        let armed = may(&["osprey", "kestrel"]);
        starting.believes = believing(&armed, &[], placers);
        osprey_is_asked(&skiff, dir.path(), starting).await
    };
    assert!(
        !named(&[]).await,
        "root names no placer: kestrel stands unlisted, and no more is started"
    );
    assert!(
        named(&[("heron", 12)]).await,
        "root names heron: its list names kestrel, and osprey is asked started"
    );
}

// A node that is itself a placer's machine reads the list its own
// machine says as it reads another placer's, where root's file
// names its machine: read no list of its own, every machine it
// started stood unlisted its hour and held the next back.
#[tokio::test]
async fn a_node_reads_the_list_of_its_own_machine_where_root_names_it_a_placer() {
    let named = |placers: &'static [(&'static str, usize)]| async move {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
        let queue = dir.path().join("queue");
        fs::create_dir(&queue).expect("the queue's folder");
        let list = json!({"at": Timestamp::now().as_second(), "machines": ["kestrel"]});
        fs::write(queue.join("runs-listed.json"), list.to_string()).expect("its placer's list");
        skiff.queue_record = Some(Arc::new(ToldQueue {
            file: queue.join("record.json"),
            fault: Mutex::new(None),
        }));
        let mut starting = with_kestrel_unlisted(dir.path());
        let armed = may(&["osprey", "kestrel"]);
        starting.believes = believing(&armed, &[], placers);
        osprey_is_asked(&skiff, dir.path(), starting).await
    };
    assert!(
        named(&[("skiff", 12)]).await,
        "root names skiff: its own list names kestrel, and osprey is asked started"
    );
    assert!(
        !named(&[]).await,
        "root names no placer: its own list is no word either"
    );
}
