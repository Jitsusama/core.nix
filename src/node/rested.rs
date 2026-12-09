//! The links a node lets rest, and dials again: a stand-in that does
//! nothing yet.

use std::collections::BTreeMap;

use super::Shared;
use crate::link::at_rest::Pace;
use crate::store::Store;

/// Since when each machine's row has said its link would rest at
/// every look.
pub(super) type Due = BTreeMap<String, jiff::Timestamp>;

impl<S: Store> Shared<S> {
    /// One look as of `now` at the links this node would let rest.
    pub(super) fn rest_look(&self, due: &mut Due, pace: Pace, now: jiff::Timestamp) {
        drop((self.at_rest.all(), due.len(), pace, now));
        todo!()
    }
}
