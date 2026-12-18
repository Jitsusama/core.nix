//! Whether a carried session starts on a machine a provider's link
//! lent, as the machine declares it, read by itself, so a shape this
//! build can't read spoils nothing else declared.

use serde::{Deserialize, Serialize};

/// Whether a carried session starts on a machine a provider's link
/// lent. Said as `true`; nothing is said of one where none does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StartsCarried {
    /// None does, as on one that says nothing of it.
    #[default]
    No,
    /// One does: its launcher makes a carry's arrival a session.
    Yes,
}

impl StartsCarried {
    /// Whether none does, as on one that says nothing of it, so
    /// nothing is said of it.
    #[must_use]
    pub fn is_none(&self) -> bool {
        *self == Self::No
    }
}

impl Serialize for StartsCarried {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bool(*self == Self::Yes)
    }
}

/// Started in no shape but `true`: a word this build doesn't read, as
/// a later build may write, starts none, since read as starting it is
/// a session carried to where it ends and starts nowhere.
impl<'de> Deserialize<'de> for StartsCarried {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let said = crate::heard::word(said)?;
        Ok(match said {
            serde_json::Value::Bool(true) => Self::Yes,
            _ => Self::No,
        })
    }
}
