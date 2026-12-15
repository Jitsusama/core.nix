//! A word another node said, taken from whatever reader hands it:
//! as the text it was written in where the reader hands that, and as
//! the value it is where the reader held its record whole first.

use serde_json::Value;

/// The name `serde_json`'s own readers hand a word's text under, as
/// its raw value asks for it: a reader that knows the name hands the
/// text as it was written, and any other hands the word itself. The
/// name is one `serde_json` keeps to itself. Under another, its
/// reader of text would hand the word itself, and a word past
/// reading would cost its record again: the cases of a word that
/// can't be read at all, in `facts/tests`, fail then, saying a
/// number out of range.
const WRITTEN: &str = "$serde_json::private::RawValue";

/// A word as a record's reader hands it: read from its text where
/// the reader hands that, and taken as the value it is where the
/// reader hands no text, as one that held the record whole first
/// doesn't. A reader that hands the word in pieces, as one that
/// knows no name for a word's text may, is taken a piece at a time.
struct Word;

impl<'de> serde::de::Visitor<'de> for Word {
    type Value = Value;

    fn expecting(&self, says: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        says.write_str("any word")
    }

    /// The word's text, which a reader that knows [`WRITTEN`] hands
    /// as the one value of a map under that name: null where it
    /// can't be read. Any other map is the word itself, an object.
    fn visit_map<A: serde::de::MapAccess<'de>>(
        self,
        mut handed: A,
    ) -> Result<Self::Value, A::Error> {
        let mut object = serde_json::Map::new();
        let Some(first) = handed.next_key::<String>()? else {
            return Ok(Value::Object(object));
        };
        if first == WRITTEN {
            let written: String = handed.next_value()?;
            return Ok(serde_json::from_str(&written).unwrap_or(Value::Null));
        }
        object.insert(first, handed.next_value()?);
        while let Some((key, word)) = handed.next_entry()? {
            object.insert(key, word);
        }
        Ok(Value::Object(object))
    }

    /// The word itself, from a reader that knows no such name.
    fn visit_newtype_struct<D: serde::Deserializer<'de>>(
        self,
        said: D,
    ) -> Result<Self::Value, D::Error> {
        use serde::Deserialize as _;
        Value::deserialize(said)
    }

    fn visit_some<D: serde::Deserializer<'de>>(self, said: D) -> Result<Self::Value, D::Error> {
        use serde::Deserialize as _;
        Value::deserialize(said)
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(
        self,
        mut handed: A,
    ) -> Result<Self::Value, A::Error> {
        let mut words = Vec::new();
        while let Some(word) = handed.next_element()? {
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
/// which nothing here mends.
pub(crate) fn word<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Value, D::Error> {
    said.deserialize_newtype_struct(WRITTEN, Word)
}
