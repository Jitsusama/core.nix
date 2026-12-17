//! How a reader that runs as the worker's account says how it stands
//! as a source's receptor, through the worker socket: the node writes
//! the record into its own receptors' folder, which the reader's
//! account can't, of a source its table opens alone, in the seven
//! fields alone, and no oftener than its bound.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::Client;
use super::worker_machine;
use crate::node::tests::{P4242, alone_with};
use crate::store::memory::Memory;

/// Longer than an answer should take, so a case fails rather than
/// hangs.
const PATIENCE: Duration = Duration::from_secs(30);

/// A pid no process has: past the most a kernel hands out.
const NO_PROCESS: u32 = 4_194_305;

/// A say of how the receptor of `source` stands, kept by `pid`.
fn says(source: &str, pid: u32) -> Value {
    json!({"ReceptorSays": {
        "source": source, "state": "reading", "every": 60, "pid": pid,
        "hour": 1, "today": 3, "addressed": 0,
    }})
}

/// What the node answers `asked` on a connection of its own to `worker`.
fn asked(worker: &Path, asked: &Value) -> Value {
    Client::connect(worker).patient(PATIENCE).ask(asked)
}

/// The record of `source`'s receptor in `dir`'s receptors' folder,
/// none where none is written.
fn record(dir: &Path, source: &str) -> Option<Value> {
    let file = dir.join("receptors").join(format!("{source}.json"));
    let body = std::fs::read(file).ok()?;
    Some(serde_json::from_slice(&body).expect("a record is JSON"))
}

/// Runs `case` against a worker machine's node in `dir` whose start
/// line `opens` what cells sense, ending the node after.
pub(super) async fn on_a_node(dir: &Path, opens: bool, case: impl FnOnce(&Path) + Send + 'static) {
    let socket = dir.join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_machine(dir, Some(P4242), opens));
    tokio::task::spawn_blocking(move || case(&worker))
        .await
        .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// IFMKPP's finding bf0d7493: a worker machine's reader writes its
// own account's folder, which the node never reads, so no receptor of
// a worker machine shows. Said through the worker socket, the node
// writes it as its own, for its own realm.
#[tokio::test]
async fn a_readers_say_through_the_worker_socket_is_written_as_the_nodes_own_receptor() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = dir.path().to_owned();
    on_a_node(dir.path(), true, move |worker| {
        let pid = std::process::id();
        let answer = asked(worker, &says("changes", pid));
        assert_eq!(answer, json!({"Ok": "ReceptorSaid"}), "the say is taken");
        let written = record(&at, "changes").expect("the node wrote the receptor's record");
        assert_eq!(
            [
                &written["source"],
                &written["realm"],
                &written["state"],
                &written["every"],
                &written["pid"],
                &written["counts"]["today"],
            ],
            [
                &json!("changes"),
                &json!("work"),
                &json!("reading"),
                &json!(60),
                &json!(pid),
                &json!(3),
            ],
            "the record says what the reader said, in the node's realm: {written}"
        );
    })
    .await;
}

// A home node's worker socket is reached by agents in a fence, so one
// not started to take what cells sense writes no receptor either.
#[tokio::test]
async fn a_node_not_started_to_writes_no_receptor_a_reader_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = dir.path().to_owned();
    on_a_node(dir.path(), false, move |worker| {
        let answer = asked(worker, &says("changes", std::process::id()));
        let refused = answer["Err"].as_str().unwrap_or_default();
        assert!(
            refused.contains("wasn't started to take or say what its cells sense"),
            "wanted the say refused as the node's start line shuts it: {answer}"
        );
        assert_eq!(record(&at, "changes"), None, "and nothing written");
    })
    .await;
}

// KP0L6A's terms on the ask: a source the node's table opens, the
// seven fields and no more, and a keeper that runs; each refused
// leaves no record.
#[tokio::test]
async fn a_say_of_an_unopened_source_another_field_or_no_keeper_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = dir.path().to_owned();
    on_a_node(dir.path(), true, move |worker| {
        let pid = std::process::id();
        let unopened = asked(worker, &says("slack", pid));
        assert!(
            unopened["Err"]
                .as_str()
                .is_some_and(|why| why.contains("table of senses")),
            "wanted a source the table doesn't say refused: {unopened}"
        );
        assert_eq!(record(&at, "slack"), None, "and no record of it");
        let mut widened = says("changes", pid);
        widened["ReceptorSays"]["realm"] = json!("home");
        let answer = asked(worker, &widened);
        assert!(
            answer["Err"]
                .as_str()
                .is_some_and(|why| why.contains("unknown field")),
            "wanted a field past the seven refused: {answer}"
        );
        let unkept = asked(worker, &says("changes", NO_PROCESS));
        assert!(
            unkept["Err"]
                .as_str()
                .is_some_and(|why| why.contains("isn't running")),
            "wanted a keeper no process is refused: {unkept}"
        );
        assert_eq!(
            record(&at, "changes"),
            None,
            "and none of the source either"
        );
    })
    .await;
}

// KP0L6A's bound: a source is said at most twelve times within a
// minute, and the next is refused saying so, as a reader that says
// on and on would otherwise write the node's folder without end.
#[tokio::test]
async fn a_sources_say_past_twelve_within_a_minute_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    on_a_node(dir.path(), true, move |worker| {
        let pid = std::process::id();
        for said in 1..=12 {
            let answer = asked(worker, &says("changes", pid));
            assert_eq!(answer, json!({"Ok": "ReceptorSaid"}), "say {said} is taken");
        }
        let past = asked(worker, &says("changes", pid));
        assert!(
            past["Err"]
                .as_str()
                .is_some_and(|why| why.contains("12 times a minute")),
            "wanted the thirteenth refused by the bound: {past}"
        );
    })
    .await;
}
