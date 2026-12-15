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
const TYPED: [&str; 6] = [
    "accelerators",
    "disk_band",
    "health",
    "reached",
    "work_disk",
    "stops_and_starts",
];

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
// reads it as none said, over a count and over text, and never as
// the word the text would be; a typed key reads it as none said;
// and an accelerator's kind so shaped is left out, never read as
// the kind its text names.
#[test]
fn a_word_under_the_private_name_costs_no_record_under_a_kept_or_a_typed_key() {
    let text = json!({NAME: "{\"step\":1}"}).to_string();
    for key in KEPT_AS_SAID {
        for word in [named("5"), text.clone()] {
            for (reader, kept) in kept_by_each(key, &word) {
                assert_eq!(kept, Value::Null, "{word} as {key} read from {reader}");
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

// A record says a kept word again, so one that is or holds a map of
// the private name, however deep, is none said: said again, it
// would cost a reader that takes a record with `serde_json`'s own
// reader of a value its whole answer. What the record says again is
// read by that reader, and a word that holds no such map is said
// again as it was.
#[test]
fn a_kept_word_that_holds_the_private_name_is_passed_on_to_no_reader() {
    let within = format!("{{\"step\":[{{\"why\":{}}}]}}", named("5"));
    let listed = format!("[7,{}]", named("\"x\""));
    for key in KEPT_AS_SAID {
        for word in [named("5"), named("\"{}\""), within.clone(), listed.clone()] {
            let again = said_again(key, &word);
            assert_eq!(again.get(key), None, "{word} as {key} is not said again");
            let read = serde_json::from_str::<Value>(&again.to_string());
            assert_eq!(
                read.map_err(|why| why.to_string()),
                Ok(again),
                "the record said again of {word} as {key}, by the library's own reader"
            );
        }
        let plain = "{\"step\":[{\"why\":5}]}";
        let again = said_again(key, plain);
        assert_eq!(
            again.get(key),
            Some(&json!({"step": [{"why": 5}]})),
            "{key} that holds no such map is said again as it was"
        );
    }
}

// What a machine reaches is said again by its record, so a network
// said under the private name is left out, as is one said with no
// yes or no: the rest is kept under every reader, the log is told
// once, and what the record says again is read by the library's
// own reader of a value, which fails on a record that still holds a
// map that opens with that name. What is no map is none said, and
// the log is told of that by its shape.
#[test]
fn a_network_under_the_private_name_or_with_no_yes_or_no_is_left_out_alone() {
    let still = format!("{{\"reached\":{{\"{NAME}\":true}}}}");
    let read = serde_json::from_str::<Value>(&still).map_err(|why| why.to_string());
    assert!(
        read.is_err(),
        "the library's own reader reads a map that opens with the name: {read:?}"
    );
    let word = format!("{{\"{NAME}\":true,\"home\":true,\"lab\":7,\"office\":false}}");
    for (reader, kept) in kept_by_each("reached", &word) {
        assert_eq!(
            kept,
            json!({"home": true, "office": false}),
            "{word} read from {reader}"
        );
    }
    let again = said_again("reached", &word);
    let read = serde_json::from_str::<Value>(&again.to_string());
    assert_eq!(
        read.map_err(|why| why.to_string()),
        Ok(again),
        "the record said again of {word}, by the library's own reader"
    );
    let told = || -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.starts_with("what a machine reaches was said as"))
            .collect()
    };
    let left_out = "what a machine reaches was said as a map of more than networks with a yes \
                    or a no, which this build doesn't know and leaves the rest out";
    assert_eq!(
        told(),
        [left_out],
        "the log is told once of what was left out"
    );
    for (reader, kept) in kept_by_each("reached", "7") {
        assert_eq!(kept, Value::Null, "a count read from {reader}");
    }
    let no_map = "what a machine reaches was said as a number, which this build doesn't know \
                  and reads as none said";
    assert_eq!(told(), [left_out, no_map], "and once of what is no map");
}

/// Lists nested `deep`, the innermost empty.
fn nested(deep: usize) -> String {
    format!("{}{}", "[".repeat(deep), "]".repeat(deep))
}

/// Maps nested `deep`, each the one word of the map that holds it,
/// the innermost empty.
fn mapped(deep: usize) -> String {
    let within = deep - 1;
    format!("{}{{}}{}", "{\"a\":".repeat(within), "}".repeat(within))
}

// A record says a kept word again inside what a node answers, and
// the library's reader of text takes values nested 127 deep and no
// deeper. The one reader gives each word a depth of its own, so a
// kept word is held to 64: one so deep is said again as it was, in
// a record that is read where it lies 63 deep in an answer, and one
// deeper is none said under every reader, of lists and of maps.
#[test]
fn a_kept_word_nests_no_deeper_than_an_answer_that_says_it_again_is_read() {
    let by_the_library = |text: &str| {
        serde_json::from_str::<Value>(text)
            .map(|_| ())
            .map_err(|why| why.to_string())
    };
    assert_eq!(
        by_the_library(&nested(127)),
        Ok(()),
        "the library's reader of text takes 127 deep"
    );
    assert!(
        by_the_library(&nested(128)).is_err(),
        "the library's reader of text takes 128 deep, so the bound buys nothing"
    );
    for key in KEPT_AS_SAID {
        for of in [nested as fn(usize) -> String, mapped] {
            let whole: Value = serde_json::from_str(&of(64)).expect("a word");
            for (reader, kept) in kept_by_each(key, &of(64)) {
                assert_eq!(kept, whole, "{key} nested 64 deep, read from {reader}");
            }
            let again = said_again(key, &of(64));
            let answer = format!("{}{again}{}", "[".repeat(62), "]".repeat(62));
            assert_eq!(
                by_the_library(&answer),
                Ok(()),
                "a record that says {key} 64 deep, 63 deep in an answer"
            );
            for (reader, kept) in kept_by_each(key, &of(65)) {
                assert_eq!(
                    kept,
                    Value::Null,
                    "{key} nested 65 deep, read from {reader}"
                );
            }
        }
    }
}

// A word in another shape than its key's is none said and costs the
// record nothing else: accelerators that are no list, or hold one
// that is no object, names no kind or names no driver in text; a
// band that is no text; a health that is no health; what it
// reaches that is no map, or names nothing with a yes or a no; a
// work disk that names no size or no free space as a count; a word
// of stopping and starting machines that names no instant it looked
// at.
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
        (
            "reached",
            &[
                "\"home\"",
                "7",
                "[\"home\"]",
                "{\"home\":7}",
                "{\"home\":\"yes\"}",
            ][..],
        ),
        (
            "work_disk",
            &[
                "\"full\"",
                "7",
                "[10,4]",
                "{\"size\":10}",
                "{\"size\":\"10\",\"free\":4}",
            ][..],
        ),
        (
            "stops_and_starts",
            &[
                "\"lately\"",
                "7",
                "[\"2026-12-15T15:00:00Z\"]",
                "{\"looked\":7}",
                "{\"looked\":\"soon\"}",
            ][..],
        ),
    ] {
        for word in words {
            for (reader, kept) in kept_by_each(key, word) {
                assert_eq!(kept, Value::Null, "{word} as {key} read from {reader}");
            }
        }
    }
}

