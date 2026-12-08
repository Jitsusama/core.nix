//! The tests of what a need reads of a room's node, through the worker
//! socket: the realm's cells, the ties its messages make and the hubs
//! of the subjects its sessions declare, as a session's harness lists
//! them of a node's own socket to find who works on a thing. A module
//! of `../reads.rs` that shares its helpers. A hold the node started
//! looser than strict lists them as it reads the realm's sessions.

use std::collections::BTreeSet;
use std::io::BufRead as _;

use serde_json::{Value, json};

use super::super::presence;
use super::{client_of, room};
use crate::daemon::Holds as _;
use crate::node::Shared;
use crate::store::memory::Memory;

/// Stands a cell on `room`'s machine that declares a subject, and has
/// a peer elsewhere put a question to the lane beside the reading one.
fn talked(room: &Shared<Memory>) {
    let mut eases = presence("01c3", "EASES1");
    eases["subjects"] = json!(["mycelium:easing"]);
    room.store.start_here("01c3", eases, true);
    room.read_sessions();
    asks(room, "KESTRL", "@OTHER1");
}

/// Has `from` put a question to `to`, which the node reads.
fn asks(room: &Shared<Memory>, from: &str, to: &str) {
    let now = jiff::Timestamp::now();
    let id = format!("{}-{from}-1-00000001", now.as_millisecond());
    let body = json!({
        "v": 1, "id": id, "at": now.to_string(), "from": from,
        "to": [to], "intent": "question", "text": "which build is yours?",
        "pid": 1,
    });
    room.store.send_here(&id, body);
    room.read_message(&id);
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
// and how often, of every cell there. The door keeps that from such a
// hold wherever else it is said (the kinds of what was fed and wanted
// aren't listed, and a lane reads its own cell's tray alone), and a
// need's walk reads ties between cells, so the door hands it no tie a
// receptor ends, listed or got, and every tie of talk as before.
#[tokio::test]
async fn a_fenced_hold_on_a_room_is_handed_no_tie_a_receptor_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    talked(&room);
    let now = jiff::Timestamp::now().as_millisecond();
    room.tie_fed("slack", &BTreeSet::from(["EASES1".to_owned()]), now);
    let held: BTreeSet<String> = room
        .records("tie")
        .map(|ties| ties.into_keys().collect())
        .unwrap_or_default();
    let (found, talk): (BTreeSet<String>, BTreeSet<String>) =
        held.into_iter().partition(|tie| tie.contains("receptor:"));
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
// find. A watch is woken by a find that counts and is sent nothing of
// it, at its opening or after, and still every tie of talk.
#[tokio::test]
async fn a_watch_of_the_ties_at_a_rooms_door_is_sent_no_tie_a_receptor_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    talked(&room);
    let now = jiff::Timestamp::now().as_millisecond();
    room.tie_fed("slack", &BTreeSet::from(["EASES1".to_owned()]), now);
    let watching = client_of(&room);
    let mut watching = tokio::task::spawn_blocking(move || {
        let mut watching = watching;
        watching.ask(&json!({"id": 1, "ask": "hello"}));
        let first = keys(&watching.ask(&json!({"id": 2, "ask": "watch", "kind": "tie"})));
        assert!(
            !first.is_empty() && first.iter().all(|tie| !tie.contains("receptor:")),
            "the ties of talk, watched, and no tie of a find: {first:?}"
        );
        watching
    })
    .await
    .expect("the watcher's run");
    // A find feeds another cell, which every watch of the ties is told,
    // and then a cell talks.
    room.tie_fed("forge", &BTreeSet::from(["OTHER1".to_owned()]), now);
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
