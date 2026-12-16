//! A machine out of reach for a look is weighed by the last it said,
//! so a node that starts again on a new build moves no verdict; past
//! what may be placed by, stopped, or said to have left, it isn't.

use serde_json::{Value, json};

use super::{Machine, Readiness, machine, now, pack, refusing};
use crate::balance::STALE_SECONDS;

/// `machine` with its link ended, the last it said measured `age`
/// seconds before now.
fn away(mut machine: Machine, age: i64) -> Machine {
    machine.state = Readiness::Unreachable;
    machine.measured_at = (now() - jiff::SignedDuration::from_secs(age)).to_string();
    machine
}

/// Four machines of ninety-six cores that cost money, osprey taking
/// `taken` of its own and skiff holding the fewest sessions, with
/// wren as `wren` makes it. All four weighed, they fit on one fewer
/// while forty-eight or fewer are taken and stay as they are to
/// ninety-six; three of them want one more past forty-eight.
fn four(taken: u32, wren: fn(Machine) -> Machine) -> Vec<Machine> {
    vec![
        machine("osprey", taken, 0.0, 40, 2),
        machine("skiff", 0, 0.0, 40, 1),
        machine("tern", 0, 0.0, 40, 2),
        wren(machine("wren", 0, 0.0, 40, 3)),
    ]
}

// A node that started again on a new build was out of reach for a
// look, its machine left the weighing, and a watch holding one fewer
// of the four began its count again at each such minute.
#[test]
fn a_machine_out_of_reach_for_a_look_is_weighed_by_the_last_it_said() {
    let ready = pack(&four(21, |wren| wren));
    let dipped = pack(&four(21, |wren| away(wren, 70)));
    assert_eq!(
        ready["verdict"],
        json!("one_fewer"),
        "the four fit on one fewer: {ready}"
    );
    assert_eq!(
        dipped, ready,
        "wren, last heard seventy seconds ago, is weighed as it was: the same machines, \
         sums, emptiest and verdict"
    );
}

// The three left said one more of themselves for that minute, which
// spared one fewer for the ten readings after.
#[test]
fn the_rest_say_no_verdict_of_their_own_while_one_is_out_of_reach_for_a_look() {
    let verdict = |wren: fn(Machine) -> Machine| pack(&four(60, wren))["verdict"].clone();
    assert_eq!(
        [verdict(|wren| wren), verdict(|wren| away(wren, 70))],
        [json!("as_is"), json!("as_is")],
        "sixty taken stay as they are on the four; the three others alone would ask \
         for one more, which a look with wren out of reach doesn't say"
    );
}

#[test]
fn the_last_it_said_weighs_no_longer_than_facts_may_be_placed_by() {
    let weighed = |wren: fn(Machine) -> Machine| pack(&four(21, wren))["weighed"].clone();
    assert_eq!(
        [
            weighed(|wren| away(wren, STALE_SECONDS)),
            weighed(|wren| away(wren, STALE_SECONDS + 1)),
        ],
        [
            json!(["osprey", "skiff", "tern", "wren"]),
            json!(["osprey", "skiff", "tern"]),
        ],
        "two and a half minutes is one look missed and wren is weighed still; a second \
         more and it is left out, as a machine gone for good is"
    );
}

#[test]
fn one_stopped_or_said_to_have_left_is_not_weighed_by_the_last_it_said() {
    let machines = |wren: fn(Machine) -> Machine| pack(&four(21, wren))["machines"].clone();
    let stopped = |mut wren: Machine| {
        wren.state = Readiness::Stopped;
        wren
    };
    let left = |wren: Machine| {
        let mut wren = away(wren, 70);
        wren.declared.as_mut().expect("declared").leaves_at = Some(now());
        wren
    };
    assert_eq!(
        [
            machines(|wren| away(wren, 70)),
            machines(stopped),
            machines(left),
        ],
        [json!(4), json!(3), json!(3)],
        "one out of reach for a look is weighed; one its way in says is stopped, or \
         its node says has left, takes no work however lately it spoke"
    );
}

#[test]
fn one_that_refuses_is_named_so_while_out_of_reach_for_a_look() {
    let said = pack(&four(21, |wren| away(refusing(wren), 70)));
    assert_eq!(
        (said["refusing"].clone(), said["weighed"].clone()),
        (json!(["wren"]), json!(["osprey", "skiff", "tern"])),
        "it is apart as it was while ready, named and not weighed: {said}"
    );
}

// A machine that places runs, out of reach for a look, said nothing
// held for that minute, and a watch read it as gone quiet.
#[test]
fn what_one_out_of_reach_for_a_look_holds_unplaced_is_summed_still() {
    let said_by = |age: i64| {
        let mut heron = away(machine("heron", 0, 0.0, 40, 0), age);
        heron.declared.as_mut().expect("declared").costs_money = false;
        let held = json!({
            "said_at": heron.measured_at, "runs": 2, "cores": 16, "longest_seconds": 30
        });
        heron.unplaced = serde_json::from_value(held).expect("what a machine holds unplaced");
        let mut machines = four(21, |wren| wren);
        machines.push(heron);
        pack(&machines)["unplaced"]["said_by"].clone()
    };
    assert_eq!(
        [70, STALE_SECONDS + 1].map(said_by),
        [json!(["heron"]), Value::Null],
        "what it said seventy seconds ago is summed and it is named; past what may be \
         placed by its word counts as none"
    );
}
