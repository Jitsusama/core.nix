//! A word another node said, taken from whatever reader hands it:
//! as the text it was written in where the reader hands that, and as
//! the value it is where the reader held its record whole first.

use std::cell::Cell;

use serde::Deserialize;
use serde_json::Value;

pub(crate) mod misread;

/// The name `serde_json`'s own readers hand a word's text under, as
/// its raw value asks for it: a reader that knows the name hands the
/// text as it was written, and any other hands the word itself. The
/// name is one `serde_json` keeps to itself. Under another, its
/// reader of text would hand the word itself, and a word past
/// reading would cost its record again: the cases of a word that
/// can't be read at all, in `facts/tests`, fail then, saying a
/// number out of range.
const WRITTEN: &str = "$serde_json::private::RawValue";

/// A value within a word, built by [`Word`] and never by
/// `serde_json`'s own reader of a value, which reads a map of
/// [`WRITTEN`] as a word's text wherever it meets one: here such a
/// map is the object it looks like, whatever another node put under
/// that name.
struct Plain(Value);

impl<'de> Deserialize<'de> for Plain {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        said.deserialize_any(Word { outermost: None }).map(Self)
    }
}

/// The word `written` is the text of: none where it can't be read.
/// A word this read and that was written again as text, as a value
/// writes itself, reads here as the same word.
pub(crate) fn read(written: &str) -> Option<Value> {
    let mut text = serde_json::Deserializer::from_str(written);
    let word = Plain::deserialize(&mut text).and_then(|word| text.end().map(|()| word));
    word.ok().map(|Plain(word)| word)
}

/// A word as a record's reader hands it: read from its text where
/// the reader hands that, and taken as the value it is where the
/// reader hands no text, as one that held the record whole first
/// doesn't. A reader that hands the word in pieces, as one that
/// knows no name for a word's text may, is taken a piece at a time.
struct Word<'a> {
    /// Where this is the word as its reader hands it, which alone
    /// may come as its text under [`WRITTEN`], and no value within
    /// it: what is told that its text couldn't be read.
    outermost: Option<&'a Cell<bool>>,
}

impl<'de> serde::de::Visitor<'de> for Word<'_> {
    type Value = Value;

    fn expecting(&self, says: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        says.write_str("any word")
    }

    /// The word's text, which a reader that knows [`WRITTEN`] hands
    /// as the one value of a map under that name alone: null where
    /// it can't be read, and that is told. Any other map is the
    /// word itself, an object, as is a map of that name within a
    /// word, one over a value that is no text, and one with a key
    /// more.
    fn visit_map<A: serde::de::MapAccess<'de>>(
        self,
        mut handed: A,
    ) -> Result<Self::Value, A::Error> {
        let mut object = serde_json::Map::new();
        let Some((first, Plain(under))) = handed.next_entry::<String, Plain>()? else {
            return Ok(Value::Object(object));
        };
        let mut next = handed.next_entry::<String, Plain>()?;
        if let Some(past) = self.outermost
            && first == WRITTEN
            && next.is_none()
            && let Value::String(written) = &under
        {
            let word = read(written);
            past.set(word.is_none());
            return Ok(word.unwrap_or_default());
        }
        object.insert(first, under);
        while let Some((key, Plain(word))) = next {
            object.insert(key, word);
            next = handed.next_entry()?;
        }
        Ok(Value::Object(object))
    }

    /// The word itself, from a reader that knows no such name.
    fn visit_newtype_struct<D: serde::Deserializer<'de>>(
        self,
        said: D,
    ) -> Result<Self::Value, D::Error> {
        Plain::deserialize(said).map(|Plain(word)| word)
    }

    fn visit_some<D: serde::Deserializer<'de>>(self, said: D) -> Result<Self::Value, D::Error> {
        Plain::deserialize(said).map(|Plain(word)| word)
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(
        self,
        mut handed: A,
    ) -> Result<Self::Value, A::Error> {
        let mut words = Vec::new();
        while let Some(Plain(word)) = handed.next_element()? {
            words.push(word);
        }
        Ok(Value::Array(words))
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E: serde::de::Error>(self, said: bool) -> Result<Self::Value, E> {
        Ok(Value::Bool(said))
    }

    fn visit_i64<E: serde::de::Error>(self, said: i64) -> Result<Self::Value, E> {
        Ok(Value::from(said))
    }

    fn visit_u64<E: serde::de::Error>(self, said: u64) -> Result<Self::Value, E> {
        Ok(Value::from(said))
    }

    /// A number that is none a JSON number can be is null, as
    /// `serde_json` reads one.
    fn visit_f64<E: serde::de::Error>(self, said: f64) -> Result<Self::Value, E> {
        Ok(serde_json::Number::from_f64(said).map_or(Value::Null, Value::Number))
    }

    fn visit_str<E: serde::de::Error>(self, said: &str) -> Result<Self::Value, E> {
        Ok(Value::String(said.to_owned()))
    }
}

