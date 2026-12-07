//! The journal lines `pineapple serve` makes of what each tend did, and
//! how a failure that lasts is rationed in them: a resume that couldn't
//! finish is tried again each minute, and agents' starts that couldn't be
//! refused are asked again each minute, so either told at each try would
//! cost the journal sixty lines an hour for one cause. It hands its lines
//! to the caller and takes its clock from it, so a case can step the
//! clock between two tends and see what each says.

use std::collections::BTreeMap;

use super::standing::{each_look, starts_of};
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
/// one look to the next: each stop's failing resume by its id, each thing
/// a standing stop couldn't hold by what it is of, a realm's starts
/// among them, and each realm whose starts keep being let go, with
/// when they were last refused again. So one
/// stop's or one realm's failing words hold back none of another's, and
/// one realm failing in two ways spends one ration.
#[derive(Default)]
pub struct Tending {
    stood: Vec<String>,
    resuming: BTreeMap<String, Hourly>,
    unheld: BTreeMap<String, Hourly>,
    refused: BTreeMap<String, u64>,
    undone: BTreeMap<String, Hourly>,
}

/// How long after a realm's starts were refused again another refusal of
/// them reads as something that keeps letting them go, in milliseconds:
/// some minutes, so that two stops standing, each asking in its own
/// minute, read as one stop's asks do.
const LET_GO_MS: u64 = 5 * 60_000;

