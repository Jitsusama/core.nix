//! The sources a machine's table says: what a reader may say of each,
//! held by kinds the node knows.
//!
//! Nothing is read here yet. These are the names its tests hold it
//! by, each answering that no table says a source, so the tests are
//! seen to fail before the reading is written.

use std::collections::BTreeSet;
use std::fmt;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::{Map, Value};

use super::changes::{Fields, Said};
use super::{Sense, Unit};

/// The most sources a table says.
pub const MOST_SOURCES: usize = 16;

/// The most shapes of unit one source has.
pub const MOST_SHAPES: usize = 8;

/// The most fields one source has.
pub const MOST_FIELDS: usize = 16;

/// The most words one list holds.
pub const MOST_WORDS: usize = 16;

/// What one field may hold: a kind of this build's, or one word of a
/// list the table gives.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    /// A number or its digits.
    Count,
    /// A time.
    Time,
    /// Digits, a dot and digits.
    Stamp,
    /// Lowercase hex.
    Hex,
    /// Capitals and digits.
    Id,
    /// One of these words.
    Words(BTreeSet<String>),
}

impl Kind {
    /// `value` as this kind holds it: nothing yet.
    fn held(&self, _value: &Value) -> Option<String> {
        None
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

/// The sources a table says, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sources {}

/// Things by name as a file wrote them, each name as often as it was
/// written.
#[derive(Debug)]
pub(super) struct Named<T>(Vec<(String, T)>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Named<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Each<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Each<T> {
            type Value = Named<T>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("things by name")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut named = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    named.push(entry);
                }
                Ok(Named(named))
            }
        }
        deserializer.deserialize_map(Each(PhantomData))
    }
}

/// One source as the table's file holds it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Written {
    /// Each shape of unit.
    units: Vec<Vec<Value>>,
    /// Each field.
    fields: Named<Value>,
}

impl Sources {
    /// The sources `written` says: none yet.
    ///
    /// # Errors
    ///
    /// Always, until a table's sources are read.
    pub(super) fn written(written: Named<Written>) -> Result<Self, String> {
        let Named(written) = written;
        let said: usize = written
            .iter()
            .map(|(_, source)| source.units.len() + source.fields.0.len())
            .sum();
        Err(format!("no source is read yet, of {said} things said"))
    }

    /// Whether the table says `source`.
    #[must_use]
    pub fn says(&self, _source: &str) -> bool {
        false
    }

    /// What `line`, one a reader of `source` said, holds.
    ///
    /// # Errors
    ///
    /// Always, until a table's sources are read.
    pub fn said(&self, _source: &str, _line: &Value) -> Result<Said, String> {
        Err("this machine's table says no such source".to_owned())
    }

    /// Whether the source of what `sense` is of can ever answer it,
    /// where the table says that source.
    #[must_use]
    pub fn answers(&self, _sense: &Sense) -> Option<Result<(), String>> {
        None
    }

    /// Whether `fields`, held of `unit`, are what a line of its source
    /// could have left.
    #[must_use]
    pub fn keeps(&self, _unit: &Unit, _fields: &Fields) -> bool {
        false
    }
}

/// What `line` holds, one a node put to rest of a source that isn't
/// its own.
#[must_use]
pub fn rested(_line: &Map<String, Value>) -> Option<Said> {
    None
}

#[cfg(test)]
mod tests;
