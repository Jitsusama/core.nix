//! How an armed node starts, at need, stopped machines that bear a
//! mark root names: what its cases ask of it, laid before it is
//! built, so each of them fails on a node that starts none so.

use std::time::Duration;

use tokio::time::Instant;

use crate::unlisted::Marked;

/// The least time between two asks of the provider for the places
/// that bear the mark, after one that began no start.
pub(super) const MARK_ASKED_AGAIN_AFTER: Duration = Duration::from_secs(60);

/// What an armed node holds of its starts by a mark: nothing yet.
#[derive(Debug, Default, Clone)]
pub(super) struct Marking;

impl Marking {
    /// Begins an ask of the provider at `now`: never yet.
    pub(super) fn begins(&self, _now: Instant) -> bool {
        false
    }

    /// Ends the ask of the provider at `now`, having `begun` so
    /// many starts.
    pub(super) fn ends(&self, _now: Instant, _begun: usize) {}

    /// Whether an ask that began no start has ended: never yet.
    #[cfg(test)]
    pub(super) fn rests(&self) -> bool {
        false
    }

    /// The machines the node fills for having started them by the
    /// mark: none yet.
    pub(super) fn to_fill(&self) -> Vec<String> {
        Vec::new()
    }

    /// What the node's log is told of why no machine that bears
    /// `mark` is started: nothing yet.
    pub(super) fn told(&self, _mark: &str, _why: Option<String>) -> Option<String> {
        None
    }
}

/// How many more machines may be started by a mark that lets `most`
/// stand started: none yet.
pub(super) fn spare(_listed: &[Marked], _most: usize, _under_way: &[String]) -> usize {
    0
}

/// The machines a mark may have started: none yet.
pub(super) fn to_start_by_mark<'a>(
    _listed: &'a [Marked],
    _under_way: &[String],
    _passed: impl Fn(&str) -> bool,
) -> Vec<&'a Marked> {
    Vec::new()
}
