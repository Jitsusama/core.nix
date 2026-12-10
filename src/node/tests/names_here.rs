//! A presence that names the machine reading it, as the node lists
//! it. A link carries what another machine says of its sessions, so
//! the hold, the starter and the holder's count such a presence's
//! body says are no machine's word of it: the node lists it held by
//! nobody, started by nobody and counted by nobody, where one that
//! names another machine is listed as its link wrote it.

use super::*;

/// A presence as a link writes one it carried: held, started by
/// HARBOR and joined by no terminal, as its body says.
fn carried(session: &str, address: &str) -> Value {
    json!({"session": session, "addresses": [address], "groups": [],
           "busy": false, "state": "idle",
           "at": jiff::Timestamp::now().to_string(),
           "heldAs": "5e551011", "startedByAs": "HARBOR", "joinedAs": {"joined": 0}})
}

/// What the node lists of `session`: its machine, its hold, its
/// starter and how many terminals are joined to it.
fn listed_of(
    node: &Shared<Memory>,
    session: &str,
) -> (String, Option<String>, Option<String>, Option<u32>) {
    let found = (node.lock().state.sessions().into_iter())
        .find(|one| one.id == session)
        .expect("the session is listed");
    (found.machine, found.held, found.started_by, found.joined)
}

// Read through the store and the node's own listing, where the harm
// was: a presence standing under skiff's own name on skiff claimed
// the hold its body named, and with it that hold's starter.
#[tokio::test]
async fn a_node_lists_no_hold_starter_or_count_of_a_presence_naming_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [("s-kelp", "KELP01", json!({}), true)];
    let (skiff, store) = skiff_woven(dir.path(), &present);
    store.start_elsewhere("s-reed", "skiff", carried("s-reed", "REED01"));
    store.start_elsewhere("s-wren", "tern", carried("s-wren", "WREN01"));
    skiff.read_sessions();
    assert_eq!(
        listed_of(&skiff, "s-reed"),
        ("skiff".to_owned(), None, None, None),
        "one naming skiff says none of the three on skiff"
    );
    assert_eq!(
        listed_of(&skiff, "s-wren"),
        (
            "tern".to_owned(),
            Some("5e551011".to_owned()),
            Some("HARBOR".to_owned()),
            Some(0)
        ),
        "and tern's is listed as its link wrote it"
    );
}
