//! What a machine's node's build takes that an older build doesn't,
//! said as a fact of the machine by its node alone, so that whoever
//! would write it something an older node can't read asks the
//! machine first: whether it reads a hypha's id under `HYPH`.

use serde::Serialize;

/// An id in the shape a hypha's has: `HYPH`, a date and six letters.
pub(super) const A_HYPHAS: &str = "HYPH-20261216-AAAAAA";

/// The key a machine says it under.
const KEY: &str = "takes_hyph";

/// Whether a machine's node's build reads a hypha's id under `HYPH`
/// ([`super::Machine::takes_hyph`]). It crosses as `true` where it
/// does and not at all where it doesn't, as from a node built
/// before the word.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(into = "bool")]
pub enum TakesHyph {
    /// Its build reads one.
    Read,
    /// Its build doesn't, or it said nothing of it.
    #[default]
    Unread,
}

impl From<TakesHyph> for bool {
    fn from(takes: TakesHyph) -> Self {
        takes == TakesHyph::Read
    }
}

impl TakesHyph {
    /// Whether it is no yes, so that a record leaves it out.
    #[must_use]
    pub fn is_unread(&self) -> bool {
        *self == Self::Unread
    }

    /// Whether this build reads a hypha's id. It is asked of the
    /// reader itself ([`crate::share::ledger::is_quest`]) and is
    /// written nowhere, so the fact turns with the reader and no
    /// hand vouches for a build. A node asks it as it gathers what
    /// it measures from ([`super::Sources::taking`]), at each
    /// measure, and no other program does: the word is the node's.
    pub(super) fn here() -> Self {
        Self::by(crate::share::ledger::is_quest)
    }

    /// [`Self::here`], by the reader `reads`.
    pub(super) fn by(reads: impl FnOnce(&str) -> bool) -> Self {
        if reads(A_HYPHAS) {
            Self::Read
        } else {
            Self::Unread
        }
    }

    /// Whether another machine's node said it reads a hypha's id:
    /// only where it said true. A word in another shape reads as
    /// none said and is noted so, so a newer node's word costs its
    /// record only this and is never taken as a yes.
    pub(super) fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let said = crate::heard::misread::word(KEY, said)?;
        Ok(match crate::heard::misread::read(KEY, said) {
            Some(true) => Self::Read,
            _ => Self::Unread,
        })
    }
}
