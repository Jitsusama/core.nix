//! The words of a message a node holds past its newest. The ties are
//! folded of every message of the day and read no word of one, so a
//! node holds an older message without its words, and each reader
//! that wants them is handed them of the message's file in the
//! store: the latest messages its socket is asked for, a watch's
//! first state and a `get` of a message by its key. One whose file
//! the store has let go, as a tidy does once it is a week old, is
//! left out of each, which is no refusal. The `message` kind listed
//! whole reads no file: its record of an older message says what
//! the node holds of it, and no words. What a hold reads of the
//! latest on a worker's socket is held with that socket's other
//! words (`../worker/tests/reads/words.rs`).

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

use super::*;

/// More messages than a node holds whole, 4,096, so the oldest of a
/// day of these is held without its words.
const DAY: usize = 4_500;

/// Lays in `store` a day of [`DAY`] messages KELP01 sent, each a
/// millisecond after the one before and the last two minutes ago,
/// telling nobody, as a store holds them before its node begins.
/// Each says its number. The first goes to TERN01, the latest of its
/// group however many come after, and the rest to 4UHC5Q. Gives
/// their ids, in the order they were sent, and when the first was.
fn a_day_laid(store: &Memory) -> (Vec<String>, i64) {
    let span = i64::try_from(DAY).expect("a small count");
    let began = jiff::Timestamp::now().as_millisecond() - 120_000 - span;
    let laid = |nth: usize| {
        let at = began + i64::try_from(nth).expect("a small count");
        let sent = jiff::Timestamp::from_millisecond(at).expect("a time of this age");
        let id = format!("{at}-KELP01-1-{nth:08x}");
        let to = if nth == 0 { "@TERN01" } else { "@4UHC5Q" };
        let body = json!({"v": 1, "id": id, "at": sent.to_string(), "from": "KELP01",
            "to": [to], "intent": "fyi", "text": format!("the words of {nth}"), "pid": 1});
        store.miss(&id, body);
        id
    };
    ((0..DAY).map(laid).collect(), began)
}

/// What the day's messages from the one numbered `first` on say, in
/// the order they were sent.
fn the_days_words(first: usize) -> Vec<String> {
    (first..DAY)
        .map(|nth| format!("the words of {nth}"))
        .collect()
}

/// What each of `messages` says, in their order.
fn words_of(messages: &[Message]) -> Vec<&str> {
    messages.iter().map(|one| one.text.as_str()).collect()
}

/// When the message sent at `at`, in milliseconds since the epoch,
/// says it was sent, in the one form a node holds a time in.
fn in_one_form(at: i64) -> String {
    let sent = jiff::Timestamp::from_millisecond(at).expect("a time of this age");
    format!("{sent:.3}")
}

/// Skiff's node once it has read a store that holds a day
/// ([`a_day_laid`]), with that store, the day's ids and when it
/// began.
fn skiff_with_a_day(dir: &Path) -> (Shared<Memory>, Memory, Vec<String>, i64) {
    let store = Memory::default();
    let (ids, began) = a_day_laid(&store);
    let processes = Processes::Folder("/nowhere/proc".into());
    let shared = holding_skiff(dir, store.clone(), None, processes);
    shared.read_messages();
    (shared, store, ids, began)
}

/// The latest `limit` messages of every group, as `shared` answers
/// its socket's ask for them.
fn latest_told(shared: &Shared<Memory>, limit: usize) -> Vec<Message> {
    let groups = Pattern::everything();
    match shared.answer(Request::Messages { groups, limit }) {
        Ok(Response::Messages(latest)) => latest,
        other => panic!("the node answers its latest messages: {other:?}"),
    }
}

/// The `message` records `shared` holds, by key, each read as JSON.
fn message_records(shared: &Shared<Memory>) -> BTreeMap<String, Value> {
    let records = daemon::Holds::records(shared, "message");
    let records = records.expect("the node holds the kind");
    let read = |(key, record): (String, daemon::Record)| (key, record.value());
    records.into_iter().map(read).collect()
}

