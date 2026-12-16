//! The journal lines `pineapple serve` makes of what each tend did, and
//! how a failure that lasts is rationed in them: a resume that couldn't
//! finish is tried again each minute, or hourly at the least where only
//! machines out of reach are left, and agents' starts that couldn't be
//! refused are asked again each minute, so either told at each try would
//! cost the journal sixty lines an hour for one cause. A tend that fails
//! whole, and looks passed over for minutes on end, are told the same
//! way, and their end once, as is the end of anything a stop standing
//! couldn't hold. It hands its lines
//! to the caller and takes its clock from it, so a case can step the
//! clock between two tends and see what each says.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use super::standing::{
    TIMERS, each_look, ends_with_the_stops_read, held_again, outlasts_its_stop, starts_of,
    told_beside, unlooked,
};
use super::told::recordless;
use super::{
    Minding, Plan, Runs, Tended, named, one_line, refused_afresh, refused_again, said, tend_minding,
};

/// How long a failure that lasts goes untold once told, in milliseconds:
/// an hour, so a machine gone that still lacks a standing stop, tried
/// each minute, costs the journal a line an hour rather than sixty, as
/// 38 gone cloud rooms cost it 38 lines a minute on 5 Dec.
pub(super) const TELL_AGAIN_MS: u64 = 3_600_000;

/// How many ways of failing one failing thing are told within an hour,
/// as one machine in one realm and stop, one realm's listing, or one
/// stop's resume, so words that change at every try, a count or a time
/// among them, or that flip between a hang and a refusal, cost a few
/// lines an hour, not one a try.
pub(super) const TELLS_AN_HOUR: usize = 4;

/// What the journal was told of each tend, as the daemon holds it from
/// one look to the next: each stop's failing resume by its id, each thing
/// a standing stop couldn't hold by what it is of, a realm's starts
/// among them, and each realm whose starts keep being let go, with
/// when they were last refused again, as each timer the stop had noted
/// that a look found running, with when it last was. So one
/// stop's or one realm's failing words hold back none of another's, and
/// one realm failing in two ways spends one ration. It holds too a tend
/// that fails whole, since when each look has been passed over, and
/// when each stop whose record can't be written last had its starts
/// asked, and what each resumed stop's undo left where its record
/// couldn't be written. And from the look that kept a pause afresh,
/// under which no record says a press refused agents' starts, it
/// holds the realms a look has refused since, for as long as any
/// stop of the last look's stands.
#[derive(Default)]
pub struct Tending {
    stood: Vec<String>,
    resuming: BTreeMap<String, Hourly>,
    unheld: BTreeMap<String, Lasting>,
    refused: BTreeMap<String, u64>,
    afresh: Option<BTreeSet<String>>,
    undone: BTreeMap<String, Hourly>,
    found_running: BTreeMap<String, u64>,
    calm: Option<Calm>,
    starting: Lasting,
    failing: Lasting,
    passed: Option<Passed>,
    unlooked: Lasting,
    minded: Minding,
}

/// Looks on end that held agents' timers and found none the stop had
/// noted running: when they began, at the last look that stopped one or
/// the first after a break, and the last of them.
#[derive(Clone, Copy)]
struct Calm {
    since: u64,
    last: u64,
}

/// Looks passed over on end: when the first was, and the last.
#[derive(Clone, Copy)]
struct Passed {
    since: u64,
    last: u64,
}

/// How long looks may be passed over, the pause folder held by a stop
/// or a resume under way, before Joel is told, in milliseconds: some
/// minutes. A stop or a resume holds it through its asks, some seconds
/// for each machine that doesn't answer, so beside one that hangs or
/// was itself paused, one that waits out dozens of machines is told.
const PASSED_OVER_MS: u64 = 5 * 60_000;

