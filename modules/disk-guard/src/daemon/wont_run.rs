//! What the status tells of the commands the guard won't run, a keep's
//! hold judged again whenever the keeps change.

use super::Guard;
use super::surveying::held_at;
use crate::survey::{NO_KEEP_NOW, says_a_keep};
use std::collections::BTreeMap;
use std::fs;

/// What the status last told of the commands that won't run, and what
/// it was told from: the keeps file as it was and what the memory said.
/// A status is made three times a step, a step every few seconds, and a
/// kept folder may lie on a mount that has stopped answering, so the
/// keeps are read and their folders resolved only when one of the two
/// has changed, or a minute on from a judgement that couldn't be made,
/// and longer each time it can't.
pub(super) struct Judged {
    stamp: Option<crate::keeps::Stamp>,
    said: BTreeMap<String, String>,
    told: BTreeMap<String, String>,
    /// Set when a keep's hold couldn't be judged: the keeps wouldn't
    /// read or a command's folder wouldn't resolve, so what's told of
    /// it is the memory's word and no answer.
    unjudged: Option<Unjudged>,
}

/// When a judgement couldn't be made, in wall seconds: the step it was
/// tried at, the first step after, once there is one, and how long it
/// stands from then. A survey drops it and keeps its span, so a try
/// that fails after one stands twice as long and not a minute again.
struct Unjudged {
    tried: f64,
    next: Option<f64>,
    span: f64,
    dropped: bool,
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
    /// long, its own start being a minute gone by its end.
    fn stands(&mut self, now: f64) -> bool {
        if self.dropped {
            return false;
        }
        if now.to_bits() == self.tried.to_bits() {
            return true;
        }
        let next = *self.next.get_or_insert(now);
        (0.0..self.span).contains(&(now - next))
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
    /// command nothing is read at all.
    pub(super) fn wont_run(&self, now: f64) -> BTreeMap<String, String> {
        let said = &self.memory.unrun_why;
        if !said.values().any(|why| says_a_keep(why)) {
            return said.clone();
        }
        let stamp = crate::keeps::stamp(self.state());
        let mut last = self.told_wont_run.borrow_mut();
        // How long a try that fails now stands: twice the last's, when
        // it follows one that failed on the same keeps and reasons.
        let mut span = UNJUDGED_STANDS;
        if let Some(last) = &mut *last
            && last.stamp == stamp
            && last.said == *said
        {
            let Some(unjudged) = &mut last.unjudged else {
                return last.told.clone();
            };
            if unjudged.stands(now) {
                return last.told.clone();
            }
            span = (unjudged.span * 2.0).min(UNJUDGED_LONGEST);
        }
        let (told, judged) = self.wont_run_now();
        let unjudged = (!judged).then_some(Unjudged {
            tried: now,
            next: None,
            span,
            dropped: false,
        });
        *last = Some(Judged {
            stamp,
            said: said.clone(),
            told: told.clone(),
            unjudged,
        });
        told
    }

    /// Drops what the status last told, as each survey that says why a
    /// command is unoffered does: it has just judged the keeps against
    /// the folders as they resolve now, and one that finds a hold the
    /// memory has already changes neither the memory nor the keeps, so
    /// what was told from folders as they resolved before stood. How
    /// long a hold that couldn't be judged stood is kept: a survey of
    /// other commands says nothing of the folder that wouldn't resolve,
    /// and each one began its tries from a minute again.
    pub(super) fn forget_wont_run(&mut self) {
        let last = self.told_wont_run.get_mut();
        match last.as_mut().and_then(|last| last.unjudged.as_mut()) {
            Some(unjudged) => unjudged.dropped = true,
            None => *last = None,
        }
    }

    /// The same, read from the keeps as they are. Keeps that won't read
    /// leave what the memory said, and so does a command whose folder
    /// won't resolve, since keeps name theirs resolved: neither says a
    /// keep was let go. A command that came to leave its files alone is
    /// judged as it was held, until the survey a guard made again with
    /// that configuration begins with. Whether every keep's hold was
    /// judged comes with it.
    fn wont_run_now(&self) -> (BTreeMap<String, String>, bool) {
        let keeps = crate::keeps::load(self.state())
            .map(|keeps| crate::keeps::with_declared(keeps, &self.config.keep, 0.0));
        let mut judged = true;
        let now = |(name, why): (&String, &String)| {
            if !says_a_keep(why) {
                return (name.clone(), why.clone());
            }
            let held = keeps.as_ref().ok().and_then(|keeps| {
                let (path, podman) = self.config.runs_on(name)?;
                let folder = fs::canonicalize(path).ok()?;
                Some(held_at(keeps, &folder, podman).unwrap_or_else(|| NO_KEEP_NOW.to_owned()))
            });
            judged &= held.is_some();
            (name.clone(), held.unwrap_or_else(|| why.clone()))
        };
        let told = self.memory.unrun_why.iter().map(now).collect();
        (told, judged)
    }
}
