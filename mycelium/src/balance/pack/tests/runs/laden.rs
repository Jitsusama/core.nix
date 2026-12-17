//! What a pack makes of the machines being emptied that hold work
//! still: each that says a heavy run in hand or holds a session is
//! named as laden, and while one of them doesn't say its figures no
//! machine is let go.
//!
//! Each case weighs four idle machines that fit on one fewer, heron
//! beside them being emptied, taking no runs and not saying how busy
//! its cores are.

use serde_json::{Value, json};

use super::super::machines::in_hand;
use super::super::unplaced::sentence;
use super::super::{Machine, NOW, Reading, Session, lacking, machine, now, read, silent};

mod weighed;

/// Four machines that cost money and take work with nothing taken,
/// which fit on one fewer, and `beside` them those a case adds.
fn four(beside: Vec<Machine>) -> Vec<Machine> {
    let mut all = vec![
        machine("osprey", 0, 0.0, 40, 3),
        machine("skiff", 0, 0.0, 40, 1),
        machine("tern", 0, 0.0, 40, 5),
        machine("wren", 0, 0.0, 40, 4),
    ];
    all.extend(beside);
    all
}

/// `machine` being emptied: it refuses work by the cordon's key, as
/// a taint that says never does.
fn emptied(mut machine: Machine) -> Machine {
    use crate::declared::{Effect, Taint};
    machine.declared.get_or_insert_with(Default::default).taints = vec![Taint {
        key: crate::placement::CORDONED.to_owned(),
        effect: Effect::Never,
        why: "being emptied".to_owned(),
    }];
    machine
}

/// A machine being emptied that takes no runs, saying no run in
/// hand and not how busy its cores are, its node counting `holds`
/// sessions there.
fn apart(name: &str, holds: u32) -> Machine {
    let mut apart = emptied(machine(name, 0, 0.0, 40, holds));
    apart.cpu.busy = None;
    apart
}

/// A session the mesh knows on `machine`, standing as `state` says.
fn session(machine: &str, state: &str) -> Session {
    let known = json!({
        "id": "a", "address": "a", "machine": machine, "groups": [], "state": state, "at": NOW,
    });
    serde_json::from_value(known).expect("a session")
}

/// The pack a reading of `machines` says, the mesh knowing
/// `sessions`.
fn pack(machines: &[Machine], sessions: &[Session]) -> Value {
    serde_json::to_value(read(machines, sessions, now())).expect("a reading")["pack"].clone()
}

/// The verdict of `machines` and which of them the pack names as
/// laden, the mesh knowing `sessions`.
fn said(machines: &[Machine], sessions: &[Session]) -> (Value, Option<Value>) {
    let pack = pack(machines, sessions);
    (pack["verdict"].clone(), pack.get("laden").cloned())
}

/// What a pack says where heron alone is laden and the rest would
/// fit on one fewer.
fn held_by_heron() -> (Value, Option<Value>) {
    (json!("as_is"), Some(json!(["heron"])))
}

#[test]
fn no_machine_is_let_go_while_one_that_refuses_work_has_a_run_in_hand() {
    assert_eq!(
        said(&four(vec![apart("heron", 0)]), &[]),
        (json!("one_fewer"), None),
        "one that refuses and holds nothing stops none going, and none is named"
    );
    let running = four(vec![in_hand(apart("heron", 0), 1, 0)]);
    assert_eq!(said(&running, &[]), held_by_heron(), "a run running there");
    let waiting = four(vec![in_hand(apart("heron", 0), 0, 1)]);
    assert_eq!(said(&waiting, &[]), held_by_heron(), "a run waiting there");
    let pack = pack(&running, &[]);
    assert_eq!(
        (pack.get("emptiest_first"), pack.get("fewer")),
        (None, None),
        "and none is named as one that could go: {pack}"
    );
}

