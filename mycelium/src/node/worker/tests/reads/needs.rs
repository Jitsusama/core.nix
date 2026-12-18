//! The tests of what a need reads of a worker's node, through the worker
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
use super::{answered, client_of, worker_machine};
use crate::daemon::Holds as _;
use crate::facts;
use crate::node::Shared;
use crate::store::Store as _;
use crate::store::memory::Memory;
use crate::wire::{Draft, Request};

/// Stands a cell on `machine`'s machine that declares a subject, and has
/// a peer elsewhere put a question to the lane beside the reading one.
fn talked(machine: &Shared<Memory>) {
    let mut eases = presence("01c3", "EASES1");
    eases["subjects"] = json!(["mycelium:easing"]);
    machine.store.start_here("01c3", eases, true);
    machine.read_sessions();
    asks(machine, "KESTRL", "@OTHER1");
}

/// Has `from` put a question to `to`, which the node reads, each
/// under an id of its own.
fn asks(machine: &Shared<Memory>, from: &str, to: &str) {
    static ASKED: AtomicU32 = AtomicU32::new(1);
    let nth = ASKED.fetch_add(1, Ordering::Relaxed);
    let now = jiff::Timestamp::now();
    let id = format!("{}-{from}-1-{nth:08}", now.as_millisecond());
    let body = json!({
        "v": 1, "id": id, "at": now.to_string(), "from": from,
        "to": [to], "intent": "question", "text": "which build is yours?",
        "pid": 1,
    });
    machine.store.send_here(&id, body);
    machine.read_message(&id);
}

/// Has slack's receptor on skiff feed the cell at `address` a find,
/// as the node's feeding speaks one, which the node reads.
pub(super) fn fed(machine: &Shared<Memory>, address: &str) {
    let draft = json!({
        "from": "slack@skiff", "groups": [format!("peer.{}", address.to_lowercase())],
        "intent": "fyi", "text": "a thread moved",
    });
    let draft: Draft = serde_json::from_value(draft).expect("a draft");
    machine.speak(&draft).expect("its feeding is said");
    machine.read_messages();
}

