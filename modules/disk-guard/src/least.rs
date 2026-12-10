//! The least of each disk that was in use each day, thirty days of them.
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
//! was within it, or on how many days kept it was past it, and the
//! oldest of them: no more than the days say, since the oldest was read
//! from when its guard started and a day no guard ran has no reading.
//!
//! Days are kept by the place a guard watches, with the number its
//! disk had then. That number names a disk across boots only on Btrfs:
//! elsewhere it's a device's, or a container's, which a boot may hand
//! to another disk. So a place's days are a disk's only while the place
//! is on the disk they were kept of, and start again when it isn't,
//! rather than be said of another disk.
//!
//! The days are the wall clock's, in UTC, and one set wrong for a beat
//! costs little: the days kept are the thirty newest up to today, by
//! count and not by the calendar, so a clock far ahead lets go of one
//! day, not thirty; and the day it leaves behind, after today once the
//! clock is right, isn't read until the clock reaches it.

use crate::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The file, in a guard's state folder: the machine's for any account
/// to read.
pub const FILE: &str = "least.json";

/// Where a file that won't read is set aside, beside it.
pub const UNREAD: &str = "least.json.unread";

/// How many days' least are kept of a place: the newest up to today.
pub const KEPT: usize = 30;

/// How many places' days are kept. A guard watches a few; one it no
/// longer does, as a disk since taken away, is let go once more than
/// these are kept, the one whose newest day is oldest first.
pub const PLACES: usize = 16;

/// How far under a day's least a reading must fall before it replaces
/// it, so a disk being cleared writes the file a few times rather than
/// at every beat. A day that dipped within a line by less than this may
/// so read as one that stayed past it.
pub const STEP: u64 = 64 << 20;

/// One disk's least use, in bytes, by the day in UTC as `2026-12-09`.
pub type Days = BTreeMap<String, u64>;

/// What is kept of one place a guard watches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The disk it was on as its days were kept, as `crate::pool::pool`
    /// numbers it.
    pub disk: u64,
    #[serde(default)]
    pub days: Days,
}

/// What a guard keeps: each place it watches, by its path. A reader
/// passes over what it doesn't know, so a later guard may keep more
/// here without an earlier one taking the file for one that won't read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Least {
    #[serde(default)]
    pub places: BTreeMap<String, Place>,
}

/// What the state folder `state` keeps, or nothing when there's no
/// file.
///
/// # Errors
///
/// When there is a file and it won't read, for the caller to say.
pub fn read(state: &Path) -> std::io::Result<Least> {
    Ok(state::load(&state.join(FILE))?.unwrap_or_default())
}

/// What the state folder `state` keeps, for a reader that only says
/// what was kept: nothing when there's no file, or one that won't read,
/// since a day not kept is said as none, which is what it is.
#[must_use]
pub fn load(state: &Path) -> Least {
    read(state).unwrap_or_default()
}

/// Keeps `used`, what the place `place` on `disk` had in use at `now`,
/// where it's the day's first reading of that place or falls `STEP`
/// under the day's least. A place on another disk than its days were
/// kept of starts again. A new day lets go of the days past the newest
/// `KEPT` up to it, and a new place of the places past `PLACES`. Says
/// whether anything changed, so only then is the file written.
pub fn note(least: &mut Least, now: f64, place: &str, disk: u64, used: u64) -> bool {
    let today = crate::swap::day(now);
    let kept = least.places.entry(place.to_owned()).or_default();
    if kept.disk != disk {
        // With no day left, today's is its first: a change below.
        *kept = Place {
            disk,
            days: Days::new(),
        };
    }
    match kept.days.get_mut(&today) {
        Some(low) if used.saturating_add(STEP) <= *low => *low = used,
        Some(_) => return false,
        None => {
            kept.days.insert(today.clone(), used);
            let past: Vec<String> = kept
                .days
                .range(..=today)
                .map(|(day, _)| day.clone())
                .collect();
            for day in past.iter().rev().skip(KEPT) {
                kept.days.remove(day);
            }
            crowded(least, place);
        }
    }
    true
}

