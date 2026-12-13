//! The test of a node started again that can start no task to bring
//! a session back on, as one whose look runs inside no runtime: what
//! it would hand a task of its own it tells of instead, and says
//! which machine's node could start none.

use super::carry_failed::{carried_on, said_to};
use super::*;

// The session of a failed carry a stop left untold is brought back
// on a blocking task, since that waits on the session and on its
// holder. A look that can start none brings nothing back and tells
// whoever ordered the carry why, and whoever that is may stand on
// another machine, so the why names the machine. No runtime stands
// round this test, which is how the look finds none.
#[test]
fn a_look_that_can_start_no_task_tells_which_machines_node_brought_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    let said = jiff::Timestamp::now().to_string();
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "push", "said": said,
                         "why": "it failed", "asked": {"by": "Person"}});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept as a stopped node left it");
    skiff.settle_carries();
    let told = said_to(&skiff, "OSPREY");
    let [told] = told.as_slice() else {
        panic!("its orderer is told once: {told:?}");
    };
    let ends = " Nothing was started on tern, and HARBOR doesn't run again here, on skiff: \
                skiff's node could start no task to bring it back on.";
    assert!(
        told.text.ends_with(ends),
        "its orderer was told: {}; where it was to end: {ends}",
        told.text
    );
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
}
