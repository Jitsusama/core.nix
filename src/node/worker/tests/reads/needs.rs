//! The tests of what a need reads of a room's node, through the worker
//! socket: the realm's cells, the ties its messages make and the hubs
//! of the subjects its sessions declare, as a session's harness lists
//! them of a node's own socket to find who works on a thing. A module
//! of `../reads.rs` that shares its helpers. A hold the node started
//! looser than strict lists them as it reads the realm's sessions.

use std::collections::BTreeSet;
use std::io::BufRead as _;
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

use super::super::presence;
use super::{answered, client_of, room};
use crate::daemon::Holds as _;
use crate::facts;
use crate::node::Shared;
use crate::store::Store as _;
use crate::store::memory::Memory;
use crate::wire::{Draft, Request};

/// Stands a cell on `room`'s machine that declares a subject, and has
/// a peer elsewhere put a question to the lane beside the reading one.
fn talked(room: &Shared<Memory>) {
    let mut eases = presence("01c3", "EASES1");
    eases["subjects"] = json!(["mycelium:easing"]);
    room.store.start_here("01c3", eases, true);
    room.read_sessions();
    asks(room, "KESTRL", "@OTHER1");
}

/// Has `from` put a question to `to`, which the node reads, each
/// under an id of its own.
fn asks(room: &Shared<Memory>, from: &str, to: &str) {
    static ASKED: AtomicU32 = AtomicU32::new(1);
    let nth = ASKED.fetch_add(1, Ordering::Relaxed);
    let now = jiff::Timestamp::now();
    let id = format!("{}-{from}-1-{nth:08}", now.as_millisecond());
    let body = json!({
        "v": 1, "id": id, "at": now.to_string(), "from": from,
        "to": [to], "intent": "question", "text": "which build is yours?",
        "pid": 1,
    });
    room.store.send_here(&id, body);
    room.read_message(&id);
}

/// Has slack's receptor on skiff feed the cell at `address` a find,
/// as the node's feeding speaks one, which the node reads.
pub(super) fn fed(room: &Shared<Memory>, address: &str) {
    let draft = json!({
        "from": "slack@skiff", "groups": [format!("peer.{}", address.to_lowercase())],
        "intent": "fyi", "text": "a thread moved",
    });
    let draft: Draft = serde_json::from_value(draft).expect("a draft");
    room.speak(&draft).expect("its feeding is said");
    room.read_messages();
}

/// The ties `room`'s node holds, those of what was found and those
/// of talk.
fn held(room: &Shared<Memory>) -> (BTreeSet<String>, BTreeSet<String>) {
    room.records("tie")
        .map(|ties| ties.into_keys().collect::<BTreeSet<String>>())
        .unwrap_or_default()
        .into_iter()
        .partition(|tie| tie.contains("receptor:"))
}

/// The keys of the records `listed`, a list's answer, holds.
fn keys(listed: &Value) -> BTreeSet<String> {
    listed["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["key"].as_str().map(str::to_owned))
        .collect()
}

// A need asked from a room went nowhere on 8 December 2026: a session's
// harness finds who works on a thing by listing its node's cells, ties
// and hubs, and a room's seat has the worker socket and no other,
// which listed none of the three, though its node holds them all (387
// of 426 sessions sat on rooms that day). They are listed there as the
// node's own socket lists them, to a hold that reads the realm, and
// nothing is asked of another machine for them.
#[tokio::test]
async fn a_fenced_hold_on_a_room_lists_the_cells_ties_and_hubs_a_need_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    talked(&room);
    let held = |kind: &str| room.records(kind).map_or(0, |records| records.len());
    let held = [held("cell"), held("tie"), held("hub")];
    assert!(
        held.iter().all(|kind| *kind > 0),
        "the node holds cells, ties and hubs: {held:?}"
    );
    let lists = client_of(&room);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        let hello = lists.ask(&json!({"id": 1, "ask": "hello"}));
        assert!(
            ["cell", "tie", "hub"]
                .iter()
                .all(|kind| hello["kinds"][kind].is_object()),
            "its hello names the three kinds: {hello}"
        );
        let cells = keys(&lists.ask(&json!({"id": 2, "ask": "list", "kind": "cell"})));
        assert_eq!(cells.len(), held[0], "every cell its node holds: {cells:?}");
        let ties = keys(&lists.ask(&json!({"id": 3, "ask": "list", "kind": "tie"})));
        assert!(
            ties.len() == held[1]
                && ties.iter().any(|tie| {
                    tie.starts_with("tie:") && tie.contains("KESTRL") && tie.contains("OTHER1")
                }),
            "every tie of talk its node holds, the question's among them: {ties:?}"
        );
        let subjects = json!({
            "id": 4, "ask": "list", "kind": "hub", "fields": ["hub", "fits", "hubs"],
        });
        let hubs = lists.ask(&subjects);
        assert!(
            keys(&hubs) == BTreeSet::from(["hub:mycelium:easing".to_owned()])
                && hubs["records"][0].to_string().contains("EASES1"),
            "the hub of the subject a cell here declares, naming it: {hubs}"
        );
        let another = lists.ask(&json!({"id": 5, "ask": "list", "kind": "message"}));
        assert_eq!(
            another["error"]["code"], "unknown-kind",
            "and still no kind beyond those listed: {another}"
        );
    })
    .await
    .expect("the reader's run");
}

