//! A quest's lock, as a write of a record's file takes it: what its
//! record says, which lock met there is left and which is waited on,
//! and what its holder frees.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::super::{LOCK, QuestLock};

/// A process number no system gives, so one that is gone.
const NOBODY: i64 = 2_000_000_000;

/// The clock, in milliseconds, as a lock's record dates it.
fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// The pid namespace these tests run in, where the system names one.
fn here() -> Option<String> {
    let named = fs::read_link("/proc/self/ns/pid").ok()?;
    named.to_str().map(str::to_owned)
}

/// Has `lay` lay something under a lock's name, in a folder of its
/// own, and asserts that the lock is then taken, with nothing of
/// `what` was laid left beside it.
fn taken_at_once(what: &str, lay: impl FnOnce(&Path)) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    lay(&dir.path().join(LOCK));
    let held = QuestLock::take(dir.path());
    let refused = held.as_ref().err().map(ToString::to_string);
    assert_eq!(refused, None, "{what} is left, so the lock is taken");
    let beside = fs::read_dir(dir.path()).expect("listed").count();
    assert_eq!(beside, 1, "and nothing of {what} is left beside it");
}

/// A lock whose record is `record` is taken at once.
fn record_taken_at_once(record: &serde_json::Value) {
    let text = record.to_string();
    taken_at_once(&text, |lock| fs::write(lock, &text).expect("a lock left"));
}

// A session judges a lock whose record names no pid namespace by
// whether it can see the holder's process. On a room it can't see
// the node's, so it moved the node's lock aside at once. It dates
// the lock by the record too.
#[test]
fn a_quests_lock_says_the_pid_namespace_its_holder_runs_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = now();
    let held = QuestLock::take(dir.path()).expect("taken");
    let text = fs::read_to_string(dir.path().join(LOCK)).expect("read");
    let record: serde_json::Value = serde_json::from_str(&text).expect("a record");
    assert_eq!(record["pid"], std::process::id(), "its holder: {text}");
    let dated = record["startedAt"].as_i64();
    assert!(
        dated.is_some_and(|dated| (before..=now()).contains(&dated)),
        "when it was taken, in milliseconds: {text}"
    );
    assert_eq!(
        record.get("pidns").and_then(serde_json::Value::as_str),
        here().as_deref(),
        "the namespace it runs in, where the system names one: {text}"
    );
    drop(held);
    assert!(!dir.path().join(LOCK).exists(), "and it is let go");
}

// A lock held past thirty seconds is taken as left: taken away, and
// another made under its name. The first holder, done at last, frees
// only the file it made, though the other may bear its number.
#[test]
fn a_quests_lock_taken_over_is_not_freed_by_the_one_that_lost_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lock = dir.path().join(LOCK);
    let held = QuestLock::take(dir.path()).expect("taken");
    fs::remove_file(&lock).expect("taken away");
    fs::write(&lock, "{}").expect("another's lock");
    drop(held);
    let stands = fs::read_to_string(&lock).ok();
    assert_eq!(stands.as_deref(), Some("{}"), "another's lock still stands");
}

// A taker that judged a lock left may move another aside, made since
// under its name, and puts that one back once it sees which it
// moved. Its holder, done meanwhile, found nothing to free: put
// back, the lock must hold nobody.
#[test]
fn a_quests_lock_put_back_after_its_holder_let_go_holds_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lock = dir.path().join(LOCK);
    let aside = dir.path().join("aside");
    let held = QuestLock::take(dir.path()).expect("taken");
    fs::rename(&lock, &aside).expect("moved aside");
    drop(held);
    fs::rename(&aside, &lock).expect("put back");
    let again = QuestLock::take(dir.path());
    let refused = again.as_ref().err().map(ToString::to_string);
    assert_eq!(refused, None, "put back, it holds nobody");
}

// Who is left is judged as a session judges it, and first by the
// record's own date, whatever the file's.
#[test]
fn a_quests_lock_dated_thirty_seconds_back_is_taken_at_once() {
    let old = now() - 30_500;
    record_taken_at_once(&serde_json::json!({"pid": 1, "startedAt": old, "pidns": "pid:[1]"}));
}

// No holder dates its lock ahead of the clock.
#[test]
fn a_quests_lock_dated_ahead_of_the_clock_is_taken_at_once() {
    let ahead = now() + 10_000;
    record_taken_at_once(&serde_json::json!({"pid": 1, "startedAt": ahead, "pidns": "pid:[1]"}));
}

// A holder that is gone has left its lock, where the record names
// this very namespace: only there is its process one that can be
// looked for. A number that is no process's is gone too. Where the
// system names no namespace this holds nothing.
#[test]
fn a_quests_lock_whose_holder_is_gone_from_this_namespace_is_taken_at_once() {
    let Some(here) = here() else {
        return;
    };
    for pid in [NOBODY, -1] {
        record_taken_at_once(&serde_json::json!({"pid": pid, "startedAt": now(), "pidns": here}));
    }
}

// No holder makes anything but a plain file: a link there, to
// nothing, would otherwise hold the quest for good.
#[test]
fn a_link_under_a_quests_locks_name_is_taken_at_once() {
    taken_at_once("a link", |lock| {
        std::os::unix::fs::symlink("nowhere", lock).expect("a link laid");
    });
}
