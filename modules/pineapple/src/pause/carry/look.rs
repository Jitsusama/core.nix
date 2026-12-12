//! One look of the carrier as the daemon runs it every few seconds, and
//! the journal lines it makes: each stop given or not, told as [`Told`]
//! says, each machine left out of a stop on everything, each stop on
//! everything left alone a minute under a held lock, each line the
//! carrier tells aside from its gives ([`Carrier::take_aside`]), why the
//! machines couldn't all be listed, told as [`Unlisted`] says, and why
//! the waits couldn't be kept when that changes. It hands
//! its lines to the caller rather than printing them, and takes its clock
//! and its runs from the caller, so a case can step the clock between two
//! looks and see what each says, and when, and what each leaves on disk.
//!
//! Each look reads every stamp later than its clock as now, the journal's
//! and the carrier's alike, whether or not anything fails in it, and keeps
//! the waits before any lot runs, since its lots may run for minutes: a
//! restart within it then takes a wait up where it stood rather than
//! beginning it again, whether the step was seen at a restart or by a
//! carrier running. Why that keep failed is told before the lots too, so
//! the warning reaches the journal ahead of the restart it warns of. The
//! failures the lots meet are kept only once they have all answered, so a
//! restart among them still tries those machines again at once; they are
//! kept before any line about the lots is told, so a caller that stalls or
//! fails on a line can't keep them from disk. The early keep's line is the
//! one told ahead of the lots, so a caller stalled on it holds back that
//! look's gives: a warning that a restart now loses the waits is worth that.

use std::collections::BTreeMap;
use std::path::Path;

use super::{AGAIN_MOST_MS, Carried, Carrier, Gift, left};
use crate::pause::tending::{TELL_AGAIN_MS, TELLS_AN_HOUR};
use crate::pause::{Plan, Runs, one_line};

/// What a journal line tells where a line of why a give failed broke.
pub(super) const BROKE: &str = "; ";

/// The carrier as the daemon holds it from one look to the next, with
/// what the journal was last told.
#[derive(Default)]
pub struct Looking {
    carrier: Carrier,
    told: Told,
    unlisted: Unlisted,
    /// Why the waits couldn't be kept, as last told; empty when they were.
    unkept: String,
}

impl Looking {
    /// Takes up the waits kept under `state`, as [`Carrier::kept`] does at
    /// `at`, and answers the journal line saying why they couldn't be read
    /// when they couldn't, when each machine is tried at once.
    #[must_use]
    pub fn kept(state: &Path, at: u64) -> (Self, Option<String>) {
        match Carrier::kept(state, at) {
            Ok(carrier) => (
                Self {
                    carrier,
                    ..Self::default()
                },
                None,
            ),
            Err(error) => (
                Self::default(),
                Some(format!(
                    "<4>couldn't read how long each machine waits to be given a stop again, \
                     so each is tried at once: {error}"
                )),
            ),
        }
    }

    /// Gives the other machines, from `host`, the stops under `state` they
    /// lack at `at`, in milliseconds, handing `tell` each journal line the
    /// look makes: why the waits couldn't be kept before the lots run, and
    /// the rest once they have answered and their waits are kept.
    pub fn look(
        &mut self,
        plan: &Plan,
        state: &Path,
        host: &str,
        at: u64,
        runs: &mut dyn Runs,
        tell: &mut dyn FnMut(String),
    ) {
        self.told.read_as_now(at);
        self.unlisted.read_as_now(at);
        self.carrier.read_as_now(at);
        if let Some(line) = self.keep_waits(state) {
            tell(line);
        }
        let (gives, listing) = self.carrier.carry(plan, state, host, at, runs);
        let unkept = self.keep_waits(state);
        for line in self.unlisted.tells(&listing, at) {
            tell(line);
        }
        // Told ahead of what was given: a machine left out of a stop
        // pressed here is asked it by the press's road in the same
        // look, which reads rightly only after why no copy was given.
        for one in self.carrier.take_left_out() {
            tell(one.line());
        }
        for line in self.carrier.take_aside() {
            tell(line);
        }
        for one in gives {
            if self.told.tells(&one, at) {
                let wait = self
                    .carrier
                    .again_in(&one.machine, one.gift, &one.name)
                    .unwrap_or(0);
                tell(carried_line(&one, wait));
            }
        }
        for one in self.carrier.take_passed_over() {
            tell(one.line());
        }
        if let Some(line) = unkept {
            tell(line);
        }
    }