/// The word `said` hands, read apart from the record it is of. Where
/// the record is read from text the word is taken as it was written,
/// so one that can't be read at all, a number past any counted or a
/// word nested deeper than is read, is null, as a word that says
/// nothing is, and costs the record nothing else. Where a reader
/// holds the record whole before it reads it, as an untagged enum's
/// does, the word comes as the value that reader made of it: such a
/// reader fails on a word that can't be read before this is asked,
/// which nothing here mends. A word of any shape that reads costs
/// neither kind of reader its record here, one shaped as a map of
/// the name `serde_json` keeps to itself among them.
pub(crate) fn word<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Value, D::Error> {
    word_or_past(said).map(|(word, _)| word)
}

/// The string `said` hands, or else what it is, in the words a
/// refusal names a value of another shape by. A key that takes one
/// word or line refuses every other value by what it is, `null`
/// among them, and each such key names the shapes alike.
pub(crate) fn string_or_shape<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Result<String, &'static str>, D::Error> {
    Ok(match word(said)? {
        Value::String(said) => Ok(said),
        Value::Null => Err("null"),
        Value::Bool(_) => Err("a boolean"),
        Value::Number(_) => Err("a number"),
        Value::Array(_) => Err("a list"),
        Value::Object(_) => Err("an object"),
    })
}

/// [`word`], and whether the word was written and couldn't be read
/// at all, which reads as null as a word that says nothing does.
pub(crate) fn word_or_past<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<(Value, bool), D::Error> {
    let past = Cell::new(false);
    let outermost = Some(&past);
    let word = said.deserialize_newtype_struct(WRITTEN, Word { outermost })?;
    Ok((word, past.get()))
}

/// How deep the lists and objects of a word a record says again as
/// it was said may lie one inside another, whatever the innermost
/// holds: half of the 127 `serde_json`'s reader of text takes, so
/// a record that says such a word again is still read where it
/// lies 63 deep in what a node answers.
const DEEPEST: usize = 64;

/// The word `said` hands under `key`, as [`word`] reads it, for a
/// record that keeps the word as it was said: none where it says
/// nothing or can't be read at all. None too where it is or holds
/// a map keyed by [`WRITTEN`]: a record says a kept word again, and a reader
/// that takes what it hears with `serde_json`'s own reader of a
/// value reads the text under that name as the word, or fails where
/// no text is there, so such a word is passed on to no reader. And
/// none where it nests deeper than [`DEEPEST`]: this reader gives
/// each word a depth of its own, so one it reads may be too deep
/// for the reader of an answer that holds its record. A word that
/// was said and is kept as none is noted under `key`
/// ([`misread::note`]).
///
/// The promise is to a reader built as this crate builds
/// `serde_json`, with raw values and without numbers of any
/// precision: built with those, the library keeps a second such
/// name, for a number's text, which nothing here looks for.
pub(crate) fn kept<'de, D: serde::Deserializer<'de>>(
    key: &'static str,
    said: D,
) -> Result<Option<Value>, D::Error> {
    let word = misread::word(key, said)?;
    if word.is_null() {
        return Ok(None);
    }
    if !passed_on(&word) {
        misread::note(key);
        return Ok(None);
    }
    Ok(Some(word))
}

/// Whether a record may say `word` again as it was said, as
/// [`kept`] holds a kept word to: it neither is nor holds a map
/// keyed by [`WRITTEN`], and its lists and objects lie no deeper
/// than [`DEEPEST`].
pub(crate) fn passed_on(word: &Value) -> bool {
    !names_written(word) && !nests_past(word, DEEPEST)
}

/// Whether `key` is [`WRITTEN`], the one name a record says again
/// to no reader.
pub(crate) fn written(key: &str) -> bool {
    key == WRITTEN
}

/// Whether the lists and objects of `word` lie deeper than `most`
/// one inside another, `word` the first where it is one: what is
/// neither lies no deeper than what holds it.
fn nests_past(word: &Value, most: usize) -> bool {
    match (word, most.checked_sub(1)) {
        (Value::Object(held), Some(most)) => held.values().any(|word| nests_past(word, most)),
        (Value::Array(held), Some(most)) => held.iter().any(|word| nests_past(word, most)),
        (Value::Object(_) | Value::Array(_), None) => true,
        _ => false,
    }
}

/// Whether `word` is or holds, however deep, a map keyed by
/// [`WRITTEN`].
fn names_written(word: &Value) -> bool {
    match word {
        Value::Object(held) => held.contains_key(WRITTEN) || held.values().any(names_written),
        Value::Array(held) => held.iter().any(names_written),
        _ => false,
    }
}
