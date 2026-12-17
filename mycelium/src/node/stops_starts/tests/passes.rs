//! Which machines an armed node's look reads past, in cases: its
//! own and each root's file doesn't name; what its reading, made
//! past them, names of real machines weighed; and what its kept
//! line says of those its reading passed.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::acts::{line, may};
use super::{machine, read};
use crate::balance::pack::tests::NOW;
use crate::balance::pack::tests::machines::machine as weighed;
use crate::balance::{Act, Verdict};
use crate::node::stops_starts::passes::{self, Passes, Why};
use crate::node::stops_starts::whys::Said;

/// `named`, each machine with why a look passes it.
fn these(named: &[(&str, Why)]) -> Passes {
    let each = named
        .iter()
        .map(|(machine, why)| ((*machine).to_owned(), *why));
    each.collect::<BTreeMap<_, _>>()
}

/// The one file a look's line was kept to in `folder`, as it reads.
fn kept_in(folder: &Path) -> String {
    let day = fs::read_dir(folder).expect("the folder reads");
    let day = day.flatten().next().expect("a day's file").path();
    fs::read_to_string(day).expect("the day's file reads")
}

// A look passes the node's own machine and each machine root's file
// doesn't name, at every look, and no other. What it asked of a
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
        passes::of("skiff", &machines, &armed),
        these(&[("skiff", Why::Own), ("tern", Why::Unarmed)]),
        "its own, though root names it, and the one root doesn't name"
    );
    assert_eq!(
        passes::of("gull", &machines, &may(&[])),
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
    let now = NOW.parse().expect("a time");
    let look = |own: &str, armed: &[&str]| {
        let past = passes::of(own, &machines, &may(armed));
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