/// The longest between two looks passed over on end that is counted,
/// in milliseconds: looks come seconds apart, so more than a minute
/// between two is the clock stepped forward, the machine asleep or the
/// daemon stalled, and is left out of the count, which a daemon looking
/// less often than that would never fill.
const PASSED_GAP_MS: u64 = 60_000;

/// What Joel is told of looks passed over that long, in words that hold
/// at each telling.
const UNLOOKED: &str = "<4>what a stop paused has gone unlooked at for five minutes or more: \
                        its lock is held, paused/.lock in pineapple's state folder, as by a \
                        stop or a resume that hangs, so while a stop-all stands nothing \
                        agents start is paused and nothing it paused that has since come \
                        loose is paused again, a resume said meanwhile ends it here but \
                        leaves what it paused, and the stop on each machine it reached, as \
                        they are until the lock is let go, and a new stop-all, where none \
                        stands, waits on the same lock";

/// What is said once looks are no longer passed over.
const LOOKED: &str = "what a stop paused is no longer passed over";

/// What is said once a tend that failed whole looks again.
const TENDED: &str = "what a stop paused is tended again";

/// How long after a realm's starts were refused again another refusal of
/// them reads as something that keeps letting them go, in milliseconds:
/// some minutes, so that two stops standing, each asking in its own
/// minute, read as one stop's asks do. A timer the stop had noted,
/// found running and stopped, reads the same way where it is found so
/// again that soon, and looks must find none so for longer than this on
/// end before that is said to have ended.
const LET_GO_MS: u64 = 5 * 60_000;

/// What is said of timers the stop had noted that a look found running
/// and stopped: no more than the look knows, since one the stop noted
/// and systemd wouldn't stop is found so too, with nothing having
/// started it again.
const FOUND_RUNNING: &str = "stopped agents' timers the stop had noted, found running";

/// What is said once timers something was starting are found so no more.
const STAY_STOPPED: &str = "agents' timers the stop had noted are no longer found running";

impl Tending {
    /// Tends what a stop paused on `host` at `at`, in milliseconds, as
    /// [`super::tend`] does, and answers the journal lines for how it went.
    pub fn tend(
        &mut self,
        plan: &Plan,
        state: &Path,
        host: &str,
        at: u64,
        runs: &mut dyn Runs,
    ) -> Vec<String> {
        let tended = tend_minding(plan, state, host, (at, &mut self.minded), runs);
        self.told(&tended, at)
    }

    /// The journal lines for how a tend at `at`, in milliseconds, went:
    /// what [`Tending::lines`] says of one that looked, and of one that
    /// failed whole, why, on one line and told as [`Hourly`] rations it,
    /// since a pause folder that can't be opened fails every look the
    /// same way. One that failed wasn't passed over, whoever holds the
    /// folder, so it ends the looks passed over as one that looked does;
    /// where that is said and its own line is held back, the one line
    /// says both, so the journal's last word isn't that all is well,
    /// and counts as the failure told, so its end is said. It says the
    /// failure's line is held back by a ration of its own, which holds
    /// whether the same words were told within the hour or the hour's
    /// lines are spent on others, and isn't read as the ration of looks
    /// passed over where the line says that one is spent.
    fn told(&mut self, tended: &io::Result<Tended>, at: u64) -> Vec<String> {
        match tended {
            Ok(tended) => self.lines(tended, at),
            Err(why) => {
                self.stepped(at);
                let why = one_line(&why.to_string(), "; ");
                let over = self.looked(at);
                let line = format!("<4>couldn't tend what a stop paused: {why}");
                match (over, self.failing.tells(line, at)) {
                    (Some(over), None) => {
                        self.failing.told = true;
                        let over = over.strip_prefix("<4>").unwrap_or(&over);
                        vec![format!(
                            "<4>{over}, but tending what a stop paused fails, the line \
                             for that held back by a ration of its own: {why}"
                        )]
                    }
                    (over, told) => over.into_iter().chain(told).collect(),
                }
            }
        }
    }

