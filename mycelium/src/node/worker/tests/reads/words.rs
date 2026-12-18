//! The tests of the words a worker's node holds, read through the worker
//! socket: what waits on the mesh, each of its cells' forage and the latest
//! messages, as `mycelium unanswered`, `forage` and `messages` ask them of
//! a node's own socket. A module of `../reads.rs` that shares its helpers.
//! A hold the node started looser than strict reads them as it reads the
//! realm's sessions; a strict one, which reads strangers' text, reads no
//! other session's words and is told why. With them, what the person bid
//! and arranged of a post in their name, which the same hold reads there.

use std::sync::Arc;

use serde_json::json;

use super::super::super::Holdings;
use super::super::presence;
use super::needs::fed;
use super::{answered, client_of, client_with, refused, worker_machine};
use crate::group::Pattern;
use crate::node::Shared;
use crate::node::arrangements::Arrangements;
use crate::node::bidding::Biddings;
use crate::store::memory::Memory;
use crate::wire::Request;

/// Puts a question to the lane beside this one through `machine`'s node,
/// as a peer on another machine would; the question's id.
fn asked(machine: &Shared<Memory>) -> String {
    let now = jiff::Timestamp::now();
    let id = format!("{}-KESTRL-1-00000001", now.as_millisecond());
    let body = json!({
        "v": 1, "id": id, "at": now.to_string(), "from": "KESTRL",
        "to": ["@OTHER1"], "intent": "question", "text": "which build is yours?",
        "pid": 1,
    });
    machine.store.send_here(&id, body);
    machine.read_message(&id);
    id
}

// A seat on a room asked `mycelium unanswered`, `forage` and `messages`
// on 8 December 2026 and each was told no node answers at a socket no
// room's session has, though the same seat reads every session, machine
// and quest of its room through the worker socket. What a room's node
// holds of the mesh is read there as the node's own socket answers it,
// by a hold that reads the realm, and nothing is asked of another
// machine for it.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_reads_the_words_its_node_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let id = asked(&machine);
    let everything = Request::Messages {
        groups: Pattern::everything(),
        limit: 20,
    };
    let latest = answered(&machine, everything);
    assert_eq!(
        latest["Ok"]["Messages"][0]["id"], id,
        "the node holds the question: {latest}"
    );
    let (reader, lists) = (client_of(&machine), client_of(&machine));
    tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        assert_eq!(
            reader.ask(&json!({"Messages": {"groups": ">", "limit": 20}})),
            latest,
            "the latest messages, whole, as the node's own socket answers"
        );
        assert_eq!(
            reader.ask(&json!({"Messages": {"groups": "quest.*", "limit": 20}})),
            json!({"Ok": {"Messages": []}}),
            "and only those of the groups asked for, on the one connection"
        );
        // What waits and the forages, as `mycelium unanswered` and
        // `mycelium forage` list them of a node's socket.
        let mut lists = lists;
        let hello = lists.ask(&json!({"id": 1, "ask": "hello"}));
        assert!(
            hello["kinds"]["unanswered"].is_object() && hello["kinds"]["forage"].is_object(),
            "its hello names both kinds: {hello}"
        );
        let waits = lists.ask(&json!({"id": 2, "ask": "list", "kind": "unanswered"}));
        assert_eq!(
            (&waits["records"][0]["key"], &waits["records"][0]["from"]),
            (&json!(format!("unanswered:{id}")), &json!("KESTRL")),
            "the question waits on the peer it was put to: {waits}"
        );
        let forages = lists.ask(&json!({"id": 3, "ask": "list", "kind": "forage"}));
        assert_eq!(
            forages["records"],
            json!([]),
            "its machine's forages, none where no cell's quest is in the store: {forages}"
        );
        let another = lists.ask(&json!({"id": 4, "ask": "list", "kind": "message"}));
        assert_eq!(
            another["error"]["code"], "unknown-kind",
            "and still no kind beyond those: {another}"
        );
    })
    .await
    .expect("the reader's run");
}