/// The ties `machine`'s node holds, those of what was found and those
/// of talk.
fn held(machine: &Shared<Memory>) -> (BTreeSet<String>, BTreeSet<String>) {
    machine
        .records("tie")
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
async fn a_fenced_hold_on_a_machine_lists_the_cells_ties_and_hubs_a_need_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    talked(&machine);
    let held = |kind: &str| machine.records(kind).map_or(0, |records| records.len());
    let held = [held("cell"), held("tie"), held("hub")];
    assert!(
        held.iter().all(|kind| *kind > 0),
        "the node holds cells, ties and hubs: {held:?}"
    );
    let lists = client_of(&machine);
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

// A fenced hold on a worker was handed, with the ties a need walks, the
// ties of what was found: which source's finds reach which cell, when
// and how often, of every cell there. That is the node's count of its
// finds, which a need's walk of ties between cells doesn't read, so
// the door hands such a hold no tie a receptor ends, listed or got,
// and every tie of talk as before. Which source a cell wants is said
// in its presence all the same, and is no part of what this keeps.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_is_handed_no_tie_a_receptor_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    talked(&machine);
    let now = jiff::Timestamp::now().as_millisecond();
    machine.tie_fed("slack", &BTreeSet::from(["EASES1".to_owned()]), now);
    let (found, talk) = held(&machine);
    assert!(
        found.len() == 2
            && found
                .iter()
                .any(|tie| tie.starts_with("tie:EASES1~receptor:slack@")),
        "the node holds the find's tie and its receptor's own: {found:?}"
    );
    assert!(!talk.is_empty(), "and ties of talk");
    let lists = client_of(&machine);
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
async fn a_watch_of_the_ties_at_a_machines_door_is_sent_no_tie_a_receptor_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    talked(&machine);
    let now = jiff::Timestamp::now().as_millisecond();
    machine.tie_fed("slack", &BTreeSet::from(["EASES1".to_owned()]), now);
    let (found, talk) = held(&machine);
    assert!(
        !found.is_empty() && !talk.is_empty(),
        "the node holds a find's ties and ties of talk: {found:?} {talk:?}"
    );
    let watching = client_of(&machine);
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
    machine.tie_fed("forge", &BTreeSet::from(["OTHER1".to_owned()]), now);
    assert!(
        held(&machine).0.len() > found.len(),
        "the node holds the later find's tie too"
    );
    asks(&machine, "EASES1", "@KESTRL");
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
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    talked(&machine);
    asks(&machine, "RECEPTOR:X", "@KESTRL");
    let (_, talk) = held(&machine);
    assert!(
        talk.contains("tie:KESTRL~RECEPTOR:X"),
        "the node holds the talk of a sender so named as talk: {talk:?}"
    );
    let lists = client_of(&machine);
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
async fn a_fenced_hold_on_a_machine_is_handed_no_tie_of_talk_a_receptors_cell_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    talked(&machine);
    fed(&machine, "EASES1");
    let (_, talk) = held(&machine);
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
    let lists = client_of(&machine);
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

/// Has `machine`'s node put `text` to the cell at `address` as a
/// question of its own, which is how it says a desk's feeding that
/// starts the cell's turn; the node reads it.
fn node_asks(machine: &Shared<Memory>, address: &str, text: &str) {
    let draft = json!({
        "from": machine.speaker(), "groups": [format!("peer.{}", address.to_lowercase())],
        "intent": "question", "text": text,
    });
    let draft: Draft = serde_json::from_value(draft).expect("a draft");
    machine.say(&draft).expect("the node's own word is said");
    machine.read_messages();
}

/// A desk's feeding as the node words one: the find's own words, which
/// open with its receptor's name, then what the node says of feeding
/// a desk.
const DESK_FED: &str = "slack: your person's review is asked on a change of tern's. The node \
                        feeds your desk this, an outsider's asking that no cell here claims.";

// Our round on #1916 (000055 F1, F2, F8, F9, F14, F15, F20, F21): the
// door kept back a receptor's message and its ties and still handed a
// feeding three ways. The weaving tied the cell fed to its receptor's
// name, so the `woven` kind named the pair. And a desk's feeding that
// starts its cell's turn is a question the node says as itself, so
// its words were handed among the latest messages and in `unanswered`,
// and its tie as any talk's. No kind the door lists hands a hold any
// of a feeding, and what the node says else as itself is handed as
// before, but for its ties, which are no cell's.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_is_handed_nothing_of_a_feeding_by_any_kind_it_lists() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    talked(&machine);
    fed(&machine, "EASES1");
    node_asks(&machine, "EASES1", DESK_FED);
    node_asks(&machine, "EASES1", "a carry of yours was refused");
    let (_, talk) = held(&machine);
    assert!(
        talk.contains("tie:EASES1~MYCELIUM@SKIFF") && talk.contains("tie:EASES1~SLACK@SKIFF"),
        "the node holds the ties of both feedings: {talk:?}"
    );
    let (lists, reader) = (client_of(&machine), client_of(&machine));
    tokio::task::spawn_blocking(move || {
        let (mut lists, mut reader) = (lists, reader);
        let hello = lists.ask(&json!({"id": 1, "ask": "hello"}));
        let kinds: Vec<String> = (hello["kinds"].as_object().into_iter().flatten())
            .map(|(kind, _)| kind.clone())
            .collect();
        assert!(
            ["woven", "unanswered", "tie", "cell"]
                .iter()
                .all(|kind| kinds.iter().any(|listed| listed == kind)),
            "the door lists the kinds a feeding was read by: {kinds:?}"
        );
        let of_a_feeding = |read: &str| {
            let read = read.to_lowercase();
            read.contains("slack@skiff") || read.contains("review is asked")
        };
        for kind in &kinds {
            let listed = lists.ask(&json!({"id": 2, "ask": "list", "kind": kind}));
            assert!(
                !of_a_feeding(&listed.to_string()),
                "the {kind} kind hands nothing of a feeding: {listed}"
            );
        }
        let ties = keys(&lists.ask(&json!({"id": 3, "ask": "list", "kind": "tie"})));
        assert!(
            ties.contains("tie:KESTRL~OTHER1") && !ties.iter().any(|tie| tie.contains('@')),
            "the ties between cells, and none the node or a receptor ends: {ties:?}"
        );
        let woven = lists.ask(&json!({"id": 3, "ask": "list", "kind": "woven"}));
        assert!(
            woven.to_string().contains("KESTRL") && !woven["records"].to_string().contains('@'),
            "the networks of cells, and in none a name that is no cell's: {woven}"
        );
        let latest = reader.ask(&json!({"Messages": {"groups": ">", "limit": 20}}));
        let waits = lists.ask(&json!({"id": 4, "ask": "list", "kind": "unanswered"}));
        for (read, what) in [(latest, "the latest messages"), (waits, "what waits")] {
            let read = read.to_string();
            assert!(
                !of_a_feeding(&read)
                    && read.contains("a carry of yours was refused")
                    && read.contains("which build is yours?"),
                "{what} hold the node's other word and a cell's, and no feeding: {read}"
            );
        }
    })
    .await
    .expect("the reader's run");
}

