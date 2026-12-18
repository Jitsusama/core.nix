//! The tests of how a word another node said is read whatever its
//! shape: one shaped as the map `serde_json` hands a word's text
//! under is the object it looks like, from text, from a reader that
//! held the record whole first and from one that hands pieces; and
//! a word handed in pieces is the value it is, whole.

use serde_json::{Value, json};

use super::says_what_it_was_built_from::{heard_from_text, held_first, said_with};
use crate::facts::{Machine, Sources, measure};

/// A commit, whole.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// The name `serde_json` hands a word's text under.
pub(super) const NAME: &str = "$serde_json::private::RawValue";

/// The text of a word that is a map of [`NAME`] alone, over the word
/// whose text is `under`.
pub(super) fn named(under: &str) -> String {
    format!("{{\"{NAME}\":{under}}}")
}

/// What each reader that holds a record whole first keeps under
/// `key` where the record says `word` there, with the reader's name:
/// it fails where the word costs any of them the record.
fn kept_held_first(key: &str, word: &str) -> Vec<(&'static str, Value)> {
    held_first(&said_with(key, word))
        .into_iter()
        .map(|(reader, read)| {
            let machine = read.unwrap_or_else(|why| {
                panic!("{word} as {key} under {reader} costs the record: {why}")
            });
            let kept = serde_json::to_value(machine).expect("a record")[key].clone();
            (reader, kept)
        })
        .collect()
}

// A word that is a map of the private name over anything, text that
// is no word, a count, nothing, a list, or with a second key after
// it, and a list of one such map, names no commit and is no boot:
// none said, the record kept, under each reader that holds the
// record whole first and from text.
#[test]
fn a_word_under_the_private_name_is_none_said_and_costs_no_record() {
    let second = format!("{{\"{NAME}\":\"7\",\"x\":1}}");
    let words = [
        named("5"),
        named("\"x\""),
        named("null"),
        named("[1]"),
        second,
        format!("[{}]", named("5")),
    ];
    for key in ["booted", "built_from"] {
        for word in &words {
            for (reader, kept) in kept_held_first(key, word) {
                assert_eq!(kept, Value::Null, "{word} as {key} under {reader}");
            }
            assert_eq!(
                heard_from_text(key, word),
                Value::Null,
                "{word} as {key} from text"
            );
        }
    }
}

// The text under the private name is never read as the word: a map
// of that name over text that is itself a whole word names no commit
// and is no boot, from text and under each reader that holds the
// record whole first.
#[test]
fn the_text_under_the_private_name_is_never_read_as_the_word() {
    let commit = json!({"commit": COMMIT}).to_string();
    let boot = json!({"at": "2026-12-13T16:48:05Z"}).to_string();
    for (key, whole) in [("built_from", commit), ("booted", boot)] {
        assert_ne!(
            heard_from_text(key, &whole),
            Value::Null,
            "{whole} said outright is a word"
        );
        let word = named(&Value::String(whole).to_string());
        assert_eq!(
            heard_from_text(key, &word),
            Value::Null,
            "{word} as {key} from text"
        );
        for (reader, kept) in kept_held_first(key, &word) {
            assert_eq!(kept, Value::Null, "{word} as {key} under {reader}");
        }
    }
}

// A map of the private name within a word is one more of its keys'
// values: the word around it is read as it is.
#[test]
fn a_map_of_the_private_name_within_a_word_costs_the_word_nothing() {
    let after = format!("{{\"commit\":\"{COMMIT}\",\"more\":{}}}", named("5"));
    let before = format!("{{\"more\":{},\"commit\":\"{COMMIT}\"}}", named("5"));
    let whole = json!({"commit": COMMIT});
    for word in [after, before] {
        assert_eq!(
            heard_from_text("built_from", &word),
            whole,
            "{word} from text"
        );
        for (reader, kept) in kept_held_first("built_from", &word) {
            assert_eq!(kept, whole, "{word} under {reader}");
        }
    }
}

/// What the one reader of a heard word makes of `handed`.
fn taken<'de, D>(handed: D) -> Value
where
    D: serde::Deserializer<'de, Error = serde::de::value::Error>,
{
    crate::heard::word(handed).expect("a word in pieces is read")
}

// A reader that hands a map of the private name in pieces, over a
// value that is no text or with a key more after it, hands the
// object it is.
#[test]
fn a_map_of_the_private_name_in_pieces_that_is_no_words_text_is_the_object_it_is() {
    use serde::de::value::MapDeserializer;

    let count = MapDeserializer::new([(NAME, 5_u64)].into_iter());
    assert_eq!(taken(count), json!({NAME: 5}), "over a count");
    let more = MapDeserializer::new([(NAME, "7"), ("x", "1")].into_iter());
    assert_eq!(
        taken(more),
        json!({NAME: "7", "x": "1"}),
        "over text with a key more"
    );
}

