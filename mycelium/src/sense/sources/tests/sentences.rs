//! A source's `about` and `means`: the sentences a table may say of
//! it, and what one out of bounds is refused for.

use serde_json::{Value, json};

use super::*;

/// The longest a source's `about`, and one field's sentence under
/// `means`, may be, in bytes.
const LONGEST_ABOUT: usize = 480;
const LONGEST_MEANS: usize = 240;

/// The table's `sources` saying the disks of kestrel, with `about`
/// and `means` as given, each left out where it is null.
fn disks(about: &Value, means: &Value) -> String {
    let mut disks = json!({"units": [[["kestrel"], "name"]],
                           "fields": {"used": "count", "state": ["ok", "full"]}});
    for (word, said) in [("about", about), ("means", means)] {
        if !said.is_null() {
            disks[word] = said.clone();
        }
    }
    json!({"disks": disks}).to_string()
}

#[test]
fn a_sentence_is_held_to_its_bound_at_its_edge_and_past_it() {
    let null = Value::Null;
    let long = |bytes: usize| json!("a".repeat(bytes));
    let at_its_edge = sources(&disks(&long(LONGEST_ABOUT), &null));
    assert_eq!(at_its_edge.err(), None, "an `about` at its bound is taken");
    let at_its_edge = sources(&disks(&null, &json!({"used": long(LONGEST_MEANS)})));
    assert_eq!(
        at_its_edge.err(),
        None,
        "a field's sentence at its bound is taken"
    );
    let about = "`about` of disks is one sentence of plain text, 1 to 480 bytes";
    let means = "`means` of disks says of the field used what is no sentence of plain text, 1 to \
                 240 bytes";
    for (about_said, means_said, why) in [
        (long(LONGEST_ABOUT + 1), null.clone(), about),
        (json!(""), null.clone(), about),
        (json!("one line\nand another"), null.clone(), about),
        (json!("a bell\u{7}"), null.clone(), about),
        (
            null.clone(),
            json!({"used": long(LONGEST_MEANS + 1)}),
            means,
        ),
        (null.clone(), json!({"used": ""}), means),
        (null.clone(), json!({"used": "a tab\there"}), means),
        (
            null.clone(),
            json!({"free": "what is left of it"}),
            "`means` of disks names what is no field of disks",
        ),
    ] {
        let refused = sources(&disks(&about_said, &means_said)).expect_err("a sentence past it");
        assert!(refused.contains(why), "{refused} says why: {why}");
    }
}

#[test]
fn a_sentence_said_as_anything_but_text_or_twice_refuses_the_table() {
    let text = sources(&disks(
        &json!("A disk of a machine, by its mount's name."),
        &json!({"used": "the percent of it in use, 0 to 100"}),
    ));
    assert_eq!(text.err(), None, "each a sentence of text is taken");
    for (about, means) in [
        (json!(12), Value::Null),
        (json!(["a list"]), Value::Null),
        (Value::Null, json!("a sentence")),
        (Value::Null, json!({"used": 12})),
        (Value::Null, json!({"used": ["a list"]})),
    ] {
        assert!(
            sources(&disks(&about, &means)).is_err(),
            "{about} and {means} are no sentences"
        );
    }
    let twice = r#"{"disks": {"units": [[["kestrel"], "name"]], "fields": {"used": "count"},
                   "means": {"used": "one thing", "used": "another"}}}"#;
    assert!(sources(twice).is_err(), "a field said twice is refused");
}
