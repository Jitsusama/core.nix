//! A session's share of a quest asked of a node that shares no quests:
//! refused by what that node knows, which is that it shares none.

use serde_json::json;

use super::*;

// A node that shares no quests keeps no record of which machine made
// it and looks for none, so its refusal says that it shares none and
// nothing of a maker it never read.
#[tokio::test]
async fn a_sessions_share_asked_of_a_node_that_shares_no_quests_says_that_it_shares_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(P4242));
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let said = tokio::task::spawn_blocking(move || {
        let mut session = Client::connect(&worker);
        session.ask(&json!({"ShareOwn": {"quest": "QEST-20261210-MADE01"}}))
    })
    .await
    .expect("the seat's ask");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
    let told = "skiff's node shares no hyphae, so no ask through its worker socket shares one \
        here: tell your orchestrator, as a finding, that skiff's node shares no hyphae";
    assert_eq!(said, json!({"Err": told}), "what it knows, and no maker");
}
