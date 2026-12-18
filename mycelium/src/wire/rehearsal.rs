//! What a start says of whether the session it starts is a
//! rehearsal, and how that word is read off the wire.

use serde::{Deserialize, Serialize};

/// What a [`super::Start`] says of whether the session it starts is
/// a rehearsal (`rehearsal`): a run of the true road that is no real
/// work, whose questions and blocked runs are kept and answered
/// while no list, bell or count of the person's shows them. On the
/// wire `true` where it says so, and left out where it says nothing.
/// It rides beside [`super::Unattended`] and is read as that is
/// ([`super::unattended::true_or_false`]): a word of any other shape
/// is no start at all, since a start read without it would begin a
/// session whose asks reach the person.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(into = "bool")]
pub enum Rehearsal {
    /// Nothing is said of it, so the session is read as real work.
    #[default]
    Unsaid,
    /// The session is a rehearsal.
    Said,
}

impl Rehearsal {
    /// Whether it says the session is a rehearsal.
    #[must_use]
    pub fn said(&self) -> bool {
        matches!(self, Self::Said)
    }

    /// Whether it says nothing: such a word is written on no wire
    /// and on no line a node keeps of a start.
    #[must_use]
    pub fn unsaid(&self) -> bool {
        !self.said()
    }
}

impl From<bool> for Rehearsal {
    fn from(said: bool) -> Self {
        if said { Self::Said } else { Self::Unsaid }
    }
}

impl<'de> Deserialize<'de> for Rehearsal {
    /// Reads `true` and `false` and refuses anything else by what it
    /// is, never by what it holds, ending with what a start says
    /// there instead.
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let so = "its session is a rehearsal";
        super::unattended::true_or_false(said, "rehearsal", so).map(Self::from)
    }
}

impl From<Rehearsal> for bool {
    fn from(word: Rehearsal) -> Self {
        word.said()
    }
}
