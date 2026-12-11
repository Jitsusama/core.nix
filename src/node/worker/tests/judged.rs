//! Which of the addresses a session lists a worker may not take: 64
//! at most, the first, the one it always has, and of the rest those
//! it lists last (`crate::forage::judged_by`). A harness lists the
//! address it signs with first, its older ones after it, oldest
//! first, and the end of its id last, so of a session that lists
//! more it is the oldest a worker may take, never its newest.

use serde_json::{Value, json};

use super::super::super::tests::alone_with;
use super::named_here::refusal;
use super::{Client, own_uid, presence, worker_beside};
use crate::store::memory::Memory;

/// A session on another machine, its id as a harness mints one.
const FAR: &str = "20261205-0a1b2c3d4e5f";

/// The address [`FAR`] always has: the end of its id.
const FARS_OWN: &str = "2C3D4E5F";

/// A presence of [`FAR`] as its harness lists it: `FAR001`, which it
/// signs with, then seventy older ones, `PAST00` the oldest and
/// `PAST69` the newest, then its own.
fn lists_seventy_two() -> Value {
    let mut listed = vec!["FAR001".to_owned()];
    listed.extend((0..70).map(|nth| format!("PAST{nth:02}")));
    listed.push(FARS_OWN.to_owned());
    let mut said = presence(FAR, "FAR001");
    said["addresses"] = json!(listed);
    said
}

/// What the node answers a worker that says it is `session` under
/// each of `names` in turn, beside [`FAR`] living on another machine.
async fn taking(session: &'static str, names: &'static [&'static str]) -> Vec<Value> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    let answers = tokio::task::spawn_blocking(move || {
        held.start_elsewhere(FAR, "tern", lists_seventy_two());
        let answer = |name: &&str| {
            let said = json!({"Presence": {"presence": presence(session, name)}});
            Client::connect(&worker).ask(&said)
        };
        names.iter().map(answer).collect()
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
    answers
}

// Seen in the owner's realm on 11 December 2026: one session of 129
// listed 106 addresses, and the node held the first 64 of a list
// against a worker's taking. Its newest stood past them, so a lane
// that named itself as one was let be it, and was then the cell that
// address found (our council on the cells' finder, that day).
#[tokio::test]
async fn a_lane_naming_itself_as_a_sessions_65th_said_address_is_refused() {
    let answers = taking("01b2", &["PAST63", "PAST69"]).await;

    assert_eq!(
        answers,
        [refusal("PAST63"), refusal("PAST69")],
        "the 65th it lists and the last before its own are the session's still"
    );
}

// The end of its id is listed last, after every address it ever
// took up, and names it for as long as it lives.
#[tokio::test]
async fn a_lane_naming_itself_as_the_end_of_a_sessions_id_is_refused_wherever_that_is_listed() {
    let answers = taking("01b2", &[FARS_OWN]).await;

    assert_eq!(
        answers,
        [refusal(FARS_OWN)],
        "its own address is held, the 72nd it lists"
    );
}

// The bound a presence is held to, said as it is: 64 names are kept
// of one session, so its oldest past them are held by nothing, and
// the one it signs with, listed first, is held as ever.
#[tokio::test]
async fn the_oldest_addresses_a_session_lists_past_those_kept_are_a_workers_to_take() {
    let answers = taking("01b2", &["FAR001", "PAST08", "PAST07"]).await;

    assert_eq!(
        answers,
        [
            refusal("FAR001"),
            refusal("PAST08"),
            json!({"Ok": "Present"})
        ],
        "the first and the 62 newest beside its own are held, the 9th it lists is not"
    );
}
