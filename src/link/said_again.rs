//! What a link's log says of the words a worker says again that this
//! machine keeps as another's.
//!
//! An end of a worker from before the rule that it passes on no word
//! it heard says back each word its home tells it, and each sibling's.
//! This machine holds every one as its writer's and takes none, and
//! said a line for each: 1,038 in the six minutes after one home's
//! node started on 7 December 2026, about eight for each message it
//! told its rooms. So the first is said whole, and those that follow
//! within [`SAID_EVERY`] are counted, the count said with the next
//! line or as the link ends. Words of the worker's own that it says
//! again changed are no part of this: each is said as it comes.

use std::time::Duration;

use tokio::time::Instant;

/// How long after a line of a word said again that is kept as
/// another's the next such line is said.
pub(super) const SAID_EVERY: Duration = Duration::from_secs(600);

/// What one link's log said lately of the words its worker said again
/// that are kept as another's.
#[derive(Debug, Default)]
pub(super) struct SaidAgain {
    /// The worker, as its link names it, once a word of its went
    /// unsaid.
    other: String,
    /// When the last such line was said.
    last: Option<Instant>,
    /// How many went unsaid since.
    unsaid: u64,
}

impl SaidAgain {
    /// What the log says of `line`, which says that `other` said again
    /// a word kept as another's, at `now`: the line, and after it how
    /// many went unsaid before it; or nothing where such a line was
    /// said within [`SAID_EVERY`], and then it is counted.
    pub(super) fn said(&mut self, other: &str, line: String, now: Instant) -> Option<String> {
        let lately = |last: Instant| now.saturating_duration_since(last) < SAID_EVERY;
        if self.last.is_some_and(lately) {
            if self.unsaid == 0 {
                other.clone_into(&mut self.other);
            }
            self.unsaid += 1;
            return None;
        }
        self.last = Some(now);
        Some(match std::mem::take(&mut self.unsaid) {
            0 => line,
            unsaid => format!(
                "{line}; {unsaid} more such went unsaid before it, past a line each {} minutes",
                SAID_EVERY.as_secs() / 60
            ),
        })
    }
}

impl Drop for SaidAgain {
    /// A link that ends with such words unsaid says how many, so none
    /// goes uncounted.
    fn drop(&mut self) {
        if self.unsaid > 0 {
            said!(
                "{}'s link ended with {} more of what it said again, kept here as another's, \
                 unsaid past a line each {} minutes",
                self.other,
                self.unsaid,
                SAID_EVERY.as_secs() / 60
            );
        }
    }
}
