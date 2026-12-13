//! The failed carries a run of the node holds in memory: those that
//! are its own to tell of, and the minute the limits said of each
//! they paced again since its line was kept.

use std::collections::{HashMap, HashSet};

/// The failed carries one run of a machine's node holds in memory,
/// by their ids. A look tells of none that is the run's own, and
/// asks none the limits paced again before the minute they said
/// then. What it gives: a carry the limits refuse again and again
/// adds no line to a record that every look reads whole. A node
/// started since holds none of this: it reads the minute the record
/// keeps, which is past by then, asks once at its first look, and
/// holds what the limits say then. A minute held rests here until
/// the node stops, a name and a time for each carry paced again,
/// and is read only while the record says its carry is owed a
/// start the limits paced.
#[derive(Debug, Default)]
pub(in crate::node) struct OwnFailed {
    /// Those this run kept as failed, or took as one an earlier run
    /// left untold.
    own: HashSet<String>,
    /// From when each the limits paced again is asked its start, as
    /// they said at its last refusal.
    paced: HashMap<String, jiff::Timestamp>,
}

impl OwnFailed {
    /// Marks `id` as this run's own to tell of, and answers whether
    /// it wasn't so marked before.
    pub(super) fn mark(&mut self, id: &str) -> bool {
        self.own.insert(id.to_owned())
    }

    /// Lets go of `id` as this run's own, so a look takes it by
    /// what its record says. A minute held of it stays: it is past
    /// by the time a look took the failure, and holds nothing back.
    pub(super) fn let_go(&mut self, id: &str) {
        self.own.remove(id);
    }

    /// Lets go of `id` as this run's own and holds that the limits
    /// paced its start again, until `room`.
    pub(super) fn pace_again(&mut self, id: &str, room: jiff::Timestamp) {
        self.own.remove(id);
        self.paced.insert(id.to_owned(), room);
    }

    /// Whether the limits paced `id` again until a time after `now`.
    pub(super) fn paced_past(&self, id: &str, now: jiff::Timestamp) -> bool {
        self.paced.get(id).is_some_and(|room| *room > now)
    }

    /// How many are this run's own: what a case reads to see whether
    /// a look took one.
    #[cfg(test)]
    pub(in crate::node) fn len(&self) -> usize {
        self.own.len()
    }
}
