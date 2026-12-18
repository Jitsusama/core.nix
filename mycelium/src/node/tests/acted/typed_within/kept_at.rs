//! What the record of a run keeps of the person's line that let it
//! (`typed_at`): the time of day its node saw that line.
//!
//! An act held to the person's line does something before them or
//! in their name, and its record says who asked and when it began.
//! Which line of theirs it rested on is the other half: the time
//! this node saw it, read from the node's own memory in the one
//! look that judged the line's age, so the record names the line
//! judged and no other. A run that rested on no line, as one whose
//! row names no seconds, keeps no such time.

use jiff::{SignedDuration, Timestamp};

use super::*;

/// A second act skiff declares, held to no line of the person's.
const UNHELD: &str = "says-so-to-anyone";

/// What skiff's record of runs keeps of the act `name` as it began.
fn began(skiff: &Shared<Memory>, name: &str) -> Value {
    let kept = fs::read_to_string(&skiff.runs.journal).expect("skiff keeps a record of runs");
    let mut lines = kept.lines().map(serde_json::from_str::<Value>);
    let began = lines.find_map(|line| line.ok().filter(|line| line["act"] == name));
    began.unwrap_or_else(|| panic!("wanted a record that {name} began: {kept}"))
}

/// The time `record` keeps under `key`, as a time of day is written.
fn time_at(record: &Value, key: &str) -> Timestamp {
    let said = record[key].as_str();
    let said = said.unwrap_or_else(|| panic!("wanted a time under {key}: {record}"));
    (said.parse()).unwrap_or_else(|why| panic!("wanted {key} a time of day, {said}: {why}"))
}

// The person writes to a session and, ten minutes on, that session
// asks an act held to their line. The record of the run says when
// the node saw the line: ten minutes before the run began, and not
// the time the run was asked. The line is aged as a sleep of the
// machine's ages it, so nothing here waits on a real second. An act
// beside it that is held to no line keeps no such time, whoever
// asks it and however lately the person wrote to them.
#[tokio::test]
async fn a_run_held_to_the_persons_line_keeps_when_its_node_saw_that_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    let declares = fs::read(&skiff.declared).expect("skiff declares");
    let mut declares: Value = serde_json::from_slice(&declares).expect("it is JSON");
    declares["acts"][UNHELD] = json!({"runs": [stored("printf"), "skiff ran"]});
    fs::write(&skiff.declared, declares.to_string()).expect("both acts are declared");
    let slept = SignedDuration::from_mins(10);

    let before = Timestamp::now() - slept;
    person_writes_to(&skiff, ASKER).await;
    let after = Timestamp::now() - slept;
    skiff.marks.slept(slept.unsigned_abs());
    let held = "the act run for the session the person wrote to";
    runs_for(&skiff, act_from(WORKER, "skiff"), held).await;
    let mut unheld = act_from(WORKER, "skiff");
    if let Some(act) = unheld.act.as_deref_mut() {
        UNHELD.clone_into(&mut act.name);
    }
    runs_for(&skiff, unheld, "the act held to no line run").await;

    let record = began(&skiff, ACT);
    let typed_at = time_at(&record, "typed_at");
    assert!(
        before <= typed_at && typed_at <= after,
        "wanted the time its node saw the line, between {before} and {after}: {record}"
    );
    assert!(
        time_at(&record, "at") >= after + slept,
        "wanted the run begun ten minutes after the line it rested on: {record}"
    );
    let record = began(&skiff, UNHELD);
    assert_eq!(
        record.get("typed_at"),
        None,
        "wanted no line's time kept for a run that rested on none: {record}"
    );
}
