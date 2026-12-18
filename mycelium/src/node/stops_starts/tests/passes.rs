//! Which machines an armed node's look reads past, in cases: its
//! own, each root's file doesn't name, each a placer lists and
//! doesn't let go and each that booted lately; what its reading,
//! made past them, names of real machines weighed; and what its
//! kept line says of those its reading passed.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::acts::{line, may};
use super::{machine, read, when};
use crate::balance::pack::tests::NOW;
use crate::balance::pack::tests::machines::machine as weighed;
use crate::balance::{Act, Verdict};
use crate::facts::{Booted, Machine, Readiness, RunsListed};
use crate::node::stops_starts::passes::{self, BOOTED_HOLDS, Passes, Why};
use crate::node::stops_starts::whys::Said;

/// `named`, each machine with why a look passes it.
fn these(named: &[(&str, Why)]) -> Passes {
    let each = named
        .iter()
        .map(|(machine, why)| ((*machine).to_owned(), *why));
    each.collect::<BTreeMap<_, _>>()
}

/// `machine` saying that its placer lists `listed` and lets `go`
/// go.
pub(super) fn listing(mut machine: Machine, listed: &[&str], go: Option<&str>) -> Machine {
    machine.runs_listed = Some(Box::new(RunsListed {
        machines: listed.iter().map(|name| (*name).to_owned()).collect(),
        lets_go: go.map(str::to_owned),
    }));
    machine
}

/// The one file a look's line was kept to in `folder`, as it reads.
fn kept_in(folder: &Path) -> String {
    let day = fs::read_dir(folder).expect("the folder reads");
    let day = day.flatten().next().expect("a day's file").path();
    fs::read_to_string(day).expect("the day's file reads")
}

// A look passes the node's own machine and each machine root's file
// doesn't name, at every look, and no other where no placer lists
// one. What it asked of a
// machine is no part of what it is handed: the watch says a stop
// only of a machine named for twenty minutes together, so one
// passed for the twenty before it is asked again would begin that
// count anew for itself and end it for the machine behind.
#[test]
fn a_look_passes_its_own_machine_and_each_unarmed_and_no_other() {
    let named = ["skiff", "osprey", "tern", "wren", "kestrel"];
    let machines = named.map(|name| machine(name, None));
    let armed = may(&["skiff", "osprey", "wren", "kestrel"]);
    assert_eq!(
        passes::of("skiff", &machines, &armed, when(10)),
        these(&[("skiff", Why::Own), ("tern", Why::Unarmed)]),
        "its own, though root names it, and the one root doesn't name"
    );
    assert_eq!(
        passes::of("gull", &machines, &may(&[]), when(10)),
        these(&[
            ("gull", Why::Own),
            ("kestrel", Why::Unarmed),
            ("osprey", Why::Unarmed),
            ("skiff", Why::Unarmed),
            ("tern", Why::Unarmed),
            ("wren", Why::Unarmed),
        ]),
        "a file that names none passes every one, and its own unseen is passed too"
    );
}

// A look passes each machine a placer lists to place runs on, as
// the placer's machine says its list, so a machine that stands
// idle between two runs while a placer's count stands on it is
// never the one to go. The one the list lets go is passed no more.
// A list is its machine's word for as long as a link carries what
// that machine says: the list of a machine out of reach or stopped
// keeps none and lets none go, since its placer places nothing
// the node can know of. Where two machines say a list each, what
// either names is passed and none is let go.
// One the node may never stop anyhow is passed as that, and a name
// that is no machine the node knows is passed by nothing.
#[test]
fn a_look_passes_each_machine_a_placer_lists_and_not_the_one_it_lets_go() {
    let named = ["skiff", "osprey", "tern", "wren", "kestrel"];
    let armed = may(&["skiff", "osprey", "wren", "kestrel", "gull", "kite"]);
    let passed = |hub: Machine, more: Option<Machine>| {
        let mut machines: Vec<Machine> = named.iter().map(|name| machine(name, None)).collect();
        machines.push(hub);
        machines.extend(more);
        let mut past = passes::of("skiff", &machines, &armed, when(10));
        assert_eq!(past.remove("skiff"), Some(Why::Own), "its own");
        assert_eq!(past.remove("tern"), Some(Why::Unarmed), "unarmed");
        past
    };
    let gull = || machine("gull", None);
    let lists = ["osprey", "wren", "tern", "skiff", "heron"];
    let both = these(&[("osprey", Why::Listed), ("wren", Why::Listed)]);
    assert_eq!(
        passed(listing(gull(), &lists, None), None),
        both,
        "the two it may stop that the list names; the rest as they were"
    );
    assert_eq!(
        passed(listing(gull(), &lists, Some("wren")), None),
        these(&[("osprey", Why::Listed)]),
        "the one let go is passed no more"
    );
    for state in [Readiness::Unreachable, Readiness::Stopped] {
        let mut away = listing(gull(), &lists, Some("wren"));
        away.state = state;
        assert_eq!(
            passed(away, None),
            these(&[]),
            "the list of a machine that reads {state:?} keeps none"
        );
    }
    let other = listing(machine("kite", None), &["kestrel"], Some("kestrel"));
    assert_eq!(
        passed(listing(gull(), &lists, Some("wren")), Some(other)),
        these(&[
            ("kestrel", Why::Listed),
            ("osprey", Why::Listed),
            ("wren", Why::Listed)
        ]),
        "two lists: what either names is passed, and neither lets one go"
    );
}

