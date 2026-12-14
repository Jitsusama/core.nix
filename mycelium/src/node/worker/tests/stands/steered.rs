//! A steer asked of a worker machine's own node for a session parked
//! there: the node wakes it through the wake file the presence it
//! keeps names, its hold's own, as it wakes one parked on any
//! machine, and leaves it asleep for a park dated no later than now.

use std::fs;

use serde_json::json;

use super::super::reads;
use super::rouse::{hold_of, parks_again};
use crate::node::worker::Holdings;
use crate::wire::{Response, Tell};

#[tokio::test]
async fn a_steer_asked_of_its_own_node_wakes_a_session_parked_on_a_worker_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = reads::worker_machine(dir.path(), None);
    // Named as a realm's folder of holds is, which a wake file a
    // presence names is taken as a holder's by.
    let realms = dir.path().join("work.held");
    fs::rename(&shared.held, &realms).expect("the folder of holds is named as a realm's");
    shared.held = realms;
    let holdings = Holdings::default();
    parks_again(&shared, &holdings).await;
    shared.read_sessions();
    let (_, wake, _) = hold_of(&shared);

    let before = json!({"act": "park", "at": "2020-01-01T00:00:00Z", "from": "OAR001"});
    let told = shared.steer(&Tell::to("3WRKR5", before)).await;
    assert!(
        matches!(told, Ok(Response::Steered { .. })),
        "a park dated before now is told: {told:?}"
    );
    assert!(!wake.exists(), "and wakes no session already parked");
    for steer in [
        json!({"act": "park", "at": "2999-01-01T00:00:00Z", "from": "OAR001"}),
        json!({"act": "pause", "from": "OAR001"}),
        json!({"act": "stop", "from": "OAR001"}),
        json!({"act": "resume", "from": "OAR001"}),
        json!({"text": "carry on", "from": "OAR001"}),
        json!({"act": "wake", "from": "OAR001"}),
    ] {
        let told = shared.steer(&Tell::to("3WRKR5", steer.clone())).await;
        assert!(
            matches!(told, Ok(Response::Steered { .. })),
            "{steer} is told: {told:?}"
        );
        assert!(
            wake.exists(),
            "{steer} wakes a session parked on a worker machine"
        );
        fs::remove_file(&wake).expect("the wake file is taken away");
    }
}