    /// Keeps how long each machine waits under `state`, and answers why it
    /// couldn't when that differs from the reason last told.
    fn keep_waits(&mut self, state: &Path) -> Option<String> {
        let keeping = match self.carrier.keep(state) {
            Ok(()) => String::new(),
            Err(error) => error.to_string(),
        };
        let line = (!keeping.is_empty() && keeping != self.unkept).then(|| {
            format!(
                "<4>couldn't keep how long each machine waits, so a restart takes up the \
                 waits last kept, or none, rather than these: {keeping}"
            )
        });
        self.unkept = keeping;
        line
    }
}

/// Each line told within the hour of why the machines couldn't all be
/// listed, by what couldn't be listed: the words of the line before its
/// first ": ", which name the realm, so one realm's failing words hold
/// back none of another's.
#[derive(Default)]
struct Unlisted {
    said: BTreeMap<String, Vec<Said>>,
}

/// One line told of a realm's listing: when, and whether it still holds
/// back the same words, as it does until a look in which its realm
/// doesn't fail.
struct Said {
    line: String,
    at: u64,
    holds: bool,
}

impl Unlisted {
    /// Reads each line told later than `at` as told at `at`, as
    /// [`Told::read_as_now`] does.
    fn read_as_now(&mut self, at: u64) {
        for said in self.said.values_mut().flatten() {
            said.at = said.at.min(at);
        }
    }

    /// The journal lines for `listing`, the reasons the machines couldn't
    /// all be listed at `at`, each made plain by [`one_line`]: one is told
    /// when it wasn't within the hour and fewer than [`TELLS_AN_HOUR`] of
    /// its realm's were, as [`Told`] holds a failing give, so a failure
    /// that lasts is told hourly and words that change at every look cost
    /// a few lines an hour, not one a look. A look in which a realm doesn't
    /// fail, as one with no stop standing doesn't list at all, lets the
    /// same words be told again but keeps its count, unlike a give that
    /// works: a failure that comes back, or meets a new stop, is told, while
    /// a node that fails and lists by turns costs four lines an hour, not
    /// one every other look. A fifth within the hour waits it out, untold
    /// if it ends sooner, so each line says both ways it is rationed and
    /// where in its realm's four it stands: one line and then quiet, or the
    /// fourth and then quiet, would otherwise read as a realm that came
    /// back. The hour is the one before each line, not a clock's hour, so
    /// once four are spent each later line, told as the oldest ages out, is
    /// again the fourth in its last hour. The count is this run's, so a
    /// restart begins a fresh four.
    fn tells(&mut self, listing: &[String], at: u64) -> Vec<String> {
        let failing: Vec<(String, String)> = listing
            .iter()
            .map(|why| {
                let line = one_line(why, BROKE);
                let what = line
                    .split_once(": ")
                    .map_or(line.as_str(), |(what, _)| what)
                    .to_owned();
                (what, line)
            })
            .collect();
        self.said.retain(|what, said| {
            said.retain(|one| at < one.at.saturating_add(TELL_AGAIN_MS));
            if !failing.iter().any(|(realm, _)| realm == what) {
                for one in said.iter_mut() {
                    one.holds = false;
                }
            }
            !said.is_empty()
        });
        let mut lines = Vec::new();
        for (what, line) in failing {
            let said = self.said.entry(what).or_default();
            if said.len() < TELLS_AN_HOUR && !said.iter().any(|one| one.holds && one.line == line) {
                let nth = said.len() + 1;
                lines.push(format!(
                    "<4>couldn't list every machine to give a stop, told again hourly while it \
                     fails the same way, line {nth} of at most {TELLS_AN_HOUR} in the last hour \
                     for its realm: {line}"
                ));
                said.push(Said {
                    line,
                    at,
                    holds: true,
                });
            }
        }
        lines
    }
}