/// Lets go of the places past `PLACES`, never `noted`: the one whose
/// newest day is oldest first, then by its path.
fn crowded(least: &mut Least, noted: &str) {
    while least.places.len() > PLACES {
        let newest = |place: &Place| place.days.keys().next_back().cloned();
        let others = least.places.iter().filter(|(path, _)| *path != noted);
        let Some(stale) = others
            .min_by_key(|(path, place)| (newest(place), (*path).clone()))
            .map(|(path, _)| path.clone())
        else {
            return;
        };
        least.places.remove(&stale);
    }
}

/// The days up to `today` kept of `disk` in the state folders `states`,
/// the machine's guard's and an account's: those of each place kept on
/// that disk which `on` says is on it still, and where more than one
/// kept a day, the least of them, since each read the same disk at
/// moments of its own.
#[must_use]
pub fn of(disk: u64, states: &[&Path], today: &str, on: impl Fn(&Path) -> Option<u64>) -> Days {
    let mut days = Days::new();
    for state in states {
        for (path, place) in load(state).places {
            if place.disk != disk || on(Path::new(&path)) != Some(disk) {
                continue;
            }
            for (day, least) in place.days {
                if *day > *today {
                    continue;
                }
                let low = days.entry(day).or_insert(least);
                *low = (*low).min(least);
            }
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
    /// No day kept had it within the line: how many days were kept, and
    /// the oldest of them.
    Each { days: usize, oldest: String },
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
    let oldest = days.keys().next()?.clone();
    Some(Since::Each {
        days: days.len(),
        oldest,
    })
}

/// Keeps each day's least as a guard's heartbeat calls it.
pub struct Keeper {
    state: PathBuf,
    least: Least,
    /// Whether what it holds is more than the file does: a write that
    /// failed is tried again at the next beat, changed or not.
    unwritten: bool,
    /// Why the last write failed, said once for as long as it's why.
    failed: Option<String>,
}

impl Keeper {
    /// A keeper writing to the state folder `state`, going on from what
    /// the last guard kept. A file that won't read is said and set
    /// aside as `UNREAD`, whatever was set aside before, and the days
    /// start again.
    #[must_use]
    pub fn new(state: PathBuf) -> Keeper {
        let least = read(&state).unwrap_or_else(|error| {
            let (file, aside) = (state.join(FILE), state.join(UNREAD));
            let set_aside = match std::fs::rename(&file, &aside) {
                Ok(()) => format!("set aside as {}", aside.display()),
                Err(error) => format!("written over, since it can't be set aside: {error}"),
            };
            say!(
                "disk-guard: {} won't read, so each disk's days start again and it's \
                 {set_aside}: {error}",
                file.display()
            );
            Least::default()
        });
        Keeper {
            state,
            least,
            unwritten: false,
            failed: None,
        }
    }

    /// Keeps what each of `disks` had in use at `now`, each given as the
    /// place watched, its disk and its bytes, where it's a day's least.
    /// A place whose path isn't text has no days kept: the file names
    /// each by its path.
    pub fn beat(&mut self, now: f64, disks: impl IntoIterator<Item = (PathBuf, u64, u64)>) {
        for (place, disk, used) in disks {
            let Some(place) = place.to_str() else {
                continue;
            };
            self.unwritten |= note(&mut self.least, now, place, disk, used);
        }
        if !self.unwritten {
            return;
        }
        // Unflushed: this is the heartbeat's thread, and a flush on a
        // disk that's filling waits behind whatever fills it. What a
        // machine that stops takes with it is read again at the next
        // beat, for today; a file it leaves that won't read is said.
        match state::share_unflushed(&self.state.join(FILE), &self.least) {
            Ok(()) => {
                self.unwritten = false;
                self.failed = None;
            }
            Err(error) => {
                let why = error.to_string();
                if self.failed.as_ref() != Some(&why) {
                    say!("disk-guard: keeping each disk's least use: {why}");
                    self.failed = Some(why);
                }
            }
        }
    }
}
