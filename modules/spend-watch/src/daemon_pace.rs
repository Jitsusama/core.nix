//! What a wake of the loop asks of the history between two passes:
//! nothing, unless a feed's line came with it.
//!
//! The loop wakes for every batch of writes the watch hears in pi's
//! logs, and with some ninety sessions writing that is many times a
//! second. Each wake once asked the history when the logs last grew and
//! began and committed a write, whatever woke it: three statements for a
//! wake that had nothing to keep. Only a pass reads pi's logs, so only a
//! pass can move when they last grew, and only a feed's line is kept as
//! it comes.

use super::{ACTIVE, Feed, Wake};
use crate::feed::{self, Pace};
use crate::history::History;

/// When pi's logs last grew, as the history said after the last pass.
#[derive(Default)]
pub(super) struct Logs {
    /// Whether the history was asked since the last pass, and what it
    /// said: none where it holds no turn.
    known: bool,
    at: Option<f64>,
    /// How many times the history was asked, which the cases count.
    #[cfg(test)]
    asked: usize,
}

impl Logs {
    /// A pass has ended, which alone reads pi's logs and lets old turns
    /// go: the history is asked again when they last grew.
    pub(super) fn passed(&mut self) {
        self.known = false;
    }

    /// The pace pi's logs set, working while they moved lately, told to
    /// every feed when it changes. The clock alone ends the working
    /// pace, so most wakes ask the history nothing.
    pub(super) fn repace(
        &mut self,
        history: &History,
        feeds: &mut [Feed],
        pace: Pace,
        now: f64,
    ) -> Pace {
        if !self.known {
            #[cfg(test)]
            {
                self.asked += 1;
            }
            let newest = "SELECT MAX(at) FROM turns";
            let asked = history.db.query_row(newest, [], |row| row.get(0));
            (self.known, self.at) = (true, asked.ok().flatten());
        }
        let paced = if self.at.is_some_and(|at| now - at < ACTIVE) {
            Pace::Active
        } else {
            Pace::Idle
        };
        if paced != pace {
            for feed in feeds {
                feed.say(&feed::pace_line(paced));
            }
        }
        paced
    }
}

impl Wake {
    /// Whether taking it writes to the history, which only a feed's line
    /// does: a write is begun and committed for no other.
    pub(super) fn stores(&self) -> bool {
        matches!(self, Wake::Line(..))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Refresh, take};
    use super::*;
    use crate::ingest::Walks;
    use std::sync::mpsc;
    use std::time::Instant;

    const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

    /// A turn of pi's at `at`, as a pass's read of its logs keeps one.
    fn turn(history: &History, at: f64) {
        crate::wasted::tests::turn(history, "one", at, 0.0, 0);
    }

    // The history is asked when the logs last grew once, and again only
    // after a pass: the wakes between take their pace from what it said
    // then, and the clock alone ends the working pace.
    #[test]
    fn the_history_is_asked_when_the_logs_grew_only_after_a_pass() {
        let history = History::memory();
        turn(&history, NOW - 100.0);
        let mut logs = Logs::default();
        let paced = |logs: &mut Logs, now: f64| {
            let pace = logs.repace(&history, &mut [], Pace::Idle, now);
            (pace, logs.asked)
        };
        assert_eq!(paced(&mut logs, NOW), (Pace::Active, 1));
        assert_eq!(paced(&mut logs, NOW + 30.0), (Pace::Active, 1));
        assert_eq!(paced(&mut logs, NOW + ACTIVE), (Pace::Idle, 1));
        turn(&history, NOW + ACTIVE);
        assert_eq!(paced(&mut logs, NOW + ACTIVE + 1.0), (Pace::Idle, 1));
        logs.passed();
        assert_eq!(paced(&mut logs, NOW + ACTIVE + 2.0), (Pace::Active, 2));
    }

    // Only a feed's line is kept as it comes, so only for one is a
    // write begun: every other wake is taken with no row written.
    #[test]
    fn only_a_feed_s_line_writes_to_the_history() {
        let history = History::memory();
        let (reply, _answer) = mpsc::channel();
        let line = r#"{"v":1,"kind":"heartbeat"}"#;
        let wakes = [
            Wake::Ended("proxy".into()),
            Wake::Moved,
            #[cfg(target_os = "linux")]
            Wake::Touched(vec!["/somewhere".into()]),
            Wake::Asked("refresh".into(), reply.clone()),
            Wake::Asked("ping".into(), reply),
            Wake::Tick,
        ];
        let mut refresh = Refresh {
            waiting: Vec::new(),
            owed: Vec::new(),
            until: Instant::now(),
        };
        let mut walks = Walks::default();
        for (nth, wake) in wakes.into_iter().enumerate() {
            assert!(!wake.stores(), "a write is begun for wake {nth}");
            take(wake, &history, &mut [], &mut refresh, &mut walks, NOW);
        }
        assert_eq!(history.written(), 0, "a wake no write was begun for wrote");
        let line = Wake::Line("proxy".into(), line.into());
        assert!(line.stores(), "no write is begun for a feed's line");
    }
}
