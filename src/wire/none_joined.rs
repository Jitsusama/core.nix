//! What a start says of the terminals that ever joined the session
//! it brings in, and how that word is read off the wire.

use serde::{Deserialize, Serialize};

/// What a [`super::Start`] says of the terminals that ever joined the
/// session it brings in (`none_joined`): on the wire `true` where it
/// says none did, and left out where it says nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(into = "bool")]
pub enum NoneJoined {
    /// Nothing is said of them, so the session is read as one a
    /// terminal may have joined.
    #[default]
    Unsaid,
    /// None ever joined it.
    Said,
}

impl NoneJoined {
    /// Whether it says none ever joined.
    #[must_use]
    pub fn said(&self) -> bool {
        matches!(self, Self::Said)
    }

    /// Whether it says nothing, so is left off the wire.
    pub(super) fn unsaid(&self) -> bool {
        !self.said()
    }
}

impl From<bool> for NoneJoined {
    fn from(said: bool) -> Self {
        if said { Self::Said } else { Self::Unsaid }
    }
}

impl<'de> Deserialize<'de> for NoneJoined {
    /// Reads `true` as said and anything else as unsaid, so a word
    /// of a shape this build doesn't know costs the start that word
    /// alone, as what it says of who asked it does.
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let said = serde_json::Value::deserialize(said)?;
        Ok(matches!(said, serde_json::Value::Bool(true)).into())
    }
}

impl From<NoneJoined> for bool {
    fn from(word: NoneJoined) -> Self {
        word.said()
    }
}
