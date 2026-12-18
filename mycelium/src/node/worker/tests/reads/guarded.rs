//! The networks a worker's node guards, read through the worker socket by a
//! session on it: answered as the node's own socket answers them, to a hold
//! that reads the realm and no other. A session's command judges a machine
//! by them, and has no other socket to ask.

use super::*;
use crate::guarded::Guards;

/// `machine`, its node started to guard `moorage` and `basin`.
fn guarding(mut machine: Shared<Memory>) -> Shared<Memory> {
    machine.guarded = Arc::new(Guards::of(&["moorage", "basin"]));
    machine
}

// A lead's ruling of 11 December 2026, its second term: the ask is
// answered on a room's worker socket too, since a seat's commands
// judge as a command beside the node does.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_reads_the_networks_its_node_guards() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = guarding(worker_machine(dir.path(), Some("\"fence\"")));
    let mut reader = client_of(&machine);
    let read = tokio::task::spawn_blocking(move || {
        // As a command's one ask opens a connection, and again after
        // another read on the one connection, as any read is.
        let first = reader.ask(&json!({"Guarded": {}}));
        let builders = reader.ask(&json!("Builders"));
        (first, builders, reader.ask(&json!({"Guarded": {}})))
    })
    .await
    .expect("the reader's run");
    let said = json!({"Ok": {"Guarded": ["moorage", "basin"]}});
    assert_eq!(
        read.0, said,
        "as the node's own socket answers, in its order"
    );
    assert_eq!(read.1, json!({"Ok": {"Builders": []}}), "a read between");
    assert_eq!(read.2, said, "and again after another read");
}

#[tokio::test]
async fn a_strict_hold_is_refused_the_networks_as_it_is_the_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let strict = guarding(worker_machine(dir.path(), Some("\"strict\"")));
    let why = refused(&strict, json!({"Guarded": {}})).await;
    assert!(
        why.contains("runs in the strict fence"),
        "refused as any read of the realm is: {why}"
    );
}

// The holds a cell started on other machines are a node's word to
// the end of a link, asked at the node's own socket. A session on a
// worker machine has the worker socket alone, which knows no such
// ask: it is refused there as any word that socket doesn't know is,
// and nothing of the node's book is said.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_is_refused_the_holds_a_cell_started_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let mut reader = client_of(&machine);
    let refused =
        tokio::task::spawn_blocking(move || reader.ask(&json!({"StartedOn": ["4UHC5Q"]})))
            .await
            .expect("the reader's run");
    assert!(
        refused["Err"]
            .as_str()
            .is_some_and(|why| why.starts_with("not an ask of the worker socket")),
        "wanted the ask refused as none the worker socket knows: {refused}"
    );
}
