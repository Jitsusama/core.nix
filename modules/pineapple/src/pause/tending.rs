//! The journal lines `pineapple serve` makes of what each tend did, and
//! how a failure that lasts is rationed in them: a resume that couldn't
//! finish is tried again each minute, and agents' starts that couldn't be
//! refused are asked again each minute, so either told at each try would
//! cost the journal sixty lines an hour for one cause. It hands its lines
//! to the caller and takes its clock from it, so a case can step the
//! clock between two tends and see what each says.

use super::{Tended, refused_again, said};

/// How long a failure that lasts goes untold once told, in milliseconds:
/// an hour, so a machine gone that still lacks a standing stop, tried
/// each minute, costs the journal a line an hour rather than sixty, as
/// 38 gone cloud rooms cost it 38 lines a minute on 5 Dec.
pub(super) const TELL_AGAIN_MS: u64 = 3_600_000;

/// How many ways of failing one machine and stop are told within an hour,
/// so words that change at every try, a count or a time among them, or
/// that flip between a hang and a refusal, cost a few lines an hour, not
/// one a try.
pub(super) const TELLS_AN_HOUR: usize = 4;

/// What the journal was told of each tend, as the daemon holds it from
/// one look to the next.
#[derive(Default)]
pub struct Tending {
    resuming: Hourly,
    unrefused: Hourly,
}

impl Tending {
    /// The journal lines for what a tend at `at`, in milliseconds, did:
    /// the work it froze, the starts it refused again, why it couldn't
    /// refuse others, and how each machine took a resume. A resume that
    /// finished and starts refused are told each time; a failure of
    /// either is told as [`Hourly`] rations it, saying so, and starts
    /// over once a resume finishes or the starts are asked with none
    /// failing, so the same failure after either is told at once.
    pub fn lines(&mut self, tended: &Tended, at: u64) -> Vec<String> {
        let mut lines = Vec::new();
        if !tended.froze.is_empty() {
            lines.push(format!(
                "paused agents' work started since: {}",
                tended.froze.join(", ")
            ));
        }
        if !tended.refused.is_empty() {
            lines.push(refused_again(&tended.refused));
        }
        if !tended.unrefused.is_empty() {
            let line = format!(
                "<4>{}; where starts stand open agents may start through the stop, and they \
                 are asked again each minute",
                tended.unrefused.join("; ")
            );
            lines.extend(self.unrefused.tells(line, at));
        } else if tended.asked_starts {
            self.unrefused = Hourly::default();
        }
        if !tended.took.is_empty() {
            let line = said("resuming", &tended.took, None);
            if tended.took.iter().all(|one| one.failed.is_empty()) {
                self.resuming = Hourly::default();
                lines.push(line);
            } else {
                lines.extend(self.resuming.tells(line, at));
            }
        }
        lines
    }
}

/// Each line told within the hour of one thing that keeps failing, with
/// when, as the carrier holds a failing give (carry/look.rs).
#[derive(Default)]
struct Hourly {
    said: Vec<(String, u64)>,
}