impl Tending {
    /// The journal lines for what a tend at `at`, in milliseconds, did:
    /// the work it froze, the starts it refused again, what it couldn't
    /// hold, and how each machine took each stop's resume. A resume that
    /// finished and starts refused are told each time; a failure of
    /// either is told as [`Hourly`] rations it, saying so, and so are
    /// starts refused again within [`LET_GO_MS`] of the last time, which
    /// something keeps letting go. A stop's resume starts over once it
    /// finishes, starts let go once that long passes without them, and
    /// what couldn't be held once the stops standing aren't those of the
    /// last look, so the same failure after any of those, a new stop's
    /// among them, is told at once. What couldn't be held and isn't
    /// among what fails has ended, starts once they are listed and work
    /// at any look, as each look holds it: the same words are told if
    /// it comes back, but its lines of the last hour still count, so a
    /// node that fails and answers by turns costs four lines an hour,
    /// not one every other minute. Starts told as refused again, plainly
    /// or as that warning, start their failing over, since a failure
    /// after would otherwise leave the journal's last word on them that
    /// they are refused. A look passed over says nothing of what stands,
    /// so it changes nothing here.
    pub fn lines(&mut self, tended: &Tended, at: u64) -> Vec<String> {
        let mut lines = Vec::new();
        if tended.skipped {
            return lines;
        }
        if !tended.froze.is_empty() {
            lines.push(format!(
                "paused agents' work started since: {}",
                tended.froze.join(", ")
            ));
        }
        if tended.stood != self.stood {
            self.unheld.clear();
            self.undone.clear();
            self.refused.clear();
            self.stood.clone_from(&tended.stood);
        }
        let fails = |what: &String| tended.unheld.iter().any(|one| one.what == *what);
        self.unheld.retain(|what, told| {
            let looked_at = tended.asked_starts || each_look(what);
            !looked_at || fails(what) || told.ended(at)
        });
        self.refused
            .retain(|_, last| at.saturating_sub(*last) <= LET_GO_MS);
        self.undone
            .retain(|realm, _| self.refused.contains_key(realm));
        let (again, first): (Vec<String>, Vec<String>) = tended
            .refused
            .iter()
            .cloned()
            .partition(|realm| self.refused.contains_key(realm));
        if !first.is_empty() {
            lines.push(refused_again(&first));
        }
        for realm in &first {
            self.unheld.remove(&starts_of(realm));
        }
        for realm in again {
            let line = format!(
                "<4>{}, as minutes before: something keeps letting them go, so agents may \
                 start in between",
                refused_again(std::slice::from_ref(&realm))
            );
            let told = self
                .undone
                .entry(realm.clone())
                .or_default()
                .tells(line, at);
            if told.is_some() {
                self.unheld.remove(&starts_of(&realm));
            }
            lines.extend(told);
        }
        for realm in &tended.refused {
            self.refused.insert(realm.clone(), at);
        }
        for unheld in &tended.unheld {
            let told = self.unheld.entry(unheld.what.clone()).or_default();
            lines.extend(told.tells(format!("<4>{}", unheld.why), at));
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

/// Each line told within the hour of one thing that keeps failing, with
/// when, as the carrier holds a failing give (carry/look.rs).
#[derive(Default)]
struct Hourly {
    said: Vec<Said>,
}

/// One line told: when, and whether it still holds back the same words,
/// as it does until what it tells of ends.
struct Said {
    line: String,
    at: u64,
    holds: bool,
}

impl Hourly {
    /// `line` as the journal is told it at `at`, or none while it is held
    /// back: it is told when it wasn't within the hour, or since what it
    /// tells of last ended, and fewer than [`TELLS_AN_HOUR`] lines were
    /// within the hour, so a failure that lasts is told
    /// hourly, and words that change at every try cost a few lines an
    /// hour. Each line told says both ways it is rationed and where in
    /// the hour's lines it stands, so quiet after it doesn't read as the
    /// failure having ended. A line told later than `at` is read as told
    /// at `at`, so a clock stepped back holds a line back an hour from the
    /// step at most.
    fn tells(&mut self, line: String, at: u64) -> Option<String> {
        self.forgets(at);
        let held = |said: &Said| said.holds && said.line == line;
        if self.said.len() >= TELLS_AN_HOUR || self.said.iter().any(held) {
            return None;
        }
        let nth = self.said.len() + 1;
        let told = format!(
            "{line}; told again hourly while it fails the same way, line {nth} of at most \
             {TELLS_AN_HOUR} in the last hour"
        );
        self.said.push(Said {
            line,
            at,
            holds: true,
        });
        Some(told)
    }

    /// Forgets each line told an hour or more before `at`.
    fn forgets(&mut self, at: u64) {
        for said in &mut self.said {
            said.at = said.at.min(at);
        }
        self.said
            .retain(|said| at < said.at.saturating_add(TELL_AGAIN_MS));
    }

    /// Lets the same words be told again, as what they told of has
    /// ended at `at`, and answers whether any line of the last hour
    /// still counts against what comes back, as the carrier counts a
    /// realm that fails and lists by turns (carry/look.rs).
    fn ended(&mut self, at: u64) -> bool {
        self.forgets(at);
        for said in &mut self.said {
            said.holds = false;
        }
        !self.said.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pause::{Took, Unheld};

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
            "and the same failure after it is told at once, not held back as before"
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

    /// What a tend couldn't hold of `realm`'s starts, for `why`.
    fn unheld(realm: &str, why: &str) -> Unheld {
        Unheld {
            what: starts_of(realm),
            why: format!("couldn't refuse agents' starts in {realm}: {why}; asked again"),
        }
    }

    /// A tend that listed agents' starts while `stop` stood and couldn't
    /// refuse `realm`'s, for `why`.
    fn open_in(stop: &str, realm: &str, why: &str) -> Tended {
        Tended {
            unheld: vec![unheld(realm, why)],
            ..asked(stop, &[])
        }
    }

    /// A tend that listed agents' starts while `stop` stood, and refused
    /// those of `refused` again.
    fn asked(stop: &str, refused: &[&str]) -> Tended {
        Tended {
            refused: refused.iter().map(|realm| (*realm).to_owned()).collect(),
            asked_starts: true,
            ..waiting(stop)
        }
    }

    /// A tend between two asks, as all but one look a minute are: `stop`
    /// stands and nothing was asked of agents' starts.
    fn waiting(stop: &str) -> Tended {
        Tended {
            stood: vec![stop.to_owned()],
            ..Tended::default()
        }
    }

    #[test]
    fn starts_refused_again_are_told_and_those_that_couldnt_be_are_rationed() {
        let mut tending = Tending::default();
        let open = open_in("stop-all-1", "work", "read-only");
        let line = "<4>couldn't refuse agents' starts in work: read-only; asked again";
        assert_eq!(
            tending.lines(&open, 0),
            vec![rationed(line, 1)],
            "starts that couldn't be refused again are told as a warning, in the words \
             they came in and no others"
        );
        assert!(
            tending.lines(&open, MINUTE).is_empty(),
            "and not at each minute's ask"
        );
        assert!(
            tending.lines(&waiting("stop-all-1"), MINUTE + 1).is_empty()
                && tending.lines(&open, 2 * MINUTE).is_empty(),
            "nor after a look that asked nothing of them"
        );
        let passed = Tended {
            skipped: true,
            ..Tended::default()
        };
        assert!(
            tending.lines(&passed, 2 * MINUTE + 1).is_empty()
                && tending.lines(&open, 3 * MINUTE).is_empty(),
            "nor after a look passed over, which names no stop and says none stands"
        );
        let refused = Tended {
            froze: vec!["work-9.scope".to_owned()],
            ..asked("stop-all-1", &["work", "personal"])
        };
        assert_eq!(
            tending.lines(&refused, 4 * MINUTE),
            vec![
                "paused agents' work started since: work-9.scope".to_owned(),
                "refused agents' starts again in work and personal, open while a stop stands"
                    .to_owned(),
            ],
            "starts refused again are told beside the work frozen"
        );
        assert_eq!(
            tending.lines(&open, 5 * MINUTE).len(),
            1,
            "and a failure after they were refused is told afresh"
        );
        assert!(
            tending
                .lines(&asked("stop-all-1", &[]), 6 * MINUTE)
                .is_empty()
                && tending.lines(&open, 7 * MINUTE).len() == 1,
            "as is one after an ask that found them refused already"
        );
        assert_eq!(
            tending.lines(&asked("stop-all-1", &[""]), 8 * MINUTE),
            vec!["refused agents' starts again, open while a stop stands".to_owned()],
            "mycelium's own realm goes unnamed"
        );
    }

    #[test]
    fn starts_let_go_after_each_ask_are_a_warning_told_hourly() {
        let mut tending = Tending::default();
        let again = asked("stop-all-1", &["work"]);
        let plain = "refused agents' starts again in work, open while a stop stands";
        assert_eq!(
            tending.lines(&again, 0),
            vec![plain.to_owned()],
            "starts found open once are told plainly"
        );
        let warned = format!(
            "<4>{plain}, as minutes before: something keeps letting them go, so agents may \
             start in between"
        );
        assert_eq!(
            tending.lines(&again, MINUTE),
            vec![rationed(&warned, 1)],
            "found open at the next ask too, they are a warning that says what it means"
        );
        let stand = asked("stop-all-1", &[]);
        assert!(
            tending.lines(&waiting("stop-all-1"), MINUTE + 1).is_empty()
                && tending.lines(&again, 2 * MINUTE).is_empty(),
            "which the looks between asks don't start afresh"
        );
        assert!(
            tending.lines(&stand, 3 * MINUTE).is_empty()
                && tending.lines(&again, 4 * MINUTE).is_empty()
                && tending.lines(&again, 4 * MINUTE + LET_GO_MS).is_empty(),
            "nor does an ask that finds them refused, as another stop's does between two \
             of this one's, nor minutes without them"
        );
        let later = 4 * MINUTE + 2 * LET_GO_MS + 1;
        assert!(
            tending.lines(&again, later) == [plain.to_owned()]
                && tending.lines(&again, later + MINUTE) == [rationed(&warned, 1)],
            "starts that stayed refused longer than that start over: told plainly, then \
             as a warning told at once"
        );
        let quiet: usize = (16..60)
            .map(|minute| tending.lines(&again, minute * MINUTE).len())
            .sum();
        assert_eq!(quiet, 0, "and not sixty lines an hour");
        let other = asked("stop-all-2", &["work"]);
        assert!(
            tending.lines(&other, 60 * MINUTE) == [plain.to_owned()]
                && tending.lines(&other, 61 * MINUTE) == [rationed(&warned, 1)],
            "another stop's are told for themselves, plainly and then as its own warning"
        );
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
            unheld: vec![unheld("work", "try 6"), unheld("late", "read-only")],
            ..asked("stop-all-1", &[])
        };
        let told = tending.lines(&both, 6 * MINUTE);
        assert!(
            told.len() == 1 && told[0].contains("in late: read-only; asked again"),
            "and another realm, open through the stop since, is still warned of at once: \
             {told:?}"
        );
        let late = open_in("stop-all-1", "late", "read-only");
        assert!(
            tending.lines(&late, 7 * MINUTE).is_empty()
                && tending.lines(&both, 8 * MINUTE).is_empty(),
            "a realm listed and no longer among those failing keeps its four of the hour, \
             so its failing again isn't a fifth: the other's line stays held back"
        );
        let told = tending.lines(&both, 61 * MINUTE);
        assert!(
            told.len() == 1 && told[0].contains("in work: try 6; asked again"),
            "and is told once the hour has let the first of them go: {told:?}"
        );
    }

    #[test]
    fn a_node_that_fails_and_answers_by_turns_costs_four_lines_an_hour() {
        let mut tending = Tending::default();
        let line = "<4>couldn't refuse agents' starts in work: timed out; asked again";
        let told: Vec<String> = (0..60)
            .flat_map(|minute| {
                let look = if minute % 2 == 0 {
                    open_in("stop-all-1", "work", "timed out")
                } else {
                    asked("stop-all-1", &[])
                };
                tending.lines(&look, minute * MINUTE)
            })
            .collect();
        assert_eq!(
            told,
            (1..=4).map(|nth| rationed(line, nth)).collect::<Vec<_>>(),
            "each failure after an answer is told in the same words, saying where in the \
             hour's four it stands, and the fifth waits the hour out"
        );
        assert_eq!(
            tending.lines(&open_in("stop-all-1", "work", "timed out"), 60 * MINUTE),
            vec![rationed(line, 4)],
            "which is told once the first is an hour old"
        );
    }

    #[test]
    fn a_realm_failing_now_one_way_and_now_another_spends_one_ration() {
        let mut tending = Tending::default();
        let unlisted = Tended {
            unheld: vec![Unheld {
                what: "starts in work".to_owned(),
                why: "couldn't list agents' starts in work: no answer; listed again".to_owned(),
            }],
            ..asked("stop-all-1", &[])
        };
        let unrefused = open_in("stop-all-1", "work", "read-only");
        let told: Vec<String> = (0..60)
            .flat_map(|minute| {
                let tended = if minute % 2 == 0 {
                    &unlisted
                } else {
                    &unrefused
                };
                tending.lines(tended, minute * MINUTE)
            })
            .collect();
        assert!(
            told.len() == 2 && told[1].ends_with("line 2 of at most 4 in the last hour"),
            "a node whose list fails one minute and whose hold fails the next is told \
             once for each, not at every ask: {told:?}"
        );
        let mut tending = Tending::default();
        let answers = asked("stop-all-1", &[]);
        let told: Vec<String> = [&unlisted, &unrefused, &answers, &unlisted]
            .into_iter()
            .zip(0..)
            .flat_map(|(tended, minute)| tending.lines(tended, minute * MINUTE))
            .collect();
        assert!(
            told.len() == 3 && told[2].ends_with("line 3 of at most 4 in the last hour"),
            "and once an ask finds neither failing, the older of the two is told when it \
             comes back, though the newer was told since: {told:?}"
        );
    }

    #[test]
    fn a_failure_after_starts_told_refused_is_told_though_the_hours_lines_are_spent() {
        // A realm by its name, and mycelium's own, which goes unnamed.
        for realm in ["late", ""] {
            let mut tending = Tending::default();
            let fails = |minute: u64| open_in("stop-all-1", realm, &format!("try {minute}"));
            let refused = asked("stop-all-1", &[realm]);
            let mut told = |tended: &Tended, minute: u64| tending.lines(tended, minute * MINUTE);
            let first = "line 1 of at most 4 in the last hour";
            let spent: usize = (0..5)
                .map(|minute| told(&fails(minute), minute).len())
                .sum();
            assert_eq!(spent, 4, "five ways of failing in an hour cost four lines");
            let plain = told(&refused, 10);
            let after = told(&fails(11), 11);
            assert!(
                plain.len() == 1
                    && !plain[0].starts_with("<4>")
                    && after.len() == 1
                    && after[0].ends_with(first),
                "the node then takes the hold, told plainly, so starts in {realm:?} that \
                 fail after it are told, the hour's four starting over: the journal's last \
                 word on them would otherwise be that they are refused: {plain:?} {after:?}"
            );
            let spent: usize = (12..15)
                .map(|minute| told(&fails(minute), minute).len())
                .sum();
            assert_eq!(spent, 3, "which three more ways of failing spend again");
            let warned = told(&refused, 15);
            let after = told(&fails(16), 16);
            assert!(
                warned.len() == 1
                    && warned[0].starts_with("<4>refused agents' starts again")
                    && after.len() == 1
                    && after[0].ends_with(first),
                "as they are told after the warning that something keeps letting them \
                 go, which says they are refused too: {warned:?} {after:?}"
            );
            let spent: usize = (17..20)
                .map(|minute| told(&fails(minute), minute).len())
                .sum();
            assert!(
                spent == 3 && told(&refused, 20).is_empty() && told(&fails(21), 21).is_empty(),
                "a warning the hour holds back starts nothing over: the last word on them \
                 is then that they fail, and the hour's lines stay four"
            );
        }
    }

    #[test]
    fn work_that_couldnt_be_held_is_rationed_through_the_looks_between_asks() {
        let mut tending = Tending::default();
        let unwritable = Tended {
            unheld: vec![Unheld {
                what: "work".to_owned(),
                why: "couldn't note agents' work: read-only".to_owned(),
            }],
            ..waiting("stop-all-1")
        };
        let told: usize = (0..1_800)
            .map(|look| tending.lines(&unwritable, look * 2_000).len())
            .sum();
        assert_eq!(
            told, 1,
            "a record that can't be written, found so at every look, is told once an hour"
        );
        for what in [
            "work",
            "work's list",
            "timers' list",
            "timers",
            "work's freeze",
        ] {
            let unheld = Tended {
                unheld: vec![Unheld {
                    what: what.to_owned(),
                    why: "couldn't hold agents' work or timers: refused".to_owned(),
                }],
                ..waiting("stop-all-1")
            };
            let mut tending = Tending::default();
            let told: Vec<String> = [&unheld, &waiting("stop-all-1"), &unheld]
                .into_iter()
                .zip(0..)
                .flat_map(|(tended, look)| tending.lines(tended, look * 2_000))
                .collect();
            assert!(
                told.len() == 2 && told[1].ends_with("line 2 of at most 4 in the last hour"),
                "a look that held the {what} ends it, though no starts were listed, as none \
                 are on a machine without mycelium: it is told when it comes back, as each \
                 way agents' work and timers couldn't be held is: {told:?}"
            );
        }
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
