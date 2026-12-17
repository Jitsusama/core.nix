//! What a pack makes of a machine being emptied that says its
//! figures: its work is weighed as landing on the rest, its cores,
//! its memory and its sessions, and one fewer is said only where
//! they carry it. One that refuses by another key keeps what it
//! holds and changes nothing.

use serde_json::{Value, json};

use super::super::super::machines::in_hand;
use super::super::super::unplaced::sentence;
use super::super::super::{Machine, Reading, lacking, machine, now, read, refusing};
use super::{emptied, four, pack};

/// The verdict of `machines`, how many could go together, which the
/// pack names as laden and the cores it says are taken on them.
fn weighed(machines: &[Machine]) -> [Value; 4] {
    let pack = pack(machines, &[]);
    ["verdict", "fewer", "laden", "laden_cores"].map(|part| pack[part].clone())
}

/// Osprey with `taken` of its cores taken beside three idle, and
/// `beside` them those a case adds.
fn osprey_taking(taken: u32, beside: Vec<Machine>) -> Vec<Machine> {
    let mut all = four(beside);
    all[0] = machine("osprey", taken, 0.0, 40, 3);
    all
}

#[test]
fn a_machine_being_emptied_with_forty_cores_taken_makes_the_rest_carry_forty_more() {
    let heron = || emptied(machine("heron", 40, 0.0, 40, 1));
    assert_eq!(
        weighed(&four(Vec::new())),
        [json!("one_fewer"), json!(2), Value::Null, Value::Null],
        "four idle carry their work on two"
    );
    let line = serde_json::to_value(read(&four(vec![heron()]), &[], now())).expect("a reading");
    assert_eq!(
        weighed(&four(vec![heron()])),
        [json!("one_fewer"), json!(1), json!(["heron"]), json!(40.0)],
        "with heron's forty to land, one may go and not two: {}",
        line["pack"]
    );
    let kept: Reading = serde_json::from_value(line.clone()).expect("a line kept with them");
    assert_eq!(
        serde_json::to_value(kept).expect("a reading"),
        line,
        "a line kept with its cores reads back saying the same"
    );
    assert_eq!(
        weighed(&osprey_taking(10, Vec::new()))[0],
        json!("one_fewer"),
        "ten cores taken among four fit on three"
    );
    assert_eq!(
        weighed(&osprey_taking(10, vec![heron()])),
        [json!("as_is"), Value::Null, json!(["heron"]), json!(40.0)],
        "ten and heron's forty are more than three may fill, so none goes"
    );
}

#[test]
fn a_machine_that_refuses_by_another_key_and_holds_work_changes_nothing() {
    use crate::declared::{Effect, Taint};
    let mut stepping = in_hand(refusing(machine("heron", 80, 0.0, 40, 2)), 18, 4);
    let taints = &mut stepping.declared.as_mut().expect("what it declares").taints;
    taints.push(Taint {
        key: crate::placement::CORDONED.to_owned(),
        effect: Effect::PreferNot,
        why: "kept quiet".to_owned(),
    });
    let mut beside = pack(&osprey_taking(10, vec![stepping]), &[]);
    let parts = beside.as_object_mut().expect("a pack");
    assert_eq!(
        parts.remove("refusing"),
        Some(json!(["heron"])),
        "it is named as refusing"
    );
    assert_eq!(
        beside,
        pack(&osprey_taking(10, Vec::new()), &[]),
        "and but for that the pack reads as it does without heron, whose cordon only \
         prefers not: none laden, heron not weighed and never one that could go"
    );
    assert_eq!(
        beside["verdict"],
        json!("one_fewer"),
        "so one fewer is said though heron holds runs and sessions"
    );
}

#[test]
fn the_memory_in_use_on_a_machine_being_emptied_is_carried_by_the_rest() {
    let heavy = |beside: Vec<Machine>| {
        let four = ["osprey", "skiff", "tern", "wren"].map(|name| machine(name, 0, 0.0, 200, 1));
        let mut all = four.to_vec();
        all.extend(beside);
        all
    };
    let heron = |used: u64| in_hand(emptied(machine("heron", 0, 0.0, used, 0)), 1, 0);
    assert_eq!(
        weighed(&heavy(vec![heron(40)]))[..3],
        [json!("one_fewer"), json!(1), json!(["heron"])],
        "the memory of four and heron's forty fits in the share three may use"
    );
    assert_eq!(
        weighed(&heavy(vec![heron(150)]))[..3],
        [json!("as_is"), Value::Null, json!(["heron"])],
        "with heron's run using more it doesn't, so none goes"
    );
}

#[test]
fn a_session_on_a_machine_being_emptied_lands_only_where_a_session_may() {
    let beside = |heron: Machine| {
        vec![
            machine("osprey", 0, 0.0, 250, 2),
            machine("skiff", 0, 0.0, 250, 3),
            lacking(machine("tern", 0, 0.0, 40, 0)),
            lacking(machine("wren", 0, 0.0, 40, 0)),
            heron,
        ]
    };
    let runs_alone = in_hand(emptied(machine("heron", 0, 0.0, 150, 0)), 1, 0);
    assert_eq!(
        weighed(&beside(runs_alone))[..3],
        [json!("one_fewer"), json!(1), json!(["heron"])],
        "a run heron holds lands on any of the rest, whose memory holds it"
    );
    let holding = emptied(machine("heron", 0, 0.0, 150, 1));
    assert_eq!(
        weighed(&beside(holding))[..3],
        [json!("as_is"), Value::Null, json!(["heron"])],
        "its session lands only on osprey or skiff, whose share of memory is short"
    );
}

#[test]
fn the_sentence_says_the_cores_weighed_and_holds_its_count_to_its_nouns() {
    let heron = || emptied(machine("heron", 40, 0.0, 40, 1));
    let one = sentence(&four(vec![heron()]));
    assert!(
        one.contains(
            "; 1 machine being emptied holds runs or sessions still, its 40 cores of work \
             weighed as landing on the rest: heron"
        ),
        "one is said as one, with its cores: {one}"
    );
    let kite = in_hand(emptied(machine("kite", 0, 0.0, 40, 0)), 1, 0);
    let two = sentence(&four(vec![heron(), kite]));
    assert!(
        two.contains(
            "; 2 machines being emptied hold runs or sessions still, their 41 cores of work \
             weighed as landing on the rest: heron and kite"
        ),
        "two are counted and named, heron's forty and the core of kite's run summed: {two}"
    );
}
