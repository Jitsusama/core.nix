//! Whether a person works at a machine, as its node says it and as
//! another machine's node reads it.

use serde::{Deserialize, Serialize};

/// Whether a person works at a machine, as its node alone says it, by
/// how it was started: nothing else a machine says tells it, not what
/// it costs, when it leaves or who lent it. It crosses as `true` or
/// `false`, and not at all where it can't be told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Option<bool>", into = "Option<bool>")]
pub enum Attended {
    /// Not told: a node too old to say, or a machine only measured.
    #[default]
    Untold,
    /// A person works there, whose link's end relays as theirs.
    ByAPerson,
    /// No person works there, as on an agents' machine: every asker is an
    /// agent.
    ByNone,
}

impl Attended {
    /// Whether it can't be told, as of a machine measured.
    #[must_use]
    pub fn is_untold(&self) -> bool {
        *self == Self::Untold
    }

    /// The word as another machine's node said it, or untold where it
    /// is neither `true` nor `false`, so that a newer node's word costs
    /// its record only this, never the whole machine, and what can't be
    /// read is never taken as either.
    ///
    /// # Errors
    ///
    /// Fails only where the reader that hands the word does, as on
    /// text that is no JSON.
    pub fn or_untold<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        Ok(match crate::heard::misread::word("attended", said)? {
            serde_json::Value::Bool(by_a_person) => by_a_person.into(),
            other => {
                crate::heard::misread::lost("attended", &other);
                Self::Untold
            }
        })
    }
}

impl From<bool> for Attended {
    fn from(by_a_person: bool) -> Self {
        if by_a_person {
            Self::ByAPerson
        } else {
            Self::ByNone
        }
    }
}

impl From<Option<bool>> for Attended {
    fn from(said: Option<bool>) -> Self {
        said.map_or(Self::Untold, Self::from)
    }
}

impl From<Attended> for Option<bool> {
    fn from(attended: Attended) -> Self {
        match attended {
            Attended::Untold => None,
            Attended::ByAPerson => Some(true),
            Attended::ByNone => Some(false),
        }
    }
}
