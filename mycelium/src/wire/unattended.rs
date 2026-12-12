//! What a start says of who attends the session it starts, and how
//! that word is read off the wire.

use serde::{Deserialize, Serialize};

/// What a [`super::Start`] says of who attends the session it starts
/// (`unattended`): on the wire `true` where it says nobody does, and
/// left out where it says nothing. Read as a boolean and nothing
/// else: a word of any other shape is no start at all, since a start
/// read without it would begin a session that asks as an attended
/// one does, and its refusal says the two values the word takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(into = "bool")]
pub enum Unattended {
    /// Nothing is said of it, so the session is read as one somebody
    /// attends.
    #[default]
    Unsaid,
    /// Nobody attends it.
    Said,
}

impl Unattended {
    /// Whether it says nobody attends the session.
    #[must_use]
    pub fn said(&self) -> bool {
        matches!(self, Self::Said)
    }

    /// Whether it says nothing, so is left off the wire and off the
    /// line a node keeps of the start.
    #[must_use]
    pub fn unsaid(&self) -> bool {
        !self.said()
    }
}

impl From<bool> for Unattended {
    fn from(said: bool) -> Self {
        if said { Self::Said } else { Self::Unsaid }
    }
}

impl<'de> Deserialize<'de> for Unattended {
    /// Reads `true` and `false` and refuses anything else by what it
    /// is, never by what it holds, ending with what a start says
    /// there instead.
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let other = match serde_json::Value::deserialize(said)? {
            serde_json::Value::Bool(said) => return Ok(said.into()),
            serde_json::Value::Null => "null",
            serde_json::Value::Number(_) => "a number",
            serde_json::Value::String(_) => "a string",
            serde_json::Value::Array(_) => "a list",
            serde_json::Value::Object(_) => "an object",
        };
        Err(serde::de::Error::custom(format!(
            "a start's unattended is true or false and this one says {other}: say true where \
             nobody attends its session, or leave the word out"
        )))
    }
}

impl From<Unattended> for bool {
    fn from(word: Unattended) -> Self {
        word.said()
    }
}
