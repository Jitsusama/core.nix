//! The tests of what a session told to carry is told of the bulk
//! road: that the node which tells it sends the parts of its scratch
//! to the machine it goes to. The node says so only where that
//! machine declares that it takes a bulk stream and a way this node
//! keeps to it carries one, and it is only ever the node's own word:
//! nothing whoever asks the carry said of it is written.

use super::bulk_sent::line_to;
use super::*;
use crate::link::dial::bulk::Unborne;

/// `machine` as it says, in the word that crosses the wire, that its
/// node takes a bulk stream.
fn taking_bulk(mut machine: facts::Machine) -> facts::Machine {
    let said = machine.declared.take().unwrap_or_default();
    let mut said = serde_json::to_value(said).expect("what it declares is written");
    said["takes_bulk"] = json!(true);
    machine.declared = Some(serde_json::from_value(said).expect("and read again"));
    machine
}

/// What the one steer HARBOR was told says of the bulk road, once a
/// node on skiff whose socket is `socket` carried it to tern to ease
/// itself, tern being `tern` and `way` the way skiff keeps to it,
/// where it keeps one.
async fn told_of_bulk(
    socket: &Path,
    tern: facts::Machine,
    way: Option<Result<(), Unborne>>,
) -> Vec<Value> {
    let shared = easing_skiff(socket, &["remote"]).await;
    shared
        .store
        .put_machine(&tern)
        .expect("what tern said is kept");
    let _way = way.map(|carries| shared.run.ways.keeping(line_to("tern", carries)));
    assert_eq!(
        shared
            .carry_to_ease(&chose("s-harbour", "tern"), None)
            .await,
        Ok(()),
        "the carry is made"
    );
    held_in(&inboxes(socket).join("HARBOR"))
        .iter()
        .map(|steer| steer["bulk"].clone())
        .collect()
}

// The harness packs a scratch past one archive in parts only where
// its node says it sends them, and the node sends them only by a way
// that carries a bulk stream to a machine that lands one.
#[tokio::test]
async fn a_session_told_to_carry_is_told_its_node_sends_parts_where_a_way_carries_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let tern = taking_bulk(fenced("tern", &["remote"]));

    let told = told_of_bulk(&socket, tern, Some(Ok(()))).await;

    assert_eq!(
        told,
        [json!(true)],
        "the one steer says skiff's node sends a scratch's parts to tern"
    );
}
