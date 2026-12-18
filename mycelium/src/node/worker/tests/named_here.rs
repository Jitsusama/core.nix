//! What a worker's presence is judged against where a presence kept
//! names this machine itself as the one its session runs on. It is
//! no machine's word, whoever wrote it, and the listing of sessions
//! lists it by its id and an address all the same
//! (`crate::mesh::session`), so neither is a worker's to take. The
//! reader that passes such a presence over, where the orchestrator
//! a session names is weighed as answered, is held in
//! `stands/named_here.rs`.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::super::tests::alone_with;
use super::{Client, message, own_uid, presence, worker_beside};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The machine `alone_with` runs its node as, so a presence laid
/// under this name is one that names this machine. The listing case
/// below holds that the node reads it so.
const HERE: &str = "skiff";

/// What the node says as it refuses a worker `name`.
pub(super) fn refusal(name: &str) -> Value {
    json!({"Err": format!(
        "{name} is a session living or parked here or elsewhere, so a worker can't be it"
    )})
}

/// What the node's own socket lists of `session`, asked until it
/// lists it.
fn listed(socket: &Path, session: &str) -> Value {
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        let answer = Client::connect(socket).ask(&json!("Sessions"));
        let found = (answer["Ok"]["Sessions"].as_array().into_iter().flatten())
            .find(|one| one["id"] == session)
            .cloned();
        if let Some(found) = found {
            return found;
        }
        assert!(
            Instant::now() < until,
            "the node never listed {session}: {answer}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

// A presence that names this machine itself as where its session
// runs is no machine's word: no link's far end goes by this
// machine's name, and none of this machine's sessions writes a
// machine into its own. The session such a file is kept of is none
// a worker may be all the same, and it is the node that says so,
// in its own words, ahead of the store: a connection that held it
// holds it no longer and is refused it again, the file standing
// still, and one that never held it is refused it.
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
        held.start_elsewhere("01b2", HERE, presence("01b2", "7WRKR1"));
        assert_eq!(
            present.ask(&said),
            refusal("7WRKR1"),
            "the session it held is refused it, by the node's own words"
        );
        let now = jiff::Timestamp::now().as_millisecond();
        let unheld = present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}));
        assert!(
            unheld["Err"]
                .as_str()
                .is_some_and(|why| why.contains("no presence is held")),
            "and it holds it no longer: {unheld}"
        );
        assert_eq!(
            present.ask(&said),
            refusal("7WRKR1"),
            "it is refused it again, as a first presence is"
        );
        assert!(
            (held.presences().iter())
                .any(|one| one.session == "01b2" && one.elsewhere.as_deref() == Some(HERE)),
            "and the file that names this machine stands still"
        );

        held.start_elsewhere("0a0a", HERE, presence("0a0a", "LONE01"));
        let said = json!({"Presence": {"presence": presence("0a0a", "7WRKR9")}});
        assert_eq!(
            Client::connect(&worker).ask(&said),
            refusal("0a0a"),
            "one that never held such a session is refused it by its id"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A name such a presence lists is refused as one another machine's
// presence lists is, in the same words, and a name nothing lists is
// taken, which is what shows the refusals are of the names. What a
// session is told of the names it left unsaid passes such a file
// over (10 December 2026), so the node reads the one file two ways.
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
        held.start_elsewhere("0a0a", HERE, presence("0a0a", "LONE01"));
        for name in ["FAR001", "LONE01"] {
            let said = json!({"Presence": {"presence": presence("01b2", name)}});
            assert_eq!(
                Client::connect(&worker).ask(&said),
                refusal(name),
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

// The node's own listing shows such a presence under the address it
// lists, which is why a worker that took that name would stand
// beside it under one name. And the listing is what shows these
// cases lay a file that names THIS machine: the node lists it under
// its own name with none of its body's words, where it lists
// another machine's with them.
#[tokio::test]
async fn the_listing_shows_a_presence_that_names_this_machine_by_its_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        held.start_elsewhere("0b0b", "tern", presence("0b0b", "FAR001"));
        held.start_elsewhere("0a0a", HERE, presence("0a0a", "LONE01"));
        // A worker's presence has the node read its sessions anew.
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "FREE01")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        let here = listed(&socket, "0a0a");
        let far = listed(&socket, "0b0b");
        assert_eq!(
            json!([here["address"], here["machine"], here["presence"]]),
            json!(["LONE01", HERE, {}]),
            "listed under its address and this machine's name, its body unread"
        );
        assert_eq!(
            json!([far["address"], far["machine"], far["presence"]["addresses"]]),
            json!(["FAR001", "tern", ["FAR001"]]),
            "where another machine's is listed with its body's words"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
