//! Whether a machine's node takes a bulk stream, as the machine
//! declares it, read by itself, so a shape this build can't read
//! spoils nothing else declared.

use serde::{Deserialize, Serialize};

use super::Declared;

/// Whether a machine says its node takes a bulk stream, as declared
/// ([`Declared::takes_bulk`]). Written as `true`; a machine that
/// doesn't say so writes nothing of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TakesBulk {
    /// It says nothing of it, as a machine from before the word.
    #[default]
    Unsaid,
    /// It says its node takes one.
    Said,
}

impl TakesBulk {
    /// Whether the machine says nothing of it, so that nothing is
    /// written of it either.
    #[must_use]
    pub fn is_unsaid(&self) -> bool {
        matches!(self, Self::Unsaid)
    }
}

impl Serialize for TakesBulk {
    fn serialize<S: serde::Serializer>(&self, onto: S) -> Result<S::Ok, S::Error> {
        onto.serialize_bool(matches!(self, Self::Said))
    }
}

/// Said in no shape but `true`. A word this build doesn't read, as a
/// later build may write, says none, since read as said it is a
/// scratch packed in parts for a road that ends in a refusal; and all
/// else the machine declares is still read.
impl<'de> Deserialize<'de> for TakesBulk {
    fn deserialize<D: serde::Deserializer<'de>>(written: D) -> Result<Self, D::Error> {
        let word = crate::heard::word(written)?;
        Ok(if word == serde_json::Value::Bool(true) {
            Self::Said
        } else {
            Self::Unsaid
        })
    }
}

/// Whether the machine whose own record is `there` takes a bulk
/// stream ([`Declared::takes_bulk`]), as a node asks of the machine
/// it would carry a session to: only where that machine is known and
/// says so. One nothing is known of takes none, as one from before
/// the word does.
#[must_use]
pub fn takes_bulk(there: Option<&Declared>) -> bool {
    there.is_some_and(|machine| machine.takes_bulk == TakesBulk::Said)
}