/// Each key a record reads through the one reader of a heard word,
/// with a word of it that a record keeps.
const KEYS: [(&str, &str); 16] = [
    ("made_by", "\"osprey\""),
    ("here_mark", "{\"mark\":\"here\",\"written\":5}"),
    ("beside", "{\"ran\":3}"),
    ("talked", "{\"TERN01\":1}"),
    ("attended", "true"),
    ("keeps_unattended", "true"),
    ("state", "\"ready\""),
    ("held_for", "\"agents\""),
    ("updated", "{\"step\":\"switched\"}"),
    ("taken", "{\"kind\":\"node\"}"),
    ("accelerators", "[{\"kind\":\"gpu\",\"driver\":\"xe\"}]"),
    ("disk_band", "\"filling\""),
    ("health", "{\"health\":\"good\"}"),
    ("reached", "{\"home\":true}"),
    ("work_disk", "{\"size\":10,\"free\":4}"),
    ("stops_and_starts", "{\"looked\":\"2026-12-15T15:00:00Z\"}"),
];

// A word this build knows is kept under each key the one reader
// reads, so a case that finds a word past reading read as null is
// finding it under a key the record reads.
#[test]
fn a_word_a_record_knows_is_kept_under_each_key_the_one_reader_reads() {
    for (key, word) in KEYS {
        let nothing = kept_alone(key, "null");
        for (reader, kept) in kept_by_each(key, word) {
            assert_ne!(kept, nothing, "{word} as {key} read from {reader}");
        }
    }
    assert_eq!(
        kept_alone("kit", "{\"path\":\"/kit\",\"tools\":[],\"made\":5}"),
        json!({"path": "/kit", "tools": [], "made": 5}),
        "a kit keeps when it was made"
    );
}