impl Hourly {
    /// `line` as the journal is told it at `at`, or none while it is held
    /// back: it is told when it wasn't within the hour and fewer than
    /// [`TELLS_AN_HOUR`] lines were, so a failure that lasts is told
    /// hourly, and words that change at every try cost a few lines an
    /// hour. Each line told says both ways it is rationed and where in
    /// the hour's lines it stands, so quiet after it doesn't read as the
    /// failure having ended. A line told later than `at` is read as told
    /// at `at`, so a clock stepped back holds a line back an hour from the
    /// step at most.
    fn tells(&mut self, line: String, at: u64) -> Option<String> {
        for (_, when) in &mut self.said {
            *when = (*when).min(at);
        }
        self.said
            .retain(|(_, when)| at < when.saturating_add(TELL_AGAIN_MS));
        if self.said.len() >= TELLS_AN_HOUR || self.said.iter().any(|(said, _)| *said == line) {
            return None;
        }
        let nth = self.said.len() + 1;
        let told = format!(
            "{line}; told again hourly while it fails the same way, line {nth} of at most \
             {TELLS_AN_HOUR} in the last hour"
        );
        self.said.push((line, at));
        Some(told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pause::Took;

    const MINUTE: u64 = 60_000;

    /// A tend whose resume the Mac couldn't take, for `why`.
    fn stuck(why: &str) -> Tended {
        Tended {
            took: vec![
                took("here", None),
                took("mac", Some(&format!("couldn't resume there: {why}"))),
            ],
            ..Tended::default()
        }
    }

    fn took(machine: &str, failed: Option<&str>) -> Took {
        Took {
            machine: machine.to_owned(),
            failed: failed.into_iter().map(str::to_owned).collect(),
            recorded: true,
            reached: true,
            realm: None,
        }
    }

    fn rationed(line: &str, nth: usize) -> String {
        format!(
            "{line}; told again hourly while it fails the same way, line {nth} of at most 4 \
             in the last hour"
        )
    }

    #[test]
    fn a_resume_that_keeps_failing_is_told_hourly_not_each_minute() {
        let mut tending = Tending::default();
        let line = "resuming every session on here and mac; mac couldn't resume there: \
                    nowhere, tried again each minute";
        assert_eq!(
            tending.lines(&stuck("nowhere"), 0),
            vec![rationed(line, 1)],
            "a resume that couldn't finish is told, saying how it is rationed"
        );
        let quiet: Vec<String> = (1..60)
            .flat_map(|minute| tending.lines(&stuck("nowhere"), minute * MINUTE))
            .collect();
        assert_eq!(
            quiet,
            Vec::<String>::new(),
            "and not again at each try within the hour"
        );
        assert_eq!(
            tending.lines(&stuck("nowhere"), 60 * MINUTE),
            vec![rationed(line, 1)],
            "an hour on it is told again, the first of that hour"
        );
    }

    #[test]
    fn a_resume_failing_in_words_that_change_costs_four_lines_an_hour() {
        let mut tending = Tending::default();
        let told: Vec<String> = (0..10)
            .flat_map(|minute| tending.lines(&stuck(&format!("try {minute}")), minute * MINUTE))
            .collect();
        assert_eq!(
            (told.len(), told.last().map(|line| line.contains("try 3"))),
            (4, Some(true)),
            "words that count each try are told four times, then held back: {told:?}"
        );
        assert!(
            told[3].ends_with("line 4 of at most 4 in the last hour"),
            "the last says it is: {}",
            told[3]
        );
    }

    #[test]
    fn a_resume_that_finishes_is_told_and_starts_its_failing_afresh() {
        let mut tending = Tending::default();
        tending.lines(&stuck("nowhere"), 0);
        let done = Tended {
            took: vec![took("here", None), took("mac", None)],
            ..Tended::default()
        };
        assert_eq!(
            tending.lines(&done, MINUTE),
            vec!["resuming every session on here and mac".to_owned()],
            "a resume that finished is told plainly"
        );
        assert_eq!(
            tending.lines(&stuck("nowhere"), 2 * MINUTE).len(),
            1,
            "and the same failure after it, another stop's, is told at once"
        );
    }

    #[test]
    fn a_line_told_ahead_of_a_clock_stepped_back_is_told_an_hour_from_the_step() {
        let mut tending = Tending::default();
        tending.lines(&stuck("nowhere"), 100 * MINUTE);
        assert!(
            tending.lines(&stuck("nowhere"), MINUTE).is_empty()
                && tending.lines(&stuck("nowhere"), 60 * MINUTE).is_empty(),
            "a line told later than the clock now reads is held back as one told now"
        );
        assert_eq!(
            tending.lines(&stuck("nowhere"), 61 * MINUTE).len(),
            1,
            "and told again an hour from the step, not from when it was first told"
        );
    }

    #[test]
    fn starts_refused_again_are_told_and_those_that_couldnt_be_are_rationed() {
        let mut tending = Tending::default();
        let open = Tended {
            unrefused: vec!["couldn't refuse agents' starts in work: read-only".to_owned()],
            ..Tended::default()
        };
        let line = "<4>couldn't refuse agents' starts in work: read-only; where starts stand \
                    open agents may start through the stop, and they are asked again each minute";
        assert_eq!(
            tending.lines(&open, 0),
            vec![rationed(line, 1)],
            "starts that couldn't be refused again are told as a warning"
        );
        assert!(
            tending.lines(&open, MINUTE).is_empty(),
            "and not at each minute's ask"
        );
        assert!(
            tending.lines(&Tended::default(), MINUTE + 1).is_empty()
                && tending.lines(&open, 2 * MINUTE).is_empty(),
            "nor after a look that asked nothing of them"
        );
        let refused = Tended {
            froze: vec!["work-9.scope".to_owned()],
            refused: vec!["work".to_owned(), "personal".to_owned()],
            asked_starts: true,
            ..Tended::default()
        };
        assert_eq!(
            tending.lines(&refused, 3 * MINUTE),
            vec![
                "paused agents' work started since: work-9.scope".to_owned(),
                "refused agents' starts again in work and personal, open while a stop stands"
                    .to_owned(),
            ],
            "starts refused again are told beside the work frozen"
        );
        assert_eq!(
            tending.lines(&open, 4 * MINUTE).len(),
            1,
            "and a failure after they were refused is told afresh"
        );
        let stand = Tended {
            asked_starts: true,
            ..Tended::default()
        };
        assert!(
            tending.lines(&stand, 5 * MINUTE).is_empty()
                && tending.lines(&open, 6 * MINUTE).len() == 1,
            "as is one after an ask that found them refused already"
        );
        let own = Tended {
            refused: vec![String::new()],
            ..Tended::default()
        };
        assert_eq!(
            tending.lines(&own, 7 * MINUTE),
            vec!["refused agents' starts again, open while a stop stands".to_owned()],
            "mycelium's own realm goes unnamed"
        );
    }
}
