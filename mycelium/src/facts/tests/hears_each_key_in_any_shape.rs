//! The tests of how each key of a machine's record that another
//! node may say in a shape this build doesn't know is read: a word
//! this build knows is kept, and one past reading, one shaped as the
//! map `serde_json` hands a word's text under, or one in another
//! shape costs the record only itself, from text, from a reader that
//! held the record whole first and from a value.

use serde_json::{Value, json};

use super::hears_a_word_of_any_shape::{NAME, kept_alone, named, said_alone};
use super::says_what_it_was_built_from::held_first;
use crate::facts::Machine;

/// The keys a record keeps as they were said, whatever their shape.
const KEPT_AS_SAID: [&str; 2] = ["updated", "taken"];

/// The keys a record reads into a shape of its own.
const TYPED: [&str; 3] = ["accelerators", "disk_band", "health"];

/// What each reader of a record keeps under `key` where the record
/// says `word` there and no other word under that key: read from
/// text, under each reader that holds the record whole first, and
/// from a value, one the one reader made of the text, since
/// `serde_json` makes a value of a map of that name by reading the
/// text under it. It fails where the word costs any of them the
/// record.
fn kept_by_each(key: &str, word: &str) -> Vec<(&'static str, Value)> {
    let record = said_alone(key, word);
    let mut kept = vec![("text", kept_alone(key, word))];
    for (reader, read) in held_first(&record) {
        let machine =
            read.unwrap_or_else(|why| panic!("{word} as {key} under {reader} costs it: {why}"));
        assert_eq!(machine.name, "tern", "the rest of the record with it");
        kept.push((
            reader,
            serde_json::to_value(machine).expect("a record")[key].clone(),
        ));
    }
    let mut text = serde_json::Deserializer::from_str(&record);
    let value = crate::heard::word(&mut text).expect("a record's text");
    let machine: Machine = serde_json::from_value(value)
        .unwrap_or_else(|why| panic!("{word} as {key} from a value costs it: {why}"));
    kept.push((
        "a value",
        serde_json::to_value(machine).expect("a record")[key].clone(),
    ));
    kept
}

/// The record of a machine that says `word` under `key`, read from
/// text and said again.
fn said_again(key: &str, word: &str) -> Value {
    let machine: Machine = serde_json::from_str(&said_alone(key, word))
        .unwrap_or_else(|why| panic!("{word} as {key} costs the record: {why}"));
    serde_json::to_value(machine).expect("a record")
}

// A word past reading, a number past any counted or a word nested
// deeper than is read, costs a record read from text only itself
// under the keys a record keeps as said and the ones it reads into a
// shape of its own: each reads as it does where null is said. A
// list of accelerators that holds such a word is past reading
// whole, where one whose kind is null is left out and the log told.
#[test]
fn a_word_past_reading_under_a_kept_or_a_typed_key_costs_a_record_only_itself() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for key in KEPT_AS_SAID.into_iter().chain(TYPED) {
        let nothing = kept_alone(key, "null");
        for word in ["1e999", deep.as_str()] {
            assert_eq!(kept_alone(key, word), nothing, "{word:.20} as {key}");
        }
    }
    for key in KEPT_AS_SAID {
        let again = said_again(key, "1e999");
        assert_eq!(again.get(key), None, "{key} past reading is not said again");
    }
    let told = || -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.starts_with("an accelerator's kind was said as"))
            .collect()
    };
    assert_eq!(
        kept_alone("accelerators", "[{\"kind\":1e999,\"driver\":\"xe\"}]"),
        Value::Null,
        "a list that holds a kind past reading is past reading whole"
    );
    assert!(
        told().is_empty(),
        "and nothing is told of a kind: {:?}",
        told()
    );
    assert_eq!(
        kept_alone("accelerators", "[{\"kind\":null,\"driver\":\"xe\"}]"),
        json!([]),
        "an accelerator whose kind is null is left out"
    );
    assert_eq!(
        told(),
        [
            "an accelerator's kind was said as nothing, which this build doesn't know and \
             is left out"
        ],
        "and the log is told of it"
    );
}

// A word shaped as the map `serde_json` hands a word's text under
// costs no reader its record under those keys. A key kept as said
// keeps the object it looks like, over a count and over text, and
// never the word the text would be; a typed key reads it as none
// said; and an accelerator's kind so shaped is left out, never read
// as the kind its text names.
#[test]
fn a_word_under_the_private_name_costs_no_record_under_a_kept_or_a_typed_key() {
    let text = json!({NAME: "{\"step\":1}"}).to_string();
    for key in KEPT_AS_SAID {
        for (word, whole) in [
            (named("5"), json!({NAME: 5})),
            (text.clone(), json!({NAME: "{\"step\":1}"})),
        ] {
            for (reader, kept) in kept_by_each(key, &word) {
                assert_eq!(kept, whole, "{word} as {key} read from {reader}");
            }
        }
    }
    for key in TYPED {
        for word in [named("5"), named("\"filling\"")] {
            for (reader, kept) in kept_by_each(key, &word) {
                assert_eq!(kept, Value::Null, "{word} as {key} read from {reader}");
            }
        }
    }
    let kind = format!(
        "[{{\"kind\":{},\"driver\":\"xe\"}}]",
        named("\"\\\"gpu\\\"\"")
    );
    for (reader, kept) in kept_by_each("accelerators", &kind) {
        assert_eq!(kept, json!([]), "a kind under that name, from {reader}");
    }
}

// A word in another shape than its key's is none said and costs the
// record nothing else: accelerators that are no list, or hold one
// that is no object, names no kind or names no driver in text; a
// band that is no text; a health that is no health.
#[test]
fn a_word_in_another_shape_under_a_typed_key_is_none_said_and_costs_no_record() {
    for (key, words) in [
        (
            "accelerators",
            &[
                "\"gpu\"",
                "7",
                "{\"kind\":\"gpu\",\"driver\":\"xe\"}",
                "[7]",
                "[{\"kind\":\"gpu\"}]",
                "[{\"driver\":\"xe\"}]",
                "[{\"kind\":\"gpu\",\"driver\":7}]",
                "[{\"kind\":\"gpu\",\"driver\":\"xe\"},{\"kind\":\"tpu\"}]",
            ][..],
        ),
        ("disk_band", &["7", "[\"filling\"]", "{}", "true"][..]),
        (
            "health",
            &["\"good\"", "7", "{\"health\":7}", "{\"parts\":{}}", "[]"][..],
        ),
    ] {
        for word in words {
            for (reader, kept) in kept_by_each(key, word) {
                assert_eq!(kept, Value::Null, "{word} as {key} read from {reader}");
            }
        }
    }
}