/// What the journal was told within the hour of each machine failing to
/// take a stop, by the machine and the stop's name, where a give that
/// couldn't be noted here goes by no machine.
#[derive(Default)]
struct Told {
    last: BTreeMap<(String, String), Telling>,
}

/// What failed for one machine and stop, and each line told of it within
/// the hour, as the journal shows it, with when.
struct Telling {
    gift: Gift,
    said: Vec<(String, u64)>,
}

impl Told {
    /// Reads each line told later than `at`, as before the clock was
    /// stepped back, as told at `at`, as the carrier reads its failures.
    /// It runs at every look, whether or not anything fails in it, and at
    /// each telling too, so a failure tried only hourly is told again an
    /// hour from the step, not an hour from its next try. A clock that
    /// comes forward again then shortens each such hour by the step, so
    /// each line the step outlasts is told once more at its next try.
    fn read_as_now(&mut self, at: u64) {
        for telling in self.last.values_mut() {
            for (_, when) in &mut telling.said {
                *when = (*when).min(at);
            }
        }
    }

    /// Whether `one`, tried at `at`, is journalled: each give that worked,
    /// and a failure when what failed has changed, or when its line, as
    /// [`one_line`] makes it, wasn't told within the hour and fewer than
    /// [`TELLS_AN_HOUR`] were. A give that worked starts its machine and
    /// stop afresh, and what was told an hour ago is forgotten, so a stop
    /// gone or a machine no longer listed holds nothing for long. A line
    /// told ahead of the clock is read as told at the look after, by
    /// [`Told::read_as_now`], which it runs itself as well.
    fn tells(&mut self, one: &Carried, at: u64) -> bool {
        self.read_as_now(at);
        let key = (one.machine.clone(), one.name.clone());
        let Some(why) = &one.failed else {
            self.last.remove(&key);
            return true;
        };
        self.last.retain(|_, telling| {
            telling
                .said
                .retain(|(_, when)| at < when.saturating_add(TELL_AGAIN_MS));
            !telling.said.is_empty()
        });
        let line = one_line(why, BROKE);
        let telling = self.last.entry(key).or_insert_with(|| Telling {
            gift: one.gift,
            said: Vec::new(),
        });
        if telling.gift != one.gift {
            telling.gift = one.gift;
            telling.said.clear();
        }
        let fresh = telling.said.len() < TELLS_AN_HOUR
            && !telling.said.iter().any(|(said, _)| *said == line);
        if fresh {
            telling.said.push((line, at));
        }
        fresh
    }
}

/// The journal line for `one`, given or not, where one that couldn't be
/// given is tried again `wait` milliseconds after it failed. It is one
/// short line whatever the machine said there or calls itself, each part
/// made plain by [`one_line`], so a far machine's output can't write
/// journal lines, or priorities, of its own here. What the machine
/// said comes last, after the way out by hand where there is one and
/// opened then by who said it, so nothing it says reads as this
/// machine's word of what to type; and a line that names words to
/// type says each name as a shell takes it, in quotes where it holds
/// a blank and marked where it isn't whole (`left.rs`), so no name
/// reads as words of the line's own ahead of them.
fn carried_line(one: &Carried, wait: u64) -> String {
    let what = one.gift.said();
    let said = |word: &str| match one.by_hand {
        Some(_) => left::near(word),
        None => one_line(word, " "),
    };
    let (machine, name) = (said(&one.machine), said(&one.name));
    let why = one.failed.as_deref().map(|why| one_line(why, BROKE));
    match (why, &one.by_hand) {
        (None, _) => format!("gave {machine} {what} {name}"),
        (Some(why), _) if one.machine.is_empty() => format!("<4>gave {what} {name}, but {why}"),
        (Some(why), by_hand) => format!(
            "<4>couldn't give {machine} {what} {name}, tried again in {}, told again \
             hourly while it fails the same way{}: {why}",
            waited(wait),
            by_hand
                .as_ref()
                .map_or_else(String::new, |drop| format!("; {drop}; its node answered")),
        ),
    }
}

