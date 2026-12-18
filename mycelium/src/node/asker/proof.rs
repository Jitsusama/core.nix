//! How far a session that asks to read what is kept for it alone is
//! proved to be the one that asks, and the fence one so proved reads
//! at.

use crate::declared::Kind;

/// How far a session that asks to read what is kept for it alone is
/// proved to be the one that asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proof {
    /// By its own process or the spawner its host said for it, as
    /// [`session_alone`](super::session_alone) proves one.
    Alone,
    /// Only by the session its process names (`PI_SESSION_ID`), as its
    /// host's own child: which of its host's sessions it is, is its own
    /// word.
    Named,
    /// By the hold the kernel names its process in, on a machine whose
    /// sessions run as an account of their own, and the fence this
    /// node itself says it started that hold in: the strictest where
    /// it says none, or what says it isn't the node's word alone.
    /// Which session that hold runs is the hold's own word.
    Held(Kind),
}

impl Proof {
    /// The fence one so proved reads at, which shows it what the
    /// person's table opens to a cell so fenced and no more: none
    /// where it is proved alone, since all that is kept for its
    /// session is then its own to read; the strictest where only its
    /// process names it, since it may be any session of its host; its
    /// hold's where the kernel names that, since no session that hold
    /// might run is fenced looser than the node started it.
    pub fn reads_at(self) -> Option<Kind> {
        match self {
            Self::Alone => None,
            Self::Named => Some(Kind::Strict),
            Self::Held(fence) => Some(fence),
        }
    }
}
