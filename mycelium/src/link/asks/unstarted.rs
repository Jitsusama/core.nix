//! The words that open the refusal of a start this end handed nothing
//! on for: those that promise nothing started, told only to an end
//! whose hello says it reads them.

use crate::link::End;
use crate::store::Store;

impl<S: Store> End<S> {
    /// What opens the refusal of a start nothing was handed to this
    /// machine's node for, as the other end is told it: the words
    /// that promise nothing started
    /// ([`NOTHING_STARTED`](crate::wire::NOTHING_STARTED)) where that
    /// end's hello says it reads them, and nothing where it doesn't.
    pub(super) fn opens_unstarted(&self) -> &'static str {
        if self.said.seats {
            crate::wire::NOTHING_STARTED
        } else {
            ""
        }
    }
}