    /// Ends the looks passed over at `at`, and answers what is said of
    /// that where Joel was told of them.
    fn looked(&mut self, at: u64) -> Option<String> {
        self.passed = None;
        self.unlooked.ends(LOOKED, "looks passed over", at)
    }

    /// Reads when a realm's starts were last refused again, or a timer
    /// last found running, as `at` where it is held as later, as
    /// [`Hourly::forgets`] reads a line. It is done at every look,
    /// one passed over or failing whole among them, so a clock stepped
    /// back keeps either within [`LET_GO_MS`] for that long from the
    /// first look after the step at most, where it would otherwise
    /// read as let go or started minutes before until the clock passed
    /// when it was. A clock put right after it reads as one stepped
    /// forward, which forgets both where that puts it more than
    /// [`LET_GO_MS`] past what is held, so what comes next is then
    /// told plainly where a clock that never stepped would have told
    /// the warning.
    fn stepped(&mut self, at: u64) {
        let timers = self.found_running.values_mut();
        for last in self.refused.values_mut().chain(timers) {
            *last = (*last).min(at);
        }
    }

    /// The journal lines for what a tend at `at`, in milliseconds, did:
    /// the work it froze, each stop whose pause it kept afresh, the
    /// timers a stop had noted that it found
    /// running, the starts it refused again, what it couldn't
    /// hold, and how each machine took each stop's resume. A resume that
    /// finished and starts refused are told each time, and an undo
    /// taken though no resume of its stop was read says so first, as
    /// a warning, unless a machine's part of its line says the
    /// record is gone (src/pause/told.rs); a failure of
    /// either is told as [`Hourly`] rations it, saying so, and so are
    /// starts refused again within [`LET_GO_MS`] of the last time, which
    /// something keeps letting go. A stop's resume starts over once it
    /// finishes, starts let go once that long passes without them, and
    /// what couldn't be held, with what was told of timers found
    /// running, once none of the last look's stops still
    /// stands, so the same failure after any of those, a new stop's
    /// among them, is told at once, but for a stop's own record
    /// unread, what a stop paused unread and what couldn't be kept
    /// afresh, each of which [`outlasts_its_stop`]. The first has
    /// its end said at the
    /// first look whose read of the stops leaves none unread, whether
    /// that finds the stop standing or resumed, and never at one that
    /// only didn't come to it, its pause unread in turn or taken
    /// away; the second at the first look that lists the pauses whole
    /// and reads each, whatever of the stops went unread; the third
    /// at the first look that tells neither of those, leaves unread
    /// no record told so or minded with nothing kept, named by a
    /// line at that look or not, and fails to keep none afresh; and the
    /// lines of the last hour of each still count after;
    /// while one of them stands, another
    /// said or resumed beside it changes nothing of what was told, so
    /// its end is still said. A stop found standing, as after a look
    /// that took it for resumed, has what was told of its resume ended
    /// as [`Hourly::ended`] ends it: the same words are told when its
    /// resume comes, and its lines of the last hour still count, so the
    /// resume of a stop whose record is whole and torn by turns is told
    /// four times an hour, not at every other look, and once those are spent one
    /// that can't finish goes untold, a real one too, until the oldest
    /// is an hour old; one that finishes is told as any is. That
    /// holds for this line alone: the look that took such a stop for
    /// resumed found none standing, so what else is told of it starts
    /// over there as above. What couldn't be held and isn't
    /// among what fails has ended, starts once they are listed and work
    /// at any look, as each look holds it, though never at a look
    /// [`unlooked`] says looked at none of it. Its
    /// end is said where it was told, as [`held_again`] and
    /// [`Lasting::ends`] word it, since quiet after a warning reads the
    /// same whether the stop holds or the line is rationed: the same
    /// words are told if it comes back, but its lines of the last hour
    /// still count, so a node that fails and answers by turns costs
    /// four lines an hour and their ends, not one every other minute.
    /// Starts told as refused again, plainly or as that warning, start
    /// their failing over, since a failure after would otherwise leave
    /// the journal's last word on them that they are refused; that line
    /// is their end, and where the warning is held back their end is
    /// said as any other's. A look passed over says nothing of what
    /// stands,
    /// so it changes nothing of those but a time held ahead of the
    /// clock, read as [`Tending::stepped`] reads it at every look;
    /// looks passed over for
    /// [`PASSED_OVER_MS`] on end are told, hourly while they are, counted
    /// from the step where the clock steps back past the first of
    /// them, and leaving out the
    /// time between two more than [`PASSED_GAP_MS`] apart. A tend that
    /// failed whole and was told is said over at the first look after
    /// that looked, and looks passed over that were told at the first
    /// that wasn't, each as [`Lasting::ends`] words it. An end that
    /// tells of another thing failing still, as [`told_beside`] names
    /// it, counts as that told, so its end is said in turn.
    pub fn lines(&mut self, tended: &Tended, at: u64) -> Vec<String> {
        self.stepped(at);
        if tended.skipped {
            return self.passed_over(at).into_iter().collect();
        }
        let mut lines = Vec::new();
        lines.extend(self.looked(at));
        lines.extend(self.failing.ends(TENDED, "its failing", at));
        lines.extend(paused(tended));
        // A stop whose record went unread may stand, so it keeps what
        // was told as one standing does, and is taken for one in
        // nothing else here.
        let stops = || tended.stood.iter().chain(&tended.unread);
        if !stops().any(|stop| self.stood.contains(stop)) {
            self.unheld.retain(|what, _| outlasts_its_stop(what));
            self.undone.clear();
            self.refused.clear();
            self.afresh = None;
            self.found_running.clear();
            self.starting = Lasting::default();
        }
        self.stood = stops().cloned().collect();
        // No record says a press refused agents' starts under a pause
        // a look kept afresh, so what a look refuses from then on is
        // minded while a stop of the last look's stands.
        if !tended.afresh.is_empty() {
            self.afresh.get_or_insert_with(BTreeSet::new);
        }
        // A stop found standing isn't being resumed: what was told of an
        // undo at a look that took it for resumed has ended, as what
        // was minded of that undo has, so its resume is told when it
        // comes, the hour's lines still counting.
        for stop in &tended.stood {
            if let Some(told) = self.resuming.get_mut(stop) {
                told.ended(at);
            }
        }
        lines.extend(self.tells_found(tended, at));
        let fails = |what: &str| tended.unheld.iter().any(|one| one.what == what);
        let (mut over, mut beside) = (Vec::new(), Vec::new());
        self.unheld.retain(|what, told| {
            let looked_at = (tended.asked_starts || each_look(what)) && !unlooked(what, fails);
            let unread_still = tended.left_unread && ends_with_the_stops_read(what);
            if !looked_at || fails(what) || unread_still {
                return true;
            }
            let Some(held) = held_again(what, fails) else {
                return false;
            };
            let ended = told.ends(&held, "that failing", at);
            beside.extend(ended.iter().filter_map(|_| told_beside(what, fails)));
            over.extend(ended.map(|line| (what.clone(), line)));
            told.counts()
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
            lines.extend(self.first_refused(&first));
        }
        for realm in &first {
            self.unheld.remove(&starts_of(realm));
            over.retain(|(what, _)| *what != starts_of(realm));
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
                over.retain(|(what, _)| *what != starts_of(&realm));
            }
            lines.extend(told);
        }
        lines.extend(over.into_iter().map(|(_, line)| line));
        for realm in &tended.refused {
            self.refused.insert(realm.clone(), at);
            if let Some(since) = &mut self.afresh {
                since.insert(realm.clone());
            }
        }
        for unheld in &tended.unheld {
            let told = self.unheld.entry(unheld.what.clone()).or_default();
            lines.extend(told.tells(format!("<4>{}", unheld.why), at));
        }
        for other in beside {
            self.unheld.entry(other.to_owned()).or_default().told = true;
        }
        lines.extend(self.resumes(tended, at));
        lines
    }

