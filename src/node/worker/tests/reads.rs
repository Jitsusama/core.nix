//! The realm read through the worker socket by a room's session, which
//! can't open the node's own: every session and machine, where work
//! would go, and what a read of the cells lists, from a hold the node
//! started looser than strict; its own machine's cells alone from any
//! other.

use std::fs;
use std::io::BufReader;
use std::path::Path;

use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::super::super::Shared;
use super::{Client, own_uid, presence, whole_for_its_own_alone, worker_within};
use crate::link::membership::{Membership as _, Realm};
use crate::mesh;
use crate::store::Store as _;
use crate::store::memory::Memory;
use crate::wire::Request;

/// Skiff as a room, its sessions run as an account of their own: the
/// reading lane's own session in hold 5e551011, where this process runs
/// below its program 4242, another lane's beside it, and one of tern's.
/// Its node said it started 5e551011 in the fence `said` names, if any.
fn room(dir: &Path, said: Option<&str>) -> Shared<Memory> {
    let store = Memory::default();
    let mut own = presence("01a1", "4UHC5Q");
    own[mesh::HELD_AS] = json!("5e551011");
    store.start_here("01a1", own, true);
    let mut another = presence("01b2", "OTHER1");
    another["cwd"] = json!("/world/trees/other");
    another["title"] = json!("Another Lane");
    another["prompt"] = json!("what it was told");
    store.start_here("01b2", another, true);
    let mut far = presence("02f9", "FAR001");
    far["machine"] = json!("tern");
    store
        .put_presence("02f9", "tern", &far)
        .expect("a session of tern's is kept");
    let given = worker_within(dir, Some(4242));
    if let Some(said) = said {
        fs::write(given.held.join("5e551011.fenced"), said).expect("its fence is said");
    }
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let hello = (membership.hello(), dir.join("node.sock"));
    let (mut shared, _) = Shared::of(store, hello, given, to_dial);
    shared.starts_apart = true;
    shared.read_sessions();
    shared
}

/// A client of `room`'s worker socket, served as the node serves each:
/// the kernel names this process at its other end.
fn client_of(room: &Shared<Memory>) -> Client {
    let (ours, theirs) = tokio::net::UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(super::super::serve(
        theirs,
        room.clone(),
        own_uid(),
        super::super::Holdings::default(),
    ));
    let ours = ours.into_std().expect("a plain socket");
    ours.set_nonblocking(false).expect("it waits for an answer");
    let writing = ours.try_clone().expect("the socket clones");
    Client {
        lines: BufReader::new(ours),
        writing,
    }
    .patient(std::time::Duration::from_secs(30))
}

/// What the node's own socket answers `request`, as a line's JSON.
fn answered(room: &Shared<Memory>, request: Request) -> Value {
    serde_json::to_value(room.answer(request)).expect("an answer")
}

