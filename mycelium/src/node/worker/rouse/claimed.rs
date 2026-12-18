//! A parked hold its node claimed for a carry, as the node's own looks
//! read it. A carry that packs a session at rest starts no program
//! for it, and from the claim until the carry ends its hold is the
//! carry's: a wake written meanwhile starts nothing, its holder
//! keeping it until the mark goes, and a line settled here as the
//! one that woke its session would be told to the machine it lands
//! on as one it took. So a look passes a claimed hold over, for a
//! line that lands and for its own time alike, settles nothing for
//! it, and what its session is owed stays owed: to be woken for
//! here once the claim is lifted, or where the session lands, by the
//! link that sends its lines after it.

use std::path::Path;
use std::sync::TryLockError;

use super::super::super::Shared;
use super::held;
use crate::store::Store;

// Whether a claim's mark stands beside a hold: one look at the
// file, so each look of the node's may ask it of every parked hold.
pub(in crate::node) use crate::hold::holder::claimed::stands;

impl<S: Store> Shared<S> {
    /// Whether a look owes `session` a line, or holds one it is yet
    /// to judge, which may be its: asked before a hold is claimed
    /// and while one stands, of a session a line may wake. None
    /// where a look runs now, so the thread that asks waits on
    /// none; whoever asks takes that as a line owed.
    pub(in crate::node) fn owes(&self, session: &str) -> Option<bool> {
        if !held(&self.rousing.landed).is_empty() {
            return Some(true);
        }
        let kept = match self.rousing.kept.try_lock() {
            Ok(kept) => kept,
            Err(TryLockError::Poisoned(kept)) => kept.into_inner(),
            Err(TryLockError::WouldBlock) => return None,
        };
        Some(!kept.pending.is_empty() || kept.owed.contains_key(session))
    }
}

/// Whether a claim's mark stands beside the hold that `wake` wakes.
pub(super) fn holds(wake: &str) -> bool {
    let wake = Path::new(wake);
    let id = wake.file_stem().and_then(|id| id.to_str());
    (wake.parent().zip(id)).is_some_and(|(folder, id)| stands(folder, id))
}
