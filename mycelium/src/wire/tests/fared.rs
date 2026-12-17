//! How lines fared on a link, as the socket reads the word an end
//! apart says to its node and writes it back, with what that end
//! heard its far machine say each session is stuck on: left out, as
//! an end from before it leaves it, apart from an object that names
//! none; whole or not at all, so one past a bound or of a shape not
//! known reads as not said, and the lines beside it are read still.

use serde_json::{Value, json};

use super::relayed_ended::asked_back;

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
