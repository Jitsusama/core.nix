//! What a reading's pack says of the runs nodes turned away for want
//! of cores or memory: summed over each machine counted that says
//! them, weighed or not, since the oldest, one out of reach for a
//! look by the last it said; none from a machine stopped or whose
//! facts are stale; left out where none waits; and read by no
//! verdict.

use serde_json::json;

use super::{Machine, machine, now, pack};
use crate::balance::STALE_SECONDS;
use crate::facts::Readiness;

/// A second of 2026 the cases count from.
const THEN: i64 = 1_797_454_000;

/// `machine`, its node saying `runs` runs of `cores` cores waited
/// since `since`, `for_memory` of them for memory.
fn saying(mut machine: Machine, (runs, cores, since, for_memory): (u32, u32, i64, u32)) -> Machine {
    let said = json!({"runs": runs, "cores": cores, "since": since, "for_memory": for_memory});
    machine.waited = serde_json::from_value(said).expect("what a node says waited");
    machine
}

/// A machine that costs nothing, as the one a person works at, where
/// runs are asked.
fn asked_at(name: &str) -> Machine {
    let mut home = machine(name, 0, 0.0, 40, 0);
    home.declared
        .get_or_insert_with(Default::default)
        .costs_money = false;
    home
}

/// Three machines that cost money with nothing taken, osprey first,
/// and `beside` them the machines runs are asked at.
fn three(osprey: Machine, beside: Vec<Machine>) -> Vec<Machine> {
    let mut three = vec![
        osprey,
        machine("skiff", 0, 0.0, 40, 1),
        machine("tern", 0, 0.0, 40, 1),
    ];
    three.extend(beside);
    three
}

/// Osprey, saying no run waited.
fn osprey() -> Machine {
    machine("osprey", 0, 0.0, 40, 1)
}

// What each ready machine says is summed, the node a run was asked
// of costing money or not, and the second is the oldest's. Where no
// machine says a run waited the pack says nothing of it.
#[test]
fn a_pack_sums_what_each_ready_machine_says_waited_weighed_or_not() {
    let heron = saying(asked_at("heron"), (2, 16, THEN + 40, 0));
    let machines = three(saying(osprey(), (1, 8, THEN, 1)), vec![heron]);
    assert_eq!(
        pack(&machines)["waited"],
        json!({"runs": 3, "cores": 24, "since": THEN, "for_memory": 1}),
        "heron's two and osprey's one, since osprey's"
    );
    let none = pack(&three(osprey(), vec![asked_at("heron")]));
    assert!(none.get("waited").is_none(), "left out: {none}");
}

// None turned away for memory is left out of the sum as it is of a
// machine's word.
#[test]
fn a_sum_with_none_for_memory_says_nothing_of_memory() {
    let heron = saying(asked_at("heron"), (2, 16, THEN, 0));
    assert_eq!(
        pack(&three(osprey(), vec![heron]))["waited"],
        json!({"runs": 2, "cores": 16, "since": THEN})
    );
}

// A machine stopped, and one whose facts are older than may be
// placed by, say runs that by their own count wait no more: each
// counts as none. One out of reach whose facts are fresh is summed
// by the last it said, so the sum doesn't dip while a node starts
// again.
#[test]
fn a_machine_stopped_or_stale_counts_as_none_and_one_out_of_reach_by_its_last_word() {
    let mut stopped = saying(asked_at("heron"), (2, 16, THEN, 0));
    stopped.state = Readiness::Stopped;
    let mut stale = saying(asked_at("wren"), (4, 32, THEN, 0));
    let long_ago = now() - jiff::SignedDuration::from_secs(STALE_SECONDS + 1);
    stale.measured_at = long_ago.to_string();
    let mut away = saying(asked_at("kestrel"), (1, 4, THEN + 5, 0));
    away.state = Readiness::Unreachable;
    let all = vec![stopped.clone(), stale.clone(), away];
    assert_eq!(
        pack(&three(osprey(), all))["waited"],
        json!({"runs": 1, "cores": 4, "since": THEN + 5}),
        "kestrel's alone, by the last it said"
    );
    let none = pack(&three(osprey(), vec![stopped, stale]));
    assert!(none.get("waited").is_none(), "none that counts: {none}");
}

// No verdict reads it: the three say what they say with it and
// without, and nothing is asked for by it.
#[test]
fn runs_that_waited_move_no_verdict() {
    let without = pack(&three(osprey(), vec![asked_at("heron")]));
    let heron = saying(asked_at("heron"), (40, 640, THEN, 3));
    let mut with = pack(&three(osprey(), vec![heron]));
    let said = with.as_object_mut().expect("a pack").remove("waited");
    assert_eq!(
        said,
        Some(json!({"runs": 40, "cores": 640, "since": THEN, "for_memory": 3}))
    );
    assert_eq!(with, without, "all else as it was");
}
