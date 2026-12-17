//! The hyphae a machine's node took up, read through the worker
//! socket by a session on it: answered as the node's own socket
//! answers them, of this machine's own node, to a hold that reads
//! the realm and no other. A session's harness has no other socket
//! to ask.

use super::*;
use crate::node::tests::taken_up::{SIX, marked};
use crate::share::exchange::Places;

/// A hypha tern began.
const TERNS: &str = "QEST-20261216-TERNS2";

/// `machine`, sharing hyphae, its state under `dir`, where its node
/// took up one hypha tern began.
fn took_up(mut machine: Shared<Memory>, dir: &Path) -> Shared<Memory> {
    let places = dir.join("places");
    let sharing = Places {
        quests: places.join("quests"),
        scratch: places.join("scratch"),
        home: places.join("home"),
        state: places.join("state"),
    };
    marked(&sharing.state, "tern", TERNS, "taken\n", SIX);
    machine.shares = Some(Arc::new(sharing));
    machine
}

// The owner's word: the worker socket answers
// the read of its own node, and relays it to no other.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_reads_the_hyphae_its_node_took_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = took_up(worker_machine(dir.path(), Some("\"fence\"")), dir.path());
    let mut first = client_of(&machine);
    let first = tokio::task::spawn_blocking(move || first.ask(&json!({"TakenUp": {}})))
        .await
        .expect("the first reader's run");
    let quests = json!({TERNS: {
        "began_on": "tern",
        "taken_up": "2026-12-16T18:00:00Z",
        "last_write": null,
        "named_by": [],
    }});
    assert_eq!(
        first.pointer("/Ok/TakenUp/quests"),
        Some(&quests),
        "as the node's own socket answers: {first}"
    );
    let mut reader = client_of(&machine);
    let read = tokio::task::spawn_blocking(move || {
        let builders = reader.ask(&json!("Builders"));
        (builders, reader.ask(&json!({"TakenUp": {}})))
    })
    .await
    .expect("the second reader's run");
    assert_eq!(read.0, json!({"Ok": {"Builders": []}}), "a read before it");
    assert_eq!(
        read.1.pointer("/Ok/TakenUp/quests"),
        Some(&quests),
        "and it is answered after another read on one connection: {}",
        read.1
    );
}

#[tokio::test]
async fn a_strict_hold_is_refused_the_hyphae_taken_up_as_it_is_the_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let strict = took_up(worker_machine(dir.path(), Some("\"strict\"")), dir.path());
    let why = refused(&strict, json!({"TakenUp": {}})).await;
    assert!(
        why.contains("runs in the strict fence"),
        "refused as any read of the realm is: {why}"
    );
}
