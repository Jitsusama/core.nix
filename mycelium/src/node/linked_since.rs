//! Which of the machines that told this node of carries a link
//! carried here lately, asked of them all at once.
//!
//! A node shows what another machine's node told it of its carries
//! while a link carried that machine within the day, and lets it go
//! after. It asked that of one machine at a time, and each ask listed
//! every other machine of the realm to find the one. Its carries are
//! built anew at any session's word, so a node that many machines
//! told of carries listed them all once for each of those at every
//! build, and spent most of the build so, by one profile of it.
//!
//! So the machines are asked of together. Those a link carries now
//! are read in one listing, by their names, for which the store reads
//! no other machine's row ([`Shared::others_named`]); and only one no
//! link carries now is asked when it was last linked.

use std::collections::BTreeSet;

use super::Shared;
use crate::facts::Readiness;
use crate::store::{self, Store};

impl<S: Store> Shared<S> {
    /// Those of `machines`, this one aside, that a link carried here
    /// since `since`, or carries now: a link just made keeps its mark
    /// where it began, maybe days back, until it has stood a minute
    /// past its catch-up, and what the machine told in that minute is
    /// still its own.
    pub(super) fn linked_since<'a>(
        &self,
        machines: impl IntoIterator<Item = &'a String>,
        since: jiff::Timestamp,
    ) -> BTreeSet<String> {
        let other = |machine: &&String| **machine != self.machine;
        let mut asked: BTreeSet<String> = machines.into_iter().filter(other).cloned().collect();
        if asked.is_empty() {
            return asked;
        }
        let now: BTreeSet<String> = (self.others_named(&asked).into_iter())
            .filter(|one| one.state == Readiness::Ready)
            .map(|one| one.name)
            .collect();
        let lately = |machine: &str| {
            store::last_linked(&self.store, machine)
                .and_then(|at| jiff::Timestamp::from_millisecond(at).ok())
                .is_some_and(|at| at >= since)
        };
        asked.retain(|machine| now.contains(machine) || lately(machine));
        asked
    }
}
