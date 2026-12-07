//! The journal lines `pineapple serve` makes of what each tend did, and
//! how a failure that lasts is rationed in them: a resume that couldn't
//! finish is tried again each minute, and agents' starts that couldn't be
//! refused are asked again each minute, so either told at each try would
//! cost the journal sixty lines an hour for one cause. A tend that fails
//! whole, and looks passed over for minutes on end, are told the same
//! way, and their end once. It hands its lines
//! to the caller and takes its clock from it, so a case can step the
//! clock between two tends and see what each says.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use super::standing::{each_look, starts_of};
use super::{Plan, Runs, Tended, refused_again, said, tend};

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
/// one realm failing in two ways spends one ration. It holds too a tend
/// that fails whole, and since when each look has been passed over.
#[derive(Default)]
pub struct Tending {
    stood: Vec<String>,
    resuming: BTreeMap<String, Hourly>,
    unheld: BTreeMap<String, Hourly>,
    refused: BTreeMap<String, u64>,
    undone: BTreeMap<String, Hourly>,
    failing: Lasting,
    passed: Option<u64>,
    unlooked: Lasting,
}

/// How long looks may be passed over, the pause folder held by a stop
/// or a resume under way, before Joel is told, in milliseconds: some
/// minutes, which is longer than either holds it for all its asks, so
/// only one that hangs or was itself paused is told.
const PASSED_OVER_MS: u64 = 5 * 60_000;

/// What Joel is told of looks passed over that long.
const UNLOOKED: &str = "<4>what a stop paused has gone unlooked at for five minutes: something \
                        else holds the pause folder, so while a stop stands nothing agents \
                        start is paused, and no resume is finished";

/// How long after a realm's starts were refused again another refusal of
/// them reads as something that keeps letting them go, in milliseconds:
/// some minutes, so that two stops standing, each asking in its own
/// minute, read as one stop's asks do.
const LET_GO_MS: u64 = 5 * 60_000;

impl Tending {
    /// Tends what a stop paused on `host` at `at`, in milliseconds, as
    /// [`tend`] does, and answers the journal lines for how it went.
    pub fn tend(
        &mut self,
        plan: &Plan,
        state: &Path,
        host: &str,
        at: u64,
        runs: &mut dyn Runs,
    ) -> Vec<String> {
        self.told(&tend(plan, state, host, at, runs), at)
    }

    /// The journal lines for how a tend at `at`, in milliseconds, went:
    /// what [`Tending::lines`] says of one that looked, and of one that
    /// failed whole, why, told as [`Hourly`] rations it, since a pause
    /// folder that can't be opened fails every look the same way.
    fn told(&mut self, tended: &io::Result<Tended>, at: u64) -> Vec<String> {
        match tended {
            Ok(tended) => self.lines(tended, at),
            Err(why) => {
                let line = format!("<4>couldn't tend what a stop paused: {why}");
                self.failing.tells(line, at).into_iter().collect()
            }
        }
    }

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
    /// so it changes nothing of those; looks passed over for
    /// [`PASSED_OVER_MS`] on end are told, hourly while they are, counted
    /// from the step where the clock steps back. A tend that failed
    /// whole and was told, and looks passed over that were, are each
    /// said over at the first look after that looked.
    pub fn lines(&mut self, tended: &Tended, at: u64) -> Vec<String> {
        let mut lines = Vec::new();
        if tended.skipped {
            let since = self.passed.map_or(at, |since| since.min(at));
            self.passed = Some(since);
            if at - since >= PASSED_OVER_MS {
                lines.extend(self.unlooked.tells(UNLOOKED.to_owned(), at));
            }
            return lines;
        }
        self.passed = None;
        if self.unlooked.ends(at) {
            lines.push("what a stop paused is looked at again".to_owned());
        }
        if self.failing.ends(at) {
            lines.push("what a stop paused is tended again".to_owned());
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

/// One thing told while it lasts, as [`Hourly`] rations it, and whether
/// any of it was told since it last ended, so its end is said only
/// where Joel was told it began.
#[derive(Default)]
struct Lasting {
    said: Hourly,
    told: bool,
}

impl Lasting {
    /// `line` as the journal is told it at `at`, or none while it is
    /// held back.
    fn tells(&mut self, line: String, at: u64) -> Option<String> {
        let told = self.said.tells(line, at);
        self.told |= told.is_some();
        told
    }

    /// Whether any of it was told since it last ended, as it ends at
    /// `at`: the same words are told if it comes back, though its lines
    /// of the last hour still count.
    fn ends(&mut self, at: u64) -> bool {
        self.said.ended(at);
        std::mem::take(&mut self.told)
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
mod tests;
