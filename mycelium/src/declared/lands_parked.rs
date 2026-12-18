//! Whether a machine's launcher lands a carried session parked, as
//! the machine declares it, read by itself, so a shape this build
//! can't read spoils nothing else declared.

use serde::{Deserialize, Serialize};

use super::Declared;

/// Whether a machine says its launcher lands a carried session
/// parked, as declared ([`Declared::lands_parked`]). Written as
/// `true`; a machine that doesn't say so writes nothing of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LandsParked {
    /// It says nothing of it, as a machine from before the word.
    #[default]
    Unsaid,
    /// It says its launcher lands one.
    Said,
}

impl LandsParked {
    /// Whether the machine says nothing of it, so that nothing is
    /// written of it either.
    #[must_use]
    pub fn is_unsaid(&self) -> bool {
        matches!(self, Self::Unsaid)
    }
}

impl Serialize for LandsParked {
    fn serialize<S: serde::Serializer>(&self, onto: S) -> Result<S::Ok, S::Error> {
        onto.serialize_bool(matches!(self, Self::Said))
    }
}

/// Said in no shape but `true`. A word this build doesn't read, as a
/// later build may write, says none, since read as said it is a
/// session sent nine words its launcher may run as any command, ended
/// where it was and begun nowhere; and all else the machine declares
/// is read as it stands.
impl<'de> Deserialize<'de> for LandsParked {
    fn deserialize<D: serde::Deserializer<'de>>(written: D) -> Result<Self, D::Error> {
        let word = crate::heard::word(written)?;
        Ok(if word == serde_json::Value::Bool(true) {
            Self::Said
        } else {
            Self::Unsaid
        })
    }
}

/// Whether the machine whose own record is `there` lands a carried
/// session parked ([`Declared::lands_parked`]), as a node asks of
/// the machine it would carry a session at rest to: only where that
/// machine is known and says so. One nothing is known of lands none,
/// as one from before the word does, and a session carried to it
/// lands awake. It says nothing of the link's end, which says its
/// own word in its hello (`link::starts::Asks::lands_parked`): a
/// node gives an arrival the shape that lands parked only where
/// both say so.
#[must_use]
pub fn lands_parked(there: Option<&Declared>) -> bool {
    there.is_some_and(|machine| machine.lands_parked == LandsParked::Said)
}
