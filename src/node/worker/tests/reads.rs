//! The realm read through the worker socket by a room's session, which
//! can't open the node's own: every session and machine, where work
//! would go, and what a read of the cells lists, from a hold the node
//! started looser than strict; its own machine's cells alone from any
//! other.

use std::fs;
use std::io::{BufRead as _, BufReader};
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::super::super::Shared;
use super::{Client, own_uid, presence, whole_for_its_own_alone, worker_within};
use crate::link::membership::{Membership as _, Realm};
use crate::mesh;
use crate::node::tests::{P4242, P4343};
use crate::store::Store as _;
use crate::store::memory::Memory;
use crate::wire::Request;

/// Skiff as a room, its sessions run as an account of their own: the
/// reading lane's own session in hold 5e551011, where this process runs
/// below its program 4242, another lane's beside it, and one of tern's.
/// Its node said it started 5e551011 in the fence `said` names, if any.
pub(super) fn room(dir: &Path, said: Option<&str>) -> Shared<Memory> {
    room_below(dir, said, Some(P4242))
}

/// Says, in `dir`'s stand-in for `/proc`, that this process started
/// `ticks` after the machine did.
pub(super) fn started(dir: &Path, ticks: u64) {
    let pid = std::process::id();
    let zeros = "0 ".repeat(17);
    let stat = format!("{pid} (pi) S 1 {zeros}{ticks} 0 0\n");
    fs::write(dir.join("proc").join(pid.to_string()).join("stat"), stat)
        .expect("when it started is written");
}

/// [`room`], with this process below `program`: 4242 is the program of
/// 5e551011, 4343 of b0b0d1ce, and none is in no hold.
pub(super) fn room_below(dir: &Path, said: Option<&str>, program: Option<u32>) -> Shared<Memory> {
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
    let mut given = worker_within(dir, program);
    // As a node makes it, whatever this run's mask leaves a new folder.
    fs::set_permissions(&given.held, fs::Permissions::from_mode(0o700))
        .expect("the folder of holds is the node's alone");
    // A build's sandbox shows root as nobody, 65534.
    given.runs.declarers = vec![0, 65534];
    started(dir, 500);
    if let Some(said) = said {
        let file = given.held.join("5e551011.fenced");
        fs::write(&file, said).expect("its fence is said");
        // As the node writes it, whatever this run's mask.
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600))
            .expect("its fence is the node's alone to write");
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
pub(in crate::node) fn client_of(room: &Shared<Memory>) -> Client {
    client_with(room, &super::super::Holdings::default())
}

