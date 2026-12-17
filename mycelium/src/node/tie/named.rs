//! The ties of talk a node says, of the fold it keeps: what a fold is
//! made of as the node holds it ([`Day`]), its messages taken while it
//! is locked and read once it is let go.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::folded::{Day, Fold};
use crate::daemon;
use crate::node::{Shared, woven};
use crate::record::Message;
use crate::state::Taken;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The ties of talk [`Self::tie_records`] says, at `now`, each cell
    /// named as `aliases` says: the fold kept of the day's messages
    /// while it stands, having heard each message come since
    /// ([`super::folded::Folded::at`]), so the ties, the hubs and a
    /// weaving share one.
    pub(in crate::node) fn ties_named(&self, aliases: &woven::Who, now: i64) -> Arc<Fold> {
        self.folded.at((aliases, now), self)
    }
}

impl<S: Store> Day for Shared<S> {
    fn told(&self) -> [u64; 2] {
        [self.arrivals.noted_so_far(), self.arrivals.arrived_so_far()]
    }

    fn taken(&self, last: Option<&Message>) -> Taken {
        let inner = self.lock();
        last.map_or_else(|| inner.state.taken(), |last| inner.state.taken_after(last))
    }

    fn brought(&self, ties: &mut BTreeMap<String, daemon::Record>, now: i64) -> bool {
        self.arrivals.ties(ties, now)
    }
}