// A fenced hold on a room was handed, with the ties a need walks, the
// ties of what was found: which source's finds reach which cell, when
// and how often, of every cell there. That is the node's count of its
// finds, which a need's walk of ties between cells doesn't read, so
// the door hands such a hold no tie a receptor ends, listed or got,
// and every tie of talk as before. Which source a cell wants is said
// in its presence all the same, and is no part of what this keeps.
#[tokio::test]
async fn a_fenced_hold_on_a_room_is_handed_no_tie_a_receptor_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    talked(&room);
    let now = jiff::Timestamp::now().as_millisecond();
    room.tie_fed("slack", &BTreeSet::from(["EASES1".to_owned()]), now);
    let (found, talk) = held(&room);
    assert!(
        found.len() == 2
            && found
                .iter()
                .any(|tie| tie.starts_with("tie:EASES1~receptor:slack@")),
        "the node holds the find's tie and its receptor's own: {found:?}"
    );
    assert!(!talk.is_empty(), "and ties of talk");
    let lists = client_of(&room);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let ties = keys(&lists.ask(&json!({"id": 2, "ask": "list", "kind": "tie"})));
        assert_eq!(ties, talk, "every tie of talk and no tie of a find");
        let both: Vec<&String> = found.iter().chain(&talk).collect();
        let got = keys(&lists.ask(&json!({"id": 3, "ask": "get", "keys": both})));
        assert_eq!(got, talk, "nor is one got by its key");
    })
    .await
    .expect("the reader's run");
}

// The council on that cut: a list and a get read a kind one way and a
// watch the other, and only the first was shown to hand no tie of a
// find. A watch is sent nothing of a find that counts, at its opening
// or after, and still every tie of talk. The find after and the talk
// after reach it as one build here: a watch woken by a find alone is
// sent no line, which nothing here could wait on.
#[tokio::test]
async fn a_watch_of_the_ties_at_a_rooms_door_is_sent_no_tie_a_receptor_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    talked(&room);
    let now = jiff::Timestamp::now().as_millisecond();
    room.tie_fed("slack", &BTreeSet::from(["EASES1".to_owned()]), now);
    let (found, talk) = held(&room);
    assert!(
        !found.is_empty() && !talk.is_empty(),
        "the node holds a find's ties and ties of talk: {found:?} {talk:?}"
    );
    let watching = client_of(&room);
    let mut watching = tokio::task::spawn_blocking(move || {
        let mut watching = watching;
        watching.ask(&json!({"id": 1, "ask": "hello"}));
        let first = keys(&watching.ask(&json!({"id": 2, "ask": "watch", "kind": "tie"})));
        assert_eq!(
            first, talk,
            "every tie of talk, watched, and no tie of a find"
        );
        watching
    })
    .await
    .expect("the watcher's run");
    // A find feeds another cell, which the node counts, and then a cell
    // talks, which every watch of the ties is told.
    room.tie_fed("forge", &BTreeSet::from(["OTHER1".to_owned()]), now);
    assert!(
        held(&room).0.len() > found.len(),
        "the node holds the later find's tie too"
    );
    asks(&room, "EASES1", "@KESTRL");
    tokio::task::spawn_blocking(move || {
        let mut next = String::new();
        watching
            .lines
            .read_line(&mut next)
            .expect("the watch's next line");
        assert!(
            next.contains("tie:EASES1~KESTRL") && !next.contains("receptor:"),
            "it is sent the talk, and nothing of what was found: {next}"
        );
    })
    .await
    .expect("the watcher's run");
}

// The council on the door's words: they say a tie of talk with an end
// under `receptor:` in any case is left out with those of what was
// found, and nothing asked that of the door.
#[tokio::test]
async fn a_tie_of_talk_named_as_a_receptor_in_capitals_is_handed_to_no_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    talked(&room);
    asks(&room, "RECEPTOR:X", "@KESTRL");
    let (_, talk) = held(&room);
    assert!(
        talk.contains("tie:KESTRL~RECEPTOR:X"),
        "the node holds the talk of a sender so named as talk: {talk:?}"
    );
    let lists = client_of(&room);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let ties = keys(&lists.ask(&json!({"id": 2, "ask": "list", "kind": "tie"})));
        assert!(
            ties.contains("tie:KESTRL~OTHER1") && ties.iter().all(|tie| !tie.contains("RECEPTOR:")),
            "the talk between cells, and no tie so named: {ties:?}"
        );
    })
    .await
    .expect("the reader's run");
}

