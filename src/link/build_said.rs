//! The build this end's node last said it runs, kept through a short
//! silence of that node.
//!
//! A link another machine dialled runs apart from its machine's node
//! and asks the node what it measures the machine to be. Only the node
//! knows which build it is, so an end that measures in its place, as
//! while the node restarts or is too slow to answer, knows none, and
//! the machine would read as saying no build just as a take restarts
//! its node and a person looks to see whom the take reached. So what
//! the node last said is said on, for [`KEPT_FOR`] at most: a node
//! restarting runs what it ran until it answers again, and one silent
//! longer is vouched for no more. What the node answers takes its
//! place at once, a node that says none included.

use tokio::time::Instant;

use super::declared_heard::KEPT_FOR;

/// The revision this end's node last said its build is, and when.
#[derive(Debug, Default)]
pub(super) struct BuildSaid {
    last: Option<(u64, Instant)>,
}

impl BuildSaid {
    /// Keeps what the node answered at `now`: `revision`, or that it
    /// says none.
    pub(super) fn said(&mut self, revision: Option<u64>, now: Instant) {
        self.last = revision.map(|revision| (revision, now));
    }

    /// What stands for the node's build at `now`, while it answers
    /// nothing: what it last said, while that is no older than
    /// [`KEPT_FOR`].
    pub(super) fn stands(&self, now: Instant) -> Option<u64> {
        let (revision, at) = self.last?;
        (now.saturating_duration_since(at) <= KEPT_FOR).then_some(revision)
    }
}
