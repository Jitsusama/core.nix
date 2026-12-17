//! What a reading whose verdict is one fewer says beside it: each
//! machine that could go alone, the emptiest first, and how many
//! from the front of those could go together.

use serde_json::{Value, json};

use super::{Kept, Machine, Reading, machine, now, pack, pressed, read};
use crate::balance::read_past;

/// What `machines` say of those that could go, and of how many.
fn said(machines: &[Machine]) -> (Value, Value) {
    let pack = pack(machines);
    (pack["emptiest_first"].clone(), pack["fewer"].clone())
}

/// Thirty-six cores are taken between four machines of ninety-six,
/// so any one of them could go and no two together.
#[test]
fn each_that_could_go_alone_is_named_the_emptiest_first() {
    let machines = [
        machine("osprey", 12, 0.125, 100, 3),
        machine("tern", 12, 0.25, 120, 5),
        machine("skiff", 0, 0.0, 40, 1),
        machine("wren", 0, 0.0, 40, 4),
    ];
    assert_eq!(
        said(&machines),
        (json!(["skiff", "osprey", "wren", "tern"]), json!(1)),
        "by the sessions each holds, and one alone: with two gone, both left are \
         set aside and the thirty-six taken have nowhere to go"
    );
    let line = serde_json::to_value(read(&machines, &[], now())).expect("a reading");
    let kept: Reading = serde_json::from_value(line.clone()).expect("a line kept with them");
    assert_eq!(
        serde_json::to_value(kept).expect("a reading"),
        line,
        "a line kept with them said reads back saying the same"
    );
}

/// Six machines hold twelve cores of work between them, so three
/// could go together; with far more memory in use, only two.
#[test]
fn as_many_go_together_as_the_rest_would_carry_with_the_overhead_kept() {
    let names = ["heron", "kite", "osprey", "skiff", "tern", "wren"];
    let six = |used: u64| {
        let one = |(holds, name): (usize, &&str)| {
            let holds = u32::try_from(holds).expect("a few sessions");
            machine(name, if holds == 0 { 12 } else { 0 }, 0.0, used, holds)
        };
        names.iter().enumerate().map(one).collect::<Vec<Machine>>()
    };
    assert_eq!(
        said(&six(40)),
        (json!(names), json!(3)),
        "twelve taken fit in half of the one left of three once two are set aside"
    );
    assert_eq!(
        said(&six(160)),
        (json!(names), json!(2)),
        "960 GiB in use fit in four fifths of the four left, and not of three"
    );
}

/// Tern alone has space, so it is never the one to go, and a machine
/// kept by its own word is passed over as the emptiest is chosen.
#[test]
fn one_the_rest_wouldnt_carry_without_and_one_kept_are_passed_over() {
    let machines = [
        pressed(machine("osprey", 0, 0.0, 40, 2)),
        pressed(machine("skiff", 0, 0.0, 40, 0)),
        machine("tern", 0, 0.0, 40, 5),
        pressed(machine("wren", 0, 0.0, 40, 3)),
    ];
    assert_eq!(
        said(&machines),
        (json!(["skiff", "osprey", "wren"]), json!(2)),
        "with tern gone none left has space, so it isn't named, and two others may go"
    );
    let mut keeps = machines.clone();
    keeps[1].declared.as_mut().expect("declared").kept = Kept::Yes;
    assert_eq!(
        said(&keeps),
        (json!(["osprey", "wren"]), json!(2)),
        "skiff is kept, so osprey is the emptiest, and it and wren could go"
    );
    let stay = [
        pressed(machine("osprey", 0, 0.0, 40, 3)),
        machine("skiff", 0, 0.0, 40, 0),
        pressed(machine("tern", 0, 0.0, 40, 3)),
    ];
    let pack = pack(&stay);
    assert_eq!(
        (
            pack["verdict"].clone(),
            pack.get("emptiest_first"),
            pack.get("fewer")
        ),
        (json!("as_is"), None, None),
        "where the emptiest alone has space they stay as they are, and a reading \
         names none that could go, though the rest would carry either other"
    );
}

