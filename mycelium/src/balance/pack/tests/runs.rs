//! Machines that take runs and no session, weighed among the others:
//! one that says a session there would lack a thing still takes
//! runs, so it is weighed and may go, while what a machine holding
//! sessions leaves lands only where a session may.

use serde_json::{Value, json};

use super::{Machine, lacking, machine, pack, pressed, refusing};

mod laden;

/// What `machines` say: how many are weighed, the verdict and the
/// emptiest of them.
fn said(machines: &[Machine]) -> (Value, Value, Value) {
    let pack = pack(machines);
    let emptiest = pack["emptiest"]["machine"].clone();
    (pack["machines"].clone(), pack["verdict"].clone(), emptiest)
}

/// Osprey and skiff take sessions, tern and wren runs alone, and no
/// core of the four is taken.
#[test]
fn a_machine_that_takes_runs_alone_is_weighed_and_goes_first_when_idle() {
    let pack = pack(&[
        machine("osprey", 0, 0.0, 40, 2),
        machine("skiff", 0, 0.0, 40, 3),
        lacking(machine("tern", 0, 0.0, 40, 0)),
        lacking(machine("wren", 0, 0.0, 40, 0)),
    ]);
    assert_eq!(
        (pack.get("refusing"), &pack["weighed"], &pack["verdict"]),
        (
            None,
            &json!(["osprey", "skiff", "tern", "wren"]),
            &json!("one_fewer")
        ),
        "runs still go there, so it is weighed with the others and named apart by none"
    );
    assert_eq!(
        (&pack["emptiest_first"], &pack["fewer"]),
        (&json!(["tern", "wren", "osprey", "skiff"]), &json!(2)),
        "holding no session each leads those that could go, and both may go together"
    );
}

/// `machine` declaring that it takes runs alone, under the key a
/// machine says so by, beside what `machine` declares already.
fn alone(mut machine: Machine) -> Machine {
    use crate::declared::{Effect, Taint};
    let declared = machine.declared.get_or_insert_with(Default::default);
    declared.taints.push(Taint {
        key: "runs-alone".to_owned(),
        effect: Effect::Never,
        why: "kept for runs by its own word".to_owned(),
    });
    machine
}

/// Osprey and skiff take sessions; tern declares that it takes runs
/// alone and wren says so beside what a session there would lack.
#[test]
fn a_machine_that_declares_it_takes_runs_alone_is_weighed_as_one_that_lacks() {
    let sessions = [
        machine("osprey", 0, 0.0, 40, 2),
        machine("skiff", 0, 0.0, 40, 3),
    ];
    let beside = |tern: Machine, wren: Machine| {
        let [osprey, skiff] = sessions.clone();
        pack(&[osprey, skiff, tern, wren])
    };
    let idle = |name: &str| machine(name, 0, 0.0, 40, 0);
    let said = beside(alone(idle("tern")), alone(lacking(idle("wren"))));
    assert_eq!(
        (said.get("refusing"), &said["weighed"], &said["verdict"]),
        (
            None,
            &json!(["osprey", "skiff", "tern", "wren"]),
            &json!("one_fewer")
        ),
        "runs go to each still, so both are weighed and neither is named apart"
    );
    assert_eq!(
        said["emptiest_first"],
        json!(["tern", "wren", "osprey", "skiff"]),
        "holding no session each leads those that could go"
    );
    let held = beside(alone(refusing(idle("tern"))), lacking(idle("wren")));
    assert_eq!(
        (&held["refusing"], &held["weighed"]),
        (&json!(["tern"]), &json!(["osprey", "skiff", "wren"])),
        "tern refuses by a key of its own too, so nothing goes there"
    );
}

/// Osprey, the emptiest, holds sessions, and skiff is the only
/// other that takes any.
#[test]
fn a_machine_holding_sessions_goes_only_where_one_that_takes_them_carries_it() {
    let beside = |skiff: Machine| {
        said(&[
            machine("osprey", 0, 0.0, 40, 1),
            skiff,
            lacking(machine("tern", 0, 0.0, 40, 5)),
            lacking(machine("wren", 0, 0.0, 40, 6)),
        ])
    };
    let goes = |verdict: &str| (json!(4), json!(verdict), json!("osprey"));
    assert_eq!(
        beside(machine("skiff", 0, 0.0, 40, 3)),
        goes("one_fewer"),
        "skiff has space and takes sessions, so osprey may go"
    );
    assert_eq!(
        beside(pressed(machine("skiff", 0, 0.0, 40, 3))),
        goes("as_is"),
        "the space tern and wren have is none for a session"
    );
    assert_eq!(
        beside(machine("skiff", 0, 0.0, 280, 3)),
        goes("as_is"),
        "nor is their memory: 320 GiB in use where sessions go don't fit in four \
         fifths of skiff's 384"
    );
}

/// One more is wanted for the sessions, whatever stands idle for
/// runs; and where none takes sessions the machines are weighed
/// among themselves.
#[test]
fn one_more_is_wanted_where_none_that_takes_sessions_has_space() {
    let runs = |name: &str| lacking(machine(name, 0, 0.0, 40, 0));
    assert_eq!(
        said(&[
            pressed(machine("osprey", 0, 0.0, 40, 2)),
            runs("tern"),
            runs("wren"),
        ]),
        (json!(3), json!("one_more"), json!("tern")),
        "osprey alone takes sessions and has no space, though two stand idle"
    );
    assert_eq!(
        said(&[runs("osprey"), runs("tern"), runs("wren")]),
        (json!(3), json!("one_fewer"), json!("osprey")),
        "three that take runs alone and stand idle fit on one fewer"
    );
}
