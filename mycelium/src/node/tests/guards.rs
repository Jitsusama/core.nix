//! The tests of what a node says it guards, and of its own judging
//! by it. A process that judges a machine apart from its node, as
//! the end of a link the node didn't start and a command do, asks
//! the node which networks it was started to guard, and the node
//! answers with them as it was given them.

use super::makers::{Keeps, MAKER, a_room, declaring_none, relayed_as};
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

// The second step of that ruling: a start line may say a network
// more than once, as one put together from two lists does, and the
// node's word holds it once, where it was first given.
#[tokio::test]
async fn a_node_given_a_network_twice_says_it_once_where_it_was_first_given() {
    assert_eq!(
        guarded_said(&["moorage", "basin", "moorage", "cove", "basin"]).await,
        json!({"Ok": {"Guarded": ["moorage", "basin", "cove"]}}),
        "each once, in the order each was first given"
    );
}

// Our council 000009, 12 December 2026: a worker's standing is given
// as well as held to, and no case handed a judge above the leaf a
// network its node named. A machine that keeps which one made it
// takes that maker's relay as the person's only where what it
// declares reads as a worker's. Here it declares that it always
// reaches `moorage` and nothing else of a worker, so it is one only
// to a node started to guard `moorage`, here after `cove`: that node
// begins the start in its agent fence, as the person's, and a node
// started to guard another network, or none, begins it strict, as
// an agent's. Not run here: the other places a worker's standing
// opens something.
#[tokio::test]
async fn a_node_started_to_guard_a_network_gives_a_machine_that_reaches_it_a_workers_standing() {
    for (networks, begins) in [
        (&["cove", "moorage"][..], "FENCED=fence"),
        (&["cove"][..], "FENCED=strict"),
        (&[][..], "FENCED=strict"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut link, fenced) = a_room(dir.path(), Keeps::AsNoWorker, false);
        let said = fs::read(&link.declared).expect("it declares");
        let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
        said["reach"] = json!(["remote", "moorage"]);
        fs::write(&link.declared, serde_json::to_vec(&said).expect("JSON"))
            .expect("this machine's declaration is written");
        link.guarded = Arc::new(Guarded::of(networks));
        let start = declaring_none(&fenced);
        assert_eq!(
            relayed_as(&link, dir.path(), (MAKER, true, true), start).await,
            Ok(begins),
            "its maker's relay, on a node started to guard {networks:?}"
        );
    }
}