// The person's say on a post in their name is kept by the node, and a
// review on a room reads it before it posts. A fenced session there has
// the worker socket alone, where both kinds were unknown (asked on a
// room, 16 December 2026), so the review was held for the person
// whatever they bid. What the node keeps of each is read there as its
// own socket lists it.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_reads_what_the_person_bid_and_arranged() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = worker_machine(dir.path(), Some("\"fence\""));
    let beside = dir.path().join("carries.jsonl");
    machine.biddings = Arc::new(Biddings::beside(&beside, "work"));
    machine.arrangements = Arc::new(Arrangements::beside(&beside, "work"));
    let now = jiff::Timestamp::now();
    let change = "https://example.com/harbour/skiff/pull/7";
    let bid = json!({
        "change": change, "person": "person", "mode": "show", "by": "press",
        "surface": "launcher", "at": now,
    });
    let bid = serde_json::from_value(bid).expect("a bidding");
    let brought = machine.biddings.bid(bid, "tern", now);
    assert!(brought.is_ok(), "the node keeps what a machine brought it");
    let arranged = json!({
        "person": "person", "host": "example.com", "author": "Tern",
        "repository": "harbour/skiff", "paths": [], "mode": "post", "state": "stands",
        "by": "press", "surface": "launcher", "at": now,
    });
    let arranged = serde_json::from_value(arranged).expect("an arrangement");
    let kept = machine.arrangements.arranged_here(arranged, now);
    assert_eq!(kept.err(), None, "the node keeps what was arranged");
    let reader = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        let hello = reader.ask(&json!({"id": 1, "ask": "hello"}));
        assert!(
            hello["kinds"]["bidding"].is_object(),
            "its hello names the biddings: {hello}"
        );
        assert!(
            hello["kinds"]["arrangement"].is_object(),
            "and the arrangements: {hello}"
        );
        let bid = reader.ask(&json!({"id": 2, "ask": "list", "kind": "bidding"}));
        assert_eq!(
            (&bid["records"][0]["change"], &bid["records"][0]["mode"]),
            (&json!(change), &json!("show")),
            "the bidding, as the node's own socket lists it: {bid}"
        );
        let arranged = reader.ask(&json!({"id": 3, "ask": "list", "kind": "arrangement"}));
        assert_eq!(
            (
                &arranged["records"][0]["author"],
                &arranged["records"][0]["state"]
            ),
            (&json!("Tern"), &json!("stands")),
            "and the arrangement: {arranged}"
        );
    })
    .await
    .expect("the reader's run");
}

// What a strict session reads, a stranger's text may ask it to say, so
// it reads no word another session was sent; nor does a hold whose fence
// the node never said. Each is told that, in the line that refuses it,
// so the refusal says what it is for.
#[tokio::test]
async fn a_strict_hold_reads_no_words_of_another_sessions_and_is_told_why() {
    for (said, why) in [
        (Some("\"strict\""), "runs in the strict fence"),
        (None, "said no fence"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), said);
        asked(&machine);
        let refusal = refused(&machine, json!({"Messages": {"groups": ">", "limit": 20}})).await;
        assert!(
            refusal.contains(why) && refusal.contains("reads its own machine's cells alone"),
            "the messages are refused it, as the realm is: {refusal}"
        );
        let lists = refused(&machine, json!({"id": 1, "ask": "hello"})).await;
        assert!(
            lists.contains(why),
            "and so is what waits and each forage: {lists}"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let strict = worker_machine(dir.path(), Some("\"strict\""));
    for ask in [
        json!({"Messages": {"groups": ">", "limit": 20}}),
        json!({"id": 1, "ask": "hello"}),
    ] {
        let refusal = refused(&strict, ask).await;
        assert!(
            refusal.contains("a stranger's text may ask it to say"),
            "a strict hold is told what the refusal is for: {refusal}"
        );
    }
}

// HBZALA's reading of #1691 (969590f5, 8 December): the most a hold
// asks for is its own word, a number of any size, so what it is
// answered is bounded by what its node keeps and never by the ask.
#[tokio::test]
async fn a_limit_far_past_what_the_node_keeps_answers_what_it_keeps() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let id = asked(&machine);
    let kept = answered(
        &machine,
        Request::Messages {
            groups: Pattern::everything(),
            limit: usize::MAX,
        },
    );
    assert_eq!(
        kept["Ok"]["Messages"].as_array().map(Vec::len),
        Some(1),
        "the node keeps the one question: {kept}"
    );
    let reader = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        for limit in [json!(1_000_000_000_000_u64), json!(u64::MAX)] {
            let read = reader.ask(&json!({"Messages": {"groups": ">", "limit": limit}}));
            assert_eq!(read, kept, "a limit of {limit} answers the one it keeps");
            assert_eq!(read["Ok"]["Messages"][0]["id"], id, "whole: {read}");
        }
    })
    .await
    .expect("the reader's run");
}

// KP0L6A's ruling of 8 December 2026 (2a00bd36): a feeding is a message
// its receptor's cell sends the cell fed, so the latest messages read
// at this door told a fenced hold which source's finds reach which
// other seat, when, and in what words. A fed cell's own watch sends it
// what it was fed; the latest messages hand no hold one a receptor
// said, and still the latest it asked for of the rest.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_reads_no_message_a_receptor_fed_a_cell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let asked = asked(&machine);
    fed(&machine, "OTHER1");
    let everything = Request::Messages {
        groups: Pattern::everything(),
        limit: 20,
    };
    let held = answered(&machine, everything);
    let senders = |read: &serde_json::Value| -> Vec<String> {
        (read["Ok"]["Messages"].as_array().into_iter().flatten())
            .filter_map(|message| message["from"].as_str().map(str::to_owned))
            .collect()
    };
    assert_eq!(
        senders(&held),
        ["KESTRL", "slack@skiff"],
        "the node holds the question and then the feeding: {held}"
    );
    let reader = client_of(&machine);
    tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        for limit in [20, 1] {
            let read = reader.ask(&json!({"Messages": {"groups": ">", "limit": limit}}));
            assert_eq!(
                (senders(&read), &read["Ok"]["Messages"][0]["id"]),
                (vec!["KESTRL".to_owned()], &json!(asked)),
                "of the latest {limit}, the question and no feeding: {read}"
            );
        }
    })
    .await
    .expect("the reader's run");
}

