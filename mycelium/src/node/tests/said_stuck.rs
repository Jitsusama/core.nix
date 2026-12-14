//! That a session is stuck, said in its record by the node that
//! finds it so: never of one that said it ended, that parked, or
//! whose hold was ended as asked.

use super::every_end::{began, ends, looks, session};
use super::told_lost::{ended_here, started};
use super::*;

/// What the record skiff makes of `session` says of it being stuck.
fn stuck(skiff: &Shared<Memory>, session: &str) -> Value {
    use crate::daemon::Holds as _;
    let records = skiff.records("session").unwrap_or_default();
    (records.get(&format!("session:{session}"))).map_or(json!("no record of it"), |record| {
        record.value()["stuck"].clone()
    })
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