#[test]
fn a_session_on_a_machine_that_refuses_work_lets_none_go_by_its_nodes_count_or_the_meshs() {
    let counted = four(vec![apart("heron", 1)]);
    assert_eq!(said(&counted, &[]), held_by_heron(), "its node counts one");
    let heron = four(vec![apart("heron", 0)]);
    for state in ["busy", "idle"] {
        assert_eq!(
            said(&heron, &[session("heron", state)]),
            held_by_heron(),
            "its node counts none and the mesh knows one {state} there"
        );
    }
    let free = (json!("one_fewer"), None);
    for state in ["ended", "unreachable"] {
        assert_eq!(
            said(&heron, &[session("heron", state)]),
            free,
            "a session {state} is none it holds"
        );
    }
    assert_eq!(
        said(&heron, &[session("osprey", "idle")]),
        free,
        "nor is one on a machine weighed"
    );
}

#[test]
fn only_a_machine_named_as_refusing_is_laden_and_one_more_is_said_beside_it() {
    let takes_runs = in_hand(lacking(machine("heron", 0, 0.0, 40, 2)), 1, 0);
    let weighed = pack(&four(vec![takes_runs]), &[]);
    assert_eq!(
        (
            weighed.get("refusing"),
            weighed.get("laden"),
            &weighed["machines"]
        ),
        (None, None, &json!(5)),
        "one that takes runs still is weighed, so what it holds is weighed with it"
    );
    let short = [
        machine("osprey", 60, 0.25, 100, 3),
        machine("skiff", 48, 0.25, 100, 3),
        apart("heron", 1),
    ];
    assert_eq!(
        said(&short, &[]),
        (json!("one_more"), Some(json!(["heron"]))),
        "two short of the cores kept free want one more as they would without heron"
    );
}

#[test]
fn one_fewer_isnt_said_of_a_part_while_a_machine_that_refuses_work_is_laden() {
    let kestrel = || silent(machine("kestrel", 0, 0.0, 40, 0));
    assert_eq!(
        said(&four(vec![kestrel(), apart("heron", 0)]), &[]),
        (json!("one_fewer"), None),
        "those that say fit on one fewer beside a silent one"
    );
    assert_eq!(
        said(&four(vec![kestrel(), apart("heron", 1)]), &[]),
        (Value::Null, Some(json!(["heron"]))),
        "with heron laden nothing is said of the part, and heron is named"
    );
}

#[test]
fn the_laden_are_named_in_order_where_every_machine_refuses_and_in_a_line_kept() {
    let machines = [
        apart("wren", 2),
        apart("heron", 0),
        in_hand(apart("kite", 0), 0, 2),
    ];
    let line = serde_json::to_value(read(&machines, &[], now())).expect("a reading");
    let pack = &line["pack"];
    assert_eq!(
        (&pack["refusing"], &pack["laden"], &pack["verdict"]),
        (
            &json!(["heron", "kite", "wren"]),
            &json!(["kite", "wren"]),
            &Value::Null
        ),
        "kite's two runs waiting and wren's two sessions, heron holding nothing"
    );
    let kept: Reading = serde_json::from_value(line.clone()).expect("a line kept with them");
    assert_eq!(
        serde_json::to_value(kept).expect("a reading"),
        line,
        "a line kept with them named reads back saying the same"
    );
}

#[test]
fn the_sentence_says_how_many_that_refuse_work_hold_work_and_names_them() {
    let one = sentence(&four(vec![apart("heron", 1)]));
    assert!(
        one.contains(
            "; 1 machine being emptied holds runs or sessions still and not each says its \
             figures, so no machine is let go: heron"
        ),
        "one is said as one: {one}"
    );
    let two = sentence(&four(vec![
        emptied(machine("heron", 0, 0.0, 40, 1)),
        in_hand(apart("kite", 0), 1, 0),
    ]));
    assert!(
        two.contains(
            "; 2 machines being emptied hold runs or sessions still and not each says its \
             figures, so no machine is let go: heron and kite"
        ),
        "two are counted and named, heron saying its figures and kite not: {two}"
    );
    let none = sentence(&four(vec![apart("heron", 0)]));
    assert!(
        !none.contains("runs or sessions still"),
        "nothing is said of one that holds nothing: {none}"
    );
}