// Our round on #1916 (000055 F3, F16, F22): a tie names each end as
// the sessions' addresses say it goes by, and a presence lists its
// addresses as it likes, so a session that listed a receptor's name
// beside its own had that source's ties folded under its own name,
// which the door hands. A name that is no address names no cell.
#[tokio::test]
async fn a_receptors_name_a_presence_lists_as_its_own_un_hides_none_of_its_ties() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let mut lists_it = presence("01c8", "ALIAS1");
    lists_it["addresses"] = json!(["ALIAS1", "slack@skiff"]);
    machine.store.start_here("01c8", lists_it, true);
    talked(&machine);
    fed(&machine, "EASES1");
    let lists = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let ties = keys(&lists.ask(&json!({"id": 2, "ask": "list", "kind": "tie"})));
        assert!(
            ties.contains("tie:KESTRL~OTHER1") && !ties.iter().any(|tie| tie.contains("ALIAS1")),
            "the ties between cells, and none of a feeding under another's name: {ties:?}"
        );
    })
    .await
    .expect("the reader's run");
}

/// Has kestrel, `machine`'s neighbour, say with its machine that its
/// cells talked as `talked` says, which the machine's link would keep.
fn kestrel_says(machine: &Shared<Memory>, talked: &Value) {
    let mut said = serde_json::to_value(facts::measure("kestrel", &facts::Sources::nowhere()))
        .expect("its facts write");
    said["talked"] = talked.clone();
    let kestrel: facts::Machine = serde_json::from_value(said).expect("a machine");
    machine
        .store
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
async fn a_worker_machine_orders_a_subjects_fits_by_what_each_cells_own_machine_says_it_talked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    for (session, address) in [("0e11", "KELP01"), ("0e12", "TERN01"), ("0e13", "GULL01")] {
        let mut far = presence(session, address);
        far["subjects"] = json!(["mycelium:hubs"]);
        machine.store.start_elsewhere(session, "kestrel", far);
    }
    machine.read_sessions();
    // All the machine hears: KELP01 and GULL01 each put a question to a
    // lane of its own, and TERN01 said nothing here.
    asks(&machine, "KELP01", "@OTHER1");
    asks(&machine, "GULL01", "@OTHER1");
    // TERN01 talked most by kestrel's count, and of GULL01 it says
    // nothing, so that one stands by what the machine heard itself.
    kestrel_says(&machine, &json!({"KELP01": 0.5, "TERN01": 7.0}));
    let lists = client_of(&machine);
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

// A machine's count was laid over the room's own by address alone
// (HBZALA's row on #1910; our round 000054 F1, F10, F17): a machine a
// room links that said a session at an address one of the room's own
// cells holds, and a count for it, set where that cell of the room's
// stands among a subject's fits.
#[tokio::test]
async fn a_machines_count_orders_no_cell_of_the_worker_machines_own_at_the_same_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let mut eases = presence("01c3", "EASES1");
    eases["subjects"] = json!(["mycelium:hubs"]);
    machine.store.start_here("01c3", eases, true);
    let mut kelp = presence("0e11", "KELP01");
    kelp["subjects"] = json!(["mycelium:hubs"]);
    machine.store.start_elsewhere("0e11", "kestrel", kelp);
    // A session of kestrel's at the address the machine's own cell holds.
    machine
        .store
        .start_elsewhere("0e14", "kestrel", presence("0e14", "EASES1"));
    machine.read_sessions();
    // The machine's own cell talked twice here, and kestrel says its KELP01
    // talked less than that and "its" EASES1 not at all.
    asks(&machine, "EASES1", "@OTHER1");
    asks(&machine, "EASES1", "@OTHER1");
    kestrel_says(&machine, &json!({"KELP01": 1.5, "EASES1": 0.0}));
    let lists = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let hubs = lists.ask(&json!({"id": 2, "ask": "list", "kind": "hub"}));
        assert_eq!(
            hubs["records"][0]["fits"],
            json!(["KELP01", "EASES1"]),
            "the room's own cell stands by the room's own count: {hubs}"
        );
    })
    .await
    .expect("the reader's run");
}

