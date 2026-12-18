//! What a carry's line says of a session its node packed at rest,
//! and of what the carry first saw each session as where it went.
//!
//! A move is clocked from its ask to its session parked and whole
//! where it lands, and a line that says only how long a session took
//! to hear it was told says nothing of one that was told nothing.
//! So the entry of a session its node packed says who packed it and
//! leaves `told` out; and each entry says what the carry first saw
//! its session as, with when the presence it read says it was
//! written, as the carry's own line says them.

use serde_json::{Value, json};

use super::{BEFORE_ANSWER, done, lines, moves, put, record};
use crate::timings::Log;

/// A line the carry says as it waits on its answer, saying it saw
/// `session` as `seen` by a presence written at `at`.
fn sighted(session: &str, seen: &str, at: &Value) -> Value {
    json!({"step": "answer", "state": "doing", "said": "waiting",
           "sighting": {"session": session, "as": seen, "presence_at": at}})
}

// Three sessions of one carry. The first its node packed: its done
// file says so, and the carry saw it parked, then running once
// something woke it. The second packed itself and was seen running
// by a presence that says no time. The third was never seen.
#[test]
fn a_session_its_node_packed_says_who_packed_it_and_each_what_it_was_first_seen_as() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut moves = moves(dir.path(), &["s-one", "s-two", "s-three"], false);
    let left = "2026-11-28T20:00:05.25Z";
    let mut packed = done("s-one", left);
    packed["landsParked"] = json!(true);
    put(&moves.handover, "s-one.done.json", &packed);
    put(&moves.handover, "s-two.done.json", &done("s-two", left));
    put(&moves.handover, "s-three.done.json", &done("s-three", left));
    for line in [
        sighted("s-one", "parked", &json!("2026-11-28T20:00:07.5Z")),
        sighted("s-one", "running", &json!("2026-11-28T20:00:09Z")),
        sighted("s-two", "running", &Value::Null),
        sighted("s-three", "asleep", &json!("2026-11-28T20:00:08Z")),
    ] {
        moves.heard(&line, || {
            panic!("a machine nobody made lays nothing as its answer begins")
        });
    }

    moves.ended(&Log::at(dir.path().join("timings")), record(&BEFORE_ANSWER));

    let kept = lines(&dir.path().join("timings"));
    let [line] = kept.as_slice() else {
        panic!("the carry is kept as one line: {kept:?}");
    };
    let [one, two, three] = &line["sessions"].as_array().expect("its sessions")[..] else {
        panic!("each session has its entry: {line}");
    };
    assert_eq!(
        (&one["packed"], one.get("told")),
        (&json!("node"), None),
        "one its node packed says so, and no time it took to hear it was told: {one}"
    );
    assert_eq!(
        (&one["seen"], &one["presence_at"]),
        (&json!("parked"), &json!("2026-11-28T20:00:07.5Z")),
        "what it was first seen as, and when that presence says: {one}"
    );
    assert_eq!(
        (two.get("packed"), &two["told"]),
        (None, &json!(1_820)),
        "one that packed itself says how long it took to hear, as it did: {two}"
    );
    assert_eq!(
        (&two["seen"], two.get("presence_at")),
        (&json!("running"), None),
        "a presence that says no time leaves the time out: {two}"
    );
    assert_eq!(
        (three.get("seen"), three.get("presence_at")),
        (None, None),
        "and a word that is neither parked nor running is no sighting: {three}"
    );
}

// The shape asked is the node's to say, whatever the session landed
// as: a machine that lands a session parked may still start a pi for
// it, where its harness or its launcher falls back, and the line
// then says both.
#[test]
fn a_packed_session_says_its_node_asked_the_parked_landing_whatever_it_landed_as() {
    let dir = tempfile::tempdir().expect("a folder");
    let left = "2026-11-28T20:00:05.25Z";
    let mut packed = done("s-one", left);
    packed["landsParked"] = json!(true);
    let kept_as = |lands: bool| {
        let folder = dir.path().join(if lands { "lands" } else { "wakes" });
        let mut moves = moves(&folder, &["s-one", "s-two"], false).landing_parked(lands);
        put(&moves.handover, "s-one.done.json", &packed);
        put(&moves.handover, "s-two.done.json", &done("s-two", left));
        let at = json!("2026-11-28T20:00:07.5Z");
        moves.heard(&sighted("s-one", "running", &at), || {
            panic!("a machine nobody made lays nothing as its answer begins")
        });
        moves.ended(&Log::at(folder.join("timings")), record(&BEFORE_ANSWER));
        lines(&folder.join("timings")).remove(0)
    };

    let line = kept_as(true);
    let (one, two) = (&line["sessions"][0], &line["sessions"][1]);
    assert_eq!(
        (&one["lands_parked"], &one["seen"]),
        (&json!(true), &json!("running")),
        "the shape asked beside what it landed as: {one}"
    );
    assert_eq!(
        two.get("lands_parked"),
        None,
        "one that packed itself is asked the waking arrival: {two}"
    );
    let line = kept_as(false);
    assert_eq!(
        line["sessions"][0].get("lands_parked"),
        None,
        "and where the machine lands none parked the word is left out: {line}"
    );
}
