//! What the daemon tells the journal, each kind of line paced apart.
//!
//! Most of its lines are caused by what lies in the windows' folder, and
//! any program of the account can lay a name there, take it away and lay
//! it again as fast as it likes. A line for each would crowd the
//! daemon's others out of the journal, and journald drops a unit's lines
//! once it has said too many in a while. So a line of one kind is said
//! once a minute at most, and the next of that kind says how many like
//! it went unsaid meanwhile. Kinds are paced apart, so one a program can
//! cause at will never holds back another.
//!
//! Three lines are said each time. One is a show that was passed on,
//! which moved a window of his at his own press, and is what a person
//! reads back to learn how it came to move. Another is a window that
//! was passed a show and ended (told.rs), which is what a person finding
//! two windows moved for one press has to go on. The third is a line
//! to say that was passed on (say/told.rs), which put words on a row
//! of his. A program of the account that stands in as windows can
//! cause each as often as it asks, the second once for each name it
//! laid: that is let through, since a line dropped here is the one
//! that would be wanted.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long after one line of a kind the next of that kind is said.
const EVERY: Duration = Duration::from_secs(60);

/// How many kinds are paced apart at once. The daemon's own are fewer,
/// the ten a show is refused as and the nine a line to say is among
/// them (told.rs, say/told.rs), so a program that causes every one of
/// those holds back none of the rest. Some are named by what a program
/// caused; a kind past as many takes the place of one unsaid for
/// [`EVERY`], and where each was said since shares the last one's
/// pace, so however its kinds come to be named no more lines than this
/// are said in [`EVERY`].
const PACED_MOST: usize = 32;

/// One kind of line the journal was told: when, and how many more of it
/// went unsaid since.
#[derive(Debug)]
struct Told {
    kind: String,
    at: Instant,
    unsaid: u64,
}

/// What the journal was last told, by kind.
#[derive(Debug, Default)]
pub struct Pace {
    told: Vec<Told>,
}

impl Pace {
    /// `line`, of `kind`, as the journal is told it at `now`, with how
    /// many more of its kind went unsaid since one was last said; or
    /// none, counted, where one was said less than [`EVERY`] ago.
    pub fn said(&mut self, kind: &str, line: String, now: Instant) -> Option<String> {
        let Some(told) = self.paced_as(kind, now) else {
            self.told.push(Told {
                kind: kind.to_owned(),
                at: now,
                unsaid: 0,
            });
            return Some(line);
        };
        if now.saturating_duration_since(told.at) < EVERY {
            told.unsaid += 1;
            return None;
        }
        let unsaid = std::mem::take(&mut told.unsaid);
        told.at = now;
        Some(if unsaid == 0 {
            line
        } else {
            format!("{line}; {unsaid} more like it went unsaid since the last")
        })
    }

    /// What `kind` is paced by at `now`: its own telling, the last
    /// one's where as many are held as are told apart and each was said
    /// within [`EVERY`], and none where it is new. One unsaid for that
    /// long is let go for a new kind, the one with the fewest lines
    /// unsaid first; its count goes with it, which nothing of its kind
    /// has come to say.
    fn paced_as(&mut self, kind: &str, now: Instant) -> Option<&mut Told> {
        if let Some(own) = self.told.iter().position(|told| told.kind == kind) {
            return self.told.get_mut(own);
        }
        if self.told.len() < PACED_MOST {
            return None;
        }
        let quiet = |told: &&Told| now.saturating_duration_since(told.at) >= EVERY;
        let fewest = self.told.iter().filter(quiet).map(|told| told.unsaid).min();
        let quiet = |told: &Told| quiet(&told) && Some(told.unsaid) == fewest;
        match self.told.iter().position(quiet) {
            Some(quiet) => {
                self.told.swap_remove(quiet);
                None
            }
            None => self.told.last_mut(),
        }
    }
}

/// The journal as the daemon's threads tell it, one pace between them.
#[derive(Debug, Default)]
pub struct Journal {
    pace: Mutex<Pace>,
}

impl Journal {
    /// Tells the journal `line`, of `kind`, at the priority `level`
    /// (syslog's, as systemd reads it off the line's start), unless one
    /// of its kind was said within the minute.
    pub fn say(&self, level: u8, kind: &str, line: String) {
        let paced = self
            .pace
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .said(kind, line, Instant::now());
        if let Some(line) = paced {
            self.tell(level, &line);
        }
    }