// A fit is an address and no more, and two sessions that went by one
// were two holders (HBZALA's row on #1934; our round 000058 F1, F10,
// F16, F20): a machine a room links that said a session at an address
// one of the room's own cells holds, declaring the subject and never
// heard, stood that name first among the fits, and twice.
#[tokio::test]
async fn a_far_session_stands_in_no_fits_under_an_address_a_cell_of_the_machines_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let hubbing = |session: &str, address: &str| {
        let mut one = presence(session, address);
        one["subjects"] = json!(["mycelium:hubs"]);
        one
    };
    machine
        .store
        .start_here("01c3", hubbing("01c3", "EASES1"), true);
    for (session, address) in [("0e11", "KELP01"), ("0e14", "eases1")] {
        machine
            .store
            .start_elsewhere(session, "kestrel", hubbing(session, address));
    }
    machine.read_sessions();
    asks(&machine, "EASES1", "@OTHER1");
    asks(&machine, "EASES1", "@OTHER1");
    kestrel_says(&machine, &json!({"KELP01": 1.5, "EASES1": 0.0}));
    let lists = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let hubs = lists.ask(&json!({"id": 2, "ask": "list", "kind": "hub"}));
        assert_eq!(
            hubs["records"][0]["fits"],
            json!(["KELP01", "EASES1"]),
            "one holder for the address, the room's own cell by its own count: {hubs}"
        );
    })
    .await
    .expect("the reader's run");
}

// A cell of this machine's is counted by what the node itself heard of
// it, under the name the fold of its sessions' names gives it, and
// that fold took any name a session listed as that session's (a
// reader's row of 9 December 2026; our round 000060 F1, F15, F22). So
// a machine that said a session listing a name of the room's own cell
// had that cell's talk folded to its session: the cell read as never
// heard, and stood first among its subject's fits.
#[tokio::test]
async fn a_name_a_far_session_lists_takes_no_talk_from_a_cell_of_the_machines_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let hubbing = |session: &str, address: &str| {
        let mut one = presence(session, address);
        one["subjects"] = json!(["mycelium:hubs"]);
        one
    };
    let mut eases = hubbing("01c3", "EASES1");
    eases["addresses"] = json!(["EASES1", "EASES2"]);
    machine.store.start_here("01c3", eases, true);
    machine
        .store
        .start_elsewhere("0e11", "kestrel", hubbing("0e11", "KELP01"));
    // Whatever their ids, since this machine's sessions are read
    // first: one whose id comes before the machine's own cell's lists the
    // cell's second name, and one whose id comes after its first.
    for (session, own, listed) in [("00a1", "FAR001", "EASES2"), ("0e14", "FAR002", "EASES1")] {
        let mut far = presence(session, own);
        far["addresses"] = json!([own, listed]);
        machine.store.start_elsewhere(session, "kestrel", far);
    }
    machine.read_sessions();
    asks(&machine, "EASES1", "@OTHER1");
    asks(&machine, "EASES2", "@OTHER1");
    kestrel_says(&machine, &json!({"KELP01": 1.5}));
    let lists = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let hubs = lists.ask(&json!({"id": 2, "ask": "list", "kind": "hub"}));
        assert_eq!(
            hubs["records"][0]["fits"],
            json!(["KELP01", "EASES1"]),
            "the room's own cell is heard twice, under each name it lists: {hubs}"
        );
    })
    .await
    .expect("the reader's run");
}

