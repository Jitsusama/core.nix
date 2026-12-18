//! The fence a machine's node starts a carried session's arrival in,
//! as that node says it and as another machine's node reads it.

use serde::{Deserialize, Serialize};

/// The fence a machine's node starts a carried session's arrival in,
/// where a link its key proved relays it, as that node alone says it.
/// It crosses as `true` or `false`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum ArrivalFence {
    /// Strict, whatever the arrival declares, as a worker machine whose
    /// agent fence opens something of the person's starts it, or a node
    /// too old to say.
    #[default]
    Strict,
    /// The fence the arrival declares, strict where it declares none on a
    /// machine no person works at: a machine a person works at, or a
    /// worker machine whose agent fence opens nothing of the person's. It
    /// says what the node could do, not what it will: a relay may still be
    /// raised, as one no key proved, or of a session seen strict there.
    AsDeclared,
}

impl ArrivalFence {
    /// Whether an arrival keeps the fence it declares there.
    #[must_use]
    pub fn is_as_declared(&self) -> bool {
        *self == Self::AsDeclared
    }

    /// Whether an arrival starts strict there, as one measured does.
    #[must_use]
    pub fn is_strict(&self) -> bool {
        *self == Self::Strict
    }
}

impl From<bool> for ArrivalFence {
    fn from(as_declared: bool) -> Self {
        if as_declared {
            Self::AsDeclared
        } else {
            Self::Strict
        }
    }
}

impl From<ArrivalFence> for bool {
    fn from(fence: ArrivalFence) -> Self {
        fence.is_as_declared()
    }
}
