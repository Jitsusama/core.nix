//! How an end leaves: the marks it lays for its link and its machine
//! as the link ends.

use std::io;

use super::{End, Ending, Housed};
use crate::link::presence::heard::left::left_now;
use crate::store::{self, Store};

impl<S: Store> End<S> {
    /// Marks the link left as it ends, however it ended, and its machine
    /// out of reach, and gives back how it ended.
    pub(super) fn leave(&mut self, result: io::Result<Ending>) -> io::Result<Ending> {
        let left = left_now();
        self.stands_apart(true);
        // Had the link died outright, the last minute's mark would stand.
        let _ = self
            .store
            .mark_linked(&self.other, self.hearing.linked_until());
        // A handover is the link's work done, so only a drop counts as one.
        if !matches!(result, Ok(Ending::HandedOver)) {
            let _ = self.store.mark_ended(&self.other, left);
        }
        // A link the node keeps drops as the node runs, so it sees the
        // drop as it is. One running apart may drop while the node is
        // stopped, so it marks when the link went and leaves the seeing
        // to the node: its next start, or its easing, which times a mark
        // it hasn't seen from the drop.
        let seen = (self.housed == Housed::InItsNode).then_some(left);
        store::out_of_reach(&self.store, &self.other, left, seen, left);
        result
    }
}