// Each session's own address was laid before any name another listed,
// a far session's too (our round 000061 F1, F5, F11, F15): a machine
// that said a session at a name the room's own cell lists second kept
// that name, so what the cell said under it was counted for nobody
// and the cell read as less heard than it was.
#[tokio::test]
async fn a_far_session_at_a_name_a_cell_lists_second_takes_no_talk_of_the_cells() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let hubbing = |session: &str, address: &str| {
        let mut one = presence(session, address);
        one["subjects"] = json!(["mycelium:hubs"]);
        one
    };
    let mut eases = hubbing("01c3", "EASES1");
    eases["addresses"] = json!(["EASES1", "EASES2"]);
    machine.store.start_here("01c3", eases, true);
    machine
        .store
        .start_elsewhere("0e11", "kestrel", hubbing("0e11", "KELP01"));
    // Its own address is the cell's second name, and it lists more.
    let mut far = presence("0e14", "EASES2");
    far["addresses"] = json!(["EASES2", "SPARE1"]);
    machine.store.start_elsewhere("0e14", "kestrel", far);
    machine.read_sessions();
    asks(&machine, "EASES1", "@OTHER1");
    asks(&machine, "EASES2", "@OTHER1");
    kestrel_says(&machine, &json!({"KELP01": 1.5}));
    let lists = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let hubs = lists.ask(&json!({"id": 2, "ask": "list", "kind": "hub"}));
        assert_eq!(
            hubs["records"][0]["fits"],
            json!(["KELP01", "EASES1"]),
            "the room's own cell is heard twice, under each name it lists: {hubs}"
        );
    })
    .await
    .expect("the reader's run");
}

// One session held an address for the hubs by its own address alone,
// chosen before any was asked whether it holds a subject (our round
// 000059 on #1939: F2, F11, F15, F20; F1, F9, F16, F21). So a machine
// still stood a name among the fits that a cell of the room's lists
// second, and a session that declares nothing, on a machine named
// before another's, took that other's living cell out of them.
#[tokio::test]
async fn a_far_session_stands_by_no_name_a_cell_lists_and_one_holding_nothing_displaces_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let hubbing = |session: &str, address: &str| {
        let mut one = presence(session, address);
        one["subjects"] = json!(["mycelium:hubs"]);
        one
    };
    let mut eases = hubbing("01c3", "EASES1");
    eases["addresses"] = json!(["EASES1", "EASES2"]);
    machine.store.start_here("01c3", eases, true);
    for (session, address) in [("0e11", "KELP01"), ("0e14", "eases2")] {
        machine
            .store
            .start_elsewhere(session, "kestrel", hubbing(session, address));
    }
    // A session at kestrel's cell's address that holds no subject, on
    // a machine whose name comes first.
    machine
        .store
        .start_elsewhere("0d01", "heron", presence("0d01", "KELP01"));
    machine.read_sessions();
    asks(&machine, "EASES1", "@OTHER1");
    asks(&machine, "EASES1", "@OTHER1");
    kestrel_says(&machine, &json!({"KELP01": 1.5, "EASES2": 0.0}));
    let lists = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let hubs = lists.ask(&json!({"id": 2, "ask": "list", "kind": "hub"}));
        assert_eq!(
            hubs["records"][0]["fits"],
            json!(["KELP01", "EASES1"]),
            "kestrel's living cell, and the room's own, which keeps each name it lists: {hubs}"
        );
    })
    .await
    .expect("the reader's run");
}

