//! That the person is behind the session that asks a start, that
//! session's word alone, as a start and a sprout say it and the
//! socket reads it and writes it back.

use serde_json::{Value, json};

use crate::wire::{Sprout, Start};

/// The words a seed is hashed to, as a start's `asked` says them.
fn words() -> String {
    "0a".repeat(32)
}

/// What a start that says `asked` of who asked it writes of that,
/// once the socket has read it.
fn written_of(asked: &str) -> Value {
    let said = format!(r#"{{"work":{{}},"command":["pi"],"asked":{asked}}}"#);
    let start: Start = serde_json::from_str(&said).expect("a start reads");
    let written = serde_json::to_value(&start).expect("a start writes");
    written.get("asked").cloned().unwrap_or(Value::Null)
}

/// Who asked a start, a cell whose hold one terminal was joined to,
/// saying `more` after that count, each key as written.
fn a_cells(more: &str) -> String {
    let words = words();
    format!(r#"{{"by":{{"cell":"OSPREY"}},"at":1,"words":"{words}","joined":1{more}}}"#)
}

// The person's word, 14 December 2026: a session he was behind
// started another to publish a review he asked for, and that one was
// held from it, since a start carried nothing of who was behind its
// asker. A start says that session's word beside how its hold stood,
// and leaves the key out where the session said nothing or no.
#[test]
fn a_start_says_its_asker_said_the_person_is_behind_it_beside_how_its_hold_stood() {
    let written = written_of(&a_cells(r#","behind":true"#));
    assert_eq!(
        written.get("behind"),
        Some(&json!(true)),
        "the asking session's word is read and written back: {written}"
    );
    assert_eq!(
        written.get("joined"),
        Some(&json!(1)),
        "beside the node's count of that hold: {written}"
    );

    for (how, more) in [("no", r#","behind":false"#), ("nothing", "")] {
        let written = written_of(&a_cells(more));
        assert_eq!(
            written.get("behind"),
            None,
            "a session that said {how} has the key left out: {written}"
        );
        assert_eq!(
            written.get("joined"),
            Some(&json!(1)),
            "said {how}, the hold's count stands: {written}"
        );
    }
}

// A sprout carries the word as its asker said it, for the node to
// keep or drop, and one that says nothing writes no such key, so a
// node from before the word reads every sprout that doesn't say it.
#[test]
fn a_sprout_says_the_person_is_behind_its_asker_and_leaves_the_key_out_where_it_says_nothing() {
    for (said, kept) in [
        (
            json!({"words": ["make", "tea"], "behind": true}),
            Some(json!(true)),
        ),
        (json!({"words": ["make", "tea"], "behind": false}), None),
        (json!({"words": ["make", "tea"]}), None),
    ] {
        let sprout: Sprout = serde_json::from_value(said.clone()).expect("a sprout reads");
        assert_eq!(
            sprout.behind,
            kept.is_some(),
            "read as its asker said it: {said}"
        );
        let written = serde_json::to_value(&sprout).expect("a sprout writes");
        assert_eq!(
            written.get("behind"),
            kept.as_ref(),
            "written only where it was said so: {said}"
        );
    }
}

// A word a later build writes in another shape, or a line that says
// it twice, costs a start that word alone: who asked it and how the
// asking hold stood are read all the same, and nothing is read as
// the person being behind anything.
#[test]
fn a_word_of_who_is_behind_said_twice_or_as_no_yes_is_unsaid_and_the_rest_stands() {
    for (how, more) in [
        ("twice", r#","behind":true,"behind":true"#),
        ("as text", r#","behind":"yes""#),
        ("as a number", r#","behind":1"#),
        ("as nothing", r#","behind":null"#),
    ] {
        let written = written_of(&a_cells(more));
        assert_eq!(
            written.get("behind"),
            None,
            "said {how}, it is unsaid: {written}"
        );
        assert_eq!(
            written.get("joined"),
            Some(&json!(1)),
            "said {how}, the hold's count stands: {written}"
        );
        assert_eq!(
            written.get("by"),
            Some(&json!({"cell": "OSPREY"})),
            "said {how}, who asked stands: {written}"
        );
    }
}

// The word is a session's own and proves nothing, so it is kept only
// beside the node's reading of the hold that session ran in: a start
// that says no count of terminals, or that the person asked, says
// nothing of who is behind its asker.
#[test]
fn that_the_person_is_behind_is_never_kept_without_how_the_asking_hold_stood() {
    let words = words();
    let uncounted =
        format!(r#"{{"by":{{"cell":"OSPREY"}},"at":1,"words":"{words}","behind":true}}"#);
    let written = written_of(&uncounted);
    assert_eq!(
        (written.get("behind"), written.get("joined")),
        (None, None),
        "no count of terminals, no word: {written}"
    );
    assert_eq!(
        written.get("by"),
        Some(&json!({"cell": "OSPREY"})),
        "who asked stands: {written}"
    );

    let persons = format!(r#"{{"by":"person","at":1,"words":"{words}","joined":1,"behind":true}}"#);
    let written = written_of(&persons);
    assert_eq!(
        (written.get("behind"), written.get("joined")),
        (None, None),
        "nothing of a hold is said of the person's ask: {written}"
    );
    assert_eq!(
        written.get("by"),
        Some(&json!("person")),
        "who asked stands: {written}"
    );
}
