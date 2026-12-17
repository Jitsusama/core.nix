//! A word another program said, read at the socket by the crate's
//! one reader of a heard word ([`crate::heard::word`]), so an object
//! under the name `serde_json` keeps to itself for a word's text is
//! the object it looks like and never the text under that name. A
//! word read for what it says is refused only where it can't be read
//! at all. A word an ask or an answer keeps as it was said is held
//! to what a record says again ([`crate::heard::passed_on`]) too:
//! kept, it would be said on to a reader that takes what it hears
//! with the library's own reader of a value.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// A word read for what it says. One that can't be read at all, a
/// number past any counted or one nested deeper than is read, is
/// refused with what holds it, as the library's own reader refuses
/// it.
pub(super) struct Word(pub(super) Value);

impl<'de> Deserialize<'de> for Word {
    fn deserialize<D: Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        match crate::heard::word_or_past(said)? {
            (word, false) => Ok(Self(word)),
            (_, true) => Err(serde::de::Error::custom("a word that can't be read at all")),
        }
    }
}

/// A word kept as it was said: a [`Word`] that neither is nor holds
/// an object keyed by the library's name, and nests no deeper than a
/// record says again. Any other is refused with what holds it.
struct Kept(Value);

impl<'de> Deserialize<'de> for Kept {
    fn deserialize<D: Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let Word(word) = Word::deserialize(said)?;
        if crate::heard::passed_on(&word) {
            return Ok(Self(word));
        }
        Err(serde::de::Error::custom(
            "a word kept as it was said is or holds an object keyed by \
             $serde_json::private::RawValue, or nests more than 64 deep, and such a word \
             is passed on to no reader",
        ))
    }
}

/// The word `said` hands, kept as it was said.
pub(super) fn word<'de, D: Deserializer<'de>>(said: D) -> Result<Value, D::Error> {
    Kept::deserialize(said).map(|Kept(word)| word)
}

/// The word `said` hands, kept as it was said, or none where it
/// hands null.
pub(super) fn or_none<'de, D: Deserializer<'de>>(said: D) -> Result<Option<Value>, D::Error> {
    let word = Option::<Kept>::deserialize(said)?;
    Ok(word.map(|Kept(word)| word))
}

/// Each word of the list `said` hands, kept as it was said and in
/// its order.
pub(super) fn list<'de, D: Deserializer<'de>>(said: D) -> Result<Vec<Value>, D::Error> {
    let words = Vec::<Kept>::deserialize(said)?;
    Ok(words.into_iter().map(|Kept(word)| word).collect())
}

/// Each word of the object `said` hands, kept as it was said under
/// its key: the last where a key is said twice.
pub(super) fn object<'de, D: Deserializer<'de>>(
    said: D,
) -> Result<serde_json::Map<String, Value>, D::Error> {
    let words = BTreeMap::<String, Kept>::deserialize(said)?;
    Ok(words
        .into_iter()
        .map(|(key, Kept(word))| (key, word))
        .collect())
}