// A word handed in pieces is the value it is, whole: text, a count,
// a count below nothing, a yes, a number, a number that is none
// read as nothing, a list, nothing, and a map with each of its keys.
#[test]
fn a_word_handed_in_pieces_is_the_value_it_is_whole() {
    use std::collections::BTreeMap;

    use serde::de::IntoDeserializer;
    use serde::de::value::Error;

    fn pieces<'de, T: IntoDeserializer<'de, Error>>(of: T) -> T::Deserializer {
        of.into_deserializer()
    }
    assert_eq!(taken(pieces("x")), json!("x"), "text");
    assert_eq!(taken(pieces(7_u64)), json!(7), "a count");
    assert_eq!(taken(pieces(-7_i64)), json!(-7), "a count below nothing");
    assert_eq!(taken(pieces(true)), json!(true), "a yes");
    assert_eq!(taken(pieces(1.5_f64)), json!(1.5), "a number");
    assert_eq!(taken(pieces(f64::NAN)), Value::Null, "no number");
    assert_eq!(taken(pieces(vec![1_u64, 2])), json!([1, 2]), "a list");
    assert_eq!(taken(pieces(())), Value::Null, "nothing");
    assert_eq!(
        taken(Probe::Count(7)),
        json!(7),
        "a count that may be there"
    );
    assert_eq!(taken(Probe::None), Value::Null, "none there");
    let map = BTreeMap::from([("commit", "c"), ("since", "s")]);
    assert_eq!(
        taken(pieces(map)),
        json!({"commit": "c", "since": "s"}),
        "a map with each of its keys"
    );
}

// A reader that hands a map of the private name alone over text, in
// pieces, can't be told from `serde_json` handing a word's text, and
// is read as that: the word the text is, and null where it is none.
#[test]
fn a_map_of_the_private_name_alone_over_text_in_pieces_is_read_as_that_text() {
    use serde::de::value::MapDeserializer;

    for (text, word) in [("7", json!(7)), ("7 x", Value::Null)] {
        let pieces = MapDeserializer::new([(NAME, text)].into_iter());
        assert_eq!(taken(pieces), word, "over {text:?}");
    }
}

/// A reader of no record: one that hands a count as one that may be
/// there, one that says none is there, and one that fails, saying
/// the name it was asked a word under.
enum Probe {
    Count(u64),
    None,
    Name,
}

impl<'de> serde::Deserializer<'de> for Probe {
    type Error = serde::de::value::Error;

    fn deserialize_any<V: serde::de::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        use serde::de::IntoDeserializer;

        match self {
            Self::Count(count) => visitor.visit_some(count.into_deserializer()),
            Self::None | Self::Name => visitor.visit_none(),
        }
    }

    fn deserialize_newtype_struct<V: serde::de::Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        match self {
            Self::Name => Err(serde::de::Error::custom(name)),
            handing => handing.deserialize_any(visitor),
        }
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str
        string bytes byte_buf option unit unit_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

// The one reader asks its word under the name `serde_json` hands a
// word's text under. Under any other its reader of text hands the
// word itself, and a word past reading costs its record: the cases
// of a word past reading, here and of a boot, a system and a
// harness, hold that.
#[test]
fn a_word_is_asked_under_the_name_a_words_text_is_handed_under() {
    let asked = crate::heard::word(Probe::Name).expect_err("the probe hands no word");
    assert_eq!(
        asked.to_string(),
        NAME,
        "the name the one reader asks its word under"
    );
}

/// The text of a record of a machine named `tern` that says `word`
/// under `key`, first, and no other word under that key.
pub(super) fn said_alone(key: &str, word: &str) -> String {
    let mut record = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    let said = record.as_object_mut().expect("a record is one object");
    said.remove(key);
    let rest = record.to_string();
    let rest = rest.strip_prefix('{').expect("a record is one object");
    format!("{{\"{key}\":{word},{rest}")
}

/// What a record read from text keeps under `key` where it says
/// `word` there and no other word under that key, as the record says
/// it again. The rest of the record is read with it.
pub(super) fn kept_alone(key: &str, word: &str) -> Value {
    let machine: Machine = serde_json::from_str(&said_alone(key, word))
        .unwrap_or_else(|error| panic!("{word:.40} as {key} costs the whole record: {error}"));
    assert_eq!(machine.name, "tern", "and the rest of its record with it");
    serde_json::to_value(machine).expect("a record")[key].clone()
}

// A word that can't be read at all, a number past any counted or a
// word nested deeper than is read, costs a record read from text
// only itself under each key this reader reads: the key reads as it
// does where null is said.
#[test]
fn a_word_past_reading_under_each_key_costs_a_record_read_from_text_only_itself() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for key in [
        "made_by",
        "emptied_by",
        "carried_unwhole",
        "here_mark",
        "beside",
        "talked",
        "attended",
        "keeps_unattended",
        "takes_hyph",
        "state",
        "held_for",
    ] {
        let nothing = kept_alone(key, "null");
        for word in ["1e999", deep.as_str()] {
            assert_eq!(kept_alone(key, word), nothing, "{word:.20} as {key}");
        }
    }
    for made in ["1e999", deep.as_str()] {
        let kit = format!("{{\"path\":\"/kit\",\"tools\":[],\"made\":{made}}}");
        assert_eq!(
            kept_alone("kit", &kit),
            json!({"path": "/kit", "tools": []}),
            "a kit made at {made:.20}"
        );
    }
}

// A state or a holding that came as null, or as a word that can't be
// read at all, is told to the log once as null or past reading, and
// reads as one this build doesn't know does.
#[test]
fn a_state_or_a_holding_past_reading_is_told_to_the_log_as_null_or_past_reading() {
    for (key, what, reads) in [
        ("state", "a machine's state", "reads as out of reach"),
        (
            "held_for",
            "whom a machine is held for",
            "reads as held as it is booked",
        ),
    ] {
        let unknown = kept_alone(key, "[]");
        for word in ["1e999", "null"] {
            assert_eq!(kept_alone(key, word), unknown, "{word} as {key}");
        }
        let told: Vec<String> = (crate::lines::said().into_iter())
            .filter(|line| line.starts_with(&format!("{what} was said as n")))
            .collect();
        assert_eq!(
            told,
            [format!(
                "{what} was said as null or past reading, which this build doesn't know and {reads}"
            )],
            "of {key}"
        );
    }
}