/// What a reading made past `passed` names: its verdict, the
/// emptiest, each that could go alone, and those it passed.
fn past(
    machines: &[Machine],
    passed: &[&str],
) -> (Value, Option<String>, Vec<String>, Vec<String>) {
    let passed: Vec<String> = passed.iter().map(|&one| one.to_owned()).collect();
    let reading = read_past(machines, &[], now(), &passed);
    let line = serde_json::to_value(&reading).expect("a reading");
    assert_eq!(
        line["pack"].get("passed"),
        None,
        "those passed are told the reader and said on no line"
    );
    let pack = reading.pack.expect("a pack");
    let emptiest = pack.emptiest.map(|one| one.machine);
    (
        line["pack"]["verdict"].clone(),
        emptiest,
        pack.emptiest_first,
        pack.passed,
    )
}

/// `names`, each its own.
fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&one| one.to_owned()).collect()
}

/// A reader that may let only some machines go reads past the rest:
/// one it passes is weighed and never the one to go, the next is
/// named in its place, and the reader is told which stood before
/// that one. One passed that stands behind it is named by none.
#[test]
fn a_reader_reads_past_those_it_may_not_let_go_and_is_told_which_it_passed() {
    let machines = [
        machine("osprey", 12, 0.125, 100, 3),
        machine("tern", 12, 0.25, 120, 5),
        machine("skiff", 0, 0.0, 40, 1),
        machine("wren", 0, 0.0, 40, 4),
    ];
    let fewer = json!("one_fewer");
    assert_eq!(
        past(&machines, &["skiff"]),
        (
            fewer.clone(),
            Some("osprey".to_owned()),
            names(&["osprey", "wren", "tern"]),
            names(&["skiff"])
        ),
        "skiff is the emptiest and passed, so osprey is named and skiff said passed"
    );
    assert_eq!(
        past(&machines, &["osprey", "skiff"]),
        (
            fewer.clone(),
            Some("wren".to_owned()),
            names(&["wren", "tern"]),
            names(&["skiff", "osprey"])
        ),
        "two passed at the front, in the order they would have gone"
    );
    assert_eq!(
        past(&machines, &["wren"]),
        (
            fewer,
            Some("skiff".to_owned()),
            names(&["skiff", "osprey", "tern"]),
            Vec::new()
        ),
        "wren stands behind the emptiest, so it is named by none and passed for none"
    );
    assert_eq!(
        past(&machines, &["osprey", "skiff", "tern", "wren"]),
        (json!("as_is"), None, Vec::new(), Vec::new()),
        "with every one passed none is named: they stay as they are, and \
         none is said passed for naming none"
    );
    assert_eq!(
        read_past(&machines, &[], now(), &[]),
        read(&machines, &[], now()),
        "passing none is the plain reading"
    );
}

/// The verdict is of the first machine the reader may let go: where
/// the rest wouldn't carry that one's going, they stay as they are,
/// though they would carry the going of the one passed.
#[test]
fn the_verdict_is_of_the_first_machine_a_reader_may_let_go() {
    let machines = [
        pressed(machine("skiff", 0, 0.0, 40, 0)),
        machine("tern", 0, 0.0, 40, 2),
        pressed(machine("wren", 0, 0.0, 40, 3)),
    ];
    assert_eq!(
        past(&machines, &[]),
        (
            json!("one_fewer"),
            Some("skiff".to_owned()),
            names(&["skiff", "wren"]),
            Vec::new()
        ),
        "tern has space, so the rest carry skiff's going"
    );
    assert_eq!(
        past(&machines, &["skiff"]),
        (
            json!("as_is"),
            Some("tern".to_owned()),
            Vec::new(),
            names(&["skiff"])
        ),
        "with skiff passed tern is the first, and none left has space without it: \
         skiff is said passed all the same, so a reader knows why they stay"
    );
}
