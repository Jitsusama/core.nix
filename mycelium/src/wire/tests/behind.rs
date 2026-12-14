//! That the person is behind the session that asks a start, that
//! session's word alone, as a start and a sprout say it and the
//! socket reads it and writes it back.

use serde_json::{Value, json};

use crate::wire::Start;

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
