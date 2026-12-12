//! The tests of what a node says it guards. A process that judges a
//! machine apart from its node, as the end of a link the node didn't
//! start and a command do, asks the node which networks it was
//! started to guard, and the node answers with them as it was given
//! them.

use super::shown_alone::home_given;
use super::*;

/// Has `given` started to guard `networks`, in that order.
fn guards(given: &mut Given, networks: &[&str]) {
    let networks = networks.iter().map(|&one| one.to_owned()).collect();
    given.guards = Guarded::started_with(networks);
}

/// What skiff's node, started to guard `networks`, answers at its
/// socket to the line a client writes as `{"Guarded": {}}`.
async fn guarded_said(networks: &[&str]) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, _rooms) = home_given(dir.path(), &store, &[], &[], |given| {
        guards(given, networks);
    });
    skiff.answers("{\"Guarded\": {}}").await
}

// A lead's ruling of 11 December 2026: the node of whoever judges a
// machine says which networks are guarded, and the machine judged
// says only what it reaches. A process apart from the node has the
// word by this ask of its own node's socket.
#[tokio::test]
async fn a_node_says_the_networks_it_was_started_to_guard_in_the_order_given() {
    assert_eq!(
        guarded_said(&["moorage", "basin", "cove"]).await,
        json!({"Ok": {"Guarded": ["moorage", "basin", "cove"]}}),
        "as the node was given them, in that order and not sorted"
    );
}

#[tokio::test]
async fn a_node_started_to_guard_no_network_says_an_empty_list() {
    assert_eq!(
        guarded_said(&[]).await,
        json!({"Ok": {"Guarded": []}}),
        "an empty list, and no refusal"
    );
}