/// [`client_of`], its connection kept among `holdings`, so two of them
/// are one process's as the node's own are.
pub(super) fn client_with(room: &Shared<Memory>, holdings: &super::super::Holdings) -> Client {
    let (ours, theirs) = tokio::net::UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(super::super::serve(
        theirs,
        room.clone(),
        super::super::socket::Answers {
            uid: own_uid(),
            senses: false,
        },
        holdings.clone(),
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
        // Nowhere, as this node runs nothing; and judged for the fence
        // its hold started in, where the node's own socket, asked by a
        // process it can tell nothing of, judges for the strict one.
        let placed = reader.ask(&json!({"Place": {"needs": [{"machine": "skiff"}]}}));
        let miss = &placed["Ok"]["Placement"]["refused"]["misses"][0];
        let why = miss["because"][0]["refuses"]["why"].as_str();
        assert!(
            miss["machine"] == "skiff"
                && why.is_some_and(|why| why.contains("can't say how a fenced command runs")),
            "where work would go, placed as for its hold's fence: {placed}"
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
    // A machine of the realm's beside its own, which the node knows of
    // and a read of its own machine's cells never lists (#719's
    // fix-after).
    room.store
        .put_machine(&crate::placement::tests::machine("tern", "linux", 32, &[]))
        .expect("tern's word is kept");
    let known = answered(room, Request::Machines);
    assert!(
        known["Ok"]["Machines"]
            .as_array()
            .is_some_and(|all| all.iter().any(|one| one["name"] == "tern")),
        "the node knows of another machine: {known}"
    );
    // And has measured its own, as a node that runs has, so the read
    // keeps one machine and passes over one.
    let _ = room.keep_measured(&room.measure());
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
        let machines: Vec<&Value> = read["Ok"]["Cells"]["machines"]
            .as_array()
            .expect("the machines it reads")
            .iter()
            .map(|one| &one["name"])
            .collect();
        assert_eq!(machines, ["skiff"], "its own machine and no other: {read}");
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

/// Why `room` refuses this process `ask`, a read of the realm.
async fn refused(room: &Shared<Memory>, ask: Value) -> String {
    let mut client = client_of(room);
    let answer = tokio::task::spawn_blocking(move || client.ask(&ask))
        .await
        .expect("the reader's run");
    answer["Err"]
        .as_str()
        .or_else(|| answer["error"]["message"].as_str())
        .unwrap_or_else(|| panic!("it is refused: {answer}"))
        .to_owned()
}

// A room's sessions reach the node through the worker socket alone,
// a watch of the cells asking every two seconds, and those answers
// were still made, and written as JSON, on the thread every
// link's hearing and sending shares, as the node's own socket's were.
#[tokio::test]
async fn a_read_through_the_worker_socket_is_answered_apart_from_the_nodes_thread() {
    use crate::node::{ANSWERED_HERE, AS_A_LINE_BEGINS};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let reader = client_of(&room);
    let written = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    AS_A_LINE_BEGINS.set(Some(Box::new({
        let written = written.clone();
        move || written.set(written.get() + 1)
    })));
    let answered = ANSWERED_HERE.get();
    let asked = tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        ["Machines", "Sessions", "Builders"].map(|ask| reader.ask(&json!(ask)))
    })
    .await
    .expect("asked");
    AS_A_LINE_BEGINS.set(None);
    let [machines, sessions, builders] = asked;
    assert!(machines["Ok"]["Machines"].is_array(), "{machines}");
    assert!(sessions["Ok"]["Sessions"].is_array(), "{sessions}");
    assert!(builders["Ok"]["Builders"].is_array(), "{builders}");
    assert_eq!(
        (ANSWERED_HERE.get() - answered, written.get()),
        (1, 1),
        "the builders' alone is made, and written, on the thread every link shares"
    );
}

// The council on #778: a placement asked there was kept in the node's
// placements log, health named every source the node has, only a list
// was shown held to the seven kinds, and the ask shown refused was one
// no socket reads.
#[tokio::test]
async fn a_read_through_the_worker_socket_keeps_nothing_and_tells_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = room(dir.path(), Some("\"fence\""));
    let kept = dir.path().join("placements");
    room.placements = Some(Arc::new(crate::placements::Log::at(kept.clone())));
    // Every record the node holds of a kind no read of the cells lists,
    // each of which its own socket gets by its key.
    let listed = [
        "builder", "formed", "machine", "receptor", "session", "team", "woven",
    ];
    let mut keys: Vec<String> = crate::daemon::Holds::kinds(&room)
        .into_keys()
        .filter(|kind| !listed.contains(&kind.as_str()))
        .filter_map(|kind| crate::daemon::Holds::records(&room, &kind))
        .flat_map(std::collections::BTreeMap::into_keys)
        .collect();
    assert!(!keys.is_empty(), "the node holds some");
    let session = crate::daemon::Holds::records(&room, "session")
        .and_then(|sessions| sessions.into_keys().next())
        .expect("a session it holds");
    keys.push(session.clone());
    // Each a line the node's own socket takes, so none is refused for
    // want of reading.
    let others = [
        json!({"Start": {"work": {}, "command": ["pi"]}}),
        json!({"PlaceToStart": {}}),
        json!("Machine"),
        // What a link's end says of a carry it runs for the person is
        // the node's own socket's to take, marked or not.
        json!({"Steer": {
            "address": "7WRKR1", "proven": true,
            "steer": {"act": "carry", "to": "kite", "from": "person"},
        }}),
        json!({"Takes": {"starts": [], "proven": true}}),
    ];
    let after: Vec<Client> = others.iter().map(|_| client_of(&room)).collect();
    let first: Vec<Client> = others.iter().map(|_| client_of(&room)).collect();
    let (reader, cells) = (client_of(&room), client_of(&room));
    tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        let placed = reader.ask(&json!({"Place": {"needs": [{"machine": "skiff"}]}}));
        assert_eq!(
            placed["Ok"]["Placement"]["refused"]["misses"][0]["machine"], "skiff",
            "where work would go, which is nowhere, as this node runs nothing: {placed}"
        );
        assert!(
            !kept.exists(),
            "and nothing of it is kept for the placements' monitor"
        );
        for ((ask, mut after), mut first) in others.iter().zip(after).zip(first) {
            assert!(
                serde_json::from_value::<Request>(ask.clone()).is_ok(),
                "an ask of the node's own socket: {ask}"
            );
            assert!(after.ask(&json!("Builders"))["Ok"].is_object(), "a read");
            for (client, why) in [
                (&mut after, "not a read of the realm"),
                (&mut first, "not an ask of the worker socket"),
            ] {
                let refused = client.ask(ask);
                assert!(
                    refused["Err"]
                        .as_str()
                        .is_some_and(|said| said.starts_with(why)),
                    "{ask} is refused, as {why}: {refused}"
                );
            }
        }
        let mut cells = cells;
        let hello = cells.ask(&json!({"id": 1, "ask": "hello"}));
        let kinds: Vec<&String> = hello["kinds"]
            .as_object()
            .expect("its kinds")
            .keys()
            .collect();
        assert_eq!(
            kinds,
            [
                "builder", "formed", "machine", "receptor", "session", "team", "woven"
            ],
            "it says only what a read of the cells lists: {hello}"
        );
        let watched = cells.ask(&json!({"id": 2, "ask": "watch", "kind": "message"}));
        assert_eq!(
            watched["error"]["code"], "unknown-kind",
            "no other kind is watched: {watched}"
        );
        let got = cells.ask(&json!({"id": 3, "ask": "get", "keys": keys}));
        let got: Vec<&Value> = got["records"]
            .as_array()
            .expect("what it got")
            .iter()
            .map(|record| &record["key"])
            .collect();
        assert_eq!(got, [&json!(session)], "nor got, as a session is");
        let health = cells.ask(&json!({"id": 4, "ask": "health"}));
        assert!(
            health["state"] == "answering" && health.get("sources").is_none(),
            "that it answers, and nothing of its sources: {health}"
        );
    })
    .await
    .expect("the reader's run");
}

