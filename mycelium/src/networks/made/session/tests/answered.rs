//! What a cell says its session is answered by: the want's id, its
//! raising, its choices and whether words are taken, said only of a
//! want a person answers from away.

use serde_json::{Value, json};

use super::{MARKED, on_tern, said};

/// When each want here began, as the harness writes a time.
const BEGAN: &str = "2026-12-14T07:00:00.000Z";

/// The record of a session of tern's at ASKS01 that waits on its
/// person for `wants`, as a node lists one.
fn wanting(wants: &Value) -> Value {
    let mut record = on_tern("ASKS01", 1, "idle", &json!({}));
    record["wants"] = wants.clone();
    record
}

/// A want of `kind` begun at [`BEGAN`], asking `ask`.
fn asking(kind: &str, ask: &Value) -> Value {
    json!({"kind": kind, "since": BEGAN, "said": "Which tide?", "ask": ask})
}

/// The ebb and the flood, as an ask's choices.
fn tides() -> Value {
    json!([{"value": "ebb", "label": "The ebb"}, {"value": "flood", "label": "The flood"}])
}

/// The four keys a cell says what it is answered by, those of them
/// `cell` says.
fn answered_by(cell: &Value) -> Value {
    let said = ["want", "raised", "choices", "other"]
        .into_iter()
        .filter_map(|key| Some((key.to_owned(), cell.get(key)?.clone())));
    Value::Object(said.collect())
}

// A page that draws the map reads the `cell` kind, which said what a
// session asks and nothing an answer names: an answer is a steer
// naming the want's id, its raising and one of its choices or the
// person's own words, and the launcher alone could make one.
#[test]
fn a_cell_says_what_its_session_is_answered_by_as_the_launcher_offers_it() {
    let mut question = asking(
        "question",
        &json!({
            "choices": [
                {"value": "ebb", "label": "The ebb", "description": "It runs at six."},
                {"value": "", "label": "Neither"},
                {"value": "flood", "label": "The flood"},
                {"value": "slack", "label": ""},
            ],
            "recommended": "flood", "allowOther": true, "raised": 1_765_695_600_001_u64,
        }),
    );
    question["id"] = json!(format!("question@{BEGAN}"));
    let cell = said(&wanting(&question));
    assert_eq!(
        answered_by(&cell),
        json!({
            "want": "question@2026-12-14T07:00:00.000Z",
            "raised": 1_765_695_600_001_u64,
            "choices": [
                {"value": "flood", "label": "The flood"},
                {"value": "ebb", "label": "The ebb"},
                {"value": "slack", "label": "slack"},
            ],
            "other": true,
        }),
        "the want by its id, its raising, each choice that says a value with the one it \
         recommends first and a value standing in for no label, and that words are taken"
    );
    assert_eq!(
        (&cell["want"], &cell["asks"]),
        (&question["id"], &json!("Which tide?")),
        "the id is the very one its session says, and it asks as it did"
    );
    // A harness from before a want said its id still says when it
    // began, and the launcher makes the id of that, to the millisecond.
    let mut approval = asking("approval", &json!({"choices": tides()}));
    approval["since"] = json!("2026-12-14T09:00:00+02:00");
    assert_eq!(
        answered_by(&said(&wanting(&approval))),
        json!({"want": "approval@2026-12-14T07:00:00.000Z", "choices": tides()}),
        "an approval that names no raising, recommends nothing and takes no words says \
         its id and its choices in their order, and no more"
    );
    // The launcher's rule reads neither mark: the harness says no ask
    // with one, so a want that says both offers what it says.
    for mark in ["held", "answer"] {
        let mut marked = asking("question", &json!({"choices": tides()}));
        marked[mark] = json!(true);
        assert_eq!(
            answered_by(&said(&wanting(&marked))),
            json!({"want": format!("question@{BEGAN}"), "choices": tides()}),
            "a want marked `{mark}` that offers choices says them"
        );
    }
    for (kind, ask, why) in [
        (
            "approval",
            json!({"choices": [{"value": "seen", "label": "Seen"}], "allowOther": true}),
            "a look that takes the person's words asks them",
        ),
        (
            "question",
            json!({"choices": [{"value": "seen", "label": "Seen"}]}),
            "a question's values are its asker's, so one reading as seen is no look",
        ),
    ] {
        let cell = said(&wanting(&asking(kind, &ask)));
        assert_eq!(
            cell.get("want"),
            Some(&json!(format!("{kind}@{BEGAN}"))),
            "{why}: {cell}"
        );
    }
}

#[test]
fn a_cell_that_asks_nothing_a_person_answers_from_away_says_none_of_the_four() {
    let offered = json!({"choices": tides(), "allowOther": true, "raised": 3});
    let answered = said(&wanting(&asking("question", &offered)));
    assert_eq!(
        answered.get("want"),
        Some(&json!(format!("question@{BEGAN}"))),
        "a question that offers choices is answered by its id: {answered}"
    );
    let mut undated = asking("question", &offered);
    undated["since"] = json!("yesterday");
    let seventeen: Vec<Value> = (0..17)
        .map(|n| json!({"value": format!("tide-{n}")}))
        .collect();
    for (wants, why) in [
        (
            json!({"kind": "question", "since": BEGAN, "said": "Which tide?"}),
            "a question that offers nothing is answered in its window",
        ),
        (
            asking("question", &json!({"choices": [], "allowOther": true})),
            "the launcher offers no answer to an ask of no choice",
        ),
        (
            asking(
                "question",
                &json!({"choices": [{"value": "", "label": "Ebb"}]}),
            ),
            "a choice that says no value picks nothing",
        ),
        (
            asking("question", &json!({"choices": seventeen})),
            "an ask past what a record keeps is kept as no ask",
        ),
        (
            asking("secret-ask", &offered),
            "a secret ask is its machine's to answer",
        ),
        (
            asking("blocked", &offered),
            "a run that ended blocked is neither a question nor an approval",
        ),
        (
            asking(
                "approval",
                &json!({"choices": [{"value": "seen", "label": "Seen"}]}),
            ),
            "a look that asks nothing back only shows",
        ),
        (undated, "a want that says no time has no id"),
    ] {
        let cell = said(&wanting(&wants));
        assert_eq!(
            (answered_by(&cell), &cell["asks"]),
            (json!({}), &json!("Which tide?")),
            "{why}, and its cell asks as it did: {cell}"
        );
    }
    let mark = json!({"unreachableSince": MARKED});
    let mut far = on_tern("FAR001", 1, "unreachable", &mark);
    far["wants"] = asking("question", &offered);
    let cell = said(&far);
    assert_eq!(
        (answered_by(&cell), &cell["asks"], &cell["standing"]),
        (json!({}), &json!("Which tide?"), &json!("unreachable")),
        "no steer reaches a session out of reach, which asks as it did: {cell}"
    );
}