    /// Tells the journal `line` at the priority `level`, however many
    /// were told before it.
    pub fn tell(&self, level: u8, line: &str) {
        eprintln!("<{level}>ostioles: {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(words: &str) -> String {
        words.to_owned()
    }

    #[test]
    fn the_first_line_of_a_kind_is_said_as_it_is() {
        let mut pace = Pace::default();

        let said = pace.said("anothers", line("one"), Instant::now());

        assert_eq!(said.as_deref(), Some("one"));
    }

    #[test]
    fn a_second_of_its_kind_within_the_minute_goes_unsaid() {
        let mut pace = Pace::default();
        let began = Instant::now();
        pace.said("anothers", line("one"), began);

        let said = pace.said("anothers", line("two"), began + Duration::from_secs(59));

        assert_eq!(said, None);
    }

    #[test]
    fn the_next_after_the_minute_says_how_many_went_unsaid() {
        let mut pace = Pace::default();
        let began = Instant::now();
        pace.said("anothers", line("one"), began);
        pace.said("anothers", line("two"), began + Duration::from_secs(1));
        pace.said("anothers", line("three"), began + Duration::from_secs(2));

        let said = pace.said("anothers", line("four"), began + EVERY);

        assert_eq!(
            said.as_deref(),
            Some("four; 2 more like it went unsaid since the last")
        );
        let after = pace.said("anothers", line("five"), began + EVERY + EVERY);
        assert_eq!(after.as_deref(), Some("five"), "none went unsaid since");
    }

    #[test]
    fn one_kind_holds_back_no_other() {
        let mut pace = Pace::default();
        let began = Instant::now();
        pace.said("anothers", line("one"), began);

        let said = pace.said("given-up", line("two"), began);

        assert_eq!(said.as_deref(), Some("two"));
    }

    #[test]
    fn a_kind_unsaid_for_a_minute_gives_its_place_to_a_new_one() {
        let mut pace = Pace::default();
        let began = Instant::now();
        for kind in 0..PACED_MOST {
            pace.said(&format!("kind-{kind}"), line("one"), began);
        }
        let later = began + EVERY;
        let last = format!("kind-{}", PACED_MOST - 1);
        pace.said(&last, line("two"), later);

        let said = pace.said("no thread", line("three"), later);

        assert_eq!(
            said.as_deref(),
            Some("three"),
            "a kind first said late was held back by another's line"
        );
        let after = pace.said(&last, line("four"), later);
        assert_eq!(after, None, "a kind said within the minute lost its pace");
    }

    #[test]
    fn a_kind_said_within_the_minute_keeps_its_place() {
        let mut pace = Pace::default();
        let began = Instant::now();
        for kind in 0..PACED_MOST {
            pace.said(&format!("kind-{kind}"), line("one"), began);
        }
        let nearly = began + Duration::from_secs(59);

        let said = pace.said("no thread", line("two"), nearly);

        assert_eq!(said, None, "a seventeenth line was said within the minute");
    }

    #[test]
    fn a_kind_with_lines_unsaid_is_let_go_after_one_with_none() {
        let mut pace = Pace::default();
        let began = Instant::now();
        for kind in 0..PACED_MOST {
            pace.said(&format!("kind-{kind}"), line("one"), began);
        }
        pace.said("kind-0", line("two"), began + Duration::from_secs(1));
        let later = began + EVERY;
        pace.said("no thread", line("three"), later);

        let said = pace.said("kind-0", line("four"), later);

        assert_eq!(
            said.as_deref(),
            Some("four; 1 more like it went unsaid since the last"),
            "a kind lost its count where another had none to lose"
        );
    }

    #[test]
    fn however_many_kinds_are_sent_no_more_lines_than_are_paced_apart_are_said_in_a_minute() {
        let mut pace = Pace::default();
        let began = Instant::now();

        let said = (0..1000)
            .filter_map(|kind| pace.said(&format!("kind-{kind}"), line("one"), began))
            .count();

        assert_eq!(said, PACED_MOST);
    }
}