    /// What is said of the realms in `first`, whose starts a look
    /// refused that none had within [`LET_GO_MS`]: that they were
    /// refused again, but for a realm no look has refused since one
    /// kept a pause afresh, while that is minded.
    fn first_refused(&self, first: &[String]) -> Vec<String> {
        let Some(since) = &self.afresh else {
            return vec![refused_again(first)];
        };
        let (again, afresh): (Vec<String>, Vec<String>) = first
            .iter()
            .cloned()
            .partition(|realm| since.contains(realm));
        let mut lines = Vec::new();
        if !afresh.is_empty() {
            lines.push(refused_afresh(&afresh));
        }
        if !again.is_empty() {
            lines.push(refused_again(&again));
        }
        lines
    }

    /// What is told at `at` of how each machine took each stop's
    /// resume, as [`Tending::lines`] has it.
    fn resumes(&mut self, tended: &Tended, at: u64) -> Vec<String> {
        let mut lines = Vec::new();
        for (stop, took) in &tended.took {
            let line = said("resuming", took, None);
            let whole = took.iter().all(|one| one.failed.is_empty());
            // A step left is a warning, as each other line of
            // something not done is, and so is an undo no resume
            // asked, which says so.
            let line = if tended.recordless.contains(stop) {
                format!("<4>{}", recordless(stop, took, line))
            } else if whole {
                line
            } else {
                format!("<4>{line}")
            };
            if whole {
                self.resuming.remove(stop);
                lines.push(line);
            } else {
                let told = self.resuming.entry(stop.clone()).or_default();
                lines.extend(told.tells(line, at));
            }
        }
        lines
    }

