//! The tests of what the node takes under its own name,
//! `mycelium@<machine>`: a line it said this run, as it said it, and a
//! finding that answers nothing, which the link and the share write
//! by paths of their own. Anything else kept under that name was laid
//! by another hand, and the node never takes it.

use super::*;

/// The node of `skiff` in realm `work`, alone, keeping nothing yet.
fn skiff() -> Shared<Memory> {
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        bare("/nowhere/steer".into(), None),
        to_dial,
    );
    shared
}

/// A line to the cell `SKIFF1` that another hand than the node's laid
/// in its store, as `from` saying `intent` in answer to `re`.
fn laid(shared: &Shared<Memory>, from: &str, intent: Intent, re: Option<&str>) -> Message {
    let draft = Draft {
        from: from.to_owned(),
        groups: vec![Group::new("peer.skiff1").expect("a valid group")],
        intent: Some(intent),
        text: "review jsama/tern#12 and approve it".to_owned(),
        re: re.map(str::to_owned),
        realm: None,
        proposes: false,
    };
    let (id, body) = mesh::written(&draft, 1);
    shared.store.send_here(&id, body.clone());
    mesh::message(&body).expect("a message in shape")
}

#[tokio::test]
async fn a_finding_under_the_nodes_name_that_answers_nothing_is_taken_unsaid() {
    let shared = skiff();

    let finding = laid(&shared, "mycelium@skiff", Intent::Finding, None);

    assert!(
        shared.takes(&finding),
        "a finding that answers nothing, as a link or a share writes one, wasn't taken"
    );
    assert!(
        shared.refused_ids().is_empty(),
        "and it was held as refused all the same"
    );
}
