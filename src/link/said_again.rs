//! What a link's log says of the words a worker says back as it was
//! told them.
//!
//! An end of a worker from before the rule that it passes on no word
//! it heard says back each word its home tells it, and each sibling's.
//! This machine holds every one as its writer's and takes none, and
//! said a line for each: 1,038 in the six minutes after one home's
//! node started on 7 December 2026, about eight for each message it
//! told its rooms. So the first is said whole, and those that follow
//! within [`SAID_EVERY`] are counted. The count is said with the next
//! such line, by the clock once that time is up and none came
//! ([`SaidAgain::owed`]), so a burst that stops is dated within it,
//! or as the link ends. Other words under an id this machine holds
//! are no part of this, the worker's own or another's: each is said
//! as it comes, with its id.

use std::time::Duration;

use tokio::time::Instant;

/// How long after a line of a word said back the next such line is
/// said.
pub(super) const SAID_EVERY: Duration = Duration::from_secs(600);

/// What one link's log said lately of the words its worker said back
/// as it was told them.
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
    /// What the log says of `line`, which says that `other` said a
    /// word back, at `now`: the line, and after it how many went
    /// unsaid before it; or nothing where such a line was said within
    /// [`SAID_EVERY`], and then it is counted.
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
                "{line}; {unsaid} more it said back went unsaid before it, past a line each \
                 {} minutes",
                SAID_EVERY.as_secs() / 60
            ),
        })
    }

    /// What the log says at `now` of those that went unsaid, where
    /// [`SAID_EVERY`] is up since the last such line and no other came
    /// to say them with: how many, and what a room that says back what
    /// it is told is. Nothing where none went unsaid or that time
    /// isn't up. The next word said back is then said whole.
    pub(super) fn owed(&mut self, now: Instant) -> Option<String> {
        let lately = |last: Instant| now.saturating_duration_since(last) < SAID_EVERY;
        if self.unsaid == 0 || self.last.is_some_and(lately) {
            return None;
        }
        let unsaid = std::mem::take(&mut self.unsaid);
        Some(format!(
            "{} said back {unsaid} more of what it was told, each kept here already and \
             unsaid past a line each {} minutes; an end that says back what it is told is \
             older than the rule that a worker passes on no word it heard",
            self.other,
            SAID_EVERY.as_secs() / 60
        ))
    }
}

impl Drop for SaidAgain {
    /// A link that ends with such words unsaid says how many, so none
    /// goes uncounted.
    fn drop(&mut self) {
        if self.unsaid > 0 {
            said!(
                "{}'s link ended with {} more of what it said back as it was told, unsaid \
                 past a line each {} minutes",
                self.other,
                self.unsaid,
                SAID_EVERY.as_secs() / 60
            );
        }
    }
}