// KP0L6A's ruling of 8 December 2026 (2a00bd36): a feeding is a message
// its receptor's cell, `slack@skiff`, sends the cell fed, so the node
// makes of it a tie of talk between the two and the receptor's own
// record of talk, which say what a find's tie says: which source's
// finds reach which cell, when and how often. The door hands a hold
// neither, listed or got, and every tie between cells as before.
#[tokio::test]
async fn a_fenced_hold_on_a_room_is_handed_no_tie_of_talk_a_receptors_cell_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    talked(&room);
    fed(&room, "EASES1");
    let (_, talk) = held(&room);
    let (fed, between): (BTreeSet<String>, BTreeSet<String>) =
        (talk.into_iter()).partition(|tie| tie.contains("SLACK@SKIFF"));
    assert_eq!(
        fed,
        BTreeSet::from(["tie:EASES1~SLACK@SKIFF", "tie:SLACK@SKIFF"].map(str::to_owned)),
        "the node holds the feeding's tie of talk and its receptor's own"
    );
    assert!(
        between.contains("tie:KESTRL~OTHER1"),
        "and the talk between cells: {between:?}"
    );
    let lists = client_of(&room);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let ties = keys(&lists.ask(&json!({"id": 2, "ask": "list", "kind": "tie"})));
        assert_eq!(
            ties, between,
            "every tie between cells and none of a feeding"
        );
        let both: Vec<&String> = fed.iter().chain(&between).collect();
        let got = keys(&lists.ask(&json!({"id": 3, "ask": "get", "keys": both})));
        assert_eq!(got, between, "nor is one got by its key");
    })
    .await
    .expect("the reader's run");
}

/// Has kestrel, `room`'s neighbour, say with its machine that its
/// cells talked as `talked` says, which the room's link would keep.
fn kestrel_says(room: &Shared<Memory>, talked: &Value) {
    let mut said = serde_json::to_value(facts::measure("kestrel", &facts::Sources::nowhere()))
        .expect("its facts write");
    said["talked"] = talked.clone();
    let kestrel: facts::Machine = serde_json::from_value(said).expect("a machine");
    room.store
        .put_machine(&kestrel)
        .expect("what kestrel says it is is kept");
}

// A need asked on a room found another hub than home's (8 December
// 2026): a room's node counts how much a cell talked by the messages
// its own store holds, and of a cell elsewhere it holds a part, the
// talk with its own lanes. So a room orders a cell living on another
// machine by what that machine says of it, where it says, and by its
// own count where it doesn't.
#[tokio::test]
async fn a_room_orders_a_subjects_fits_by_what_each_cells_own_machine_says_it_talked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    for (session, address) in [("0e11", "KELP01"), ("0e12", "TERN01"), ("0e13", "GULL01")] {
        let mut far = presence(session, address);
        far["subjects"] = json!(["mycelium:hubs"]);
        room.store.start_elsewhere(session, "kestrel", far);
    }
    room.read_sessions();
    // All the room hears: KELP01 and GULL01 each put a question to a
    // lane of its own, and TERN01 said nothing here.
    asks(&room, "KELP01", "@OTHER1");
    asks(&room, "GULL01", "@OTHER1");
    // TERN01 talked most by kestrel's count, and of GULL01 it says
    // nothing, so that one stands by what the room heard itself.
    kestrel_says(&room, &json!({"KELP01": 0.5, "TERN01": 7.0}));
    let lists = client_of(&room);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let hubs = lists.ask(&json!({"id": 2, "ask": "list", "kind": "hub"}));
        assert_eq!(
            hubs["records"][0]["fits"],
            json!(["KELP01", "GULL01", "TERN01"]),
            "the least heard first, each cell elsewhere as its own machine counts it: {hubs}"
        );
    })
    .await
    .expect("the reader's run");
}

// What a machine says its cells talked orders this node's hubs and is
// served to nobody: a hold that reads the machines here reads no count.
#[tokio::test]
async fn a_room_serves_no_machines_count_of_its_cells_talk() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    kestrel_says(&room, &json!({"KELP01": 0.5}));
    let known = answered(&room, Request::Machines);
    let kestrel = (known["Ok"]["Machines"].as_array().into_iter().flatten())
        .find(|one| one["name"] == "kestrel")
        .expect("the node knows of kestrel");
    assert_eq!(
        kestrel.get("talked"),
        None,
        "its count orders the hubs and is said on to nobody: {kestrel}"
    );
}