// The door hands no hold a receptor's message among the latest
// messages, its own cell's included, so what a cell on a worker was fed
// reaches it one way: its own watch of this socket, which sends a
// session what goes to its own groups.
#[tokio::test]
async fn a_fed_cells_own_watch_at_a_machines_door_is_sent_its_feeding() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let holdings = Holdings::default();
    let (mut present, mut watch) = (
        client_with(&machine, &holdings),
        client_with(&machine, &holdings),
    );
    let present = tokio::task::spawn_blocking(move || {
        let said = json!({"Presence": {"presence": presence("01c7", "FEDME1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        present
    })
    .await
    .expect("the session's run");
    fed(&machine, "FEDME1");
    tokio::task::spawn_blocking(move || {
        let asked = json!({"Watch": {"session": "01c7", "recent": 10}});
        assert_eq!(watch.ask(&asked), json!({"Ok": "Watching"}));
        let first = watch.next();
        assert_eq!(
            first["MessagesChanged"]["messages"][0]["from"], "slack@skiff",
            "the watch's first state holds what its cell was fed: {first}"
        );
        drop(present);
    })
    .await
    .expect("the watcher's run");
}

/// More messages than a node holds whole, 4,096, so the oldest of a
/// day of these is held without its words.
const DAY: usize = 4_500;

/// Lays in `machine`'s store a day of [`DAY`] messages KESTRL sent
/// the lane beside this one, each a millisecond after the one before
/// and the last two minutes ago, each saying its number, and has the
/// node read them. Gives their ids, in the order they were sent.
fn a_day(machine: &Shared<Memory>) -> Vec<String> {
    let span = i64::try_from(DAY).expect("a small count");
    let began = jiff::Timestamp::now().as_millisecond() - 120_000 - span;
    let laid = |nth: usize| {
        let at = began + i64::try_from(nth).expect("a small count");
        let sent = jiff::Timestamp::from_millisecond(at).expect("a time of this age");
        let id = format!("{at}-KESTRL-1-{nth:08x}");
        let body = json!({"v": 1, "id": id, "at": sent.to_string(), "from": "KESTRL",
            "to": ["@OTHER1"], "intent": "fyi", "text": format!("the words of {nth}"), "pid": 1});
        machine.store.miss(&id, body);
        id
    };
    let ids = (0..DAY).map(laid).collect();
    machine.read_messages();
    ids
}

/// What each of the latest `limit` messages of every group says, in
/// their order, as a hold reads them at `machine`'s worker socket.
async fn read_by_a_hold(machine: &Shared<Memory>, limit: usize) -> Vec<String> {
    let mut reader = client_of(machine);
    let asked = json!({"Messages": {"groups": ">", "limit": limit}});
    let read = tokio::task::spawn_blocking(move || reader.ask(&asked));
    let read = read.await.expect("the reader's run");
    let latest = read["Ok"]["Messages"].as_array();
    let latest = latest.unwrap_or_else(|| panic!("the hold reads the latest: {read}"));
    let said = |one: &serde_json::Value| one["text"].as_str().map(str::to_owned);
    latest.iter().filter_map(said).collect()
}

/// What the day's messages from the one numbered `first` on say, in
/// the order they were sent.
fn the_days_words(first: usize) -> Vec<String> {
    (first..DAY)
        .map(|nth| format!("the words of {nth}"))
        .collect()
}

// A node holds a message past its newest without its words, which
// only a reader of them wants: a hold that reads the latest at this
// door is handed each whole, the older ones of their files in the
// store.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_reads_the_latest_whole_however_long_ago_each_was_sent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    a_day(&machine);
    assert_eq!(
        read_by_a_hold(&machine, DAY).await,
        the_days_words(0),
        "every message of the day, the oldest first, each saying its words whole"
    );
}

// And one whose file the store has let go, as a tidy does once it is
// a week old, is left out of what the hold reads, which is no
// refusal.
#[tokio::test]
async fn a_fenced_hold_on_a_machine_reads_no_message_whose_file_the_store_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let ids = a_day(&machine);
    machine.store.lose_read_of(&ids[0]);
    assert_eq!(
        read_by_a_hold(&machine, DAY).await,
        the_days_words(1),
        "the oldest, whose words are nowhere, is left out, and every other is read whole"
    );
}
