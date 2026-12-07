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
/// has changed.
pub(super) struct Judged {
    stamp: Option<crate::keeps::Stamp>,
    said: BTreeMap<String, String>,
    told: BTreeMap<String, String>,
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
    pub(super) fn wont_run(&self) -> BTreeMap<String, String> {
        let said = &self.memory.unrun_why;
        if !said.values().any(|why| says_a_keep(why)) {
            return said.clone();
        }
        let stamp = crate::keeps::stamp(self.state());
        let mut last = self.told_wont_run.borrow_mut();
        if let Some(last) = &*last
            && last.stamp == stamp
            && last.said == *said
        {
            return last.told.clone();
        }
        let told = self.wont_run_now();
        *last = Some(Judged {
            stamp,
            said: said.clone(),
            told: told.clone(),
        });
        told
    }

    /// The same, read from the keeps as they are. Keeps that won't read
    /// leave what the memory said, and so does a command whose folder
    /// won't resolve, since keeps name theirs resolved: neither says a
    /// keep was let go. A command that came to leave its files alone is
    /// judged as it was held, until the survey a guard made again with
    /// that configuration begins with.
    fn wont_run_now(&self) -> BTreeMap<String, String> {
        let keeps = crate::keeps::load(self.state())
            .map(|keeps| crate::keeps::with_declared(keeps, &self.config.keep, 0.0));
        let now = |(name, why): (&String, &String)| {
            let said = || (name.clone(), why.clone());
            let (Ok(keeps), true) = (&keeps, says_a_keep(why)) else {
                return said();
            };
            let Some((path, podman)) = self.config.runs_on(name) else {
                return said();
            };
            let Ok(folder) = fs::canonicalize(path) else {
                return said();
            };
            let why = held_at(keeps, &folder, podman);
            (name.clone(), why.unwrap_or_else(|| NO_KEEP_NOW.to_owned()))
        };
        self.memory.unrun_why.iter().map(now).collect()
    }
}
