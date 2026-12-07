//! The journal lines `pineapple serve` makes of what each tend did, and
//! how a failure that lasts is rationed in them: a resume that couldn't
//! finish is tried again each minute, and agents' starts that couldn't be
//! refused are asked again each minute, so either told at each try would
//! cost the journal sixty lines an hour for one cause. It hands its lines
//! to the caller and takes its clock from it, so a case can step the
//! clock between two tends and see what each says.

use std::collections::BTreeMap;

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
/// one look to the next: each stop's failing resume by its id, and each
/// realm's starts that couldn't be refused by what couldn't be done, the
/// words of its reason before their first ": ", which name the realm. So
/// one stop's or one realm's failing words hold back none of another's.
#[derive(Default)]
pub struct Tending {
    stood: Vec<String>,
    resuming: BTreeMap<String, Hourly>,
    unrefused: BTreeMap<String, Hourly>,
}

impl Tending {
    /// The journal lines for what a tend at `at`, in milliseconds, did:
    /// the work it froze, the starts it refused again, why it couldn't
    /// refuse others, and how each machine took each stop's resume. A
    /// resume that finished and starts refused are told each time; a
    /// failure of either is told as [`Hourly`] rations it, saying so.
    /// A stop's resume starts over once it finishes, and a realm's
    /// starts once they are asked and it isn't among those failing, or
    /// the stops standing aren't those of the last look, so the same
    /// failure after any of those, a new stop's among them, is told at
    /// once.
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
        if tended.stood != self.stood {
            self.unrefused.clear();
            self.stood.clone_from(&tended.stood);
        }
        if tended.asked_starts {
            let failing: Vec<&str> = tended.unrefused.iter().map(|why| what_of(why)).collect();
            self.unrefused
                .retain(|what, _| failing.contains(&what.as_str()));
        }
        for why in &tended.unrefused {
            let line = format!(
                "<4>{why}; where starts stand open agents may start through the stop, and they \
                 are asked again each minute"
            );
            let told = self.unrefused.entry(what_of(why).to_owned()).or_default();
            lines.extend(told.tells(line, at));
        }
        for (stop, took) in &tended.took {
            let line = said("resuming", took, None);
            if took.iter().all(|one| one.failed.is_empty()) {
                self.resuming.remove(stop);
                lines.push(line);
            } else {
                let told = self.resuming.entry(stop.clone()).or_default();
                lines.extend(told.tells(line, at));
            }
        }
        lines
    }
}

/// What a reason says couldn't be done: its words before their first
/// ": ", or all of them where it has none.
fn what_of(why: &str) -> &str {
    why.split_once(": ").map_or(why, |(what, _)| what)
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

    /// A tend whose resume of `stop-all-1` the Mac couldn't take, for
    /// `why`.
    fn stuck(why: &str) -> Tended {
        Tended {
            took: vec![resuming("stop-all-1", Some(why))],
            ..Tended::default()
        }
    }

    /// How here and the Mac took the resume of `stop`, the Mac failing
    /// for `why` where one is given.
    fn resuming(stop: &str, why: Option<&str>) -> (String, Vec<Took>) {
        let failed = why.map(|why| format!("couldn't resume there: {why}"));
        (
            stop.to_owned(),
            vec![took("here", None), took("mac", failed.as_deref())],
        )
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
            took: vec![resuming("stop-all-1", None)],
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

    /// A tend that couldn't refuse `realm`'s starts, for `why`, while
    /// `stop` stood.
    fn open_in(stop: &str, realm: &str, why: &str) -> Tended {
        Tended {
            unrefused: vec![format!("couldn't refuse agents' starts in {realm}: {why}")],
            asked_starts: true,
            stood: vec![stop.to_owned()],
            ..Tended::default()
        }
    }

    #[test]
    fn a_realms_failing_words_hold_back_none_of_another_realms() {
        let mut tending = Tending::default();
        let told: Vec<String> = (0..6)
            .flat_map(|minute| {
                let why = format!("try {minute}");
                tending.lines(&open_in("stop-all-1", "work", &why), minute * MINUTE)
            })
            .collect();
        assert_eq!(told.len(), 4, "one realm's changing words spend its four");
        let both = Tended {
            unrefused: vec![
                "couldn't refuse agents' starts in work: try 6".to_owned(),
                "couldn't refuse agents' starts in late: read-only".to_owned(),
            ],
            ..open_in("stop-all-1", "work", "")
        };
        let told = tending.lines(&both, 6 * MINUTE);
        assert!(
            told.len() == 1 && told[0].contains("in late: read-only; where starts stand open"),
            "and another realm, open through the stop since, is still warned of at once: \
             {told:?}"
        );
        let late = open_in("stop-all-1", "late", "read-only");
        assert!(
            tending.lines(&late, 7 * MINUTE).is_empty()
                && tending.lines(&both, 8 * MINUTE).len() == 1,
            "a realm asked and no longer among those failing starts over, so its failing \
             again is told: the other's line stays held back"
        );
    }

    #[test]
    fn a_new_stops_failing_starts_are_told_afresh() {
        let mut tending = Tending::default();
        let first = open_in("stop-all-1", "late", "read-only");
        assert!(
            tending.lines(&first, 0).len() == 1 && tending.lines(&first, MINUTE).is_empty(),
            "a stop's failing starts are told once in the hour"
        );
        let second = open_in("stop-all-2", "late", "read-only");
        assert_eq!(
            tending.lines(&second, 2 * MINUTE).len(),
            1,
            "another stop's, failing in the same words, are told at once: the line held \
             back was the first stop's"
        );
        assert!(
            tending.lines(&second, 3 * MINUTE).is_empty(),
            "and then rationed as the first's were"
        );
        tending.lines(&Tended::default(), 4 * MINUTE);
        assert_eq!(
            tending.lines(&second, 5 * MINUTE).len(),
            1,
            "as they are after a look that found none standing"
        );
    }

    #[test]
    fn a_resume_that_finished_is_told_beside_another_stops_that_keeps_failing() {
        let mut tending = Tending::default();
        tending.lines(&stuck("nowhere"), 0);
        let both = Tended {
            took: vec![
                resuming("stop-all-1", Some("nowhere")),
                resuming("stop-all-2", None),
            ],
            ..Tended::default()
        };
        assert_eq!(
            tending.lines(&both, MINUTE),
            vec!["resuming every session on here and mac".to_owned()],
            "the stop that resumed is told, and the other's failure stays held back"
        );
        let other = Tended {
            took: vec![resuming("stop-all-2", Some("nowhere"))],
            ..Tended::default()
        };
        assert_eq!(
            tending.lines(&other, 2 * MINUTE).len(),
            1,
            "a stop failing as another does is told for itself"
        );
    }
}
