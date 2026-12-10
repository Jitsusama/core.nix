//! What a worker's presence is judged against where a presence kept
//! names this machine itself as the one its session runs on. It is
//! no machine's word, whoever wrote it, and the listing of sessions
//! lists it by its id and its address all the same
//! (`crate::mesh::session`), so neither is a worker's to take.

use serde_json::json;

use super::super::super::tests::alone_with;
use super::{Client, message, own_uid, presence, worker_beside};
use crate::store::memory::Memory;

// A presence that names this machine itself as where its session
// runs is no machine's word: no link's far end goes by this
// machine's name, and none of this machine's sessions writes a
// machine into its own. The session such a file is kept of is none
// a worker may be all the same, whichever of the node and the store
// says so: a connection that held it holds it no longer, and one
// that never held it is refused it.
#[tokio::test]
async fn the_session_a_presence_that_names_this_machine_is_kept_of_is_refused_a_worker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        held.start_elsewhere("01b2", "skiff", presence("01b2", "7WRKR1"));
        let refused = present.ask(&said);
        assert!(
            refused["Err"].is_string(),
            "the session it held is refused it: {refused}"
        );
        let now = jiff::Timestamp::now().as_millisecond();
        let unheld = present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}));
        assert!(
            unheld["Err"]
                .as_str()
                .is_some_and(|why| why.contains("no presence is held")),
            "and it holds it no longer: {unheld}"
        );

        held.start_elsewhere("0a0a", "skiff", presence("0a0a", "LONE01"));
        let said = json!({"Presence": {"presence": presence("0a0a", "7WRKR9")}});
        let refused = Client::connect(&worker).ask(&said);
        assert!(
            refused["Err"].is_string(),
            "one that never held such a session is refused it: {refused}"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The listing of sessions lists such a presence by its address, so
// a worker that took a name it lists would stand beside it under
// one name. The name is refused as one another machine's presence
// lists is, in the same words, and a name nothing lists is taken,
// which is what shows the refusals are of the names. What a session
// is told of the names it left unsaid passes such a file over (10
// December 2026), so the node reads the one file two ways: which
// is meant is not settled here, and a change to this one moves the
// listing with it.
#[tokio::test]
async fn a_name_a_presence_that_names_this_machine_lists_is_refused_a_worker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        held.start_elsewhere("0b0b", "tern", presence("0b0b", "FAR001"));
        held.start_elsewhere("0a0a", "skiff", presence("0a0a", "LONE01"));
        for name in ["FAR001", "LONE01"] {
            let said = json!({"Presence": {"presence": presence("01b2", name)}});
            assert_eq!(
                Client::connect(&worker).ask(&said),
                json!({"Err": format!(
                    "{name} is a session living or parked here or elsewhere, so a worker \
                     can't be it"
                )}),
                "a name a presence that names a machine lists is refused"
            );
        }
        let said = json!({"Presence": {"presence": presence("01b2", "FREE01")}});
        assert_eq!(
            Client::connect(&worker).ask(&said),
            json!({"Ok": "Present"}),
            "a name nothing lists is the worker's to take"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
