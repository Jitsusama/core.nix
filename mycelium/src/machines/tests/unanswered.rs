//! The table of machines under a node that gave no answer of what
//! it guards: a machine is told as an agents' machine by what it declares
//! only where it is given a worker's standing, which a reach gives only by
//! a network a node named or by the one the source names.

use super::super::is_worker_machine;
use crate::guarded::Guarded;
use crate::placement::tests::machine;

// A lead's rulings of 11 and 12 December 2026: a worker's standing is
// given, never held to, where a machine is told as a room, since a
// room is counted in the net of rooms and left out of the person's
// own. The machine here says that it always reaches `cove`, costs
// nothing and never leaves.
#[test]
fn a_machine_is_told_as_a_worker_machine_by_a_reach_only_where_a_node_named_its_network() {
    let tern = machine("tern", "linux", 60, &["cove"]);
    assert!(
        is_worker_machine(&tern, &Guarded::of(&["cove"])),
        "a room to a node that named the network"
    );
    assert!(
        !is_worker_machine(&tern, &Guarded::of(&[])),
        "one of the person's own to a node that guards nothing"
    );
    assert!(
        !is_worker_machine(&tern, &Guarded::of_no_node()),
        "and given no standing by a reach where no node answered"
    );
}
