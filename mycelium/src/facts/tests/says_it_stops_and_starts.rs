//! The tests of the word a machine's node says where it stops and
//! starts machines: that a measure says none, and how such a word
//! is read when another node says it.

use serde_json::{Value, json};

use super::super::{Sources, measure};
use super::says_what_it_was_built_from::{heard_from_text, held_first, said_with};

/// The key a record says the word under.
const KEY: &str = "stops_and_starts";

/// What tells the log of the word said in a way that isn't read.
const WHAT: &str = "a machine's word that it stops and starts machines";

/// How the log's line of such a word ends.
const NONE_SAID: &str = "which this build doesn't know and reads as none said";

/// What a record keeps of `word` heard twice under [`KEY`], and what
/// the log is told of it: heard on a thread of its own, as a node
/// that hears no other such word would.
fn heard_twice_alone(word: &str) -> ([Value; 2], Vec<String>) {
    let heard = || {
        let kept = ["first", "again"].map(|_| heard_from_text(KEY, word));
        (kept, crate::lines::said_holding(WHAT))
    };
    std::thread::scope(|scope| scope.spawn(heard).join())
        .unwrap_or_else(|_| panic!("{word} costs more than itself"))
}

// A record keeps when a machine's node last looked, from text and
// under each reader that holds the record whole first; a key more
// within it is read past; an instant said by another offset is said
// again as the instant it is, so no text a machine chose is passed
// on; the log is told nothing; and a measure says no such word,
// which only a node lays.
#[test]
fn a_record_keeps_when_a_node_that_stops_and_starts_machines_looked() {
    let whole = json!({"looked": "2026-12-15T15:00:00Z"});
    let word = r#"{"looked":"2026-12-15T15:00:00Z","more":[1]}"#;
    assert_eq!(heard_from_text(KEY, word), whole, "from text");
    for (reader, read) in held_first(&said_with(KEY, word)) {
        let machine = read.unwrap_or_else(|why| panic!("under {reader}: {why}"));
        assert_eq!(
            serde_json::to_value(machine).expect("a record")[KEY],
            whole,
            "under {reader}"
        );
    }
    assert_eq!(
        heard_from_text(KEY, r#"{"looked":"2026-12-15T16:00:00+01:00"}"#),
        whole,
        "an instant said by another offset is said again as the instant it is"
    );
    assert_eq!(
        crate::lines::said_holding(WHAT),
        [""; 0],
        "and the log is told nothing of a word it reads"
    );
    let measured = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    assert_eq!(
        measured.get(KEY),
        None,
        "a measure says no such word, which only a node lays"
    );
}

// A word that says no instant it looked at is none said, and so is
// one that can't be read at all: the record kept, and the log told
// once of it, however often it is heard. Each is heard on a thread
// of its own, as a node that hears no other such word would.
#[test]
fn a_looked_that_is_no_instant_is_none_said_and_the_log_is_told_once() {
    for (word, shown) in [
        ("7", "a number"),
        ("{}", "a map"),
        (r#"{"looked":7}"#, "a map"),
        (r#"{"looked":"soon"}"#, "a map"),
        (r#"{"looked":"2026-12-15"}"#, "a map"),
        (r#"{"looked":"2026-12-15T15:00:00"}"#, "a map"),
        (r#"["2026-12-15T15:00:00Z"]"#, "a list"),
        (r#""lately""#, "`lately`"),
        ("null", "null or past reading"),
        ("1e999", "null or past reading"),
    ] {
        let (kept, told) = heard_twice_alone(word);
        assert_eq!(kept, [Value::Null, Value::Null], "{word} from text, twice");
        let line = format!("{WHAT} was said as {shown}, {NONE_SAID}");
        assert_eq!(told, [line], "{word}: one line, heard twice");
    }
}
