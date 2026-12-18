//! The lines a start says its session took where it was (`settled`),
//! the word of the node that relays the start: read from a line's
//! text and written back, the key left out where none is said, and a
//! word of any other shape costing the start that word alone.

use serde_json::{Value, json};

use crate::wire::{LinesSettled, Start};

/// The most lines a start says so, as a node keeps no more settled.
const MOST: u64 = 1024;

/// The id of the `nth` line a session on tern took.
fn line(nth: u64) -> String {
    format!("{}-TERN01-4242-{nth:04x}", 1_795_000_000_000 + nth)
}

/// What a start that says `settled` of the lines its session took
/// writes of them, once the socket has read it: none where it
/// writes no such key.
fn written_of(settled: &str) -> Option<Value> {
    let said = format!(r#"{{"work":{{}},"command":["pi"],"settled":{settled}}}"#);
    let start: Start = serde_json::from_str(&said)
        .unwrap_or_else(|error| panic!("a start that says {settled} of them reads: {error}"));
    let written = serde_json::to_value(&start).expect("a start writes");
    written.get("settled").cloned()
}

// The node a session leaves knows which lines it took there, and the
// node it lands on wakes it for none of those. So the start that
// brings it in says them, and a link carries them as it was said.
#[test]
fn a_start_says_the_lines_its_session_took_and_writes_them_back() {
    let took = json!([line(1), line(2)]);
    assert_eq!(
        written_of(&took.to_string()),
        Some(took),
        "each line said is written back, in the order said"
    );
    assert_eq!(
        written_of("[]"),
        None,
        "a start that says none has the key left out"
    );
    let bare: Start = serde_json::from_str(r#"{"work":{},"command":["pi"]}"#)
        .expect("a start that says nothing of them reads");
    let written = serde_json::to_value(&bare).expect("a start writes");
    assert_eq!(
        written.get("settled"),
        None,
        "nor does one from before the word say it: {written}"
    );
}

// The word is another node's, so what it holds is never trusted to
// be of the shape: a start keeps the lines shaped as a line's id and
// passes over the rest, and a word that is no list says none. Either
// way it is a start still, since a session arrives by it.
#[test]
fn a_start_keeps_of_what_is_said_settled_only_what_is_shaped_as_a_lines_id() {
    let said = json!([line(1), 5, "no id", {"line": line(2)}, null, line(3), ""]);
    assert_eq!(
        written_of(&said.to_string()),
        Some(json!([line(1), line(3)])),
        "only the two shaped as a line's id are kept"
    );
    for misshapen in [r#""lines""#, "7", "true", "null", r#"{"a":[1]}"#] {
        assert_eq!(
            written_of(misshapen),
            None,
            "a word of {misshapen} says no line and costs the start nothing else"
        );
    }
}

// Whoever takes the lines says once what was passed over, so the
// count is of every word that didn't become a line kept.
#[test]
fn what_is_read_says_how_many_words_it_passed_over() {
    let said = json!([line(1), 5, "no id", line(2)]);
    let read: LinesSettled = serde_json::from_value(said).expect("a list reads");
    assert_eq!(
        (read.lines().len(), read.passed_over()),
        (2, 2),
        "the two lines are kept and the two other words counted: {read:?}"
    );
    let none: LinesSettled = serde_json::from_value(json!("lines")).expect("a word reads");
    assert_eq!(
        (none.lines().len(), none.passed_over()),
        (0, 0),
        "a word that is no list says no line and passes none over: {none:?}"
    );
    assert_eq!(
        LinesSettled::of([line(1), "no id".to_owned()]),
        LinesSettled::of([line(1)]),
        "lines given here are held to the shape as those read are"
    );
}

// A node keeps its newest 1024 lines settled, so no honest start says
// more, and one that does is held to that count: the newest, which
// are said last.
#[test]
fn a_start_keeps_the_newest_lines_said_settled_and_no_more_than_a_node_keeps() {
    let said: Vec<String> = (0..MOST + 6).map(line).collect();
    let kept = written_of(&json!(said).to_string());
    let kept = kept.as_ref().and_then(Value::as_array);
    assert_eq!(
        kept.and_then(|kept| u64::try_from(kept.len()).ok()),
        Some(MOST),
        "a start that says {} lines keeps {MOST}",
        MOST + 6
    );
    assert_eq!(
        kept.and_then(|kept| kept.first()),
        Some(&json!(line(6))),
        "the six said first, the oldest, are the ones passed over"
    );
    assert_eq!(
        kept.and_then(|kept| kept.last()),
        Some(&json!(line(MOST + 5))),
        "and the one said last is kept"
    );
}
