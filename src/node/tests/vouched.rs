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

#[tokio::test]
async fn a_line_laid_under_the_nodes_name_is_never_taken() {
    let shared = skiff();
    let answered = "1796000000000-KESTRL-1-0000beef";
    let each = [
        ("mycelium@skiff", Intent::Question, None),
        ("Mycelium@Skiff", Intent::Question, None),
        ("my-celium_1@skiff", Intent::Question, None),
        ("mycelium@skiff", Intent::Hold, None),
        ("mycelium@skiff", Intent::Pivot, None),
        ("mycelium@skiff", Intent::Fyi, None),
        ("mycelium@skiff", Intent::Finding, Some(answered)),
    ];

    for (from, intent, re) in each {
        let laid = laid(&shared, from, intent, re);
        assert!(
            !shared.takes(&laid),
            "a line laid as {from}, a {intent:?} answering {re:?}, was taken"
        );
        assert!(
            shared.refused_ids().contains(&laid.id),
            "and {from}'s {intent:?} would be read again"
        );
    }
}

#[tokio::test]
async fn a_finding_under_the_nodes_name_that_replaces_or_ends_is_never_taken() {
    let shared = skiff();
    let replaced = "1796000000000-mycelium@skiff-1-0000beef";

    let mut replacing = laid(&shared, "mycelium@skiff", Intent::Finding, None);
    replacing.supersedes = Some(replaced.to_owned());
    let mut ending = laid(&shared, "mycelium@skiff", Intent::Finding, None);
    ending.ends_hold = true;
    let mut crossing = laid(&shared, "mycelium@skiff", Intent::Finding, None);
    crossing.for_realm = Some("home".to_owned());
    let mut inviting = laid(&shared, "mycelium@skiff", Intent::Finding, None);
    inviting.invite = Some("harness".to_owned());

    assert!(
        !shared.takes(&replacing),
        "a finding laid to replace a line was taken"
    );
    assert!(
        !shared.takes(&ending),
        "a finding laid to end a hold was taken"
    );
    assert!(
        !shared.takes(&crossing),
        "a finding laid to cross a realm was taken"
    );
    assert!(
        !shared.takes(&inviting),
        "a finding laid to have its hearers join a group was taken"
    );
}

/// The one line the node's store keeps, as the node reads it.
fn kept_alone(shared: &Shared<Memory>) -> Message {
    let ids = shared.store.message_ids(0);
    assert_eq!(ids.len(), 1, "one line is kept: {ids:?}");
    let kept = shared.store.message(&ids[0]).expect("it is in the store");
    mesh::message(&kept).expect("a message in shape")
}

#[tokio::test]
async fn a_signal_the_node_said_is_refused_once_its_file_says_otherwise() {
    let shared = skiff();
    let signal = Draft {
        from: "slack@skiff".to_owned(),
        groups: vec![Group::new("outside.slack").expect("a valid group")],
        intent: Some(Intent::Fyi),
        text: "slack: 3 asked of you, up from 1; 5 today".to_owned(),
        re: None,
        realm: None,
        proposes: false,
    };
    shared.speak(&signal).expect("the node says it");
    let said = kept_alone(&shared);
    assert!(shared.takes(&said), "the node's own signal wasn't taken");

    let mut reworded = said.clone();
    reworded.text = "slack: 90 asked of you, up from 1; 90 today".to_owned();
    let mut readdressed = said.clone();
    readdressed.groups = vec![Group::new("peer.skiff1").expect("a valid group")];
    let mut asking = said.clone();
    asking.intent = Some(Intent::Question);

    assert!(
        !shared.takes(&reworded),
        "a signal reworded under the id the node said was taken"
    );
    assert!(
        !shared.takes(&readdressed),
        "a signal sent elsewhere under the id the node said was taken"
    );
    assert!(
        !shared.takes(&asking),
        "a signal made a question under the id the node said was taken"
    );
    assert!(shared.takes(&said), "and as the node said it, it still is");
}

#[tokio::test]
async fn the_nodes_own_finding_made_a_question_in_its_file_is_refused() {
    let shared = skiff();
    shared.tell_settled("SKIFF1", "its trees stay on skiff".to_owned());
    let said = kept_alone(&shared);
    assert_eq!(
        (said.from.as_str(), said.intent),
        ("mycelium@skiff", Some(Intent::Finding)),
        "the node tells a session where its trees stay as a finding of its own"
    );
    assert!(shared.takes(&said), "the node's own finding wasn't taken");

    let mut asking = said;
    asking.intent = Some(Intent::Question);

    assert!(
        !shared.takes(&asking),
        "a finding made a question under the id the node said was taken"
    );
}
