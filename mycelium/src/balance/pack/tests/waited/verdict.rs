//! What a reading's verdict makes of the runs nodes turned away:
//! one fewer isn't said while any is said; one first turned away a
//! quarter of an hour ago asks a machine where no machine has space
//! for more, though a placer's list is short of none, and asks none
//! where one has; and the sentence says which.

use serde_json::json;

use super::super::{Machine, Session, machine, now, pack, pressed, read, verdict};
use super::{asked_at, osprey, saying, three};
use crate::balance::said;

/// Heron, where runs are asked, its node saying one run of eight
/// cores was first turned away `seconds` before now.
fn heron(seconds: i64) -> Machine {
    let since = now().as_second() - seconds;
    saying(asked_at("heron"), (1, 8, since, 0))
}

/// A machine that costs nothing and places runs, saying now that it
/// holds one run of eight cores a minute and that its placer's list
/// is short of no machine.
fn short_of_none() -> Machine {
    let mut crane = asked_at("crane");
    let held = json!({
        "said_at": now().to_string(), "runs": 1, "cores": 8, "longest_seconds": 60,
        "machines_short": 0
    });
    crane.unplaced = serde_json::from_value(held).expect("what a machine holds unplaced");
    crane
}

/// Four machines that cost money with nothing taken, which fit on
/// one fewer, and `beside` them the machines runs are asked at.
fn four(mut beside: Vec<Machine>) -> Vec<Machine> {
    beside.push(machine("wren", 0, 0.0, 40, 3));
    three(osprey(), beside)
}

/// Three machines that cost money, each under pressure, so none has
/// space for more, and `beside` them the machines runs are asked at.
fn shut(beside: Vec<Machine>) -> Vec<Machine> {
    let mut all: Vec<Machine> = (three(osprey(), Vec::new()).into_iter())
        .map(pressed)
        .collect();
    all.extend(beside);
    all
}

/// Three machines that cost money, forty of each one's cores busy,
/// so each has space and together they hold more than they may
/// fill, and `beside` them the machines runs are asked at.
fn busy(beside: Vec<Machine>) -> Vec<Machine> {
    let mut all: Vec<Machine> = ["osprey", "skiff", "tern"]
        .into_iter()
        .map(|name| machine(name, 40, 0.0, 40, 1))
        .collect();
    all.extend(beside);
    all
}

/// The sentence a reading of `machines` says of the pack, on one
/// line.
fn sentence(machines: &[Machine]) -> String {
    let no_sessions: [Session; 0] = [];
    let drawn = said(&read(machines, &no_sessions, now()), "a realm", 4000, false);
    drawn.split_whitespace().collect::<Vec<_>>().join(" ")
}

// A run a node turned away half a minute ago found no machine to
// take it, so none is let go, though the four are idle.
#[test]
fn one_fewer_is_not_said_while_a_node_says_a_run_waited() {
    let idle = four(vec![asked_at("heron")]);
    assert_eq!(verdict(&idle), json!("one_fewer"), "the four idle");
    assert_eq!(
        verdict(&four(vec![heron(30)])),
        json!("as_is"),
        "none goes while a run is turned away"
    );
}

// The placer's list is short of none, so one more asks for none,
// until a run a node turned away has gone a quarter of an hour with
// no machine that has space: then it asks for one.
#[test]
fn a_run_turned_away_a_quarter_hour_asks_a_machine_where_none_has_space() {
    let more = |seconds: i64| {
        let said = pack(&shut(vec![heron(seconds), short_of_none()]));
        (said["verdict"].clone(), said["more"].clone())
    };
    assert_eq!(more(899), (json!("one_more"), json!(0)), "a second under");
    assert_eq!(more(900), (json!("one_more"), json!(1)), "a quarter hour");
}

// Where a machine has space the run was a placer's to place, and a
// machine more would sit beside it idle: none is asked for.
#[test]
fn a_long_wait_asks_no_machine_while_one_has_space() {
    let said = pack(&busy(vec![heron(900), short_of_none()]));
    assert_eq!(
        (&said["verdict"], &said["more"]),
        (&json!("one_more"), &json!(0)),
        "one more by the cores taken, and none asked: {said}"
    );
}

#[test]
fn the_sentence_says_the_runs_turned_away_keep_every_machine() {
    let line = sentence(&four(vec![heron(30)]));
    assert!(
        line.contains(
            "; 1 run was turned away by its node for want of cores or memory, first 30 s \
             ago, so no machine is let go"
        ),
        "how many, since when, and what follows: {line}"
    );
    let none = sentence(&four(vec![asked_at("heron")]));
    assert!(!none.contains("turned away"), "nothing where none: {none}");
}

#[test]
fn the_sentence_says_a_machine_is_asked_for_where_none_has_space() {
    let heron = saying(asked_at("heron"), (3, 24, now().as_second() - 960, 1));
    let line = sentence(&shut(vec![heron, short_of_none()]));
    assert!(
        line.contains(
            "; 3 runs were turned away by their nodes for want of cores or memory, the \
             first 960 s ago, and no machine has room, so that asks for one"
        ),
        "why one is asked for though the list is short of none: {line}"
    );
}

#[test]
fn the_sentence_says_a_long_wait_is_a_placers_where_machines_have_space() {
    let line = sentence(&busy(vec![heron(900), short_of_none()]));
    assert!(
        line.contains(
            "first 900 s ago, though 3 machines have room, so that asks for none: a \
             placer's to mend"
        ),
        "why none is asked for: {line}"
    );
}
