//! What a node keeps, at its own look, of where it saw a carried
//! session: kept on the node's loop, so it waits on the lines' lock
//! only a little.

use std::sync::atomic::Ordering;
use std::time::Duration;

use super::{LOCK_WAITED, Settler, came_back, gave_up};
use crate::carry::kept::Kept;

impl Settler {
    /// Keeps `id`'s carry for good, since its session came back here, or
    /// says in the log that it can't, to be tried again at the next look.
    /// A look is made on the node's loop, so it waits on the lines' lock
    /// [`LOCK_WAITED`] and no more; and once one gave up on it, each
    /// after asks for it once, until one keeps or fails another way, so
    /// a lock stuck held costs the loop that wait once, not at each
    /// carry seen back nor at each look.
    pub(super) fn close_held(&self, carry: &Kept) {
        let stuck = self.lock_stuck.load(Ordering::Relaxed);
        let waited = if stuck { Duration::ZERO } else { LOCK_WAITED };
        let kept = self.keep_within(&carry.id, &came_back(carry.said("from")), waited);
        self.lock_stuck
            .store(kept.as_ref().is_err_and(gave_up), Ordering::Relaxed);
        if let Err(error) = kept {
            said!(
                "{}'s carry, its session back here, can't be kept for good ({error}); it is \
                 tried again at the next look",
                carry.said("address").escape_debug()
            );
        }
    }
}
