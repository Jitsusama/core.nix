//! The sessions of this machine waiting on a command of their own,
//! read from the leases its store holds.

use std::collections::HashSet;

use super::{Shared, idle};
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The sessions of this machine holding a background command's
    /// lease at `now`, by id. A job a session has out otherwise, as a
    /// wait, a fleet or a round, is its presence's to say as what it
    /// `waits` on ([`idle::waits`]), which each reader of this asks
    /// beside it. The note a harness keeps of a session's jobs is
    /// that session's own record, which a node of another account
    /// can't open, and is not read.
    pub(super) fn waiting_here(&self, now: jiff::Timestamp) -> HashSet<String> {
        idle::waiting(&self.store.holdings(), now)
    }
}