/// The ids of the sessions `answer` lists.
fn sessions_in(answer: &Value) -> Vec<&str> {
    let mut ids: Vec<&str> = answer["Ok"]["Sessions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|session| session["id"].as_str())
        .collect();
    ids.sort_unstable();
    ids
}

// Seats moved to cloud machines on 4 December, and within ten minutes one
// couldn't read the realm from there: the worker socket answered Sessions,
// Machines and Place "unknown variant", and Cells for its own machine
// alone (36FE9CE7, and LHUSRO on the same room).
#[tokio::test]
async fn a_fenced_hold_on_a_room_reads_the_realm_as_the_node_answers_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let sessions = answered(&room, Request::Sessions);
    assert_eq!(
        sessions_in(&sessions),
        ["01a1", "01b2", "02f9"],
        "the node knows the realm's: {sessions}"
    );
    let (reader, cells) = (client_of(&room), client_of(&room));
    tokio::task::spawn_blocking(move || {
        // One connection, as `mycelium balance` reads both on one.
        let mut reader = reader;
        let machines = reader.ask(&json!("Machines"));
        let named: Vec<&Value> = machines["Ok"]["Machines"]
            .as_array()
            .expect("the realm's machines")
            .iter()
            .map(|machine| &machine["name"])
            .collect();
        assert_eq!(named, ["skiff"], "every machine it knows of: {machines}");
        assert_eq!(
            reader.ask(&json!("Sessions")),
            sessions,
            "every session of the realm, whole, as the node's own socket answers"
        );
        assert_eq!(
            reader.ask(&json!("Builders")),
            json!({"Ok": {"Builders": []}}),
            "the builders `mycelium machines` says beside them"
        );
        let placed = reader.ask(&json!({"Place": {"needs": [{"machine": "skiff"}]}}));
        assert!(
            placed["Ok"]["Placement"].is_object(),
            "where work would go, as the node places it: {placed}"
        );
        let refused = reader.ask(&json!({"Start": {}}));
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.starts_with("not a read of the realm")),
            "it starts nothing: {refused}"
        );
        // The cells, as `mycelium cells` reads them of a node's socket.
        let mut cells = cells;
        let hello = cells.ask(&json!({"id": 1, "ask": "hello"}));
        assert_eq!(hello["id"], 1, "it speaks the daemon interface: {hello}");
        let listed = cells.ask(&json!({"id": 2, "ask": "list", "kind": "session"}));
        let mut ids: Vec<&str> = listed["records"]
            .as_array()
            .expect("the realm's session records")
            .iter()
            .filter_map(|record| record["id"].as_str())
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, ["01a1", "01b2", "02f9"], "the realm's cells: {listed}");
        let another = cells.ask(&json!({"id": 3, "ask": "list", "kind": "message"}));
        assert_eq!(
            another["error"]["code"], "unknown-kind",
            "only what a read of the cells lists: {another}"
        );
        let steered = cells.ask(&json!({
            "id": 4, "ask": "steer", "address": "FAR001", "steer": {"text": "stop"},
        }));
        assert!(
            steered["error"]["message"]
                .as_str()
                .is_some_and(|why| why.contains("steers, updates and carries nothing")),
            "and it steers nothing: {steered}"
        );
    })
    .await
    .expect("the reader's run");
}

/// That each read of the realm is refused `reader`'s kind of hold for a
/// reason holding `why`, which still reads its own machine's cells.
async fn reads_its_own_machine_alone(room: &Shared<Memory>, why: &'static str) {
    let asks = [
        json!("Sessions"),
        json!("Machines"),
        json!("Builders"),
        json!({"Place": {"needs": []}}),
        json!({"id": 1, "ask": "hello"}),
    ];
    let clients: Vec<Client> = asks.iter().map(|_| client_of(room)).collect();
    let cells = client_of(room);
    tokio::task::spawn_blocking(move || {
        for (ask, mut client) in asks.iter().zip(clients) {
            let refused = client.ask(ask);
            let said = refused["Err"]
                .as_str()
                .or_else(|| refused["error"]["message"].as_str());
            assert!(
                said.is_some_and(|said| said.contains(why)),
                "{ask} is refused, saying {why:?}: {refused}"
            );
        }
        let mut cells = cells;
        let read = cells.ask(&json!({"Cells": {}}));
        let sessions = read["Ok"]["Cells"]["sessions"]
            .as_array()
            .expect("its own machine's sessions");
        assert!(
            sessions.iter().all(|one| one["machine"] == "skiff"),
            "no session of another machine's: {read}"
        );
        whole_for_its_own_alone(sessions);
    })
    .await
    .expect("the reader's run");
}

// What a strict session reads, a stranger's text may ask it to say, so it
// keeps the security desk's term on #719 (90c129a9): its own machine's
// cells, another lane's cut to who and where it is.
#[tokio::test]
async fn a_strict_hold_reads_its_own_machines_cells_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let strict = room(dir.path(), Some("\"strict\""));
    reads_its_own_machine_alone(&strict, "runs in the strict fence").await;
}

#[tokio::test]
async fn a_hold_whose_fence_the_node_never_said_reads_as_a_strict_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let unsaid = room(dir.path(), None);
    reads_its_own_machine_alone(&unsaid, "said no fence").await;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let misread = room(dir.path(), Some("\"loose\""));
    reads_its_own_machine_alone(&misread, "said no fence").await;
}

// Where sessions run as the node's own account, one of them may write
// the folder of holds, so what says a hold's fence there proves nothing.
#[tokio::test]
async fn a_hold_beside_its_nodes_own_account_reads_as_a_strict_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut beside = room(dir.path(), Some("\"fence\""));
    beside.starts_apart = false;
    reads_its_own_machine_alone(&beside, "run as its own account").await;
}
