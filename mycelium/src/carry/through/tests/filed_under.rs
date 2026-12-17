//! Where a carry's hands look for what its sessions hand over: the
//! folder named for the machine as its node recorded it, the name
//! it goes by in the realm. A session's harness files its handover
//! under that name, and the node of the machine a carry goes to
//! reads it there, whatever the machine's system calls it.

use std::time::Duration;

use super::super::{Hands, Through};
use super::places_under;

/// The hypha the case carries.
const QUEST: &str = "QEST-20261216-AAAAAA";

// Hands that looked under the system's name would find no done file
// where the node goes by another, and wait their patience out on a
// session that had carried.
#[test]
fn a_carrys_hands_read_a_done_file_under_the_name_their_machines_node_recorded() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = places_under(dir.path());
    crate::place::record_machine(&places.state, "skiff").expect("its node records its name");
    let handover = places.scratch.join(QUEST).join("handover").join("skiff");
    std::fs::create_dir_all(&handover).expect("its handover");
    let done = r#"{"session": "0193-ab", "trees": []}"#;
    std::fs::write(handover.join("0193-ab.done.json"), done).expect("its done file");

    let socket = dir.path().join("work.sock");
    let mut hands = Through::new(socket, places, QUEST, Duration::ZERO);
    let read = hands
        .done()
        .map(|read| read.into_iter().map(|one| one.session).collect::<Vec<_>>());
    assert_eq!(
        read,
        Ok(vec!["0193-ab".to_owned()]),
        "the done file filed under skiff, as its node recorded the machine, is read"
    );
}