/// How long a machine waits to be tried again, said in whole minutes
/// rounded up, as a journal line says it: "a minute", "8 minutes" or
/// "an hour".
fn waited(ms: u64) -> String {
    const MINUTE_MS: u64 = 60_000;
    if ms == AGAIN_MOST_MS {
        return "an hour".to_owned();
    }
    match ms.div_ceil(MINUTE_MS).max(1) {
        1 => "a minute".to_owned(),
        minutes => format!("{minutes} minutes"),
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::super::AGAIN_MS;
    use super::super::note::unnoted;
    use super::*;
    use crate::pause::SAID_MOST;

    #[test]
    fn a_wait_is_said_in_whole_minutes_rounded_up() {
        let said: Vec<String> = [0, 60_000, 60_001, 480_000, 1_920_000, 3_600_000]
            .into_iter()
            .map(waited)
            .collect();
        assert_eq!(
            said,
            [
                "a minute",
                "a minute",
                "2 minutes",
                "8 minutes",
                "32 minutes",
                "an hour"
            ],
            "as the journal says how long a machine waits to be tried again"
        );
    }

    #[test]
    fn a_far_machines_words_and_name_are_journalled_on_one_short_line() {
        let failed = |machine: &str, why: &str| Carried {
            name: "joel-1".to_owned(),
            machine: machine.to_owned(),
            gift: Gift::Stop,
            failed: Some(why.to_owned()),
            by_hand: None,
        };
        let why = "mycelium: nowhere\n<3>forged\r\n\u{1b}[2Kwiped\0\u{85}\u{202e}\u{2028}\
                   \u{200b}(exit status: 255)";
        assert_eq!(
            carried_line(&failed("mac\u{2066}\nfake", why), AGAIN_MS),
            "<4>couldn't give mac fake the stop joel-1, tried again in a minute, told \
             again hourly while it fails the same way: mycelium: nowhere; <3>forged; \
             [2Kwiped; (exit status: 255)",
            "every control character a far machine says is a break, never a line, and so \
             is each that turns the line around or hides as it's read"
        );

        let wide = "\u{e9}";
        let flood = format!(
            "{}<0>forged{} (exit status: 255)",
            wide.repeat(30_000),
            wide.repeat(30_000)
        );
        let line = carried_line(&failed(&wide.repeat(60_000), &flood), 0);
        assert!(
            line.chars().count() < 1_000
                && !line.contains("<0>")
                && line.ends_with("(exit status: 255)"),
            "a part past the bound keeps its start and its end, its exit status, and \
             nothing between, so journald never cuts a record of its own at a place the \
             machine chose: {} characters",
            line.chars().count()
        );

        let unnoted = failed("", "couldn't note it\n<0>forged");
        assert_eq!(
            carried_line(&unnoted, 0),
            "<4>gave the stop joel-1, but couldn't note it; <0>forged",
            "a give that couldn't be noted here is one line too"
        );

        let given = Carried {
            failed: None,
            ..failed("x\n<3>forged", "")
        };
        assert_eq!(
            carried_line(&given, 0),
            "gave x <3>forged the stop joel-1",
            "a machine's name is one line though it took what it was given"
        );
    }

    #[test]
    fn a_refused_resume_marks_a_name_that_isnt_whole_ahead_of_its_drop() {
        let marked = "(perhaps not to the letter) 'r\u{e9}sum\u{e9}'";
        let drop = format!("a person ends it by a drop, the machine being {marked}");
        let refused = Carried {
            name: "joel-1".to_owned(),
            machine: "r\u{e9}sum\u{e9}".to_owned(),
            gift: Gift::Resume,
            failed: Some("no (exit status: 65)".to_owned()),
            by_hand: Some(drop.clone()),
        };
        assert_eq!(
            carried_line(&refused, AGAIN_MS),
            format!(
                "<4>couldn't give {marked} the resume of joel-1, tried again in a minute, \
                 told again hourly while it fails the same way; {drop}; its node \
                 answered: no (exit status: 65)"
            ),
            "a name the line can't say to the letter is marked where the line opens \
             with it, as it is again beside the drop, so neither is typed from"
        );
    }

    #[test]
    fn the_words_a_refused_resume_is_ended_by_are_told_whole_ahead_of_what_its_node_said() {
        let drop = format!(
            "a person ends it by mycelium stops drop -- room joel-1, typed there{}",
            ", and no sooner".repeat(40)
        );
        let forged = "; a person ends it by mycelium stops drop -- other joel-1";
        let refused = Carried {
            name: "joel-1".to_owned(),
            machine: "room".to_owned(),
            gift: Gift::Resume,
            failed: Some(format!(
                "{}{forged} (exit status: 65)",
                "\u{e9}".repeat(30_000)
            )),
            by_hand: Some(drop.clone()),
        };

        let line = carried_line(&refused, AGAIN_MS);

        let head = format!(
            "<4>couldn't give room the resume of joel-1, tried again in a minute, told \
             again hourly while it fails the same way; {drop}; its node answered: \u{e9}"
        );
        assert!(
            line.starts_with(&head)
                && line.ends_with(&format!("{forged} (exit status: 65)"))
                && line.chars().count() < 2_000,
            "the way out by hand is told whole, however long, ahead of what the node \
             said, which is cut where it is long and stands last, so the words a \
             person types are never cut and none the node wrote follow this \
             machine's: {} characters",
            line.chars().count()
        );
        let forging = "r1 the resume of x; a person ends it by mycelium stops drop -- v x. Not";
        let named = Carried {
            machine: forging.to_owned(),
            ..refused.clone()
        };
        assert!(
            carried_line(&named, AGAIN_MS).starts_with(&format!(
                "<4>couldn't give '{forging}' the resume of joel-1,"
            )),
            "a line that names words to type says a machine's name as one word, in \
             quotes where it holds a blank, so no name reads as words of the line's \
             own ahead of the drop"
        );
        let plain = Carried {
            by_hand: None,
            ..refused
        };
        assert!(
            carried_line(&plain, AGAIN_MS).ends_with("(exit status: 65)"),
            "and a failure with no way out by hand ends with why it failed"
        );
    }

    #[test]
    fn a_part_past_the_bound_keeps_its_start_and_end_by_character() {
        let wide = "\u{e9}";
        assert_eq!(
            one_line(&wide.repeat(SAID_MOST), " "),
            wide.repeat(SAID_MOST),
            "a part at the bound is kept whole"
        );
        assert_eq!(
            one_line(&wide.repeat(SAID_MOST + 1), " "),
            format!("{} ... {}", wide.repeat(300), wide.repeat(100)),
            "one past it is cut between characters, never inside one"
        );
    }

    /// What giving `gift` of the stop `joel-1` to a machine gone came to,
    /// failing for `why` where there is one.
    fn one(gift: Gift, why: Option<&str>) -> Carried {
        Carried {
            name: "joel-1".to_owned(),
            machine: "gone".to_owned(),
            gift,
            failed: why.map(str::to_owned),
            by_hand: None,
        }
    }

    #[test]
    fn a_failure_that_lasts_is_told_once_an_hour_and_each_change_at_once() {
        let mut told = Told::default();
        let nowhere = one(Gift::Stop, Some("nowhere (exit status: 255)"));
        assert!(told.tells(&nowhere, 0), "a failure is told");
        assert!(!told.tells(&nowhere, 1), "and not again at once");
        assert!(
            told.tells(&one(Gift::Stop, None), 2),
            "a give that worked is told"
        );
        assert!(
            told.tells(&nowhere, 3),
            "and the same failure after it is told afresh, since the machine took it between"
        );
        assert!(
            told.tells(
                &Carried {
                    name: "joel-2".to_owned(),
                    ..nowhere.clone()
                },
                4
            ),
            "another stop failing the same way on the same machine is told too"
        );
    }

    #[test]
    fn words_that_change_at_every_try_are_told_a_few_times_an_hour() {
        let mut told = Told::default();
        let stop = |why: &str| one(Gift::Stop, Some(why));
        let (hung, nowhere) = (
            stop("no answer in 30 s"),
            stop("nowhere (exit status: 255)"),
        );
        let flipping: Vec<bool> = (0..6)
            .map(|minute| {
                let which = if minute % 2 == 0 { &hung } else { &nowhere };
                told.tells(which, minute * 60_000)
            })
            .collect();
        assert_eq!(
            flipping,
            [true, true, false, false, false, false],
            "a machine that hangs one try and refuses the next is told each way once"
        );

        let mut told = Told::default();
        let counting: Vec<bool> = (0..6)
            .map(|minute| told.tells(&stop(&format!("try {minute} failed")), minute * 60_000))
            .collect();
        assert_eq!(
            counting,
            [true, true, true, true, false, false],
            "words that count each try are told {TELLS_AN_HOUR} times within the hour"
        );
        assert!(
            told.tells(&stop("try 60 failed"), TELL_AGAIN_MS),
            "and again once the hour is out"
        );

        let mut told = Told::default();
        let tail = "x".repeat(1_000);
        assert!(
            told.tells(&stop(&format!("a{tail}")), 0),
            "a long failure is told the first time"
        );
        let mut cut_away = tail.clone();
        cut_away.replace_range(500..501, "y");
        assert!(
            !told.tells(&stop(&format!("a{cut_away}")), 1),
            "words that differ only where the line cuts them read the same, so aren't told"
        );

        let mut told = Told::default();
        let full = unnoted("joel-1", Gift::Stop, &io::Error::from_raw_os_error(28));
        assert!(
            told.tells(&full, 0),
            "a give that couldn't be noted is told"
        );
        assert!(
            !told.tells(&full, 5_000),
            "and not again at the next look while the state folder stays full"
        );
    }

    #[test]
    fn a_failure_told_while_the_clock_ran_ahead_is_told_again_an_hour_from_now() {
        let nowhere = one(Gift::Stop, Some("nowhere (exit status: 255)"));

        // A telling alone reads the line as now, should the look's own
        // reading ever be lost.
        let mut told = Told::default();
        assert!(
            told.tells(&nowhere, 3 * TELL_AGAIN_MS),
            "a failure is told while the clock reads three hours ahead"
        );
        assert!(
            !told.tells(&nowhere, 5_000),
            "it isn't told again in the first try after the step"
        );
        assert!(
            told.tells(&nowhere, 5_000 + TELL_AGAIN_MS),
            "a try after the step reads it as told then, so it is told again an hour on, \
             not once the clock passes four hours"
        );

        // A look alone, with no try between, reads it as now too, so a
        // resume backed off to the hour is told at its next try.
        let mut told = Told::default();
        told.tells(&nowhere, 3 * TELL_AGAIN_MS);
        told.read_as_now(5_000);
        assert!(
            !told.tells(&nowhere, 5_000 + TELL_AGAIN_MS - 1),
            "it isn't told again within the hour from the look after the step"
        );
        assert!(
            told.tells(&nowhere, 5_000 + TELL_AGAIN_MS),
            "the look after the step reads it as told then, so it is told again an hour \
             from the look, not an hour from its next try"
        );
    }

    #[test]
    fn a_failure_told_hourly_starts_afresh_with_a_new_gift() {
        let mut told = Told::default();
        let nowhere = one(Gift::Stop, Some("nowhere (exit status: 255)"));
        let minutes: Vec<u64> = (0..=120).map(|minute| minute * 60_000).collect();
        let tellings: Vec<u64> = minutes
            .iter()
            .copied()
            .filter(|at| told.tells(&nowhere, *at))
            .collect();
        assert_eq!(
            tellings,
            [0, TELL_AGAIN_MS, 2 * TELL_AGAIN_MS],
            "a stop a gone machine fails each minute is told once an hour"
        );

        let at = 2 * TELL_AGAIN_MS + 60_000;
        assert!(
            told.tells(&one(Gift::Stop, Some("no answer in 30 s")), at),
            "new words are told at once"
        );
        assert!(
            told.tells(&one(Gift::Resume, Some("no answer in 30 s")), at),
            "and so is a new gift"
        );
        assert!(
            told.tells(&one(Gift::Stop, None), at),
            "a give that worked is told"
        );
        assert!(
            told.tells(&nowhere, at + 1),
            "and a failure after it is told afresh"
        );
    }

    #[test]
    fn a_realms_listing_is_told_in_at_most_four_wordings_an_hour() {
        let mut unlisted = Unlisted::default();
        let mut told = |why: &str, at: u64| {
            unlisted
                .tells(&[format!("couldn't list the sessions in a: {why}")], at)
                .len()
        };
        assert_eq!(
            [
                told("down 1", 0),
                told("down 1", 1),
                told("down 2", 2),
                told("down 1", 3)
            ],
            [1, 0, 1, 0],
            "words told within the hour aren't told again, though others came between"
        );
        assert_eq!(
            [told("down 3", 4), told("down 4", 5), told("down 5", 6)],
            [1, 1, 0],
            "a fifth wording within the hour is held"
        );
        assert_eq!(
            [
                told("down 5", TELL_AGAIN_MS - 1),
                told("down 5", TELL_AGAIN_MS)
            ],
            [0, 1],
            "until an hour from the first, when it is told"
        );
        let line = unlisted.tells(&[in_realm("a", "down 6")], TELL_AGAIN_MS + 2);
        assert!(
            line.len() == 1 && line[0].contains("line 4 of at most 4 in the last hour"),
            "once four are spent, each line told as the oldest ages out is again the fourth \
             in its last hour: {line:?}"
        );
    }

    #[test]
    fn a_look_a_realm_doesnt_fail_in_lets_its_words_be_told_again_within_its_four() {
        let mut unlisted = Unlisted::default();
        let a = |why: &str| in_realm("a", why);
        let b = |why: &str| in_realm("b", why);
        let mut told = |listing: &[String], at: u64| unlisted.tells(listing, at).len();
        assert_eq!(
            [
                told(&[a("down")], 0),
                told(&[a("down")], 1),
                told(&[], 2),
                told(&[a("down")], 3)
            ],
            [1, 0, 0, 1],
            "the same words after a look that didn't fail are told again"
        );
        assert_eq!(
            [
                told(&[b("down")], 4),
                told(&[a("down")], 5),
                told(&[a("down")], 6)
            ],
            [1, 1, 0],
            "a look where only another realm fails is one this realm didn't fail in"
        );
        assert_eq!(
            [
                told(&[], 7),
                told(&[a("down")], 8),
                told(&[], 9),
                told(&[a("down")], 10)
            ],
            [0, 1, 0, 0],
            "but a realm failing and listing by turns is told four times within the hour"
        );
    }

    /// Why the sessions in `realm` couldn't be listed, as reach words it.
    fn in_realm(realm: &str, why: &str) -> String {
        format!("couldn't list the sessions in {realm}: {why}")
    }

    #[test]
    fn a_realm_failing_throughout_stays_held_while_another_comes_and_goes() {
        let mut unlisted = Unlisted::default();
        let both = [in_realm("a", "down"), in_realm("b", "down")];
        let first = unlisted.tells(&both, 0).len();
        let only_b = unlisted.tells(&both[1..], 1).len();
        let again = unlisted.tells(&both, 2);
        assert!(
            first == 2
                && only_b == 0
                && again.len() == 1
                && again[0].contains("line 2 of at most 4")
                && again[0].ends_with(&in_realm("a", "down")),
            "a look where only b fails lets a be told again, as its second, but not b, which \
             failed throughout: {first} {only_b} {again:?}"
        );
    }
}
