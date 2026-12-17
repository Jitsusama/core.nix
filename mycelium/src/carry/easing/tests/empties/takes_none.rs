//! What the look of a machine told to empty says of a session where
//! its node may carry to no machine it hears of.
//!
//! A carry goes only to a machine that says what it is, and is the
//! person's own or a worker that says it takes carries and that the
//! node names to ease onto. Where no machine a node hears of is one,
//! no reading is why a session stays, so the look says that rule and
//! nothing of how full a machine is or how old its facts are. Each
//! case has skiff, told to empty, look at its one session, S1, which
//! nothing keeps; its node names osprey and tern to ease onto.

use serde_json::Value;

use super::{emptying_beside, first_look, stays, worker};
use crate::carry::ease::tests::cell;
use crate::facts::Machine;

/// What skiff, told to empty beside `others`, says of S1.
fn said_beside(others: &[Machine]) -> Value {
    let [skiff, _] = emptying_beside(worker("tern", 4.6));
    let realm: Vec<Machine> = std::iter::once(skiff)
        .chain(others.iter().cloned())
        .collect();
    let line = first_look(&realm, &[cell("s1")]);
    let said = line["empties"]
        .as_array()
        .expect("what it says of emptying");
    assert_eq!(said.len(), 1, "it says of S1, and of no other");
    said[0].clone()
}

/// What is said of S1 where skiff's node may carry to no machine.
fn by_the_rule() -> Value {
    stays(
        "s1",
        "skiff's node may carry to no machine it hears of: a carry goes only to one that \
         says what it is, and is the person's own or a worker that says it takes carries \
         and that this node names to ease onto",
    )
}

/// No machine skiff's node hears of would take a carry, each for a
/// cause of its own, and no reading is among them: the rule is said.
#[test]
fn a_session_stays_by_the_rule_of_who_takes_a_carry_where_no_machine_heard_of_would() {
    assert_eq!(said_beside(&[]), by_the_rule(), "skiff hears of no other");
    let mut takes_none = worker("tern", 4.6);
    takes_none
        .declared
        .as_mut()
        .expect("declared")
        .takes_carries = false;
    assert_eq!(
        said_beside(&[takes_none]),
        by_the_rule(),
        "tern, which the node names, says it takes no carries"
    );
    let mut says_nothing = worker("tern", 4.6);
    says_nothing.declared = None;
    assert_eq!(
        said_beside(&[says_nothing]),
        by_the_rule(),
        "tern, which the node names, doesn't say what it is"
    );
    assert_eq!(
        said_beside(&[worker("wren", 4.6), worker("heron", 4.6)]),
        by_the_rule(),
        "the node names neither wren nor heron"
    );
}

/// Tern would take a carry and is too full, so a reading is why:
/// wren, which would take none, doesn't turn that into the rule.
#[test]
fn a_named_worker_too_full_is_said_by_its_space_though_one_unnamed_stands_beside_it() {
    assert_eq!(
        said_beside(&[worker("wren", 4.6), worker("tern", 86.0)]),
        stays(
            "s1",
            "no machine skiff's node may carry to has space by facts fresh enough to place by",
        ),
        "tern, which the node names, is past its processor limit"
    );
}