// The fence a hold started in is the least it runs in: a session may
// switch its fence on after its pi began. The second council on #778
// found the first fix looked for the hold in a field the node strips
// from every presence sent here, so it never fired on a room: what a
// session tells the node of its fence, in the presence it sends from
// its hold, is what the node holds it to, whether or not that presence
// is still here, and a fence the node can't read counts as strict.
#[tokio::test]
async fn a_hold_whose_session_has_run_strict_since_reads_as_a_strict_one() {
    for word in ["strict", "tight"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let room = room(dir.path(), Some("\"fence\""));
        says_its_fence(&room, "01c3", Some(json!(word))).await;
        reads_its_own_machine_alone(&room, "runs in the strict fence").await;
        // Said again, a strict word already there is not written again,
        // so a fence left beside no record stays until one is (the
        // council on what bounds the sweep).
        let left = room.held.join("gone1.fenced");
        fs::write(&left, "fence").expect("a fence left beside no record");
        says_its_fence(&room, "01c6", Some(json!(word))).await;
        assert!(left.exists(), "{word} said again wrote no fence");
        // Nor does its start's word, where that reaches the node after
        // (the owner's round on #778).
        crate::hold::say_fenced(&room.held, "5e551011", crate::declared::Kind::Fence)
            .expect("the fence it started in is said");
        reads_its_own_machine_alone(&room, "runs in the strict fence").await;
        // Nothing it says later loosens it (third council on #778).
        says_its_fence(&room, "01c4", Some(json!("fence"))).await;
        says_its_fence(&room, "01c5", None).await;
        reads_its_own_machine_alone(&room, "runs in the strict fence").await;
    }
}

