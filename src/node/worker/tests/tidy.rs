//! The node's own tidy of the mesh's messages, on a machine whose node
//! serves workers: a message six hours old moves to its day's folder,
//! a standing hold and its thread stay at the top, and one a week old
//! goes, once as the node starts and each hour after.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use super::{alone_with, bare, own_uid, worker_beside};
use crate::store::folders::Folders;

/// An hour, in the milliseconds a message's id counts.
const HOUR: i64 = 60 * 60 * 1000;

/// A day, in the same.
const DAY: i64 = 24 * HOUR;

/// How long a test waits on the node before failing; each wait ends the
/// moment what it waits for happens.
const PATIENCE: Duration = Duration::from_secs(30);

/// The line a node says once a tidy moved or let go of anything.
const TIDIED: &str = "tidied the mesh's messages";

/// A mesh's folders under `dir`, opened, and where its messages are.
fn mesh(dir: &Path) -> (PathBuf, Folders) {
    let mesh = dir.join("mesh");
    let store = Folders::open(&mesh, &dir.join("claims")).expect("the folders open");
    (mesh.join("messages"), store)
}

/// The id of a message `from` sent `ago` milliseconds before now.
fn sent(ago: i64, from: &str) -> String {
    static SAID: AtomicU32 = AtomicU32::new(0);
    let tail = SAID.fetch_add(1, Ordering::SeqCst);
    let at = jiff::Timestamp::now().as_millisecond() - ago;
    format!("{at}-{from}-1-{tail:08x}")
}

/// The name of the day folder the message `id` moves into.
fn day(id: &str) -> String {
    let at = (id.split('-').next())
        .and_then(|at| at.parse().ok())
        .expect("an id opens with when it was sent");
    let at = jiff::Timestamp::from_millisecond(at).expect("a time");
    at.strftime("%Y-%m-%d").to_string()
}

/// What the file of the message `id` holds, with each field of `more`.
fn body(id: &str, more: &Value) -> String {
    let from = id.split('-').nth(1).expect("an id names its sender");
    let mut body = json!({"v": 1, "id": id, "at": "2026-12-05T05:00:00.000Z", "from": from,
                          "to": ["#harness"], "text": "a word", "pid": 1});
    for (field, value) in more.as_object().into_iter().flatten() {
        body[field] = value.clone();
    }
    body.to_string()
}

/// Writes the message `id` at the top of `messages`, saying `more`.
fn put(messages: &Path, id: &str, more: &Value) {
    fs::write(messages.join(format!("{id}.json")), body(id, more)).expect("a message at the top");
}

/// Writes the message `id` in its day's folder under `messages`.
fn put_in_day(messages: &Path, id: &str, more: &Value) {
    let folder = messages.join(day(id));
    fs::create_dir_all(&folder).expect("its day's folder");
    fs::write(folder.join(format!("{id}.json")), body(id, more)).expect("a message in its day");
}

/// Whether the message `id` is at the top of `messages`.
fn at_top(messages: &Path, id: &str) -> bool {
    messages.join(format!("{id}.json")).is_file()
}

/// Whether the message `id` is in its day's folder under `messages`.
fn in_day(messages: &Path, id: &str) -> bool {
    messages.join(day(id)).join(format!("{id}.json")).is_file()
}