// A key a record keeps as said that says null says nothing: the
// record says no such key again, where it would say a word.
#[test]
fn a_key_kept_as_said_that_says_null_is_not_said_again() {
    for key in KEPT_AS_SAID {
        let again = said_again(key, "null");
        assert_eq!(again.get(key), None, "{key} said as null");
        let again = said_again(key, "7");
        assert_eq!(again.get(key), Some(&json!(7)), "{key} said as a word");
    }
}

// A record read from a value keeps a machine that says what built
// it under the private name: over text that is a word, and over a
// count, it names no commit and costs nothing else.
#[test]
fn a_word_under_the_private_name_costs_no_record_read_from_a_value() {
    let commit = json!({"commit": "0123456789abcdef0123456789abcdef01234567"}).to_string();
    for word in [json!({NAME: commit}).to_string(), named("5")] {
        for (reader, kept) in kept_by_each("built_from", &word) {
            assert_eq!(kept, Value::Null, "{word} read from {reader}");
        }
    }
}

// The one reader, asked of text, hands each plain word as the value
// `serde_json` reads it as: a count is a count and never a map, as
// it would be were numbers handed under a private name of their own.
#[test]
fn a_plain_word_read_from_text_is_the_value_it_is() {
    for word in [
        "7",
        "-7",
        "7.5",
        "true",
        "null",
        "\"x\"",
        "[7,\"x\"]",
        "{\"a\":7}",
    ] {
        let mut text = serde_json::Deserializer::from_str(word);
        let heard = crate::heard::word(&mut text).expect("a word is read");
        let whole: Value = serde_json::from_str(word).expect("a word");
        assert_eq!(heard, whole, "{word}");
    }
}

// The one reader, asked of text, hands a map of the private name as
// the object itself: alone, within a word and within a list, over
// text and over a count.
#[test]
fn a_map_of_the_private_name_read_from_text_is_the_object_itself() {
    for whole in [
        json!({NAME: "7"}),
        json!({NAME: 5}),
        json!({"more": {NAME: "7"}}),
        json!([{NAME: "7"}, {NAME: 5}]),
    ] {
        let word = whole.to_string();
        let mut text = serde_json::Deserializer::from_str(&word);
        let heard = crate::heard::word(&mut text).expect("a word is read");
        assert_eq!(heard, whole, "{word}");
    }
}

// A state past reading is told to the log by itself, before any null
// is said: one line, and a null after it tells no second.
#[test]
fn a_state_past_reading_alone_is_told_to_the_log_and_a_null_after_it_tells_no_second() {
    let of_a_state = || -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.starts_with("a machine's state was said as"))
            .collect()
    };
    let line = "a machine's state was said as null or past reading, which this build \
                doesn't know and reads as out of reach";
    let _ = kept_alone("state", "1e999");
    assert_eq!(of_a_state(), [line], "after the word past reading alone");
    let _ = kept_alone("state", "null");
    assert_eq!(of_a_state(), [line], "and no second line after a null");
}

// A reader that hands a shape JSON has none of, bytes or a count of
// 128 bits, is refused: the one reader builds what JSON holds.
#[test]
fn a_shape_json_has_none_of_is_refused_by_the_one_reader() {
    use serde::de::IntoDeserializer as _;
    use serde::de::value::{BytesDeserializer, Error, U128Deserializer};

    let bytes = BytesDeserializer::<Error>::new(b"x");
    let refused = crate::heard::word(bytes).expect_err("bytes are no word");
    assert!(
        refused.to_string().contains("byte array"),
        "bytes are refused as bytes: {refused}"
    );
    let wide: U128Deserializer<Error> = 7_u128.into_deserializer();
    let refused = crate::heard::word(wide).expect_err("a count of 128 bits is no word");
    assert!(
        refused.to_string().contains("u128"),
        "a wide count is refused as one: {refused}"
    );
}
