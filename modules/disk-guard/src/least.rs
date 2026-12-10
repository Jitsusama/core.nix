//! The least of each disk that was in use each day, kept for thirty days.
//!
//! A disk past a line it's held to says how far past it is now, and
//! nothing of how long: on 9 December a disk 471 GiB past its budget
//! read the same as one that crossed it that morning, and whoever read
//! it couldn't tell a standing debt from a day's spike. Whether a disk
//! was within a line on a day is answered by the least it had in use
//! that day, so each guard reads the disks it watches at its heartbeat
//! and keeps each day's least: the machine's guard and each account's,
//! since a home on a disk of its own is watched by its account's guard
//! alone. The account then says of a disk past a line the last day it
//! was within it, or that it has been past it since before the oldest
//! day kept.

use crate::state;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The file, in a guard's state folder: the machine's for any account
/// to read.
pub const FILE: &str = "least.json";

/// How many days' least are kept, the newest among them.
const KEPT: u64 = 30;

/// How far under a day's least a reading must fall before it replaces
/// it, so a disk being cleared writes the file a few times rather than
/// at every beat. A day that dipped within a line by less than this may
/// so read as one that stayed past it.
pub const STEP: u64 = 64 << 20;

/// One disk's least use, in bytes, by the day in UTC as `2026-12-09`.
pub type Days = BTreeMap<String, u64>;

/// Each disk's days, by the disk as `crate::pool::pool` numbers it.
pub type Least = BTreeMap<u64, Days>;

/// What the state folder `state` keeps: nothing when there's no file, or
/// one that won't read, since it's a signal and starting afresh loses
/// only what was kept.
#[must_use]
pub fn load(state: &Path) -> Least {
    state::load(&state.join(FILE))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Keeps `used`, what `disk` had in use at `now`, where it's the day's
/// first reading of that disk or falls `STEP` under the day's least, and
/// lets go of days past the thirty kept, and of a disk with none left.
/// Says whether anything changed, so only then is the file written.
pub fn note(least: &mut Least, now: f64, disk: u64, used: u64) -> bool {
    let today = crate::swap::day(now);
    let oldest = crate::swap::day(now - crate::units::float(KEPT - 1) * 86_400.0);
    let kept = |least: &Least| least.values().map(BTreeMap::len).sum::<usize>();
    let before = kept(least);
    for days in least.values_mut() {
        days.retain(|day, _| *day >= oldest);
    }
    least.retain(|_, days| !days.is_empty());
    let let_go = kept(least) != before;
    let days = least.entry(disk).or_default();
    match days.get_mut(&today) {
        Some(low) if used.saturating_add(STEP) <= *low => *low = used,
        Some(_) => return let_go,
        None => {
            days.insert(today, used);
        }
    }
    true
}

/// The days kept of `disk` in the state folders `states`, the machine's
/// guard's and an account's: where both kept a day, the lesser of the
/// two, since each read the same disk at moments of its own.
#[must_use]
pub fn of(disk: u64, states: &[&Path]) -> Days {
    let mut days = Days::new();
    for state in states {
        for (day, least) in load(state).remove(&disk).unwrap_or_default() {
            let low = days.entry(day).or_insert(least);
            *low = (*low).min(least);
        }
    }
    days
}

/// How long a disk has been past a line, as far as its days say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Since {
    /// The last day its least use was within the line: it went past it
    /// that day or after.
    Within(String),
    /// No day kept had it within the line: past it since before this,
    /// the oldest day kept.
    Before(String),
}

/// Since when a disk whose days are `days` has been past `may`, the
/// most a line lets it have in use, or nothing where no day was kept.
/// For a disk that is past the line now: one within it has no since.
#[must_use]
pub fn since(days: &Days, may: u64) -> Option<Since> {
    let within = days.iter().rev().find(|(_, least)| **least <= may);
    if let Some((day, _)) = within {
        return Some(Since::Within(day.clone()));
    }
    days.keys().next().cloned().map(Since::Before)
}

/// Keeps each day's least as a guard's heartbeat calls it.
pub struct Keeper {
    state: PathBuf,
    least: Least,
}

impl Keeper {
    /// A keeper writing to the state folder `state`, going on from what
    /// the last guard kept.
    #[must_use]
    pub fn new(state: PathBuf) -> Keeper {
        let least = load(&state);
        Keeper { state, least }
    }

    /// Keeps what each of `disks` had in use at `now`, each given as the
    /// disk and its bytes, where it's a day's least.
    pub fn beat(&mut self, now: f64, disks: impl IntoIterator<Item = (u64, u64)>) {
        let mut changed = false;
        for (disk, used) in disks {
            changed |= note(&mut self.least, now, disk, used);
        }
        if !changed {
            return;
        }
        if let Err(error) = state::share(&self.state.join(FILE), &self.least) {
            say!("disk-guard: keeping each disk's least use: {error}");
        }
    }
}
