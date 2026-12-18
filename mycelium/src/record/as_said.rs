//! A record's words kept as they were said, read by the crate's one
//! reader of a heard word ([`crate::heard`]): what a session wrote
//! as its presence, and each field of a message this build names no
//! field for. A record says either again to whoever reads it, so one
//! that is or holds a map of the one name the JSON library keeps to
//! itself, or nests deeper than a kept word may, is passed on to no
//! reader ([`crate::heard::passed_on`]): a reader that takes what it
//! hears with the library's own reader would read the text under
//! that name as the word, or fail on it.

use std::sync::Arc;

use serde_json::Value;

use super::Rest;

/// A session's presence whole as it was said: null where it says
/// none, where it can't be read at all, and where a record may not
/// say it again. A word past reading costs the record its presence
/// and nothing else.
pub(super) fn presence<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Arc<Value>, D::Error> {
    let word = crate::heard::word(said)?;
    if !crate::heard::passed_on(&word) {
        return Ok(Arc::default());
    }
    Ok(Arc::new(word))
}

/// One word of a message's rest, read as it was written.
struct Said(Value);

impl<'de> serde::Deserialize<'de> for Said {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        crate::heard::word(said).map(Self)
    }
}

/// What reads a message's rest a field at a time.
struct Fields;

impl<'de> serde::de::Visitor<'de> for Fields {
    type Value = Rest;

    fn expecting(&self, says: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        says.write_str("the fields of a message")
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(
        self,
        mut handed: A,
    ) -> Result<Self::Value, A::Error> {
        let mut rest = Vec::new();
        while let Some((key, Said(word))) = handed.next_entry::<String, Said>()? {
            if crate::heard::passed_on(&word) {
                rest.push((key, word));
            }
        }
        Ok(rest.into_iter().collect())
    }
}

/// Every field a message's file says that this build names no field
/// for, each as it was said, the last where one is said twice. One a
/// record may not say again is left out, and the message is kept.
pub(super) fn rest<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Rest, D::Error> {
    said.deserialize_map(Fields)
}
