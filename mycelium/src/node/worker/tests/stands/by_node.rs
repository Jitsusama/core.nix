//! What a presence the node keeps as its own says of who presents
//! it: `byNode`, true, whatever its session said of that, so a
//! reader tells that the presence goes when the node's process does.
//! One a node from before that word kept for a parked hold says it
//! once a node started since takes it up.

use serde_json::{Value, json};

use super::super::presence;
use super::connects;
use super::kept::parks;
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// What the store's presence of `session` says of `byNode`, where it
/// says anything.
fn by_node(shared: &Shared<Memory>, session: &str) -> Option<Value> {
    let own = (shared.store.presences().into_iter()).find(|one| one.session == session);
    own.and_then(|one| one.body.get("byNode").cloned())
}

#[tokio::test]
async fn a_presence_the_node_keeps_for_a_worker_says_the_node_presents_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answered = present.be(presence("05f6", "3WRKR5"));
    assert!(answered.is_ok(), "it is present: {answered:?}");
    assert_eq!(
        by_node(&shared, "05f6"),
        Some(json!(true)),
        "the node presents it, and its presence says so"
    );
}

// A presence proves nothing, so what a session says of who presents
// it is never taken: the node says its own word over it.
#[tokio::test]
async fn what_a_session_says_of_who_presents_it_is_never_taken() {
    for said in [json!(false), json!("the session"), Value::Null] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), None);
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let mut own = presence("05f6", "3WRKR5");
        own["byNode"] = said.clone();
        let answered = present.be(own);
        assert!(answered.is_ok(), "it is present: {answered:?}");
        assert_eq!(
            by_node(&shared, "05f6"),
            Some(json!(true)),
            "it said {said}, and the node says its own word over that"
        );
    }
}

// A park a node from before that word kept says nothing of who
// presents it. A node started since takes it up as its own, and the
// presence says so from then.
#[tokio::test]
async fn a_park_kept_before_that_word_says_it_once_a_node_started_since_takes_it_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let hold = shared.held.join("5e551011.json");
    parks(&shared, &Holdings::default(), &hold);
    shared.store.start_node_again();
    let kept = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    let mut before = Value::clone(&kept.expect("the park that was kept").body);
    if let Some(fields) = before.as_object_mut() {
        fields.remove("byNode");
    }
    shared.store.start_here("05f6", before, false);
    assert_eq!(
        by_node(&shared, "05f6"),
        None,
        "it stands as a node from before that word kept it"
    );
    let after = Holdings::default();
    after.let_go_ended(&shared);
    after.let_go_ended(&shared);
    let own = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    assert!(
        own.is_some_and(|one| one.lives),
        "a node started since holds it as its own"
    );
    assert_eq!(
        by_node(&shared, "05f6"),
        Some(json!(true)),
        "and its presence says the node presents it"
    );
}
