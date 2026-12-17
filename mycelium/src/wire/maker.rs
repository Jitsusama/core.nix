//! Who asked for a cell, as a start says it, and how what is said
//! of one is read whatever its shape.

use serde::{Deserialize, Serialize};

use super::words;

/// Who asked for a cell, as a [`super::Start`] says it: `{"cell": ADDRESS}` or
/// `"person"`. Apart from the person rather than an address left out,
/// so a start that says the person asked is told from one that says
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Maker {
    /// A cell, by its address.
    Cell(String),
    /// The person, by their own hand or through a cell they told to.
    Person,
}

impl Maker {
    /// It where it could be so: a cell whose address could be none
    /// ([`crate::forage::is_address`]) is no maker.
    #[must_use]
    pub fn fit(self) -> Option<Self> {
        match &self {
            Self::Cell(address) => crate::forage::is_address(address).then_some(self),
            Self::Person => Some(self),
        }
    }

    /// What a start or its line says of who made it: none where it
    /// says nothing, and none too where what it says isn't a maker as
    /// this build writes one, as a later build may write another, or
    /// names a cell that could be no address ([`Self::fit`]), so that
    /// costs the start or the line this word alone. It is read as it
    /// was said, key by key, not out of a value already made of it: a
    /// value keeps the last of a key said twice, where another reader
    /// keeps the first, and each reader of a line has to make the same
    /// of it.
    ///
    /// # Errors
    ///
    /// Only where what is said is held by no read at all: nested
    /// deeper than a line is read to, a number past any kept, a string
    /// that is no text. One said twice is no start either, as any word
    /// a start knows is that is said twice.
    pub fn or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        Ok(said.deserialize_any(Said)?.and_then(Self::fit))
    }

    /// What a start says of the cell that started the session it
    /// carries in ([`super::Start::starter`]): read as [`Self::or_none`]
    /// reads a maker, and none where that says the person, since a
    /// starter is a cell.
    ///
    /// # Errors
    ///
    /// As [`Self::or_none`] says.
    pub fn a_cell_or_none<'de, D: serde::Deserializer<'de>>(
        said: D,
    ) -> Result<Option<Self>, D::Error> {
        Ok(Self::or_none(said)?.filter(|said| matches!(said, Self::Cell(_))))
    }
}

/// Reads what is said of a maker, whatever its shape
/// ([`Maker::or_none`]).
struct Said;

impl<'de> serde::de::Visitor<'de> for Said {
    type Value = Option<Maker>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("who asked for a cell")
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_str<E>(self, said: &str) -> Result<Self::Value, E> {
        Ok((said == "person").then_some(Maker::Person))
    }

    /// A list names none, and is read to its end as a value is, so
    /// one no read holds is no start here either.
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut said: A) -> Result<Self::Value, A::Error> {
        while said.next_element::<words::Word>()?.is_some() {}
        Ok(None)
    }

    /// A cell where `cell` is the one key said, once, and names text.
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut said: A) -> Result<Self::Value, A::Error> {
        let mut keys = 0_usize;
        let mut cell = None;
        while let Some((key, words::Word(value))) = said.next_entry::<String, words::Word>()? {
            keys += 1;
            if let ("cell", serde_json::Value::String(address)) = (key.as_str(), value) {
                cell = Some(address);
            }
        }
        Ok(cell.filter(|_| keys == 1).map(Maker::Cell))
    }
}