/// The messages a watch of every group at `socket` is sent first,
/// one that asks for the latest `recent` of them and no session.
fn first_sent(socket: &Path, recent: usize) -> Vec<Message> {
    let mut stream = UnixStream::connect(socket).expect("the watch connects");
    let bound = stream.set_read_timeout(Some(PATIENCE));
    bound.expect("a bound on each read");
    let frame = json!({"Watch": {"groups": ">", "recent": recent, "messages_only": true}});
    writeln!(stream, "{frame}").expect("the frame is written");
    let mut lines = BufReader::new(stream).lines();
    let mut said = || -> Value {
        let line = lines.next().expect("the node says a line");
        let line = line.expect("the node says it in time");
        serde_json::from_str(&line).expect("a line that reads")
    };
    assert_eq!(said(), json!({"Ok": "Watching"}), "the node watches");
    let first: Event = serde_json::from_value(said()).expect("a change a watch is sent");
    match first {
        Event::MessagesChanged { messages } => messages,
        other => panic!("the first thing it is sent is its messages: {other:?}"),
    }
}

#[tokio::test]
async fn the_latest_messages_are_answered_whole_however_long_ago_each_was_sent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, ids, began) = skiff_with_a_day(dir.path());
    let latest = latest_told(&shared, DAY);
    let told: Vec<&str> = latest.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(told, ids, "every message of the day, the oldest first");
    assert_eq!(
        words_of(&latest),
        the_days_words(0),
        "each saying its words whole"
    );
    assert_eq!(
        latest[0].at,
        in_one_form(began),
        "and when it was sent, in the one form the node holds a time in"
    );
}

#[tokio::test]
async fn the_newest_messages_are_answered_with_no_read_of_the_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _ids, _began) = skiff_with_a_day(dir.path());
    let read = store.messages_read();
    let latest = latest_told(&shared, 32);
    assert_eq!(
        words_of(&latest),
        the_days_words(DAY - 32),
        "the newest thirty-two, as a session asks them"
    );
    assert_eq!(
        store.messages_read(),
        read,
        "each is held whole, so no file of the store is read for one"
    );
}

// A message is held in its place by when it was sent, however late
// it is heard, so one heard late moves the place of every one sent
// after it: each is still answered saying its own words.
#[tokio::test]
async fn a_message_heard_late_is_answered_in_its_place_and_each_says_its_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, ids, began) = skiff_with_a_day(dir.path());
    // One sent with the day's second message and one with its last
    // but one, each by another process and heard only now.
    let late = |nth: usize| {
        let at = began + i64::try_from(nth).expect("a small count");
        let sent = jiff::Timestamp::from_millisecond(at).expect("a time of this age");
        let id = format!("{at}-KELP01-2-{nth:08x}");
        let body = json!({"v": 1, "id": id, "at": sent.to_string(), "from": "KELP01",
            "to": ["@4UHC5Q"], "intent": "fyi", "text": format!("the late words of {nth}"),
            "pid": 2});
        store.miss(&id, body);
        (id, format!("the late words of {nth}"))
    };
    let (old, new) = (late(1), late(DAY - 2));
    shared.read_messages();
    let mut sent: Vec<(String, String)> = ids.into_iter().zip(the_days_words(0)).collect();
    sent.insert(DAY - 1, new);
    sent.insert(2, old);
    let latest = latest_told(&shared, DAY + 2);
    let told = latest.iter().map(|one| (one.id.clone(), one.text.clone()));
    assert_eq!(
        told.collect::<Vec<_>>(),
        sent,
        "each late one straight after the one it was sent with, and every message of the \
         day saying its own words"
    );
    let read = store.messages_read();
    let newest = latest_told(&shared, 3);
    let told = newest.iter().map(|one| (one.id.clone(), one.text.clone()));
    assert_eq!(
        (told.collect::<Vec<_>>(), store.messages_read() - read),
        (sent[DAY - 1..].to_vec(), 0),
        "and the newest three, the late one among them, are answered with no file read"
    );
}

#[tokio::test]
async fn a_message_whose_file_the_store_let_go_is_left_out_of_the_latest_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, ids, _began) = skiff_with_a_day(dir.path());
    store.lose_read_of(&ids[0]);
    let latest = latest_told(&shared, DAY);
    assert_eq!(
        words_of(&latest),
        the_days_words(1),
        "the oldest, whose words are nowhere, is left out, and every other is answered whole"
    );
}

