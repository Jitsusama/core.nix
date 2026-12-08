//! The tests of what a need reads of a room's node, through the worker
//! socket: the realm's cells, the ties its messages make and the hubs
//! of the subjects its sessions declare, as a session's harness lists
//! them of a node's own socket to find who works on a thing. A module
//! of `../reads.rs` that shares its helpers. A hold the node started
//! looser than strict lists them as it reads the realm's sessions.

use std::collections::BTreeSet;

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
    let now = jiff::Timestamp::now();
    let id = format!("{}-KESTRL-1-00000001", now.as_millisecond());
    let body = json!({
        "v": 1, "id": id, "at": now.to_string(), "from": "KESTRL",
        "to": ["@OTHER1"], "intent": "question", "text": "which build is yours?",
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
            "every tie its node holds, the question's among them: {ties:?}"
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