/// Has a session new to `room`, in this process's hold, say `fence` of
/// itself in the presence it sends, or say none, on a connection of its
/// own that goes once it is present, and its presence with it.
async fn says_its_fence(room: &Shared<Memory>, session: &'static str, fence: Option<Value>) {
    let mut present = client_of(room);
    let mut says = presence(session, &format!("NEW{session}"));
    if let Some(fence) = fence {
        says["fence"] = fence;
    }
    let said =
        tokio::task::spawn_blocking(move || present.ask(&json!({"Presence": {"presence": says}})))
            .await
            .expect("the session's run");
    assert_eq!(said, json!({"Ok": "Present"}), "{session} is present");
}

// The third council on #778: nothing showed a session that says the
// fence it was started in, or none, as every session on a room says
// with each presence, leaves its hold reading the realm.
#[tokio::test]
async fn a_hold_whose_session_says_no_stricter_fence_still_reads_the_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let said = [
        Some(json!("fence")),
        Some(json!("none")),
        Some(Value::Null),
        None,
    ];
    for (fence, session) in said.into_iter().zip(["01c3", "01c4", "01c5", "01c6"]) {
        says_its_fence(&room, session, fence.clone()).await;
        let mut reader = client_of(&room);
        let read = tokio::task::spawn_blocking(move || reader.ask(&json!("Sessions")))
            .await
            .expect("the reader's run");
        assert!(
            read["Ok"]["Sessions"].is_array(),
            "its hold reads the realm after a session there says {fence:?}: {read}"
        );
    }
}

// The third council on #778: a connection judged before its hold's
// session said strict went on reading the realm for as long as it
// stayed.
#[tokio::test]
async fn a_connection_that_reads_already_reads_no_more_once_its_hold_says_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut wire, mut listed) = (client_of(&room), client_of(&room));
    let (mut wire, mut listed) = tokio::task::spawn_blocking(move || {
        let read = wire.ask(&json!("Sessions"));
        assert!(read["Ok"]["Sessions"].is_array(), "it reads: {read}");
        listed.ask(&json!({"id": 1, "ask": "hello"}));
        let held = listed.ask(&json!({"id": 2, "ask": "list", "kind": "session"}));
        assert!(held["records"].is_array(), "and lists: {held}");
        (wire, listed)
    })
    .await
    .expect("the readers' run");
    says_its_fence(&room, "01c3", Some(json!("strict"))).await;
    tokio::task::spawn_blocking(move || {
        let refused = wire.ask(&json!("Sessions"));
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("runs in the strict fence")),
            "the connection that read is refused the next: {refused}"
        );
        let refused = listed.ask(&json!({"id": 3, "ask": "list", "kind": "session"}));
        assert!(
            refused["records"].is_null() && refused["error"].is_object(),
            "and the one that listed lists no more: {refused}"
        );
    })
    .await
    .expect("the readers' run");
}

// The fourth council on #778: a watch opened before its hold's session
// said strict read on from the build the node shares among its watches,
// which never asked whether the hold still read.
#[tokio::test]
async fn a_watch_opened_already_is_sent_no_more_of_the_realm_once_its_hold_says_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let mut watching = client_of(&room);
    let (mut watching, held) = tokio::task::spawn_blocking(move || {
        watching.ask(&json!({"id": 1, "ask": "hello"}));
        let first = watching.ask(&json!({"id": 2, "ask": "watch", "kind": "session"}));
        let held = first["records"].as_array().map_or(0, Vec::len);
        assert!(held > 0, "the realm's sessions, watched: {first}");
        (watching, held)
    })
    .await
    .expect("the watcher's run");
    says_its_fence(&room, "01c3", Some(json!("strict"))).await;
    // A session comes, which every watch of sessions is told.
    room.store
        .start_here("01d9", presence("01d9", "NEW01d9"), true);
    room.read_sessions();
    tokio::task::spawn_blocking(move || {
        let mut next = String::new();
        watching
            .lines
            .read_line(&mut next)
            .expect("the watch's next line");
        let next: Value = serde_json::from_str(&next).expect("a line of JSON");
        assert!(
            next["changed"].as_array().is_some_and(Vec::is_empty)
                && next["gone"].as_array().map(Vec::len) == Some(held),
            "it is sent that each is gone, and no session come since: {next}"
        );
    })
    .await
    .expect("the watcher's run");
}