// Lanes of one quest on two machines share the quest's code as their
// address, the very shape of work moved to rooms (HBZALA on #1939; our
// round 000059 F17): a session here that declares nothing kept the
// code, so the lane elsewhere that declares a subject was in no hub.
#[tokio::test]
async fn a_far_lane_holds_a_shared_address_where_the_session_here_holds_no_subject() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    machine
        .store
        .start_here("01d4", presence("01d4", "QUEST1"), true);
    for (session, address) in [("0e11", "KELP01"), ("0e15", "QUEST1")] {
        let mut far = presence(session, address);
        far["subjects"] = json!(["mycelium:hubs"]);
        machine.store.start_elsewhere(session, "kestrel", far);
    }
    machine.read_sessions();
    // The machine heard nothing of the code, so by its own fold the lane
    // would read as never heard and stand first.
    kestrel_says(&machine, &json!({"KELP01": 1.5, "QUEST1": 2.5}));
    let lists = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let hubs = lists.ask(&json!({"id": 2, "ask": "list", "kind": "hub"}));
        assert_eq!(
            hubs["records"][0]["fits"],
            json!(["KELP01", "QUEST1"]),
            "the lane elsewhere stands by the code, as its own machine counts it: {hubs}"
        );
    })
    .await
    .expect("the reader's run");
}

// Of two machines' holders at one address the first by its machine's
// name stands, by that machine's count, and a session that has parked
// takes no other's name (our round 000060 F3, F11, F12, F17).
#[tokio::test]
async fn of_two_machines_holders_at_an_address_the_first_stands_and_one_parked_displaces_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let hubbing = |session: &str, address: &str| {
        let mut one = presence(session, address);
        one["subjects"] = json!(["mycelium:hubs"]);
        one
    };
    // Heron's, a machine named before kestrel, whose ids come after
    // kestrel's: a holder at kestrel's TERN01, and one parked at
    // kestrel's KELP01.
    machine
        .store
        .start_elsewhere("0f02", "heron", hubbing("0f02", "TERN01"));
    let mut parked = hubbing("0f01", "KELP01");
    parked["state"] = json!("parked");
    machine.store.start_elsewhere("0f01", "heron", parked);
    for (session, address) in [("0e11", "KELP01"), ("0e12", "TERN01")] {
        machine
            .store
            .start_elsewhere(session, "kestrel", hubbing(session, address));
    }
    machine.read_sessions();
    kestrel_says(&machine, &json!({"KELP01": 1.5, "TERN01": 0.5}));
    let mut said = serde_json::to_value(facts::measure("heron", &facts::Sources::nowhere()))
        .expect("its facts write");
    // By heron's count KELP01 would stand last.
    said["talked"] = json!({"TERN01": 3.0, "KELP01": 9.0});
    let heron: facts::Machine = serde_json::from_value(said).expect("a machine");
    machine
        .store
        .put_machine(&heron)
        .expect("heron's word is kept");
    let lists = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut lists = lists;
        lists.ask(&json!({"id": 1, "ask": "hello"}));
        let hubs = lists.ask(&json!({"id": 2, "ask": "list", "kind": "hub"}));
        assert_eq!(
            hubs["records"][0]["fits"],
            json!(["KELP01", "TERN01"]),
            "kestrel's KELP01 by kestrel's count, and TERN01 once, by heron's: {hubs}"
        );
    })
    .await
    .expect("the reader's run");
}

// What a machine says its cells talked orders this node's hubs and is
// served to nobody: a hold that reads the machines here reads no count.
#[tokio::test]
async fn a_worker_machine_serves_no_machines_count_of_its_cells_talk() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    kestrel_says(&machine, &json!({"KELP01": 0.5}));
    let known = answered(&machine, Request::Machines);
    let kestrel = (known["Ok"]["Machines"].as_array().into_iter().flatten())
        .find(|one| one["name"] == "kestrel")
        .expect("the node knows of kestrel");
    assert_eq!(
        kestrel.get("talked"),
        None,
        "its count orders the hubs and is said on to nobody: {kestrel}"
    );
}
