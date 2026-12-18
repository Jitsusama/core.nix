//! Whether a machine's holders freeze a parked program where it
//! stands, as the machine declares it, read by itself, so a shape
//! this build can't read spoils nothing else declared.

use serde::{Deserialize, Serialize};

use super::Declared;

/// Whether a machine says its holders freeze a parked program, as
/// declared ([`Declared::freezes`]). Written as `true`; a machine
/// that doesn't say so writes nothing of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Freezes {
    /// It says nothing of it, as a machine a person works at.
    #[default]
    Unsaid,
    /// It says they do.
    Said,
}

impl Freezes {
    /// Whether the machine says nothing of it, so that nothing is
    /// written of it either.
    #[must_use]
    pub fn is_unsaid(&self) -> bool {
        matches!(self, Self::Unsaid)
    }
}

impl Serialize for Freezes {
    fn serialize<S: serde::Serializer>(&self, onto: S) -> Result<S::Ok, S::Error> {
        onto.serialize_bool(matches!(self, Self::Said))
    }
}

/// Said in no shape but `true`. A word this build doesn't read, as a
/// later build may write, says none, since read as said it is a
/// program kept in memory on a machine that never said it may be;
/// and all else the machine declares is still read.
impl<'de> Deserialize<'de> for Freezes {
    fn deserialize<D: serde::Deserializer<'de>>(written: D) -> Result<Self, D::Error> {
        let word = crate::heard::word(written)?;
        Ok(if word == serde_json::Value::Bool(true) {
            Self::Said
        } else {
            Self::Unsaid
        })
    }
}

/// Whether the machine whose own configuration declares `here`
/// freezes a parked program ([`Declared::freezes`]), as its node asks
/// before it has a holder freeze one: only where what it declares is
/// known and says so. One nothing is known of freezes none.
#[must_use]
pub fn freezes(here: Option<&Declared>) -> bool {
    here.is_some_and(|machine| machine.freezes == Freezes::Said)
}
