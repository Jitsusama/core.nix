//! The two questions at each judge that may be handed no answer.
//!
//! A lead's rulings of 11 and 12 December 2026: a machine that says
//! a reach is held to a worker's rules where its judge's node gave
//! no answer, and given a worker's standing only where that node
//! named the network or the source names it. A judge in a node's own process is handed the
//! node's own word, which always answers, and asks one question; a
//! judge that a command or the end of a link another machine dialled
//! may reach keeps the two, and each has a case here, in `waits.rs`,
//! in `sprouts.rs` or beside its own code where that is private,
//! that fails where its question is moved to the other. The end of
//! a link takes a machine held and not given as held by its reach,
//! which its own cases hold. Every machine here says that it always
//! reaches `cove`, costs nothing and never leaves, so it is a worker
//! by its reach or not at all.

use crate::facts::Machine;
use crate::guarded::Guarded;
use crate::placement::tests::{machine, needing};
use crate::placement::{self, Loads, Need, Placement, Weights, Work};

/// What a judge whose node gave no answer holds.
const fn unanswered() -> Guarded {
    Guarded::of_no_node()
}

/// What a judge whose node answered that it guards `cove` holds.
fn cove_named() -> Guarded {
    Guarded::of(&["cove"])
}

/// What a judge whose node answered that it guards nothing holds.
fn none_named() -> Guarded {
    Guarded::of(&[])
}

/// A machine of the person's own that always reaches `cove`.
fn reaching_cove(name: &str) -> Machine {
    machine(name, "linux", 60, &["cove"])
}

/// Where `work` is placed among `machines` by a judge that holds
/// `guarded`, half a minute after they said their room.
fn placed(work: &Work, machines: &[Machine], guarded: &Guarded) -> Placement {
    let now: jiff::Timestamp = "2026-10-29T06:00:30Z".parse().expect("a time");
    let (loads, weights) = (Loads::new(), Weights::STARTING);
    placement::decide_as(work, machines, &loads, &[], now, &weights, guarded).placement
}

/// The machine `placement` names, if it placed the work.
fn on(placement: &Placement) -> Option<&str> {
    match placement {
        Placement::Placed { machine, .. } => Some(machine),
        _ => None,
    }
}

// Held: a machine that says a reach takes only work that names it
// where no node answered, as a worker does, and work asked on it
// stays there.
#[test]
fn placement_holds_a_machine_that_says_a_reach_to_a_workers_rules_where_no_node_answered() {
    let tern = reaching_cove("tern");
    let realm = [tern.clone()];
    let plain = needing(Vec::new());
    assert_eq!(
        on(&placed(&plain, &realm, &none_named())),
        Some("tern"),
        "one of the person's own to a node that guards nothing"
    );
    assert_eq!(
        on(&placed(&plain, &realm, &unanswered())),
        None,
        "held as a worker where no node answered, so work that names none goes nowhere"
    );
    assert_eq!(
        placement::asked_on(&plain, &tern, &realm, &none_named()),
        plain,
        "work asked on it is placed as asked where the node guards nothing"
    );
    assert_eq!(
        placement::asked_on(&plain, &tern, &realm, &unanswered()).needs,
        [Need::Machine("tern".to_owned())],
        "and stays on it where no node answered"
    );
}

// Given: a network names a worker, and a need for a machine by name
// lifts the pin of work asked on a worker, only where that machine
// is given a worker's standing, which no reach but that of the one
// network the source names gives where no node answered.
#[test]
fn placement_gives_no_workers_standing_by_a_reach_no_node_named_where_no_node_answered() {
    let (tern, wren) = (reaching_cove("tern"), reaching_cove("wren"));
    let needs_cove = needing(vec![Need::Reach("cove".to_owned())]);
    let realm = [tern.clone()];
    assert_eq!(
        on(&placed(&needs_cove, &realm, &cove_named())),
        Some("tern"),
        "a network its node named is a worker's alone, so work needing it names that worker"
    );
    assert_eq!(
        on(&placed(&needs_cove, &realm, &unanswered())),
        None,
        "where no node answered the network names no worker, and the machine is held as one"
    );
    let realm = [tern.clone(), wren];
    let needs_wren = needing(vec![Need::Machine("wren".to_owned())]);
    assert_eq!(
        placement::asked_on(&needs_wren, &tern, &realm, &cove_named()),
        needs_wren,
        "work asked on a worker that names another worker leaves for it"
    );
    assert_eq!(
        placement::asked_on(&needs_wren, &tern, &realm, &unanswered()).needs,
        [
            Need::Machine("wren".to_owned()),
            Need::Machine("tern".to_owned())
        ],
        "and is pinned where no node answered, since the machine it names is given no standing: \
         it then names both and no machine is both"
    );
}

// Our councils 000016 and 000017: a command whose one ask read no
// answer judged every machine that says a reach as held and said
// nothing, so a carry refused and a replay's count had no cause to
// read. It says one line to whoever ran it, which ends by what to
// do, and none where its node answered, whatever the answer.
#[test]
fn a_command_whose_ask_read_no_answer_says_so_once_to_whoever_ran_it() {
    let told = || crate::lines::written().len();
    let before = told();
    let answered = Guarded::asked(|_| Some(crate::wire::Response::Guarded(Vec::new())));
    assert_eq!(
        (answered, told()),
        (none_named(), before),
        "an answer that names none is an answer, and nothing is said of it"
    );
    let read = Guarded::asked(|_| None);
    let said = crate::lines::written().split_off(before);
    let line = "mycelium: no answer was read from this machine's node of the networks it guards, \
                so a machine that says a reach is held to a worker's rules wherever this \
                command judges one, and given a worker's standing by that reach only where \
                it is the one network the source names; what the command refuses for that \
                may be asked again once that node answers, and where none comes ask whoever \
                started that node\n";
    assert_eq!(
        (read, said),
        (unanswered(), vec![line.as_bytes().to_vec()]),
        "no answer is said once, whole, in one write"
    );
}