/// Waits, at most `patience`, until the node has said `passes` tidies
/// that moved or let go of anything, and answers with the last's line.
async fn tidied(passes: usize, patience: Duration) -> String {
    let said = || {
        let lines = crate::lines::said();
        let tidies: Vec<String> = (lines.into_iter())
            .filter(|line| line.contains(TIDIED))
            .collect();
        (tidies.len() >= passes).then(|| tidies[passes - 1].clone())
    };
    tokio::time::timeout(patience, async {
        loop {
            if let Some(line) = said() {
                return line;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the node says tidy {passes} of its messages"))
}

// On a room nothing but the harness's sweep moved a message out of the
// top or let go of one a week old, and the node, which writes most of
// them there, left every one where a reader lists it. As it starts,
// a node that serves workers moves each message six hours old into
// its day's folder and lets go of each a week old, at the top or in a
// day's folder, with the folder once it is empty; one under six hours
// old, one that reads as no message and a file that names no time
// stay where they are.
#[tokio::test]
async fn a_node_that_serves_workers_moves_old_messages_to_their_days_and_lets_a_weeks_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (messages, store) = mesh(dir.path());
    let plain = json!({});

    let fresh = sent(HOUR, "OWN001");
    put(&messages, &fresh, &plain);
    let old = sent(7 * HOUR, "OWN001");
    put(&messages, &old, &plain);
    let unread = sent(7 * HOUR, "OWN002");
    fs::write(messages.join(format!("{unread}.json")), b"not a message").expect("a file");
    let ancient = sent(8 * DAY, "OWN001");
    put(&messages, &ancient, &plain);
    let ancient_unread = sent(8 * DAY, "OWN002");
    fs::write(messages.join(format!("{ancient_unread}.json")), b"nor this").expect("a file");
    let settled = sent(2 * DAY, "OWN001");
    put_in_day(&messages, &settled, &plain);
    let expired = sent(9 * DAY, "OWN001");
    put_in_day(&messages, &expired, &plain);
    let just_past = sent(7 * DAY + HOUR, "OWN001");
    put_in_day(&messages, &just_past, &plain);
    let just_short = sent(7 * DAY - HOUR, "OWN001");
    put_in_day(&messages, &just_short, &plain);
    fs::write(messages.join("notes.json"), b"{}").expect("a file that names no time");
    fs::create_dir(messages.join("kept")).expect("a folder that is no day's");

    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let line = tidied(1, PATIENCE).await;

    assert!(
        line.contains("1 moved") && line.contains("4 a week old"),
        "it says how many moved and how many went: {line}"
    );
    assert!(
        !at_top(&messages, &old) && in_day(&messages, &old),
        "one six hours old moves to its day's folder"
    );
    assert!(
        at_top(&messages, &fresh) && !in_day(&messages, &fresh),
        "one under six hours old stays at the top"
    );
    assert!(
        at_top(&messages, &unread),
        "one that reads as no message stays until its week is over"
    );
    for id in [&ancient, &ancient_unread] {
        assert!(
            !at_top(&messages, id) && !in_day(&messages, id),
            "one a week old at the top goes: {id}"
        );
    }
    assert!(in_day(&messages, &settled), "one in its day stays its week");
    assert!(
        !messages.join(day(&expired)).exists(),
        "a day's folder goes once every message in it has"
    );
    assert!(
        !in_day(&messages, &just_past) && in_day(&messages, &just_short),
        "a week is counted from each message's own stamp"
    );
    assert!(
        messages.join("notes.json").is_file() && messages.join("kept").is_dir(),
        "what names no time, and a folder that is no day's, is left"
    );

    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A hold is read from the top alone, so one that stands stays there
// however old, and what answers it stays beside it; one its holder
// ended, or another ended on the person's word, moves with its end
// once both are six hours old. A hold whose end an earlier tidy moved
// away is found ended among its holder's files in the day folders. Its
// end is judged by who said it or by `endsHold`, never by the process
// that wrote it: on a room every session's is numbered within its own
// hold, so two sessions share one.
#[tokio::test]
async fn a_standing_hold_and_its_thread_stay_at_the_top_until_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (messages, store) = mesh(dir.path());
    let hold = json!({"intent": "hold"});
    let answers = |id: &str| json!({"intent": "fyi", "re": id});

    let standing = sent(9 * HOUR, "HOLD01");
    put(&messages, &standing, &hold);
    let parked = sent(8 * HOUR, "PEER01");
    put(&messages, &parked, &answers(&standing));
    let corrected = sent(8 * HOUR, "PEER02");
    put(&messages, &corrected, &json!({"supersedes": standing}));

    let ended = sent(9 * HOUR, "HOLD02");
    put(&messages, &ended, &hold);
    let its_end = sent(8 * HOUR, "HOLD02");
    put(&messages, &its_end, &answers(&ended));

    let ended_by_word = sent(9 * HOUR, "HOLD03");
    put(&messages, &ended_by_word, &hold);
    let the_word = sent(8 * HOUR, "PEER03");
    put(
        &messages,
        &the_word,
        &json!({"intent": "fyi", "re": ended_by_word, "endsHold": true}),
    );

    let ended_away = sent(30 * HOUR, "HOLD04");
    put(&messages, &ended_away, &hold);
    let moved_end = sent(29 * HOUR, "HOLD04");
    put_in_day(&messages, &moved_end, &answers(&ended_away));

    let ending = sent(9 * HOUR, "HOLD05");
    put(&messages, &ending, &hold);
    let new_end = sent(HOUR, "HOLD05");
    put(&messages, &new_end, &answers(&ending));

    // Both written by a process numbered 1, as `body` says of each.
    let same_process = sent(9 * HOUR, "HOLD06");
    put(&messages, &same_process, &hold);
    let anothers = sent(8 * HOUR, "PEER06");
    put(&messages, &anothers, &answers(&same_process));

    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let line = tidied(1, PATIENCE).await;

    assert!(line.contains("5 moved"), "five moved: {line}");
    for id in [&standing, &parked, &corrected] {
        assert!(
            at_top(&messages, id),
            "a standing hold, and what answers or replaces it, stays: {id}"
        );
    }
    for id in [&ended, &its_end, &ended_by_word, &the_word, &ended_away] {
        assert!(
            !at_top(&messages, id) && in_day(&messages, id),
            "an ended hold moves with its end: {id}"
        );
    }
    for id in [&ending, &new_end] {
        assert!(
            at_top(&messages, id),
            "a hold stays until its end is six hours old too: {id}"
        );
    }
    for id in [&same_process, &anothers] {
        assert!(
            at_top(&messages, id),
            "another session's answer ends no hold, whatever process wrote it: {id}"
        );
    }

    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The tidy runs again each hour by the node's own clock, and only
// where the node serves workers: on a machine whose sessions write
// the mesh themselves the harness's sweep tidies it, and a node that
// serves none leaves every message where it is.
#[tokio::test(start_paused = true)]
async fn the_tidy_runs_each_hour_and_only_where_the_node_serves_workers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let plain = json!({});
    let home = dir.path().join("home");
    fs::create_dir(&home).expect("a folder for the machine that serves no worker");
    let (left, at_home) = mesh(&home);
    let untouched = sent(7 * HOUR, "OWN001");
    put(&left, &untouched, &plain);
    let unserved = alone_with(
        &at_home,
        &home.join("mycelium").join("work.sock"),
        bare(home.join("steer"), None),
    );
    let (messages, store) = mesh(dir.path());
    let socket = dir.path().join("mycelium").join("work.sock");
    let served = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));

    // Each node has started, and an hour has passed for both.
    tokio::time::sleep(Duration::from_secs(61 * 60)).await;
    assert!(
        at_top(&left, &untouched),
        "a node that serves no worker tidies nothing"
    );
    let later = sent(7 * HOUR, "OWN001");
    put(&messages, &later, &plain);
    tokio::time::sleep(Duration::from_secs(30 * 60)).await;
    assert!(
        at_top(&messages, &later),
        "nothing is tidied between two hours"
    );
    let line = tidied(1, Duration::from_secs(40 * 60)).await;
    assert!(line.contains("1 moved"), "the next hour's tidy: {line}");
    assert!(
        !at_top(&messages, &later) && in_day(&messages, &later),
        "what grew old since the node started moves at the next hour"
    );
    assert!(at_top(&left, &untouched), "and still nothing where none is");

    for (stop, node) in [unserved, served] {
        let _ = stop.send(());
        node.await.expect("the node's task").expect("the node ends");
    }
}
