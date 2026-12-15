//! How often the socket tells the journal of what a program can
//! make it say as fast as it asks. A show refused for who asked it
//! is a line, and so is one refused by a window that is full, a
//! line to say that was refused or turned away, and a caller
//! hung up on, and any program of the account, a pi
//! session's command among them, can cause one without end: a
//! line for each would crowd the window's others out of the
//! journal, and journald drops a unit's lines once it has said
//! too many in a while. So a line of one kind is
//! said once a minute at most, and the next of that kind says how
//! many like it went unsaid meanwhile. Kinds are paced apart, so
//! a flood of one never holds back the first of another. A window
//! that ends says how many of every kind it never came to say.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long after one line of a kind the next of that kind is said.
const EVERY: Duration = Duration::from_secs(60);

/// The kinds of line that are paced, each apart from the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A show refused to a process that carries a session's name.
    Carries,
    /// One refused to what such a process started.
    Started,
    /// One refused to a process that ended or can't be read.
    Unread,
    /// One refused where the kernel names no process that asked.
    Unnamed,
    /// One refused by a window that holds all the shows it takes.
    Full,
    /// A line to say refused for who asked it.
    Line,
    /// One refused for words no row takes.
    Words,
    /// One turned away by a window that took all it takes in a
    /// minute.
    Often,
    /// A caller the socket hung up on. The last, which the count
    /// of kinds is read from: a new kind goes above it.
    HungUp,
}

/// How many kinds there are: one more than the last's place.
const KINDS: usize = Kind::HungUp as usize + 1;

/// When a line of one kind was last said, and how many more of it
/// went unsaid since.
#[derive(Clone, Copy, Debug, Default)]
struct Told {
    at: Option<Instant>,
    unsaid: u64,
}

/// What the journal was last told of each kind, between the
/// threads that tell it.
#[derive(Debug, Default)]
pub(super) struct Pace(Mutex<[Told; KINDS]>);

impl Pace {
    /// Whether a line of `kind` is said at `now`: how many of its
    /// kind went unsaid since the last one where it is, and none,
    /// counted, where one was said less than [`EVERY`] ago.
    pub(super) fn due(&self, kind: Kind, now: Instant) -> Option<u64> {
        // A count is whole whatever thread died holding it.
        let mut told = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let told = &mut told[kind as usize];
        let within = |last: Instant| now.saturating_duration_since(last) < EVERY;
        if told.at.is_some_and(within) {
            told.unsaid += 1;
            return None;
        }
        told.at = Some(now);
        Some(std::mem::take(&mut told.unsaid))
    }

    /// How many lines of every kind went unsaid since the last said
    /// of each: what a window that ends would never come to say.
    /// They are counted here once: a line said after, by a thread
    /// that outlives the window, counts none of them again.
    pub(super) fn unsaid(&self) -> u64 {
        let mut told = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let each = told.iter_mut();
        each.map(|told| std::mem::take(&mut told.unsaid)).sum()
    }
}

/// `line` as the journal is told it after `unsaid` more of its
/// kind went unsaid: as it is where none did.
pub(super) fn counted(line: &str, unsaid: u64) -> String {
    if unsaid == 0 {
        return line.to_owned();
    }
    format!("{line}; {unsaid} more like it went unsaid since the last")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_said_once_a_minute_and_the_next_says_how_many_went_unsaid() {
        let pace = Pace::default();
        let began = Instant::now();
        let after = |seconds| began + Duration::from_secs(seconds);
        let first = pace.due(Kind::Carries, began);
        assert_eq!(first, Some(0), "the first of its kind");
        for second in [1, 2, 59] {
            let held = pace.due(Kind::Carries, after(second));
            assert_eq!(held, None, "one {second} s after the last was said");
        }
        let next = pace.due(Kind::Carries, after(60));
        assert_eq!(next, Some(3), "the next, a minute on");
        // What was counted is said once: the one after starts anew.
        let held = pace.due(Kind::Carries, after(61));
        assert_eq!(held, None, "one a second after that was said");
        let later = pace.due(Kind::Carries, after(120));
        assert_eq!(later, Some(1), "the one a minute after that");
    }

    #[test]
    fn a_flood_of_one_kind_holds_back_no_line_of_another() {
        let pace = Pace::default();
        let now = Instant::now();
        let kinds = [
            Kind::Carries,
            Kind::Started,
            Kind::Unread,
            Kind::Unnamed,
            Kind::Full,
            Kind::Line,
            Kind::Words,
            Kind::Often,
            Kind::HungUp,
        ];
        assert_eq!(kinds.len(), KINDS, "a kind is paced by no count of its own");
        for kind in kinds {
            let first = pace.due(kind, now);
            assert_eq!(first, Some(0), "the first that was {kind:?}");
            let second = pace.due(kind, now);
            assert_eq!(second, None, "a second that was {kind:?}");
        }
    }

    #[test]
    fn what_went_unsaid_is_summed_over_every_kind_and_counted_once() {
        let pace = Pace::default();
        let now = Instant::now();
        assert_eq!(pace.unsaid(), 0, "with nothing said yet");
        // The first of each is said; two more of one kind and one
        // more of another are held back.
        for kind in [Kind::Carries, Kind::Carries, Kind::Carries] {
            let _ = pace.due(kind, now);
        }
        for kind in [Kind::HungUp, Kind::HungUp] {
            let _ = pace.due(kind, now);
        }
        assert_eq!(pace.unsaid(), 3, "what two kinds held back together");
        // A line said after the count was must not say it again.
        assert_eq!(pace.unsaid(), 0, "what was counted, asked again");
        let later = now + EVERY;
        let next = pace.due(Kind::Carries, later);
        assert_eq!(next, Some(0), "the next line of a kind counted");
    }

    #[test]
    fn a_line_says_how_many_went_unsaid_only_where_some_did() {
        let plain = counted("it carries PI_BASH_CALL", 0);
        assert_eq!(plain, "it carries PI_BASH_CALL", "a line after none unsaid");
        let said = counted("it carries PI_BASH_CALL", 12);
        let wanted = "it carries PI_BASH_CALL; 12 more like it went unsaid since the last";
        assert_eq!(said, wanted, "what a line says after twelve unsaid");
    }
}
