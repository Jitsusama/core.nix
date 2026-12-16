//! The ends of buffers behind him that the row is yet to say. A
//! session ends and begins again each time its harness is loaded
//! anew, four seconds apart on his laptop (read in his portal's
//! journal, 2026-12-16), and the row said each in turn: an end
//! that was none, and then its taking back. So an end he didn't
//! watch is held from the row for as long as the session shown is
//! waited for (`rejoined.rs`), and one whose session begins again
//! by then is said there not at all. The journal is told of each
//! as it comes, and the line counts the buffer from its end.

use std::time::{Duration, Instant};

/// How long an end stands before the row says it: the while the
/// session shown is waited for. Chosen, not measured.
const STANDS: Duration = Duration::from_secs(60);

/// Those ends, by their cells' addresses, each with when the row
/// is to say it.
#[derive(Debug, Default)]
pub(in crate::window) struct Stood {
    held: Vec<(String, Instant)>,
}

impl Stood {
    /// Holds the end of the buffer at `address`, heard at `heard`,
    /// in place of any held for it before.
    pub(super) fn holds(&mut self, address: &str, heard: Instant) {
        self.lets_go(address);
        self.held.push((address.to_owned(), heard + STANDS));
    }

    /// Lets the end of the buffer at `address` go unsaid, and says
    /// whether one was held.
    pub(super) fn lets_go(&mut self, address: &str) -> bool {
        let before = self.held.len();
        self.held.retain(|(held, _)| held != address);
        self.held.len() < before
    }

    /// The ends that have stood by `at`, which are held no more.
    pub(super) fn stood(&mut self, at: Instant) -> Vec<String> {
        let held = std::mem::take(&mut self.held);
        let (stood, held) = held.into_iter().partition(|(_, says)| *says <= at);
        self.held = held;
        let stood: Vec<(String, Instant)> = stood;
        stood.into_iter().map(|(address, _)| address).collect()
    }

    /// When the window is to be woken to say the next of them.
    pub(in crate::window) fn wakes(&self) -> Option<Instant> {
        self.held.iter().map(|(_, says)| *says).min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_end_is_given_once_it_has_stood_a_minute_and_no_sooner() {
        let mut ends = Stood::default();
        let heard = Instant::now();
        ends.holds("ROOMS1", heard);
        ends.holds("NEARBY", heard + Duration::from_secs(5));
        assert_eq!(ends.wakes(), Some(heard + STANDS), "the sooner of two");
        let early = heard + Duration::from_secs(59);
        assert_eq!(ends.stood(early), [""; 0], "one that hasn't stood");
        assert_eq!(ends.stood(heard + STANDS), ["ROOMS1"], "the one that has");
        let next = heard + STANDS + Duration::from_secs(5);
        assert_eq!(ends.wakes(), Some(next), "the one held still");
        assert_eq!(ends.stood(next), ["NEARBY"], "the other, in its turn");
        assert_eq!(ends.wakes(), None, "a wake with none held");
    }

    #[test]
    fn an_end_let_go_is_given_never_and_one_heard_again_stands_anew() {
        let mut ends = Stood::default();
        let heard = Instant::now();
        ends.holds("ROOMS1", heard);
        assert!(ends.lets_go("ROOMS1"), "one held wasn't let go");
        assert!(!ends.lets_go("ROOMS1"), "one let go was held still");
        assert_eq!(ends.stood(heard + STANDS), [""; 0], "one let go");
        ends.holds("ROOMS1", heard);
        let again = heard + Duration::from_secs(30);
        ends.holds("ROOMS1", again);
        assert_eq!(ends.stood(heard + STANDS), [""; 0], "its older end");
        assert_eq!(ends.stood(again + STANDS), ["ROOMS1"], "its newer end");
    }
}
