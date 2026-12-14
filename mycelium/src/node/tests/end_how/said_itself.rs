//! How a session said it ended, as its record carries it. How its
//! hold ended is the node's word; this is the session's own, said
//! as `ending` in the last presence it writes, and its node passes
//! that presence on whole: the record of the session says those
//! words under `presence` as they were said, of this machine's
//! session and of another machine's alike, and the node says none
//! of its own for a session that said nothing of its end.

use super::super::every_end::{began, looks, session};
use super::super::told_lost::started;
use super::super::*;

/// The moment each of these sessions says it ended.
const ENDED: &str = "2031-01-01T07:30:00Z";

/// How a session a person concluded says it ended.
fn concluded() -> Value {
    json!({"how": "concluded", "by": "person",
           "quest": {"id": "QEST-20261115-HARBOR", "title": "Mend the Harbour Wall"},
           "next": "the quay's steps"})
}

/// What the record skiff makes of `session` says of its presence,
/// or in words what is missing where it says none.
fn presence_of(skiff: &Shared<Memory>, session: &str) -> Value {
    use crate::daemon::Holds as _;
    let Some(records) = skiff.records("session") else {
        return json!("skiff makes no records of sessions");
    };
    let Some(record) = records.get(&format!("session:{session}")) else {
        return json!("no record of it");
    };
    let presence = record.value().get("presence").cloned();
    presence.unwrap_or_else(|| json!("its record bears no presence"))
}

// Whoever draws a session that ended reads how from its record, in
// the session's own words, with nothing taken out of them.
#[tokio::test]
async fn a_session_of_this_machine_that_said_how_it_ended_is_recorded_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let said = json!({"ended": ENDED, "ending": concluded()});
    session(&store, "0b31", false, 0, &said);
    let skiff = started(dir.path(), &store);
    looks(&skiff);

    let presence = presence_of(&skiff, "0b31");
    assert_eq!(
        presence.get("ending"),
        Some(&concluded()),
        "its record says how it ended whole, as the session said it: {presence}"
    );
    assert_eq!(
        presence.get("ended"),
        Some(&json!(ENDED)),
        "beside when it said it ended: {presence}"
    );
}

// A session on another machine says its end there, and that
// machine's word of it is carried here whole.
#[tokio::test]
async fn another_machines_session_that_said_how_it_ended_is_recorded_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let at = jiff::Timestamp::now().to_string();
    let said = json!({"session": "0b32", "addresses": ["0B32"], "groups": [],
                      "busy": false, "at": at, "machine": "tern",
                      "ended": ENDED, "ending": concluded()});
    let kept = store.put_presence("0b32", "tern", &said);
    assert!(kept.is_ok(), "tern's word of its session is kept: {kept:?}");
    let skiff = started(dir.path(), &store);
    looks(&skiff);

    let presence = presence_of(&skiff, "0b32");
    assert_eq!(
        presence.get("ending"),
        Some(&concluded()),
        "its record says how it ended whole, as tern carried it: {presence}"
    );
    assert_eq!(
        presence.get("ended"),
        Some(&json!(ENDED)),
        "beside when tern said it ended: {presence}"
    );
}

// The node says how a session ended in no words of its own: one
// whose process went with nothing said of its end has a record that
// says nothing of how.
#[tokio::test]
async fn a_session_that_said_nothing_of_its_end_is_recorded_with_no_ending() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0b33", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    looks(&skiff);

    let presence = presence_of(&skiff, "0b33");
    assert!(
        presence.is_object(),
        "its record carries the presence it last said: {presence}"
    );
    assert_eq!(
        presence.get("ending"),
        None,
        "and says nothing of how it ended, which it never said: {presence}"
    );
    assert_eq!(
        presence.get("ended"),
        None,
        "nor that it said it ended: {presence}"
    );
}

// The words a session ends by are its harness's, and grow: a node
// from before a word was first said carries it as it was said, for
// whoever reads the record to draw or pass over.
#[tokio::test]
async fn an_ending_in_words_no_node_knows_is_recorded_as_it_was_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let unknown = json!({"how": "set adrift", "by": "the tide", "quest": "none of these",
                         "next": ["a list", 7], "more": {"than": "four keys"}});
    let said = json!({"ended": ENDED, "ending": unknown});
    session(&store, "0b34", false, 0, &said);
    let skiff = started(dir.path(), &store);
    looks(&skiff);

    let presence = presence_of(&skiff, "0b34");
    assert_eq!(
        presence.get("ending"),
        Some(&unknown),
        "its record says the ending as it was said, each word and key of it: {presence}"
    );
}
