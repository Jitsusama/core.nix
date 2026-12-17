//! What runs held long ask where their placer says its list is
//! short of no machine: nothing, since a machine more would take
//! none of them.

use serde_json::json;

use super::{four, hub, listing, pack};

// Runs that named one machine, or waited on another run's end, were
// held past a quarter of an hour, and a reading said one more of
// the four though the placer's own list was short of none.
#[test]
fn runs_held_long_on_a_list_short_of_no_machine_ask_for_none() {
    let verdict = |short: u32| {
        let heron = listing(hub(34, 496, 1005, 0), "heron", short);
        pack(&four(21, vec![heron]))["verdict"].clone()
    };
    assert_eq!(
        [verdict(1), verdict(0)],
        [json!("one_more"), json!("as_is")],
        "a list short of one asks for one more once a run has waited so long, and a \
         list short of none asks for no machine"
    );
}
