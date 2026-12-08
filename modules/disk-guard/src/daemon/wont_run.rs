//! What the status tells of the commands the guard won't run, a keep's
//! hold judged again whenever the keeps change.

use super::Guard;
use super::surveying::held_at;
use crate::survey::{NO_KEEP_NOW, says_a_keep};
use std::collections::BTreeMap;
use std::fs;

/// What the status last told of the commands a keep was said to hold,
/// and what it was told from: the keeps file as it was and what the
/// memory said of each. A status is made three times a step, a step
/// every few seconds, and a kept folder may lie on a mount that has
/// stopped answering, so the keeps are read and a command's folder
/// resolved only when the keeps or what the memory says of it has
/// changed, or a minute on from a judgement that couldn't be made,
/// and longer each time it can't.
pub(super) struct Judged {
    stamp: Option<crate::keeps::Stamp>,
    commands: BTreeMap<String, Last>,
}

/// What was told of one command, and what the memory said of it then.
struct Last {
    said: String,
    told: String,
    /// Set when its keep's hold couldn't be judged: the keeps wouldn't
    /// read or its folder wouldn't resolve, so what's told of it is
    /// the memory's word and no answer.
    unjudged: Option<Unjudged>,
}

/// When a judgement couldn't be made, in wall seconds: the step it was
/// tried at, the step its span counts from, once there is one, and how
/// long it stands from then. That step is the first after the try, or
/// a later one that found the clock before it.
struct Unjudged {
    tried: f64,
    next: Option<f64>,
    span: f64,
}

/// How long a judgement that couldn't be made stands at first, in
/// seconds. The keeps or a folder that wouldn't read may read a moment
/// on, with neither the keeps file nor the memory changed, and what
/// was told then stood until the next survey, hours on.
const UNJUDGED_STANDS: f64 = 60.0;

/// The longest it stands, each try in a row that fails standing twice
/// as long as the last: a folder on a mount that fails only by timing
/// out stalls the step that tries it, so it is tried less and less.
const UNJUDGED_LONGEST: f64 = 1800.0;

impl Unjudged {
    /// Whether what couldn't be judged still stands at `now`: through
    /// the step that tried, and its span from the first step after it.
    /// Counted from the step that tried, a folder on a mount that takes
    /// a minute to fail was tried again at every step, each stalled as
    /// long, its own start being a minute gone by its end. A clock
    /// set back counts the span from the step that finds it so: a time
    /// before the span began read as the span waited out, so the folder
    /// was tried at once and a try that failed stood twice as long.
    fn stands(&mut self, now: f64) -> bool {
        if now.to_bits() == self.tried.to_bits() {
            return true;
        }
        let next = self.next.get_or_insert(now);
        *next = next.min(now);
        (0.0..self.span).contains(&(now - *next))
    }
}

impl Guard {
    /// What the status tells of each command that won't run: what the
    /// memory last said of it, which only a survey changes, but for a
    /// command a keep held, whose keeps are judged as they are now. A
    /// person lets a keep go between surveys, hours apart on a disk at
    /// rest, and the status went on naming it; so one held no longer
    /// says that, and that it waits for its survey, and one another
    /// keep holds still names that one. With no keep said to hold a
    /// command nothing is read at all, and the keeps are read once for
    /// the commands judged now, the others told as they last were.
    pub(super) fn wont_run(&self, now: f64) -> BTreeMap<String, String> {
        let said = &self.memory.unrun_why;
        if !said.values().any(|why| says_a_keep(why)) {
            return said.clone();
        }
        let stamp = crate::keeps::stamp(self.state());
        let mut last = self.told_wont_run.borrow_mut();
        let mut before = match last.take() {
            Some(last) if last.stamp == stamp => last.commands,
            _ => BTreeMap::new(),
        };
        let mut keeps = None;
        let mut commands = BTreeMap::new();
        for (name, why) in said.iter().filter(|(_, why)| says_a_keep(why)) {
            // How long a try that fails now stands: twice the last's,
            // when it follows one that failed on the same keeps and the
            // same reason, its span waited out.
            let mut span = UNJUDGED_STANDS;
            if let Some(mut was) = before.remove(name).filter(|was| was.said == *why) {
                let waited = was
                    .unjudged
                    .as_mut()
                    .and_then(|unjudged| (!unjudged.stands(now)).then_some(unjudged.span));
                let Some(waited) = waited else {
                    commands.insert(name.clone(), was);
                    continue;
                };
                span = (waited * 2.0).min(UNJUDGED_LONGEST);
            }
            let keeps = keeps.get_or_insert_with(|| {
                crate::keeps::load(self.state())
                    .map(|keeps| crate::keeps::with_declared(keeps, &self.config.keep, 0.0))
                    .ok()
            });
            let held = self.held_now(keeps.as_ref(), name);
            let unjudged = held.is_none().then_some(Unjudged {
                tried: now,
                next: None,
                span,
            });
            let told = Last {
                said: why.clone(),
                told: held.unwrap_or_else(|| why.clone()),
                unjudged,
            };
            commands.insert(name.clone(), told);
        }
        let tell = |(name, why): (&String, &String)| {
            let told = commands.get(name).map_or(why, |told| &told.told);
            (name.clone(), told.clone())
        };
        let told = said.iter().map(tell).collect();
        *last = Some(Judged { stamp, commands });
        told
    }

    /// Drops what the status last judged, as each survey that says why
    /// a command is unoffered does: it has just judged the keeps against
    /// the folders as they resolve now, and one that finds a hold the
    /// memory has already changes neither the memory nor the keeps, so
    /// what was told from folders as they resolved before stood. A hold
    /// that couldn't be judged stays as it is: what's told of it is the
    /// memory's word, which a survey that finds the hold again leaves,
    /// so there is nothing to drop, and tried at each survey its folder
    /// on a mount that fails by timing out stalled every survey's step
    /// and stood twice as long after each, whatever it had waited.
    pub(super) fn forget_wont_run(&mut self) {
        if let Some(last) = self.told_wont_run.get_mut() {
            last.commands.retain(|_, told| told.unjudged.is_some());
        }
    }

    /// What holds the command `name` goes by, read from `keeps` as they
    /// are, or that none does; nothing when it can't be judged. Keeps
    /// that wouldn't read can't judge it, and nor can a folder that
    /// won't resolve, since keeps name theirs resolved: neither says a
    /// keep was let go. A command that came to leave its files alone is
    /// judged as it was held, until the survey a guard made again with
    /// that configuration begins with.
    fn held_now(&self, keeps: Option<&crate::keeps::Keeps>, name: &str) -> Option<String> {
        let keeps = keeps?;
        let (path, podman) = self.config.runs_on(name)?;
        let folder = fs::canonicalize(path).ok()?;
        Some(held_at(keeps, &folder, podman).unwrap_or_else(|| NO_KEEP_NOW.to_owned()))
    }
}
