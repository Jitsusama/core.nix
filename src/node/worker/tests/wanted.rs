//! The cover a room's reader asks through the worker socket: said only
//! by a node whose own start line says it may, whatever a worker says,
//! and then as units alone, naming no cell, to a connection that asks
//! nothing else.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::super::Given;
use super::super::super::tests::{alone_with, bare};
use super::{Client, Worker, own_uid};
use crate::store::memory::Memory;

/// Two changes of repositories the node's table opens to every cell.
const TERN: &str = "changes/git.example/jsama/tern/12";
const SKIFF: &str = "changes/git.example/jsama/skiff/3";

/// A node in `dir` whose table opens both repositories to every cell,
/// serving this account on a worker socket that says the cover only
/// where `says_wanted`, as its start line would.
fn sensing_beside(dir: &Path, says_wanted: bool) -> Given {
    let table = dir.join("senses.json");
    let open = [
        "changes/git.example/jsama/tern",
        "changes/git.example/jsama/skiff",
    ];
    std::fs::write(&table, json!({"open": open}).to_string()).expect("the table is written");
    for (path, mode) in [(dir, 0o700), (&table, 0o600)] {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("it is shut");
    }
    let mut given = Given {
        worker: Some(Worker {
            socket: dir.join("worker").join("socket"),
            uid: own_uid(),
            says_wanted,
        }),
        senses: Some(table),
        ..bare(dir.join("steer"), None)
    };
    given.runs.declarers = vec![0, 65534, own_uid()];
    given
}

/// The presence of a cell that senses both changes, and says much a
/// reader of the cover is never to be told.
fn sensing_cell() -> Value {
    json!({
        "session": "01a1",
        "addresses": ["4UHC5Q"],
        "quest": "QEST-20261106-KP0L6A",
        "title": "what no reader is told",
        "cwd": "/home/jsama/kept",
        "at": "2026-12-04T19:00:00Z",
        "wanting": [
            {"id": "sense@tern", "kind": "sense", "since": "0", "said": format!("{TERN} on=checks")},
            {"id": "sense@skiff", "kind": "sense", "since": "0", "said": SKIFF},
        ],
    })
}

/// Waits until the node on `socket` holds both changes in its cover,
/// as its own socket says it.
fn covered(socket: &Path) {
    let began = Instant::now();
    loop {
        let held = crate::sense::wanted(socket, "changes", Duration::from_secs(4));
        if held.is_ok_and(|units| units.len() == 2) {
            return;
        }
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "the node never held the cover"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Why the node refused `answer`.
fn refused(answer: &Value) -> &str {
    answer["Err"].as_str().unwrap_or_default()
}

// HBZALA's ruling (ccb5e827): every lane on a room runs as the worker
// account, so the worker socket says what the machine's cells want only
// where the node's own start line says so, never for anything said to
// it. A home node is started without, and says none of it there.
#[tokio::test]
async fn a_worker_socket_says_no_cover_unless_its_node_was_started_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("01a1", sensing_cell(), true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, sensing_beside(dir.path(), false));
    tokio::task::spawn_blocking(move || {
        covered(&socket);
        for asked in [
            json!({"Wanted": {}}),
            json!({"Wanted": {"says_wanted": true}}),
        ] {
            let answer = Client::connect(&worker).ask(&asked);
            assert!(
                refused(&answer).contains("wasn't started to say what its cells want"),
                "{asked} was answered {answer}"
            );
            assert!(!answer.to_string().contains("jsama"), "{answer}");
        }
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// The same ruling's other half: what is said is units alone, so a lane
// learns what is read for this machine and nothing of which cell wants
// it, what it waits for, or anything else a presence holds.
#[tokio::test]
async fn a_node_started_to_says_the_cover_as_units_and_nothing_else() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("01a1", sensing_cell(), true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, sensing_beside(dir.path(), true));
    tokio::task::spawn_blocking(move || {
        covered(&socket);
        let answer = Client::connect(&worker).ask(&json!({"Wanted": {}}));
        assert_eq!(answer, json!({"Ok": {"Wanted": {"units": [SKIFF, TERN]}}}));
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// The ask names nothing, so nothing a lane says narrows or widens what
// is answered, and it is a connection's only ask: one that holds a
// presence asks it on another.
#[tokio::test]
async fn the_cover_is_asked_naming_nothing_on_a_connection_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, sensing_beside(dir.path(), true));
    tokio::task::spawn_blocking(move || {
        let named = Client::connect(&worker).ask(&json!({"Wanted": {"source": "changes"}}));
        assert!(refused(&named).contains("names nothing"), "{named}");

        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": super::presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        let after = present.ask(&json!({"Wanted": {}}));
        assert!(
            refused(&after).contains("a read is asked on a connection of its own"),
            "{after}"
        );
        let empty = Client::connect(&worker).ask(&json!({"Wanted": {}}));
        assert_eq!(empty, json!({"Ok": {"Wanted": {"units": []}}}));
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
