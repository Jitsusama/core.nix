//! How a hold a sprout is asked from stood is the node's word
//! alone: a session that says it of itself is refused.

use super::*;

// How a hold stood is the node's word alone: a session that says it
// of itself is refused, as it is any word the socket doesn't take.
#[tokio::test]
async fn a_sprout_that_says_how_its_own_hold_stood_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, given) = sprouting(dir.path(), &socket, None);
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    for (word, said) in [
        ("asked_of", json!({"address": "7WRKR1", "joined": 1})),
        ("joined", json!(1)),
        ("unjoined_since", json!("2026-12-11T15:38:00Z")),
        (
            "asked",
            json!({"by": "person", "at": 1, "words": "c0".repeat(32)}),
        ),
    ] {
        let mut sprout = json!({"Sprout": {"words": ["Review the change"]}});
        sprout["Sprout"][word] = said;
        refused_saying(&asks(&worker, sprout).await, word);
    }
    assert!(!given.exists(), "and nothing was started");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
