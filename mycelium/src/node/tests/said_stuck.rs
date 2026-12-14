//! That a session is stuck, said in its record by the node that
//! finds it so: one of this machine's whose process went with
//! nothing said of its end, and one whose carry stands stuck. Said
//! with why, since when and whose word it is, and with what it is
//! stuck on where the node knows more; never of one that said it
//! ended, that parked, or whose hold was ended as asked.

use super::every_end::{began, ends, looks, session};
use super::told_lost::{ended_here, started};
use super::*;
use crate::carry::ordered;

/// What the record skiff makes of `session` says of it being stuck.
fn stuck(skiff: &Shared<Memory>, session: &str) -> Value {
    use crate::daemon::Holds as _;
    let records = skiff.records("session").unwrap_or_default();
    (records.get(&format!("session:{session}"))).map_or(json!("no record of it"), |record| {
        record.value()["stuck"].clone()
    })
}

/// The digest of what a shut launcher reads of the record skiff
/// makes of `session`.
fn digest(skiff: &Shared<Memory>, session: &str) -> Value {
    use crate::daemon::Holds as _;
    let records = skiff.records("session").unwrap_or_default();
    (records.get(&format!("session:{session}"))).map_or(json!("no record of it"), |record| {
        record.value()["told"].clone()
    })
}

/// Since when the record of every end says `session` ended, in
/// milliseconds since the epoch.
fn ended_since(skiff: &Shared<Memory>, session: &str) -> Option<i64> {
    let kept = ends(skiff);
    let since = kept.get(session)?.get("since")?.as_str()?;
    let since: jiff::Timestamp = since.parse().ok()?;
    Some(since.as_millisecond())
}

/// Orders `session` carried from skiff to `to`, `minutes` ago, and
/// answers the moment such a carry counts as stuck, in milliseconds
/// since the epoch.
fn carried(skiff: &Shared<Memory>, session: &str, to: &str, minutes: i64) -> i64 {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let carry = json!({"at": at.to_string(), "by": "person", "session": session,
                       "address": session.to_ascii_uppercase(),
                       "quest": "QEST-20261115-HARBOR", "from": "skiff", "to": to});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    (at + jiff::SignedDuration::from_mins(30)).as_millisecond()
}

// A session whose process went with nothing said of its end is in
// trouble, and its own record says so: whoever draws it reads no
// record of every end beside it.
#[tokio::test]
async fn a_session_whose_process_went_unsaid_is_said_gone_since_its_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0a11", false, 0, &json!({}));
    session(&store, "0a12", true, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    let since = ended_since(&skiff, "0a11");
    assert!(since.is_some(), "the record of every end keeps its end");
    assert_eq!(
        stuck(&skiff, "0a11"),
        json!({"why": "gone", "since": since, "by": "node"}),
        "it is said gone, since its end was first seen, as the node's word, and no more"
    );
    assert_eq!(
        stuck(&skiff, "0a12"),
        Value::Null,
        "one that runs is said stuck in no way"
    );
}

// What ended the hold it ran in is what it is stuck on, where the
// end says it.
#[tokio::test]
async fn one_gone_says_what_ended_the_hold_it_ran_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0a21", false, 0, &json!({}));
    session(&store, "0a22", false, 0, &json!({}));
    let killed = json!({"signal": 9, "command": ["pi", "--session", "0a21"]});
    ended_here(dir.path(), "5e5f0a21", 0, &killed);
    let left = json!({"code": 3, "command": ["pi", "--session", "0a22"]});
    ended_here(dir.path(), "5e5f0a22", 0, &left);
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    let (first, second) = (ended_since(&skiff, "0a21"), ended_since(&skiff, "0a22"));
    assert!(
        first.is_some(),
        "the record of every end keeps the killed one's end"
    );
    assert!(second.is_some(), "and the end of the one that left");
    assert_eq!(
        stuck(&skiff, "0a21"),
        json!({"why": "gone", "since": first, "by": "node",
               "of": "killed by signal 9"}),
        "the signal that ended its program is what it is stuck on"
    );
    assert_eq!(
        stuck(&skiff, "0a22"),
        json!({"why": "gone", "since": second, "by": "node",
               "of": "exited with code 3"}),
        "and of one whose program left, the code it left"
    );
}

// A record says no more of a session gone than still holds of it:
// one that runs again is stuck no more as soon as it does, before
// the node's next look, and after it.
#[tokio::test]
async fn one_that_stands_again_is_said_gone_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0a31", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    assert_eq!(
        stuck(&skiff, "0a31")["why"],
        "gone",
        "it is said gone while it stands ended"
    );
    session(&store, "0a31", true, 0, &json!({}));
    skiff.read_sessions();
    assert_eq!(
        stuck(&skiff, "0a31"),
        Value::Null,
        "running again, it is said stuck no more, before the node looks again"
    );
    looks(&skiff);
    assert_eq!(
        stuck(&skiff, "0a31"),
        Value::Null,
        "nor once the node has looked"
    );
}