// The fourth council on #778: nothing showed that the node's word is
// its own alone to write whatever was there, that it is written through
// no link, or that a number another process has taken marks no hold.
#[tokio::test]
async fn the_nodes_word_is_written_as_its_own_alone_and_through_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let file = dir.path().join("held").join("5e551011.fenced");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).expect("it is opened");
    says_its_fence(&room, "01c3", Some(json!("strict"))).await;
    let mode = fs::metadata(&file).expect("its fence is said").mode();
    assert_eq!(mode & 0o777, 0o600, "written as the node's alone");
    assert_eq!(fs::read_to_string(&file).expect("it reads"), "\"strict\"");
}

#[tokio::test]
async fn a_link_in_the_place_of_the_nodes_word_is_written_through_by_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let file = dir.path().join("held").join("5e551011.fenced");
    let elsewhere = dir.path().join("elsewhere");
    fs::write(&elsewhere, "\"fence\"").expect("a file elsewhere");
    std::os::unix::fs::symlink(&elsewhere, &file).expect("a link in the fence's place");
    says_its_fence(&room, "01c3", Some(json!("strict"))).await;
    assert_eq!(
        fs::read_to_string(&elsewhere).expect("it reads"),
        "\"fence\"",
        "nothing is written through the link"
    );
    assert!(fs::symlink_metadata(&file).is_err(), "and the link is gone");
}

// A presence the node refuses says what it says of its fence all the
// same (fourth council): here one that names no session.
#[tokio::test]
async fn a_presence_refused_still_marks_its_hold_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let mut present = client_of(&room);
    let said = tokio::task::spawn_blocking(move || {
        present.ask(&json!({"Presence": {"presence": {"fence": "strict"}}}))
    })
    .await
    .expect("the sender's run");
    assert!(said["Err"].is_string(), "it is refused: {said}");
    reads_its_own_machine_alone(&room, "runs in the strict fence").await;
}

#[tokio::test]
async fn a_process_that_took_a_senders_number_marks_no_hold_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let mut present = client_of(&room);
    // The node has read who connected once its task waits on a line.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let mut says = presence("01c3", "NEW01c3");
    says["fence"] = json!("strict");
    let said =
        tokio::task::spawn_blocking(move || present.ask(&json!({"Presence": {"presence": says}})))
            .await
            .expect("the sender's run");
    assert_eq!(said, json!({"Ok": "Present"}), "it is present");
    let file = dir.path().join("held").join("5e551011.fenced");
    assert_eq!(
        fs::read_to_string(file).expect("its fence is said"),
        "\"fence\"",
        "another process by then, so the hold it runs in isn't the sender's"
    );
    let mut reader = client_of(&room);
    let read = tokio::task::spawn_blocking(move || reader.ask(&json!("Sessions")))
        .await
        .expect("the reader's run");
    assert!(
        read["Ok"]["Sessions"].is_array(),
        "so it still reads: {read}"
    );
}

// Who asks is the process the kernel names and the hold it runs below,
// never what a session says: one in no hold reads nothing, and one in a
// strict hold reads as it though another hold beside it is fenced.
#[tokio::test]
async fn the_hold_that_reads_is_the_one_the_asking_process_runs_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = room_below(dir.path(), Some("\"fence\""), None);
    let why = refused(&nowhere, json!("Sessions")).await;
    assert!(why.contains("runs in no hold"), "below no hold: {why}");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let beside = room_below(dir.path(), Some("\"fence\""), Some(P4343));
    let said = dir.path().join("held").join("b0b0d1ce.fenced");
    fs::write(&said, "\"strict\"").expect("its fence is said");
    fs::set_permissions(&said, fs::Permissions::from_mode(0o600))
        .expect("its fence is the node's alone to write");
    let why = refused(&beside, json!("Sessions")).await;
    assert!(
        why.contains("b0b0d1ce runs in the strict fence"),
        "below the strict hold, whatever is said of the fenced one: {why}"
    );
}

