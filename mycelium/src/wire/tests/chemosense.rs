//! A chemosense as the socket reads it and writes it back: the ask,
//! which a key it doesn't know refuses whole, and the answer, a
//! machine each, whose words under `said` are another node's.

use serde_json::{Value, json};

use crate::wire::{OneSaid, Request, Response};

/// What a node says of the `quests` it names, a row each, with
/// each count at `count`.
fn saying_of(quests: &[&str], count: u64) -> OneSaid {
    let row = |quest: &&str| {
        json!({"quest": quest, "title": null, "document": "README.md",
        "passage": "the halibut run at dusk"})
    };
    let rows: Vec<Value> = quests.iter().map(row).collect();
    let said = json!({"rows": rows, "more": count, "kept_home": count, "unread": count,
        "quests": count, "saying": [count, count]});
    serde_json::from_value(said).expect("what a node says")
}

/// What the socket writes of `line` read as a request, or why the
/// line is none.
fn asked(line: &Value) -> Result<Value, String> {
    let read: Request = serde_json::from_value(line.clone()).map_err(|none| none.to_string())?;
    Ok(serde_json::to_value(read).expect("a request is JSON"))
}

/// What the socket writes of `line` read as an answer.
fn answered(line: &Value) -> Value {
    let read: Response = serde_json::from_value(line.clone()).expect("the answer is read");
    serde_json::to_value(read).expect("an answer is JSON")
}

// Q6MSGA's bar of 16 December 2026 (583f8325): an ask of its own,
// never a field on a standing one, so a node from before it reads no
// request and answers nothing of it.
#[test]
fn a_chemosense_is_an_ask_of_its_own_written_back_as_it_was_read() {
    let line = json!({"Chemosense": {"words": ["night", "repack", "pr-42"], "most": 5}});

    assert_eq!(asked(&line), Ok(line), "the ask as it is written back");
}

// A word the reader can't weigh may be what the asker rests on, so
// the ask is refused whole, and the refusal names the word. A `most`
// left out is no ask either: a bound is said, never taken as read.
#[test]
fn a_chemosense_with_a_key_not_known_here_or_no_most_is_no_request() {
    let below = json!({"Chemosense": {"words": ["night"], "most": 5, "below": "2c456223"}});
    let unbounded = json!({"Chemosense": {"words": ["night"]}});

    let (unknown, unsaid) = (asked(&below), asked(&unbounded));

    let named = |refused: &Result<Value, String>, word: &str| {
        refused.as_ref().is_err_and(|why| why.contains(word))
    };
    assert!(
        named(&unknown, "`below`"),
        "wanted `below` named: {unknown:?}"
    );
    assert!(named(&unsaid, "`most`"), "wanted `most` named: {unsaid:?}");
}

// A link asks its own node for an end it proves alone, and says the
// answer is of the quests that name the node's realm: a node from
// before the key reads no request, and one never said false is
// written as it was before the key.
#[test]
fn an_ask_of_the_realms_quests_says_so_and_any_other_leaves_the_key_out() {
    let of_realm = json!({"Chemosense": {"words": ["night"], "most": 5, "of_realm": true}});
    let unsaid = json!({"Chemosense": {"words": ["night"], "most": 5, "of_realm": false}});
    let plain = json!({"Chemosense": {"words": ["night"], "most": 5}});

    let (kept, left_out) = (asked(&of_realm), asked(&unsaid));

    assert_eq!(kept, Ok(of_realm), "the key as it is written back");
    assert_eq!(left_out, Ok(plain), "and left out where it says no");
}

// `machine` and `silent` are the asking node's words and `said` the
// answering node's, so a reader tells whose each is; `more` is left
// out where none, and a title a hypha doesn't say is null.
#[test]
fn the_answer_says_each_machine_with_what_it_said_or_why_it_was_silent() {
    let row = json!({
        "quest": "QEST-20261116-KESTRL", "title": null,
        "document": "attachments/journey/2026-12-16-from-kestrel.md",
        "passage": "the night repack of world is stopped",
    });
    let said = json!({"rows": [row], "kept_home": 2, "unread": 1, "quests": 7, "saying": [3, 1]});
    let line = json!({"Chemosense": {"machines": [
        {"machine": "kestrel", "said": said},
        {"machine": "tern", "silent": "tern gave no answer within 20 seconds"},
    ]}});

    assert_eq!(answered(&line), line, "the answer as it is written back");
}

// A later node may say a key more under `said`, which an older asker
// reads past: nothing there is refused for a word not known here.
#[test]
fn a_key_a_later_node_says_of_its_records_is_read_past() {
    let said = json!({"rows": [], "more": 4, "kept_home": 0, "unread": 0, "quests": 9,
        "saying": [0], "heard": 1_796_000_000_000_u64});
    let line = json!({"Chemosense": {"machines": [{"machine": "kestrel", "said": said}]}});

    let written = answered(&line);

    let kept = &written["Chemosense"]["machines"][0]["said"];
    assert_eq!(
        (&kept["more"], &kept["quests"]),
        (&json!(4), &json!(9)),
        "what it knows is kept"
    );
    assert!(
        kept.get("heard").is_none(),
        "and the key it doesn't know is read past: {kept}"
    );
}

// A link lets one answer cross, of its machine alone, and a node
// that keeps copies of another machine's hyphae reads two stores
// for one recall: what it says of each is said as one.
#[test]
fn what_a_node_says_of_two_stores_is_one_answer_held_to_the_rows_asked() {
    let own = saying_of(&["QEST-20261101-OSPREY", "QEST-20261102-LATER1"], 2);
    let kept = saying_of(
        &[
            "QEST-20261102-LATER1",
            "QEST-20261103-THIRD1",
            "QEST-20261104-FOURTH",
        ],
        3,
    );

    let one = serde_json::to_value(own.with(kept, 3)).expect("what a node says");

    let named: Vec<&Value> = (one["rows"].as_array().into_iter().flatten())
        .map(|row| &row["quest"])
        .collect();
    assert_eq!(
        named,
        [
            "QEST-20261101-OSPREY",
            "QEST-20261102-LATER1",
            "QEST-20261103-THIRD1"
        ],
        "its own rows first, a hypha named once, and no more rows than asked: {one}"
    );
    assert_eq!(
        (&one["more"], &one["kept_home"], &one["unread"]),
        (&json!(6), &json!(5), &json!(5)),
        "the row past the most is one more unsaid, and each count is the two's: {one}"
    );
    assert_eq!(
        (&one["quests"], &one["saying"]),
        (&json!(5), &json!([5, 5])),
        "how many were read and how many say each word, together: {one}"
    );
}
