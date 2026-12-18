//! What a link's log says of the words a worker says, bare of their
//! label, under ids this machine keeps as another worker's.
//!
//! Other words under such an id are a try at writing over another's
//! word, never taken, and the line in the log is its only trace, so
//! each is said whole with its id. Three rooms older than the rule
//! that a worker passes on no word it heard read a sibling's day back
//! on 9 December 2026, each word as it is kept but for the label this
//! machine keeps it by: 427 lines on one home as that sibling's link
//! came back. Such a word aims at nothing, so of those alone
//! ([`super::bare_of_its_label`]) the first [`WHOLE_MOST`] in
//! [`SAID_EVERY`] are said whole, each with its id, and those past
//! them are counted. The time is counted from the first said whole,
//! and starts over with the first said after it is up, so twice
//! [`WHOLE_MOST`] less one may be said either side of its end. The
//! count is said with the next such line said
//! whole, by the clock once that time is up and none came
//! ([`OtherWords::owed`]), or as the link ends, so none goes
//! uncounted. A word said back as it was told is no part of this
//! ([`super::said_again`]). Each line that names an id says it
//! as [`super::id_said`] says one: whole where a mesh or a node
//! could have written it, and otherwise no more than its first
//! characters, with its length.

use std::time::Duration;

use tokio::time::Instant;

/// How long the lines said whole are counted over.
pub(super) const SAID_EVERY: Duration = Duration::from_secs(600);

/// How many such lines one link says whole in [`SAID_EVERY`]: more
/// than a hand at a worker tries, and under two lines a minute for
/// as long as an old machine reads a day back.
pub(super) const WHOLE_MOST: u64 = 16;

/// What one link's log said lately of the other words its worker said
/// under ids kept here as another's.
#[derive(Debug, Default)]
pub(super) struct OtherWords {
    /// The worker, as its link names it, once a line of its went
    /// unsaid.
    other: String,
    /// When the first of the lines said whole lately was said.
    since: Option<Instant>,
    /// How many were said whole since.
    whole: u64,
    /// How many went unsaid and are yet to be counted in the log.
    unsaid: u64,
}

impl OtherWords {
    /// What the log says of `line`, which says that `other` said other
    /// words under an id kept here, at `now`: the line, and after it
    /// how many went unsaid before it; or nothing where
    /// [`WHOLE_MOST`] such lines were said whole within
    /// [`SAID_EVERY`], and then it is counted.
    pub(super) fn said(&mut self, other: &str, line: String, now: Instant) -> Option<String> {
        if !self.lately(now) {
            (self.since, self.whole) = (Some(now), 0);
        }
        if self.whole >= WHOLE_MOST {
            if self.unsaid == 0 {
                other.clone_into(&mut self.other);
            }
            self.unsaid += 1;
            return None;
        }
        self.whole += 1;
        Some(match std::mem::take(&mut self.unsaid) {
            0 => line,
            unsaid => format!(
                "{line}; {unsaid} more it said in other words went unsaid before it, {}",
                past()
            ),
        })
    }

    /// What the log says at `now` of those that went unsaid, where
    /// [`SAID_EVERY`] is up since the first of the lines said whole
    /// and no other came to say them with: how many. Nothing where
    /// none went unsaid or that time isn't up.
    pub(super) fn owed(&mut self, now: Instant) -> Option<String> {
        if self.unsaid == 0 || self.lately(now) {
            return None;
        }
        let unsaid = std::mem::take(&mut self.unsaid);
        Some(format!(
            "{} said {unsaid} more again in other words, {UNDER}, unsaid {}",
            self.other,
            past()
        ))
    }

    /// Whether the time the lines said whole are counted over still
    /// runs at `now`.
    fn lately(&self, now: Instant) -> bool {
        (self.since).is_some_and(|since| now.saturating_duration_since(since) < SAID_EVERY)
    }
}

/// What a count says of those it counts, which no line names.
const UNDER: &str = "each under an id kept here as another's and none of them taken";

/// How a count of those unsaid ends: past how many lines in how long.
fn past() -> String {
    format!(
        "past {WHOLE_MOST} such lines each {} minutes",
        SAID_EVERY.as_secs() / 60
    )
}

impl Drop for OtherWords {
    /// A link that ends with such lines unsaid says how many, so none
    /// goes uncounted.
    fn drop(&mut self) {
        if self.unsaid > 0 {
            said!(
                "{}'s link ended with {} more it said again in other words, {UNDER}, unsaid {}",
                self.other,
                self.unsaid,
                past()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Instant, OtherWords, SAID_EVERY, WHOLE_MOST};

    /// The `n`th line as a link would say it, each with an id of its
    /// own.
    fn line(n: u64) -> String {
        format!("a line of {n}")
    }

    /// The lines said on this thread that count those unsaid as a
    /// link ends.
    fn ended() -> Vec<String> {
        let said = crate::lines::said().into_iter();
        said.filter(|line| line.contains("link ended with"))
            .collect()
    }

    #[test]
    fn the_first_few_are_said_whole_each_and_those_past_them_counted_with_the_next() {
        let (mut lately, start) = (OtherWords::default(), Instant::now());
        for n in 0..WHOLE_MOST {
            assert_eq!(lately.said("tern", line(n), start), Some(line(n)), "{n}");
        }
        let before = start + SAID_EVERY - std::time::Duration::from_nanos(1);
        assert_eq!(lately.said("tern", line(16), start), None, "one past them");
        assert_eq!(
            lately.said("tern", line(17), before),
            None,
            "a moment before"
        );
        let said = lately.said("tern", line(18), start + SAID_EVERY);
        assert_eq!(
            said,
            Some(
                "a line of 18; 2 more it said in other words went unsaid before it, past 16 \
                 such lines each 10 minutes"
                    .to_owned()
            ),
            "at the time the next is said whole, with the count of those unsaid"
        );
        // The count said is said no more, and the time runs afresh
        // from the line that opened it.
        assert_eq!(
            lately.said("tern", line(19), start + SAID_EVERY),
            Some(line(19))
        );
        drop(lately);
        assert_eq!(ended(), Vec::<String>::new(), "none is left as it ends");
    }

    #[test]
    fn those_unsaid_are_said_by_the_clock_at_their_time_or_as_the_link_ends() {
        let (mut lately, start) = (OtherWords::default(), Instant::now());
        assert_eq!(lately.owed(start + SAID_EVERY), None, "none went unsaid");
        for n in 0..=WHOLE_MOST {
            let _ = lately.said("tern", line(n), start);
        }
        let before = start + SAID_EVERY - std::time::Duration::from_nanos(1);
        assert_eq!(lately.owed(before), None, "a moment before");
        assert_eq!(
            lately.owed(start + SAID_EVERY),
            Some(
                "tern said 1 more again in other words, each under an id kept here as \
                 another's and none of them taken, unsaid past 16 such lines each 10 minutes"
                    .to_owned()
            ),
            "at the time, the one"
        );
        assert_eq!(lately.owed(start + SAID_EVERY), None, "and no more");
        for n in 0..=WHOLE_MOST {
            let _ = lately.said("tern", line(n), start + SAID_EVERY);
        }
        drop(lately);
        let said = ended();
        assert!(
            said.len() == 1
                && said[0].ends_with(
                    "tern's link ended with 1 more it said again in other words, each under \
                     an id kept here as another's and none of them taken, unsaid past 16 such \
                     lines each 10 minutes"
                ),
            "the one unsaid is said as the link ends, the once: {said:?}"
        );
    }
}