// A process's number is taken again once it ends, so a strict hold could
// connect, let that process end, and wait for a fenced hold's to take
// its number before asking (council on #778). Only the process that
// started when the one that connected did is judged as it.
#[tokio::test]
async fn a_process_that_took_an_askers_number_reads_nothing_of_the_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let mut client = client_of(&room);
    // The node has read who connected once its task waits on a line.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let answer = tokio::task::spawn_blocking(move || client.ask(&json!("Sessions")))
        .await
        .expect("the reader's run");
    assert!(
        answer["Err"]
            .as_str()
            .is_some_and(|why| why.contains("took its number")),
        "another process by then: {answer}"
    );
    // One whose start can't be read is told from no other.
    let stat = dir
        .path()
        .join("proc")
        .join(std::process::id().to_string())
        .join("stat");
    fs::remove_file(stat).expect("its start is unsaid");
    let why = refused(&room, json!("Sessions")).await;
    assert!(why.contains("took its number"), "no start read: {why}");
}

// What says a hold's fence is the node's word only where no other
// account may write the folder it is said in (HBZALA and the council on
// #778).
#[tokio::test]
async fn a_folder_of_holds_others_may_change_says_no_holds_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let unread = "can't be read as this node's word alone";
    let held = dir.path().join("held");
    let open = fs::Permissions::from_mode(0o777);
    fs::set_permissions(&held, open).expect("the folder is opened");
    reads_its_own_machine_alone(&room, unread).await;
    // Which folder and how is the node's to know (second council).
    let why = refused(&room, json!("Sessions")).await;
    let folder = dir.path().to_string_lossy().into_owned();
    assert!(
        !why.contains(&folder),
        "no path of the node's is told: {why}"
    );
    // The file is held to the same as it is opened to be read (the
    // round on the change after #778): one another account may write,
    // and a link to one that says a fence, are no word of the node's.
    fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).expect("the folder is shut");
    let said = held.join("5e551011.fenced");
    fs::set_permissions(&said, fs::Permissions::from_mode(0o620)).expect("the file is opened");
    reads_its_own_machine_alone(&room, unread).await;
    let elsewhere = dir.path().join("elsewhere");
    fs::rename(&said, &elsewhere).expect("the file is moved");
    fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o600)).expect("the file is shut");
    std::os::unix::fs::symlink(&elsewhere, &said).expect("a link stands in its place");
    reads_its_own_machine_alone(&room, unread).await;
    // Put back as the node wrote it, it is the node's word again.
    fs::rename(&elsewhere, &said).expect("the file is put back");
    let mut reader = client_of(&room);
    let read = tokio::task::spawn_blocking(move || reader.ask(&json!("Sessions")))
        .await
        .expect("the reader's run");
    assert_eq!(
        sessions_in(&read),
        ["01a1", "01b2", "02f9"],
        "the realm is read whole again: {read}"
    );
}

// A read of this machine's cells says how far its hold reads, so the
// command tells a hold refused the realm from a read of it that failed.
#[tokio::test]
async fn a_read_of_its_own_machines_cells_says_how_far_its_hold_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let fenced = room(dir.path(), Some("\"fence\""));
    let strict_dir = tempfile::tempdir().expect("a temporary folder");
    let strict = room(strict_dir.path(), Some("\"strict\""));
    let (whole, alone) = (client_of(&fenced), client_of(&strict));
    tokio::task::spawn_blocking(move || {
        let (mut whole, mut alone) = (whole, alone);
        let read = whole.ask(&json!({"Cells": {}}));
        let cells = &read["Ok"]["Cells"];
        assert!(
            cells["whole"] == true && cells.get("alone").is_none(),
            "a fenced hold reads the realm whole: {read}"
        );
        let read = alone.ask(&json!({"Cells": {}}));
        let cells = &read["Ok"]["Cells"];
        assert!(
            cells.get("whole").is_none()
                && cells["alone"]
                    .as_str()
                    .is_some_and(|why| why.contains("runs in the strict fence")),
            "a strict hold reads this machine alone, and why: {read}"
        );
    })
    .await
    .expect("the reader's run");
}
