//! A long read of the messages a store holds: made by sixteen
//! readers at once, so a disk that answers each small read slowly is
//! asked sixteen at a time, with what is read kept in the order of
//! the ids whichever reader answered first. Held by what waits at a
//! store whose reads a test holds, and by its count of the reads
//! under way at once, never by a clock.

use std::collections::BTreeSet;
use std::sync::mpsc;

use super::*;
// The fewest messages a node lacks that it reads by several readers,
// and how many readers a long read is made by: the node's own two,
// so a case here is held to what the node is.
use crate::node::abreast::{ALONE_UNDER as LONG, READERS};

/// A message told to nobody, as the mesh writes one: its id and what
/// it says. What a store held before its node began is made of it,
/// here and wherever a node's read at start is held.
pub(super) fn written_held() -> (String, Value) {
    let draft = Draft {
        from: "joel".to_owned(),
        groups: vec![Group::new("peer.4uhc5q").expect("a valid group")],
        intent: None,
        text: "held".to_owned(),
        re: None,
        realm: None,
        proposes: false,
    };
    mesh::written(&draft, 1)
}

/// Lays `many` messages in `store`, told to nobody, as those a store
/// held before its node began, each sent a millisecond after the one
/// before: their ids, in the order they were sent.
fn held_before(store: &Memory, many: usize) -> Vec<String> {
    let (_, body) = written_held();
    let first = jiff::Timestamp::now().as_millisecond() - 60_000;
    (0..many)
        .map(|nth| {
            let sent = first + i64::try_from(nth).expect("a small count");
            let id = format!("{sent}-joel-1-{nth:08x}");
            let mut body = body.clone();
            body["id"] = json!(id);
            store.miss(&id, body);
            id
        })
        .collect()
}

/// Skiff's node over `store`, which has read none of its messages,
/// as a node that starts is, here and wherever a case starts one.
pub(super) fn skiff_over(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    holding_skiff(dir, store.clone(), None, processes)
}

/// The ids of the messages `shared` holds, in the order it holds them.
fn kept(shared: &Shared<Memory>) -> Vec<String> {
    let inner = shared.lock();
    inner.state.messages().map(|one| one.id.clone()).collect()
}

/// Waits for `reading`, a node's read off its thread, to end, and no
/// longer than the tests' patience: a reader that never came back
/// fails its case by name.
async fn ended(reading: tokio::task::JoinHandle<()>) {
    let ended = tokio::time::timeout(PATIENCE, reading).await;
    let ended = ended.expect("the read ends within the tests' patience");
    ended.expect("the read ends, and by no panic");
}

#[tokio::test]
async fn a_long_read_of_the_store_is_made_by_sixteen_readers_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let ids = held_before(&store, LONG);
    let shared = skiff_over(dir.path(), &store);
    let (begun, begins) = mpsc::channel();
    store.tell_reads(begun);
    let held = store.hold_reads();
    let reading = shared.read_messages_apart().expect("no read runs yet");
    for nth in 1..=READERS {
        assert!(
            begins.recv_timeout(PATIENCE).is_ok(),
            "read {nth} of {READERS} begins while every read before it is held"
        );
    }
    drop(held);
    ended(reading).await;
    assert_eq!(
        store.most_reads_at_once(),
        READERS,
        "sixteen readers, and no more, were at a read at once"
    );
    assert_eq!(
        kept(&shared),
        ids,
        "every message is held, in its ids' order"
    );
}

// A read shorter than a long one is made as every read was: by its
// asker, one message after another, with no reader beside it.
#[tokio::test]
async fn a_read_of_fewer_messages_than_a_long_one_is_made_by_one_reader() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let ids = held_before(&store, LONG - 1);
    let shared = skiff_over(dir.path(), &store);
    let (begun, begins) = mpsc::channel();
    store.tell_reads(begun);
    let held = store.hold_reads();
    let reading = shared.read_messages_apart().expect("no read runs yet");
    assert!(
        begins.recv_timeout(PATIENCE).is_ok(),
        "the first message's read begins"
    );
    drop(held);
    ended(reading).await;
    assert_eq!(
        store.most_reads_at_once(),
        1,
        "one reader read them, one message after another"
    );
    assert_eq!(
        kept(&shared),
        ids,
        "every message is held, in its ids' order"
    );
}

// A message whose read fails is left out, whichever reader met it,
// and every other is kept: the log's line of the read counts the
// messages it asked for, as it did.
#[tokio::test]
async fn a_message_whose_read_fails_is_left_out_of_a_long_read_and_the_rest_are_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut ids = held_before(&store, LONG);
    let shared = skiff_over(dir.path(), &store);
    let lost = ids.remove(LONG / 2);
    store.lose_read_of(&lost);
    shared.read_messages();
    assert_eq!(
        kept(&shared),
        ids,
        "every message but the one whose read failed is held, in its ids' order"
    );
    let said = crate::lines::said_holding("messages the store holds");
    let read = format!("read {LONG} of the {LONG} messages the store holds in ");
    assert!(
        said.last().is_some_and(|line| line.starts_with(&read)),
        "the log says the read in the words it did: {said:?}"
    );
}

#[tokio::test]
async fn messages_read_while_an_earlier_one_waits_are_kept_in_the_order_of_their_ids() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let ids = held_before(&store, LONG);
    let shared = skiff_over(dir.path(), &store);
    let (begun, begins) = mpsc::channel();
    store.tell_reads(begun);
    let held = store.hold_read_of(&ids[0]);
    let reading = shared.read_messages_apart().expect("no read runs yet");
    let mut heard = BTreeSet::new();
    while heard.len() < LONG {
        let id = begins.recv_timeout(PATIENCE);
        let id = id.expect("each later message's read begins while the first one's waits");
        heard.insert(id);
    }
    assert!(
        kept(&shared).is_empty(),
        "nothing is kept before the first message is read"
    );
    drop(held);
    ended(reading).await;
    assert_eq!(
        kept(&shared),
        ids,
        "the first message, read last, is kept ahead of all read before it"
    );
}

// A node that reads the newest fifty thousand its store holds,
// whatever the day holds, reads fifteen hours of a day of seventy
// thousand, so the ties it says of the last day are made of fifteen
// hours from its first second.
#[tokio::test]
async fn a_read_of_a_day_of_more_messages_than_are_kept_whatever_their_age_reads_the_day_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let many = crate::state::KEPT_MESSAGES + 10;
    let ids = held_before(&store, many);
    let shared = skiff_over(dir.path(), &store);
    shared.read_messages();
    let held = kept(&shared);
    assert_eq!(
        held.len(),
        many,
        "every message the store holds of the last day is read and held"
    );
    assert_eq!(
        held.first(),
        ids.first(),
        "the oldest of the day among them"
    );
}
