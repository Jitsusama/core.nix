//! What the node reads of itself, cells and machines, sensed through
//! the worker socket (`Sense`), where a session on a worker machine
//! can't open the node's own: asked as the node's socket asks it, by a
//! process in a hold the node keeps, in places of the worker socket's
//! own, so its sessions never take one the person's page waits for;
//! and to one the realm's reads hold to its own machine, only that
//! machine's.

use std::time::Duration;

use serde_json::{Value, json};

use super::super::super::reads::STRICT_ENDS;
use super::super::reads::{client_of, worker_machine as machine_saying};
use super::super::{Client, said_starting};
use super::worker_machine;
use crate::node::Shared;
use crate::node::tests::{P4242, alone_with};
use crate::store::memory::Memory;

/// How long a case waits for a line before failing, rather than for good.
const PATIENCE: Duration = Duration::from_secs(10);

/// The program [`ALONE`] holds, which no other case of the program
/// names.
const P4949: u32 = crate::stand_in::pid(4949).cast_unsigned();

/// A hold no other case of the program keeps, so the line the log says
/// of it once a minute is said for this file's case alone.
const ALONE: &str = "5e115e15";

/// Keeps [`ALONE`] in the held folder `dir`'s worker machine reads, as
/// that machine keeps its own two, held by [`P4949`].
fn kept_alone(dir: &std::path::Path) {
    let held = dir.join("held");
    std::fs::create_dir_all(&held).expect("the held folder stands");
    let keeps = json!({
        "id": ALONE, "command": ["pi"], "folder": dir, "holder": std::process::id(),
        "pid": P4949, "parked": false, "since": "2026-11-28T06:00:00Z",
    });
    let record = keeps.to_string();
    std::fs::write(held.join(format!("{ALONE}.json")), record).expect("its record is written");
    std::fs::write(held.join(format!("{ALONE}.sock")), "").expect("its socket stands");
}

/// The ask of how this node's own machine is reached, and each move.
fn its_machine() -> Value {
    json!({"Sense": {"senses": ["machines/skiff on=reach"]}})
}