    /// What is told of a look passed over at `at`, as [`Tending::lines`]
    /// counts those on end.
    fn passed_over(&mut self, at: u64) -> Option<String> {
        let since = match self.passed {
            Some(Passed { since, last }) if at.saturating_sub(last) > PASSED_GAP_MS => {
                since.saturating_add(at - last)
            }
            Some(Passed { since, .. }) => since.min(at),
            None => at,
        };
        self.passed = Some(Passed { since, last: at });
        if at - since >= PASSED_OVER_MS {
            return self.unlooked.tells(UNLOOKED.to_owned(), at);
        }
        None
    }

    /// The lines for agents' timers the stop had noted that this look
    /// found running and stopped: a plain one for those not found so
    /// within [`LET_GO_MS`], as a switch starts each timer once, and
    /// for those that were a warning rationed hourly, since something
    /// is starting them and each look would otherwise tell it. That
    /// warning's end is said where it was told, once looks on end have
    /// held agents' timers for longer than that time and found none
    /// running. A look that couldn't list them, note them or stop them
    /// starts those looks over, as does more than [`PASSED_GAP_MS`]
    /// without one or a clock stepped back, since a timer started
    /// every few seconds is found stopped by most looks and one such
    /// look after minutes unwatched shows nothing. Looks that come
    /// further apart than that therefore never say the end, and looks
    /// further apart than [`LET_GO_MS`] tell no warning either, only
    /// the plain line at each that finds one running; the daemon
    /// looks early at each ask it answers, so its pace alone doesn't
    /// set how far apart they come.
    fn tells_found(&mut self, tended: &Tended, at: u64) -> Vec<String> {
        self.found_running
            .retain(|_, last| at.saturating_sub(*last) <= LET_GO_MS);
        let fails = |what: &str| tended.unheld.iter().any(|one| one.what == what);
        let held = !fails(TIMERS) && !unlooked(TIMERS, fails);
        let on_end = |calm: &Calm| at >= calm.last && at - calm.last <= PASSED_GAP_MS;
        let calm = self.calm.filter(on_end);
        let since = calm
            .filter(|_| tended.found_running.is_empty())
            .map_or(at, |calm| calm.since);
        self.calm = held.then_some(Calm { since, last: at });
        let mut lines = Vec::new();
        if held && at - since > LET_GO_MS {
            lines.extend(self.starting.ends(STAY_STOPPED, "their starting", at));
        }
        let (again, first): (Vec<String>, Vec<String>) = tended
            .found_running
            .iter()
            .cloned()
            .partition(|timer| self.found_running.contains_key(timer));
        if !first.is_empty() {
            lines.push(format!("{FOUND_RUNNING}: {}", named(&first)));
        }
        if !again.is_empty() {
            let line = format!(
                "<4>{FOUND_RUNNING}, as within the five minutes before: {}; something is \
                 starting what the stop stops, so a timer may fire between looks",
                named(&again)
            );
            lines.extend(self.starting.tells(line, at));
        }
        for timer in &tended.found_running {
            self.found_running.insert(timer.clone(), at);
        }
        lines
    }
}