#[tokio::test]
async fn the_record_of_a_message_held_past_the_newest_says_no_words_and_reads_no_file() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, ids, began) = skiff_with_a_day(dir.path());
    let read = store.messages_read();
    let records = message_records(&shared);
    assert_eq!(
        (records.len(), store.messages_read() - read),
        (MESSAGES_EACH + 1, 0),
        "the busy group's latest and the one the quiet group was sent, with no file read"
    );
    let oldest = records.get(&daemon::key("message", &ids[0]));
    let oldest = oldest.expect("the quiet group's latest is a record");
    let said = (oldest.get("text"), &oldest["from"], &oldest["at"]);
    assert_eq!(
        said,
        (None, &json!("KELP01"), &json!(in_one_form(began))),
        "saying who sent it and when, as the node holds it, and no words: {oldest}"
    );
    let newest = records.get(&daemon::key("message", &ids[DAY - 1]));
    let newest = newest.expect("the busy group's newest is a record");
    assert_eq!(
        newest["text"].as_str().map(str::to_owned),
        the_days_words(DAY - 1).pop(),
        "and one the node holds whole says its words"
    );
}

#[tokio::test]
async fn a_message_held_past_the_newest_is_got_by_its_key_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, ids, began) = skiff_with_a_day(dir.path());
    let oldest = daemon::key("message", &ids[0]);
    let got = message_got::got(&shared, std::slice::from_ref(&oldest)).await;
    let said: Vec<_> = got.iter().map(|one| (&one["text"], &one["at"])).collect();
    assert_eq!(
        said,
        [(&json!("the words of 0"), &json!(in_one_form(began)))],
        "saying its words whole, and when it was sent as the node holds it: {got:?}"
    );
}

#[tokio::test]
async fn a_get_of_messages_held_past_the_newest_reads_a_file_for_each_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, ids, _began) = skiff_with_a_day(dir.path());
    let keys = [0, DAY - 1, 1].map(|nth| daemon::key("message", &ids[nth]));
    let read = store.messages_read();
    let got = message_got::got(&shared, &keys).await;
    let said: Vec<Option<&str>> = got.iter().map(|one| one["text"].as_str()).collect();
    let words = the_days_words(0);
    assert_eq!(
        said,
        [0, DAY - 1, 1].map(|nth| Some(words[nth].as_str())),
        "each is answered whole, in the order asked: {got:?}"
    );
    assert_eq!(
        store.messages_read() - read,
        2,
        "a file is read for each of the two held without their words, and none for the \
         newest, which is held whole"
    );
}

#[tokio::test]
async fn a_message_whose_file_the_store_let_go_is_left_out_of_a_get() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, ids, _began) = skiff_with_a_day(dir.path());
    store.lose_read_of(&ids[0]);
    let keys = [0, DAY - 1].map(|nth| daemon::key("message", &ids[nth]));
    let got = message_got::got(&shared, &keys).await;
    let answered: Vec<&str> = got.iter().filter_map(|one| one["key"].as_str()).collect();
    assert_eq!(
        answered,
        [keys[1].as_str()],
        "the oldest, whose words are nowhere, is no record, which is no refusal, and the \
         other is answered: {got:?}"
    );
}

#[tokio::test]
async fn a_watchs_first_messages_are_sent_whole_however_long_ago_each_was_sent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (ids, began) = a_day_laid(&store);
    let (_stop, _node) = alone_with(&store, &socket, bare(dir.path().join("steer"), None));
    let watched = tokio::task::spawn_blocking(move || first_sent(&socket, DAY));
    let first = watched.await.expect("the watch's run");
    let sent: Vec<&str> = first.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(sent, ids, "every message of the day, the oldest first");
    assert_eq!(
        words_of(&first),
        the_days_words(0),
        "each saying its words whole"
    );
    assert_eq!(
        first[0].at,
        in_one_form(began),
        "and when it was sent, in the one form the node holds a time in"
    );
}

#[tokio::test]
async fn a_message_whose_file_the_store_let_go_is_left_out_of_a_watchs_first_messages() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (ids, _began) = a_day_laid(&store);
    let (_stop, _node) = alone_with(&store, &socket, bare(dir.path().join("steer"), None));
    let watched = tokio::task::spawn_blocking(move || {
        // A watch waits for the node to have read its store, so the
        // day is held by the time one is answered, and the file goes
        // only after.
        first_sent(&socket, 0);
        store.lose_read_of(&ids[0]);
        first_sent(&socket, DAY)
    });
    let first = watched.await.expect("the watch's run");
    assert_eq!(
        words_of(&first),
        the_days_words(1),
        "the oldest, whose words are nowhere, is left out, and every other is sent whole"
    );
}
