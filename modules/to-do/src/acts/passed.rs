//! His done on a far to-do whose session has ended, owed the session
//! that has that to-do's hypha loaded now, and the count of those that
//! still rest.
//!
//! A done given for a session that has ended rests (owed.rs): that
//! session takes nothing, and acts.rs's `inherit` hands the done on
//! only to a session that says that saying of the to-do as its own. A
//! session that takes the hypha up on another machine holds none of
//! the ended one's to-dos and says none, so his answer reached nobody
//! (DM2UB0, 2026-12-17: "his answer is read by the session or by
//! whichever session next holds its quest"). So a done that rests is
//! owed the session with its to-do's hypha loaded, by the address that
//! one goes by (far/holds.rs), and sent as any done is. It stays his
//! word on the to-do the ended session said: only where it is sent
//! changes. The session's harness takes it as a done on a to-do it
//! doesn't hold, and tells its session so in words.
//!
//! While no session has the hypha loaded it rests as before, and once
//! an hour the journal is told how many rest, each with its age, and
//! how many rest for a session that has not ended, which should be
//! none: a done is laid to rest only for one that has.
//!
//! The ended session's to-do is told done throughout, his row away,
//! so its record says where his done stands for a reader to show him:
//! `resting` while it rests ([`Acts::rested`]), and `owed` once it is
//! owed the session with the hypha loaded and late (acts.rs's `owing`;
//! DM2UB0, 2026-12-18: told done alone it "says delivered").

use std::collections::BTreeMap;
use std::sync::PoisonError;

use serde_json::{Value, json};

use super::{Acts, Afar, home, owe};
use crate::looked::iso;
use crate::owed::Done;
use crate::sends;

/// Which session has each hypha loaded: the address it goes by, by the
/// hypha's name.
pub type Holds = BTreeMap<String, String>;

/// The most dones one line of the count names.
const NAMED_MOST: usize = 6;

/// The hypha a to-do's key names: what stands before its first colon.
pub(super) fn hypha_of(key: &str) -> &str {
    key.split_once(':').map_or(key, |(hypha, _)| hypha)
}

/// The address of the session that has the hypha of `done`'s to-do
/// loaded, where one does.
pub(super) fn holder<'a>(holds: &'a Holds, done: &Done) -> Option<&'a String> {
    holds.get(hypha_of(&done.key))
}

/// Whether no session has the hypha of the to-do `key` loaded, so a
/// done on it for a session that has ended rests.
pub(super) fn unheld(holds: &Holds, key: &str) -> bool {
    !holds.contains_key(hypha_of(key))
}

/// How long ago `at` was at `now`, both in milliseconds of the epoch,
/// in whole hours and minutes.
fn ago(at: u64, now: u64) -> String {
    let minutes = now.saturating_sub(at) / 60_000;
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

/// How many `dones` there are, then the first [`NAMED_MOST`] of them,
/// each by its to-do's key, the session it was given for and how long
/// ago at `now` he gave it.
pub(super) fn named(dones: &[&Done], now: u64) -> String {
    let name = |done: &&Done| {
        let of = done.of.split('/').next().unwrap_or_default();
        format!("{:?} for {of}, given {} ago", done.key, ago(done.at, now))
    };
    let names: Vec<String> = dones.iter().take(NAMED_MOST).map(name).collect();
    let more = match dones.len().saturating_sub(NAMED_MOST) {
        0 => String::new(),
        more => format!("; and {more} more"),
    };
    match dones.len() {
        0 => "0".to_owned(),
        count => format!("{count} ({}{more})", names.join("; ")),
    }
}

impl Acts {
    /// Takes which session has each hypha loaded, and owes that session
    /// each done given for a session that has ended in `afar`: one that
    /// rests, and one owed an earlier such session that has the hypha
    /// loaded no longer. No other done changes hands: one owed a
    /// session that runs is that session's alone.
    pub fn pass_on(&self, afar: &Afar, holds: &Holds) {
        let held = self.holds.lock();
        held.unwrap_or_else(PoisonError::into_inner)
            .clone_from(holds);
        let Some(sends) = self.sends.get() else {
            return;
        };
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        for (done, rests) in sends.owed() {
            let says = afar.get(&done.key).filter(|says| says.of == done.of);
            // His done on the folder's is for a session that says the
            // folder's, a far one's for one elsewhere (acts/home.rs).
            let word = far.get(&(done.key.clone(), done.of.clone()));
            let home = word.is_some_and(|word| word.home);
            if !says.is_some_and(|says| says.gone && says.home == home) {
                continue;
            }
            let holder = holder(holds, &done).filter(|holder| rests || **holder != done.address);
            let Some(holder) = holder else {
                continue;
            };
            sends.say(&sends::passed_on(&done, holder));
            let address = holder.clone();
            owe(&mut far, sends, Done { address, ..done }, false);
        }
    }

    /// Says on each of `records` whose done rests that it does
    /// (`resting`), since when he gave it: one given on the saying its
    /// session (`afar`) ended under, while no session has its hypha
    /// loaded. It is weighed here as [`Acts::told`] lays one to rest,
    /// not read from the book, which that telling hasn't laid yet. The
    /// folder's to-do says it as a far one does, for a done on the
    /// folder's alone (acts/home.rs).
    pub(super) fn rested(&self, records: &mut [Value], afar: &Afar) {
        let Some(sends) = self.sends.get() else {
            return;
        };
        let owed = sends.owed();
        if owed.is_empty() {
            return;
        }
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let holds = self.holds.lock().unwrap_or_else(PoisonError::into_inner);
        for record in records {
            let key = record["key"]
                .as_str()
                .and_then(|key| key.strip_prefix("to-do:"));
            let (Some(key), Some(of)) = (key, home::of(record)) else {
                continue;
            };
            let says = afar.get(key).filter(|says| says.of == of && says.gone);
            let Some(says) = says.filter(|_| unheld(&holds, key)) else {
                continue;
            };
            let word = far.get(&(key.to_owned(), of.clone()));
            if word.is_none_or(|word| word.home != says.home) {
                continue;
            }
            let its = |done: &&Done| done.key == key && done.of == of && done.raised == says.raised;
            if let Some(done) = owed.iter().map(|(done, _)| done).rfind(its) {
                record["resting"] = json!({"since": iso(i64::try_from(done.at).unwrap_or(0))});
            }
        }
    }

    /// What the journal is told once an hour of his dones that rest, as
    /// `afar` says their sessions at `now`, in milliseconds of the
    /// epoch: those resting for a session that has ended, the longest
    /// owed first, and, as a warning where there are any, those resting
    /// for one that hasn't. Nothing where the daemon follows no node.
    pub fn resting(&self, afar: &Afar, now: u64) -> Vec<String> {
        let Some(sends) = self.sends.get() else {
            return Vec::new();
        };
        let owed = sends.owed();
        let rests = owed
            .iter()
            .filter(|(_, rests)| *rests)
            .map(|(done, _)| done);
        let ended = |done: &&Done| {
            let says = afar.get(&done.key).filter(|says| says.of == done.of);
            says.is_some_and(|says| says.gone)
        };
        let (ended, running): (Vec<&Done>, Vec<&Done>) = rests.partition(ended);
        let level = if running.is_empty() { 6 } else { 4 };
        let mut lines = vec![
            format!(
                "<6>a done of the person's rests for a session that has ended: {}",
                named(&ended, now)
            ),
            format!(
                "<{level}>a done resting for a session not ended: {}",
                named(&running, now)
            ),
        ];
        // And how many of his clears are owed their owner still
        // (owner.rs), where owners are told.
        lines.extend(self.owed_owners());
        lines
    }
}
