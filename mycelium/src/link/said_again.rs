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
//! are no part of this: the worker's own are said each as they come,
//! with the id, and those under an id kept as another's are paced
//! apart ([`super::other_words`]). Each line that names an id says it
//! as [`super::id_said`] says one: whole where a mesh or a node
//! could have written it, and otherwise no more than its first
//! characters, with its length.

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
    /// to say them with: how many, and what a machine that says back what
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

#[cfg(test)]
mod tests {
    use super::{Instant, SAID_EVERY, SaidAgain};

    /// A line as a link would say it, whose words don't matter here.
    fn line() -> String {
        "a line".to_owned()
    }

    /// Whether `said` is the line with a count of `unsaid` after it.
    fn counts(said: Option<&String>, unsaid: u64) -> bool {
        let opens = format!("a line; {unsaid} more ");
        let closes = "went unsaid before it, past a line each 10 minutes";
        said.is_some_and(|said| said.starts_with(&opens) && said.ends_with(closes))
    }

    /// The lines said on this thread that say a link ended.
    fn ended() -> Vec<String> {
        let said = crate::lines::said().into_iter();
        said.filter(|line| line.contains("link ended with"))
            .collect()
    }

    // Hand mutants of the count that lived on its first tests: the
    // edge of the time between two lines, a count read and not taken,
    // a count of one, and a line as a link ends with none unsaid.
    #[test]
    fn a_line_is_said_again_at_the_time_between_two_and_not_a_moment_before() {
        let (mut lately, start) = (SaidAgain::default(), Instant::now());
        assert_eq!(lately.said("tern", line(), start), Some(line()));
        let before = start + SAID_EVERY - std::time::Duration::from_nanos(1);
        assert_eq!(lately.said("tern", line(), before), None, "a moment before");
        let said = lately.said("tern", line(), start + SAID_EVERY);
        assert!(
            counts(said.as_ref(), 1),
            "at the time, with a count of one: {said:?}"
        );
    }

    #[test]
    fn a_count_said_is_said_no_more() {
        let (mut lately, start) = (SaidAgain::default(), Instant::now());
        assert_eq!(lately.said("tern", line(), start), Some(line()));
        assert_eq!(lately.said("tern", line(), start), None);
        assert_eq!(lately.said("tern", line(), start), None);
        let said = lately.said("tern", line(), start + SAID_EVERY);
        assert!(
            counts(said.as_ref(), 2),
            "the two are said with the next: {said:?}"
        );
        // The time between two lines runs from the last said, and what
        // it counted is counted no more.
        let within = start + SAID_EVERY + SAID_EVERY - std::time::Duration::from_nanos(1);
        assert_eq!(lately.said("tern", line(), within), None, "within its time");
        let said = lately.said("tern", line(), start + SAID_EVERY + SAID_EVERY);
        assert!(counts(said.as_ref(), 1), "only the one since: {said:?}");
        drop(lately);
        assert_eq!(ended(), Vec::<String>::new(), "none is left as it ends");
    }

    #[test]
    fn a_link_that_ends_says_those_unsaid_once_and_nothing_where_none_is() {
        let (mut lately, start) = (SaidAgain::default(), Instant::now());
        drop(SaidAgain::default());
        assert_eq!(lately.said("tern", line(), start), Some(line()));
        drop(std::mem::take(&mut lately));
        assert_eq!(
            ended(),
            Vec::<String>::new(),
            "one said whole leaves none unsaid"
        );
        assert_eq!(lately.said("tern", line(), start), Some(line()));
        assert_eq!(lately.said("tern", line(), start), None);
        drop(lately);
        let said = ended();
        assert!(
            said.len() == 1
                && said[0].contains("tern's link ended with 1 more of what it said ")
                && said[0].ends_with("unsaid past a line each 10 minutes"),
            "the one unsaid is said as the link ends, the once: {said:?}"
        );
    }

    // Round council-20261207T062327401-000067 (F40, F44, F52, F58):
    // nothing held the clock's count to its time, so one said at
    // every keep passed every test.
    #[test]
    fn a_count_is_said_by_the_clock_at_its_time_and_not_a_moment_before() {
        let (mut lately, start) = (SaidAgain::default(), Instant::now());
        assert_eq!(lately.owed(start + SAID_EVERY), None, "none went unsaid");
        assert_eq!(lately.said("tern", line(), start), Some(line()));
        assert_eq!(lately.owed(start + SAID_EVERY), None, "one said whole");
        assert_eq!(lately.said("tern", line(), start), None);
        let before = start + SAID_EVERY - std::time::Duration::from_nanos(1);
        assert_eq!(lately.owed(before), None, "a moment before");
        let owed = lately.owed(start + SAID_EVERY);
        assert!(
            owed.as_ref()
                .is_some_and(|said| said.starts_with("tern said back 1 more of what it was told")),
            "at the time, the one: {owed:?}"
        );
        assert_eq!(
            lately.owed(start + SAID_EVERY + SAID_EVERY),
            None,
            "said once"
        );
        // The clock having said the count, the next is said whole.
        let next = lately.said("tern", line(), start + SAID_EVERY);
        assert_eq!(next, Some(line()));
    }
}
