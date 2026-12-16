//! What the node an arrival is relayed to keeps of the starter the
//! relaying node said its session left with.

use super::super::Shared;
use crate::store::Store;
use crate::wire::{Maker, Start};

impl<S: Store> Shared<S> {
    /// The cell `from`'s node `said` the session `asked` carries left
    /// it started by ([`Start::starter`]), where this node keeps
    /// that word: `ends` says a link's key proved the relay and the
    /// end holding this node's claim on `from` asked it, where
    /// sessions run apart from the node ([`Self::relays_as_end_of`]),
    /// and `asked` is, word for word, the arrival of a session a
    /// carry brings from `from` ([`Self::carried_back`]), which the
    /// quest's own trees are not. Whatever reads the book takes the
    /// word as that session's starter here, so any other asker,
    /// which could say it of any session, is heard of none.
    pub(in crate::node) fn starter_relayed(
        (from, ends): (&str, bool),
        said: Option<Maker>,
        asked: &Start,
    ) -> Option<String> {
        let Some(Maker::Cell(cell)) = said else {
            return None;
        };
        (ends && Self::arrives_from(from, asked)).then_some(cell)
    }

    /// Whether `asked` is, word for word, the arrival of a session a
    /// carry brings from `from`, and no start only shaped as one.
    fn arrives_from(from: &str, asked: &Start) -> bool {
        Self::carried_back(from, asked).is_some() && crate::carry::arrives(&asked.command).is_some()
    }
}