// A carry that hangs is said in its session's record, not in the
// carry's own alone.
#[tokio::test]
async fn a_session_whose_carry_stands_stuck_is_said_so_with_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0a41", true, 0, &json!({}));
    session(&store, "0a42", true, 0, &json!({}));
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    // Of two carries of one session the newer is the one said.
    carried(&skiff, "0a41", "tern", 50);
    let since = carried(&skiff, "0a41", "kestrel", 40);
    carried(&skiff, "0a42", "kestrel", 10);
    looks(&skiff);
    assert_eq!(
        stuck(&skiff, "0a41"),
        json!({"why": "carry-stuck", "since": since, "by": "node",
               "of": "still running on skiff 30 minutes after it was ordered"}),
        "it is said stuck on its carry, since the carry counted as stuck, with how it stands"
    );
    assert_eq!(
        stuck(&skiff, "0a42"),
        Value::Null,
        "one whose carry was ordered ten minutes ago is said stuck in no way"
    );
}

// What it is stuck on is one line a reader draws beside a name: a
// carry's line is its asker's words, so it is cut to its first line
// and to a hundred and twenty characters.
#[tokio::test]
async fn what_it_is_stuck_on_is_cut_to_one_short_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0a51", false, 50, &json!({}));
    session(&store, "0a52", false, 50, &json!({}));
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let far = "kestrel-beyond-the-quay-".repeat(4);
    carried(&skiff, "0a51", &far, 40);
    carried(&skiff, "0a52", "kestrel\nand a second line", 40);
    looks(&skiff);
    let whole =
        format!("neither it nor its quest seen running on {far} 30 minutes after it was ordered");
    assert!(
        whole.chars().count() > 120,
        "the case's line is longer than is said: {whole}"
    );
    let cut: String = whole.chars().take(120).collect();
    assert_eq!(
        stuck(&skiff, "0a51")["of"],
        json!(cut),
        "a long line is cut to its first hundred and twenty characters"
    );
    assert_eq!(
        stuck(&skiff, "0a52")["of"],
        "neither it nor its quest seen running on kestrel",
        "and one of two lines to its first"
    );
}

// A record that says a session stuck is one its watchers must read
// again, though nothing else of the session moved.
#[tokio::test]
async fn the_look_that_finds_one_stuck_tells_the_sessions_watchers() {
    use crate::daemon::Holds as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0a61", true, 0, &json!({}));
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    looks(&skiff);
    let mut told = skiff.told("session").expect("it tells of sessions");
    told.mark_unchanged();
    let before = digest(&skiff, "0a61");
    assert!(before.is_string(), "its record bears a digest: {before}");
    carried(&skiff, "0a61", "kestrel", 40);
    looks(&skiff);
    assert_eq!(
        told.has_changed().ok(),
        Some(true),
        "the watchers of the sessions are told as the look finds it stuck"
    );
    assert_ne!(
        digest(&skiff, "0a61"),
        before,
        "its record's digest moves with it, so a launcher that was shut reads it again"
    );
    told.mark_unchanged();
    looks(&skiff);
    assert_eq!(
        told.has_changed().ok(),
        Some(false),
        "and are told nothing by a look that finds it as it was"
    );
}

// A reader that keeps a record by its lasting words is told the key
// moves while a session lives.
#[tokio::test]
async fn hello_names_stuck_among_the_fields_of_a_session_that_change() {
    use crate::daemon::Holds as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started(dir.path(), &Memory::default());
    let kinds = skiff.kinds();
    let live = kinds.get("session").cloned().unwrap_or_default();
    assert!(
        live.contains(&"stuck"),
        "`stuck` is among a session's fields that change while it lives: {live:?}"
    );
}

// An end somebody meant is no trouble: a session says it ended as
// its last word, a parked one says so, and a hold ended as asked was
// ended by whoever asked.
#[tokio::test]
async fn one_that_said_it_ended_or_parked_or_was_ended_as_asked_is_not_stuck() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let said = json!({"ended": jiff::Timestamp::now().to_string()});
    session(&store, "0a71", false, 0, &said);
    session(&store, "0a72", false, 0, &json!({"state": "parked"}));
    session(&store, "0a73", false, 0, &json!({}));
    let asked = json!({"code": 0, "asked": true, "command": ["pi", "--session", "0a73"]});
    ended_here(dir.path(), "5e5f0a73", 0, &asked);
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    let kept = ends(&skiff);
    assert_eq!(
        kept.keys().collect::<Vec<_>>(),
        ["0a71", "0a72", "0a73"],
        "the record of every end keeps each of the three: {kept:?}"
    );
    assert_eq!(
        kept["0a73"]["how"], "asked",
        "and says the third's hold was ended as asked: {kept:?}"
    );
    for (id, why) in [
        ("0a71", "it said it ended"),
        ("0a72", "it parked"),
        ("0a73", "its hold was ended as asked"),
    ] {
        assert_eq!(
            stuck(&skiff, id),
            Value::Null,
            "{id} is said stuck in no way: {why}"
        );
    }
}
