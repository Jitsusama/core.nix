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
// whether it can see the holder's process. On a worker it can't see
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

// A holder in another pid namespace, or in one its record doesn't
// name, can't be looked for from here, so its lock is judged by its
// date alone and waited on, whatever its process: one fifteen
// seconds old and one half a second ahead as one dated now. So is
// one whose holder, in this namespace, stands: this very process.
// And a record past what is read of one is no record, so its lock
// is judged by its file's date, whatever the record says of its own.
#[test]
fn a_quests_lock_held_where_its_process_cant_be_seen_is_waited_on() {
    let now = now();
    let other = "pid:[1]";
    let long = "x".repeat(5000);
    let mut held = vec![
        serde_json::json!({"pid": NOBODY, "startedAt": now, "pidns": other}),
        serde_json::json!({"pid": NOBODY, "startedAt": now}),
        serde_json::json!({"pid": NOBODY, "startedAt": now - 15_000, "pidns": other}),
        serde_json::json!({"pid": NOBODY, "startedAt": now + 500, "pidns": other}),
        serde_json::json!({"pid": 1, "startedAt": now - 31_000, "pidns": other, "pad": long}),
    ];
    if let Some(here) = here() {
        let own = std::process::id();
        held.push(serde_json::json!({"pid": own, "startedAt": now, "pidns": here}));
    }
    // Each is waited on for as long as a lock is, so all at once.
    std::thread::scope(|scope| {
        for record in &held {
            scope.spawn(move || {
                let dir = tempfile::tempdir().expect("a temporary folder");
                fs::write(dir.path().join(LOCK), record.to_string()).expect("a lock held");
                let refused = QuestLock::take(dir.path()).err().map(|error| error.kind());
                let timed_out = Some(std::io::ErrorKind::TimedOut);
                assert_eq!(refused, timed_out, "{record} is waited on");
                let stands = fs::read_to_string(dir.path().join(LOCK)).ok();
                assert_eq!(stands, Some(record.to_string()), "and left as it stood");
            });
        }
    });
}

// A lock with no record that reads, as one whose holder died before
// it wrote any, is judged by its file's own date.
#[test]
fn a_quests_lock_with_no_record_is_left_once_its_file_is_thirty_seconds_old() {
    for text in ["", "{}"] {
        taken_at_once("a lock with no record, dated back", |lock| {
            fs::write(lock, text).expect("a lock left");
            let old = SystemTime::now() - Duration::from_secs(31);
            let file = fs::File::options().write(true).open(lock).expect("opened");
            file.set_modified(old).expect("dated back");
        });
    }
}

// The node looks at a record's file under the quest's lock, and the
// write that look settles takes the lock for itself: the thread that
// holds a lock takes it again at once, and it is let go once, by
// whichever of the two is done last.
#[test]
fn a_quests_lock_is_taken_again_at_once_by_the_thread_that_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lock = dir.path().join(LOCK);
    for first_done_first in [false, true] {
        let held = QuestLock::take(dir.path()).expect("taken");
        let again = QuestLock::take(dir.path());
        let refused = again.as_ref().err().map(ToString::to_string);
        assert_eq!(refused, None, "the thread that holds it takes it again");
        let (one, other) = if first_done_first {
            (Ok(held), again)
        } else {
            (again, Ok(held))
        };
        drop(one);
        assert!(lock.exists(), "held until both are done");
        drop(other);
        assert!(!lock.exists(), "and then let go");
    }
}

// Only the thread that holds a lock takes it again, and only while
// the file it made stands under the lock's name: another thread of
// this process waits on it as on anyone's, a holder whose lock was
// taken over waits on its taker's, and the holder of one quest's
// lock makes another quest's as anyone does.
#[test]
fn a_quests_lock_is_waited_on_by_another_thread_and_by_a_holder_that_lost_it() {
    let timed_out = Some(std::io::ErrorKind::TimedOut);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let _held = QuestLock::take(dir.path()).expect("taken");
            let other = std::thread::scope(|inner| {
                let taking = inner.spawn(|| QuestLock::take(dir.path()).err());
                taking.join().expect("the other thread ended")
            });
            let refused = other.map(|error| error.kind());
            assert_eq!(refused, timed_out, "another thread waits on it");
        });
        scope.spawn(|| {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let lock = dir.path().join(LOCK);
            let _held = QuestLock::take(dir.path()).expect("taken");
            fs::remove_file(&lock).expect("taken away");
            let taker = serde_json::json!({"pid": 1, "startedAt": now(), "pidns": "pid:[1]"});
            fs::write(&lock, taker.to_string()).expect("its taker's lock");
            let refused = QuestLock::take(dir.path()).err().map(|error| error.kind());
            assert_eq!(
                refused, timed_out,
                "a holder that lost it waits on its taker's"
            );
        });
        scope.spawn(|| {
            let one = tempfile::tempdir().expect("a temporary folder");
            let other = tempfile::tempdir().expect("a temporary folder");
            let _held = QuestLock::take(one.path()).expect("taken");
            let _beside = QuestLock::take(other.path()).expect("another quest's, taken");
            let made = other.path().join(LOCK).exists();
            assert!(made, "the holder of one quest's lock makes another quest's");
        });
    });
}
