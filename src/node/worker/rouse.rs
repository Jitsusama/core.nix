//! A room's parked seat woken for a line that lands on its room:
//! nothing yet, but the words its tests wait on a look through and
//! tell of a park by.

use super::super::Shared;
use crate::store::Store;

/// What a node keeps toward waking its parked seats.
#[derive(Default)]
pub(in crate::node) struct Rousing {
    /// Whether a look of its own runs: none does yet.
    looks: bool,
}

impl Rousing {
    /// Whether a look of the node's own runs or is asked for.
    #[cfg(test)]
    pub(in crate::node) fn looks(&self) -> bool {
        self.looks
    }
}

impl<S: Store> Shared<S> {
    /// Is told that `session` parked, its park marked since
    /// `marked`: nothing is done of it yet.
    #[cfg(test)]
    pub(in crate::node) fn rouse_parked(&self, session: &str, marked: tokio::time::Instant) {
        let _ = (self, session, marked);
    }
}
