//! A carry's hands under a node that gave no answer of what it
//! guards: two machines are workers beside each other only where
//! each is given a worker's standing, which a reach gives only by a
//! network a node named or by the one the source names.

use super::super::both_work;
use crate::guarded::Guarded;
use crate::placement::tests::machine;

// A lead's rulings of 11 and 12 December 2026: a worker's standing is
// given, never held to, where two machines are read as workers
// beside each other, since that reading hands a quest over between
// them. Each machine here says that it always reaches `cove`, costs
// nothing and never leaves.
#[test]
fn two_machines_are_workers_beside_each_other_by_a_reach_only_where_a_node_named_its_network() {
    let tern = machine("tern", "linux", 60, &["cove"]);
    let wren = machine("wren", "linux", 60, &["cove"]);
    let both = |guarded: &Guarded| both_work(Some(&tern), Some(&wren), guarded);
    assert!(
        both(&Guarded::of(&["cove"])),
        "workers both to a node that named the network"
    );
    assert!(
        !both(&Guarded::of(&[])),
        "the person's own to a node that guards nothing"
    );
    assert!(
        !both(&Guarded::of_no_node()),
        "and given no standing by a reach where no node answered"
    );
}