// A look passes a machine that booted within twenty minutes, as
// its own record says its boot: whatever started it, the work it
// was started for may not have reached it, and a placer may not
// have listed it yet, so its idle count doesn't begin with its
// first minute. Past the twenty it is weighed to go as any machine, and
// one that says no boot, or says one at no time that is read, is
// passed for none. One a placer lists is passed as listed.
#[test]
fn a_look_passes_a_machine_that_booted_within_twenty_minutes() {
    let booted = |at: String| {
        let mut one = machine("osprey", None);
        let (received, sent) = (None, None);
        one.booted = Some(Booted { at, received, sent });
        one
    };
    let ago = |behind: i64| {
        let at = jiff::Timestamp::from_second(when(10).as_second() - behind);
        booted(at.expect("a time").to_string())
    };
    let armed = may(&["osprey", "wren"]);
    let passed = |osprey: Machine| {
        let machines = [osprey, machine("wren", None)];
        let mut past = passes::of("skiff", &machines, &armed, when(10));
        assert_eq!(past.remove("skiff"), Some(Why::Own), "its own");
        past
    };
    let lately = these(&[("osprey", Why::Booted)]);
    assert_eq!(passed(ago(60)), lately, "a minute after its boot");
    assert_eq!(
        passed(ago(BOOTED_HOLDS - 30)),
        lately,
        "under twenty minutes after its boot"
    );
    assert_eq!(
        passed(ago(BOOTED_HOLDS + 30)),
        these(&[]),
        "over twenty minutes after its boot it is weighed to go as any"
    );
    assert_eq!(
        passed(machine("osprey", None)),
        these(&[]),
        "a machine that says no boot"
    );
    assert_eq!(
        passed(booted("no time".to_owned())),
        these(&[]),
        "a boot said at no time that is read"
    );
    assert_eq!(
        passed(listing(ago(60), &["osprey"], None)),
        these(&[("osprey", Why::Listed)]),
        "one a placer lists is passed as listed, booted lately or not"
    );
}

// A look's reading is made past what the look passes: of machines
// weighed as the balance weighs them, the one named is the first
// the node may take, and those said passed are the ones that stood
// before it, each with why, the node's own among them. Where root
// names none of them none is named, and none is said passed.
#[test]
fn a_looks_reading_names_the_first_it_may_take_and_says_those_before_it() {
    let machines = [
        weighed("osprey", 12, 0.125, 100, 3),
        weighed("tern", 12, 0.25, 120, 5),
        weighed("skiff", 0, 0.0, 40, 1),
        weighed("wren", 0, 0.0, 40, 4),
    ];
    let now: jiff::Timestamp = NOW.parse().expect("a time");
    let look = |own: &str, armed: &[&str]| {
        let past = passes::of(own, &machines, &may(armed), now);
        let (reading, passed, more) = passes::read(&machines, &[], now, &past);
        let named = reading.pack.and_then(|pack| pack.emptiest);
        let passed = serde_json::to_value(passed).expect("those passed");
        (named.map(|one| one.machine), passed, more)
    };
    assert_eq!(
        look("skiff", &["osprey", "skiff", "wren"]),
        (
            Some("osprey".to_owned()),
            json!([{"machine": "skiff", "why": "own"}]),
            0
        ),
        "its own stood first; tern, unarmed, stands behind and is said by none"
    );
    assert_eq!(
        look("gull", &["wren"]),
        (
            Some("wren".to_owned()),
            json!([
                {"machine": "skiff", "why": "unarmed"},
                {"machine": "osprey", "why": "unarmed"}
            ]),
            0
        ),
        "two unarmed stood before the one root names"
    );
    assert_eq!(
        look("gull", &[]),
        (None, json!([]), 0),
        "root names none of them"
    );
    let mut listed = machines.clone();
    listed[1].runs_listed = Some(Box::new(RunsListed {
        machines: vec!["osprey".to_owned()],
        lets_go: None,
    }));
    let past = passes::of("skiff", &listed, &may(&["osprey", "skiff", "wren"]), now);
    let (reading, passed, more) = passes::read(&listed, &[], now, &past);
    let named = reading.pack.and_then(|pack| pack.emptiest);
    assert_eq!(
        (
            named.map(|one| one.machine),
            serde_json::to_value(passed).expect("those passed"),
            more
        ),
        (
            Some("wren".to_owned()),
            json!([
                {"machine": "skiff", "why": "own"},
                {"machine": "osprey", "why": "listed"}
            ]),
            0
        ),
        "the one a placer lists stood next and is passed for the one behind it"
    );
}

