//! How lines fared on a link, as the socket reads the word an end
//! apart says to its node and writes it back, with what that end
//! heard its far machine say each session is stuck on: left out, as
//! an end from before it leaves it, apart from an object that names
//! none; whole or not at all, so one past a bound or of a shape not
//! known reads as not said, and the lines beside it are read still.

use serde_json::{Value, json};

use super::relayed_ended::{answered_back, asked_back};

/// A word of how two lines fared with tern, with no more beside it.
fn word() -> Value {
    json!({"Fared": {"machine": "tern", "lines": [["1-a", "sent"], ["2-b", "held"]],
                     "made": 1_797_500_000_000_i64}})
}

/// [`word`] with `stuck` beside its lines.
fn with_stuck(stuck: Value) -> Value {
    let mut said = word();
    said["Fared"]["stuck"] = stuck;
    said
}

/// A word a node says of a session, as long as `of` makes it.
fn stuck_on(of: &str) -> Value {
    json!({"why": "step-silent", "since": 1_797_506_443_470_i64, "by": "session", "of": of})
}

// An end from before the key says none, and its word is read and
// written as it was: no key comes of none said.
#[test]
fn a_word_of_how_lines_fared_that_says_no_session_stuck_is_written_back_without_the_key() {
    assert_eq!(
        asked_back(&word()),
        word(),
        "wanted an older end's word written back as it was read"
    );
    let bare = json!({"Fared": {"machine": "tern", "lines": []}});
    assert_eq!(
        asked_back(&bare),
        bare,
        "wanted a word that names no line and no moment written back so"
    );
}

// What is said of the sessions is whole or not said. One cut to a
// part would read as «the rest are not stuck», so a word past a
// bound, or in a shape this build doesn't know, is read as an end
// that said nothing of them, and how its lines fared is read all the
// same: they are a thing already done.
#[test]
fn what_is_said_stuck_past_a_bound_or_in_another_shape_reads_as_not_said_and_the_lines_are_kept() {
    let long = "x".repeat(1024);
    let many: serde_json::Map<String, Value> = (0..1025)
        .map(|one| (format!("lane-{one}"), stuck_on("a")))
        .collect();
    let unsaid = [
        ("more sessions than are kept", Value::Object(many)),
        ("a word past 1024 bytes", json!({"lane-1": stuck_on(&long)})),
        (
            "a session's id past 96 bytes",
            json!({"s".repeat(97): stuck_on("a")}),
        ),
        (
            "an id that is no session's",
            json!({"../lane": stuck_on("a")}),
        ),
        ("a word that is no object", json!({"lane-1": "step-silent"})),
        (
            "a word that is null",
            json!({"lane-1": null, "lane-2": stuck_on("a")}),
        ),
        ("a list", json!([stuck_on("a")])),
        ("a string", json!("none")),
        ("null", Value::Null),
    ];
    for (what, stuck) in unsaid {
        assert_eq!(
            asked_back(&with_stuck(stuck)),
            word(),
            "wanted {what} read as not said, the lines and the moment kept"
        );
    }
}

// An object that names no session says none is stuck, which is not
// the same as saying nothing: it takes back all said before. So it
// is written back as an object, and each word as it was said, a key
// this build knows nothing of among them.
#[test]
fn what_is_said_stuck_is_written_back_as_read_and_an_empty_one_apart_from_none_said() {
    let none = with_stuck(json!({}));
    assert_eq!(
        asked_back(&none),
        none,
        "wanted «none stuck» written back apart from a key left out"
    );
    let mut later = stuck_on("bash: cd /tmp; command -v dt");
    later["seen"] = json!({"by": "a later build"});
    let said = with_stuck(json!({"lane-1": stuck_on("a"), "lane-2": later}));
    assert_eq!(
        asked_back(&said),
        said,
        "wanted each session's word written back whole, as it was read"
    );
    let most: serde_json::Map<String, Value> = (0..1024)
        .map(|one| (format!("lane-{one}"), stuck_on("a")))
        .collect();
    let full = with_stuck(Value::Object(most));
    assert_eq!(
        asked_back(&full),
        full,
        "wanted as many sessions as are kept read, each"
    );
}

// An end apart from its node holds none of what that node proved.
// It asks its node which lines it keeps as proved, each by its id
// and the 64 hex of its words, and says to it which it took as
// proved over its link: both are read and written back as said.
#[test]
fn what_an_end_apart_asks_and_says_of_lines_proved_is_read_and_written_back() {
    let words = "0f".repeat(32);
    let ask = json!({"Proved": {"lines": [["1-a", words], ["2-b", words]]}});
    assert_eq!(
        asked_back(&ask),
        ask,
        "wanted the ask of which lines are kept as proved written back"
    );
    let answer = json!({"Proved": ["1-a"]});
    assert_eq!(
        answered_back(&answer),
        answer,
        "wanted the lines a node keeps as proved written back"
    );
    let took = json!({"TookProved": {"machine": "tern", "lines": [["1-a", words]]}});
    assert_eq!(
        asked_back(&took),
        took,
        "wanted the word of the lines an end took as proved written back"
    );
}