// A session on a worker machine reaches only the worker socket, so a
// sense of the node's cells it can't ask there is one it polls for:
// asked once there, it is told how the node's machine stands, as the
// node's socket tells a place, though the node wasn't started to take
// what cells sense through it, since what the node reads of itself
// is open to every cell. The log says which hold sensed it, and what
// of it a hold the realm's reads hold to its own machine senses.
#[tokio::test]
async fn a_session_in_a_hold_senses_the_node_through_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    // A hold of this case's own, since the log says a line once a
    // minute for the whole program, so another case's ask by the same
    // hold would leave this one unsaid.
    let given = worker_machine(dir.path(), Some(P4949), false);
    kept_alone(dir.path());
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let mut place = Client::connect(&worker).patient(PATIENCE);
        assert_eq!(
            place.ask(&its_machine()),
            json!({"Ok": "Sensing"}),
            "taken as the node's socket takes it"
        );
        let whole = place.next();
        assert_eq!(
            whole["told"][0]["unit"], "machines/skiff/skiff",
            "how the node's machine stands: {whole}"
        );
        assert_eq!(
            whole["told"][0]["fields"]["reach"], "ready",
            "as the node reaches itself: {whole}"
        );
        assert_eq!(
            whole["told"][0]["changed"],
            json!([]),
            "told whole, nothing changed: {whole}"
        );
    })
    .await
    .expect("the worker's side ran");
    assert_eq!(
        said_starting(&format!("{ALONE}, held here, senses")),
        [format!(
            "{ALONE}, held here, senses what the node reads of its own machine"
        )],
        "said by its hold, with no word of the ask; its node's sessions run as its own account"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// The node tells a sense's lines to a process it holds to a hold, as
// it reads a cell's tray for one, so a process of the worker's account
// in no hold is told why and nothing of the node.
#[tokio::test]
async fn a_process_in_no_hold_senses_nothing_through_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_machine(dir.path(), None, false);
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let answer = Client::connect(&worker)
            .patient(PATIENCE)
            .ask(&its_machine());
        let why = json!({"Err": "this process runs in no hold here"});
        assert_eq!(answer, why, "why, and nothing of the node");
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// Each place holds a connection and a look at the tray each move, so
// the worker socket keeps sixteen at once, and its sessions, however
// many sense, take none of the sixteen the node's own socket keeps for
// the person's page.
#[tokio::test]
async fn the_workers_sessions_take_none_of_the_places_of_the_nodes_own_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_machine(dir.path(), Some(P4242), false);
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let mut places = Vec::new();
        for _ in 0..16 {
            let mut place = Client::connect(&worker).patient(PATIENCE);
            assert_eq!(
                place.ask(&its_machine()),
                json!({"Ok": "Sensing"}),
                "each of the sixteen is taken"
            );
            place.next();
            places.push(place);
        }
        assert_eq!(
            Client::connect(&worker)
                .patient(PATIENCE)
                .ask(&its_machine()),
            json!({"Err": "16 places sense this node through its worker socket already: one \
                           more is taken once one hangs up"}),
            "the seventeenth is told why and when"
        );
        let asked = json!({"Sense": {"senses": ["machines/skiff on=reach"], "after": 0}});
        assert_eq!(
            Client::connect(&socket).patient(PATIENCE).ask(&asked),
            json!({"Ok": "Sensing"}),
            "the node's own socket still takes a place"
        );
        places.pop();
        // A wait for the node to see the hang-up, not a bound on a step.
        let deadline = std::time::Instant::now() + PATIENCE;
        loop {
            let mut place = Client::connect(&worker).patient(PATIENCE);
            if place.ask(&its_machine()) == json!({"Ok": "Sensing"}) {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "a place is taken once one hangs up"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

/// The units of the node's cells a hold of `machine` is told when it
/// senses them all through the worker socket.
async fn cells_told(machine: &Shared<Memory>) -> Vec<Value> {
    super::super::own::woken(machine);
    let mut place = client_of(machine).patient(PATIENCE);
    tokio::task::spawn_blocking(move || {
        let asked = json!({"Sense": {"senses": ["cells/skiff"]}});
        assert_eq!(place.ask(&asked), json!({"Ok": "Sensing"}), "taken");
        let whole = place.next();
        let told = whole["told"].as_array().expect("what it is told").iter();
        told.map(|told| told["unit"].clone()).collect()
    })
    .await
    .expect("the worker's side ran")
}

// What the node says of its cells is a line for every session it lists
// on every machine, with its title and quest, which a read of the realm
// tells a strict hold none of; so a strict hold that senses the node's
// cells is told its own machine's alone.
#[tokio::test]
async fn a_strict_hold_senses_its_own_machines_cells_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let strict = machine_saying(dir.path(), Some("\"strict\""));
    let told = cells_told(&strict).await;
    assert!(!told.is_empty(), "told skiff's sessions: {told:?}");
    let own = |unit: &Value| {
        unit.as_str()
            .is_some_and(|unit| unit.starts_with("cells/skiff/skiff/"))
    };
    assert!(
        told.iter().all(own),
        "skiff's sessions alone, none of tern's: {told:?}"
    );
}

// A hold started looser than strict reads the realm, so it is told the
// cells of every machine the node lists.
#[tokio::test]
async fn a_hold_that_reads_the_realm_senses_every_machines_cells() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let fenced = machine_saying(dir.path(), Some("\"fence\""));
    let told = cells_told(&fenced).await;
    assert!(
        told.contains(&json!("cells/skiff/tern/FAR001")),
        "tern's session among them: {told:?}"
    );
}

// A hold's session may say strict after it began, so a place its hold
// opened while it read the realm reads no more from the next move on,
// as a read of the realm opened before is ended.
#[tokio::test]
async fn a_place_whose_session_says_strict_since_is_ended_at_the_next_move() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let fenced = machine_saying(dir.path(), Some("\"fence\""));
    super::super::own::woken(&fenced);
    let mut place = client_of(&fenced).patient(PATIENCE);
    let asked = json!({"Sense": {"senses": ["cells/skiff"]}});
    let mut place = tokio::task::spawn_blocking(move || {
        assert_eq!(place.ask(&asked), json!({"Ok": "Sensing"}), "taken");
        place.next();
        place
    })
    .await
    .expect("the worker's side ran");
    crate::hold::say_fenced(&fenced.held, "5e551011", crate::declared::Kind::Strict)
        .expect("strict is said beside its hold");
    let tern = json!({"unit": "cells/skiff/tern/NEW001", "fields": {"state": "busy"}});
    let now = jiff::Timestamp::now().as_millisecond();
    fenced
        .sensing
        .tray
        .found("cells", &[tern], now)
        .expect("a move of a cell is taken");
    let why = format!(
        "5e551011 runs in the strict fence, as its session has said since this connection \
         opened, so it reads its own machine's cells alone{STRICT_ENDS}"
    );
    tokio::task::spawn_blocking(move || {
        assert_eq!(place.next(), json!({"Err": why}), "told why, not the move");
        assert!(place.hung_up(), "and hung up on");
    })
    .await
    .expect("the worker's side ran");
}