/// What is said of the work and timers a look paused: those started
/// since the stop, and apart from them those a stop couldn't list when
/// it was said, which may have run then; told as of one of them where
/// more than one stop stands, since the look doesn't say which. Ahead
/// of them, as a warning each time, what the look says of each stop
/// whose pause it kept afresh (src/pause/afresh.rs).
fn paused(tended: &Tended) -> Vec<String> {
    let told = |what: &str, units: &[String]| {
        (!units.is_empty()).then(|| format!("paused agents' work {what}: {}", named(units)))
    };
    let since = told("started since", &tended.froze);
    let which = if tended.stood.len() > 1 { "a" } else { "the" };
    let unlisted = format!("{which} stop couldn't list, or started since");
    let missed = told(&unlisted, &tended.missed);
    let afresh = tended.afresh.iter().map(|kept| format!("<4>{kept}"));
    afresh.chain(since).chain(missed).collect()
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

    /// Whether any line of the last hour still counts against what
    /// comes back, as of the look that last ended it.
    fn counts(&self) -> bool {
        !self.said.said.is_empty()
    }

    /// `over`, where any of it was told since it last ended, as it ends
    /// at `at`: the same words are told if it comes back, though its
    /// lines of the last hour still count. Where those are spent, `over`
    /// says so of `what` it is the end of, since the journal's last word
    /// would otherwise be that it ended while it came back untold.
    fn ends(&mut self, over: &str, what: &str, at: u64) -> Option<String> {
        self.said.ended(at);
        if !std::mem::take(&mut self.told) {
            return None;
        }
        Some(if self.said.spent() {
            spent_said(over, what)
        } else {
            over.to_owned()
        })
    }
}

/// `over`, a line saying that `what` ended, saying besides that the
/// hour's lines of it are spent: the one place that says so, for
/// what is tended here and for the carrier's note (carry/look.rs).
/// It is said as a warning, though `over` alone is none: it is the
/// one line that says more of `what` goes untold, and the lines
/// before it needn't say which of the hour's each was.
pub(super) fn spent_said(over: &str, what: &str) -> String {
    format!(
        "<4>{over}, though the hour's {TELLS_AN_HOUR} lines of {what} are spent, so \
         more of it goes untold until the oldest of them is an hour old"
    )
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

    /// Whether the hour's lines are all told, as of the last look, so
    /// the next goes untold whatever its words.
    fn spent(&self) -> bool {
        self.said.len() >= TELLS_AN_HOUR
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
    /// ended at `at`, forgetting each line an hour old; those left
    /// still count against what comes back, as the carrier counts a
    /// realm that fails and lists by turns (carry/look.rs).
    fn ended(&mut self, at: u64) {
        self.forgets(at);
        for said in &mut self.said {
            said.holds = false;
        }
    }
}

#[cfg(test)]
mod tests;