// The reading made past them says which stood before the machine
// it names, and the look's line keeps those with why, eight at the
// most and the rest counted; a look that says no machine and passed
// none keeps the line a look always kept.
#[test]
fn a_looks_line_says_each_machine_its_reading_passed_and_why() {
    let past = these(&[
        ("kestrel", Why::Unarmed),
        ("skiff", Why::Own),
        ("tern", Why::Unarmed),
        ("wren", Why::Unarmed),
    ]);
    let mut reading = read(Some(Verdict::OneFewer), 0);
    assert_eq!(
        passes::said(&past, &reading),
        (Vec::new(), 0),
        "a reading that passed none"
    );
    let pack = reading.pack.as_deref_mut().expect("a pack");
    pack.passed = vec!["skiff".to_owned(), "kestrel".to_owned()];
    let (passed, more) = passes::said(&past, &reading);
    assert_eq!(more, 0, "both are named");
    let dir = tempfile::tempdir().expect("a folder");
    let said = Said::of(line(true, Act::Stop, Some("osprey")), Vec::new());
    let said = said.past(passed, more);
    let fits = said.keep(dir.path()).expect("the line is kept");
    assert!(fits, "a line that says two passed fits its day's file");
    let kept: Value = serde_json::from_str(&kept_in(dir.path())).expect("one line");
    assert_eq!(
        kept["passed"],
        json!([
            {"machine": "skiff", "why": "own"},
            {"machine": "kestrel", "why": "unarmed"}
        ]),
        "in the order the reading would have let them go"
    );
    assert_eq!(kept.get("passed_more"), None, "none uncounted");
    assert_eq!(kept["would"]["machine"], json!("osprey"), "beside its line");

    let many: Vec<String> = (0..11).map(|one| format!("gull{one:02}")).collect();
    let all: Passes = (many.iter())
        .map(|one| (one.clone(), Why::Unarmed))
        .collect();
    reading.pack.as_deref_mut().expect("a pack").passed = many;
    let (passed, more) = passes::said(&all, &reading);
    assert_eq!((passed.len(), more), (8, 3), "eight named, three counted");
    let capped = tempfile::tempdir().expect("a folder");
    let said = Said::of(line(true, Act::Stop, Some("osprey")), Vec::new());
    let fits = said.past(passed, more).keep(capped.path()).expect("kept");
    assert!(fits, "a line that says eight passed fits its day's file");
    let kept: Value = serde_json::from_str(&kept_in(capped.path())).expect("one line");
    let first = |one: &Value| one["machine"].clone();
    let named: Vec<Value> = kept["passed"]
        .as_array()
        .expect("those passed")
        .iter()
        .map(first)
        .collect();
    assert_eq!(
        (named, kept["passed_more"].clone()),
        (
            (0..8).map(|one| json!(format!("gull{one:02}"))).collect(),
            json!(3)
        ),
        "the first eight in the reading's order, and the count of the rest"
    );

    let plain = tempfile::tempdir().expect("a folder");
    let said = Said::of(line(true, Act::Stop, Some("osprey")), Vec::new());
    let said = said.past(Vec::new(), 0);
    let fits = said.keep(plain.path()).expect("the line is kept");
    assert!(fits, "a line that says none passed fits its day's file");
    let kept = kept_in(plain.path());
    let line = serde_json::to_string(&line(true, Act::Stop, Some("osprey"))).expect("a line");
    assert_eq!(kept.trim_end(), line, "the line of a look that passed none");
}
