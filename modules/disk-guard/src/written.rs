//! What each disk was written each day, and what it says of its wear,
//! kept for thirty days.
//!
//! A disk wears by what is written to it, and the kernel counts that
//! only since boot: on 10 December a laptop's disk had taken 19 TB in
//! the ten days of one boot, 1.8 TB a day, with 11% of its rated life
//! used, and no day's figure was kept to hold a change against. The
//! machine's guard's heartbeat keeps, by the day in UTC: what each disk
//! was written and told to discard that day, the part of the machine's
//! writes that was memory swapped out, and what the disk last said of
//! itself in its health log, which the guard asks once an hour for its
//! status (`crate::disks`): the share of its rated life used, what it
//! wrote in its life and its hours powered on.
//!
//! A day's written is the sum of what the kernel's count rose by from
//! beat to beat, read at the beat and not from the status, whose count
//! is a step old and a step can run an hour. The count as last read is
//! kept with the boot it is since. A guard restarted in that boot goes
//! on from it, so what was written while none ran is the day's it came
//! back on. One started in another boot takes the count since that
//! boot as the day's where the boot began that day; where it began on
//! a day before, or no guard kept a count before this one, it starts
//! from the count as it is, since a count over days is no one day's.
//! A disk that comes in a boot, as a stick does, brings a count begun
//! as it came, which is the day's whole. One a read leaves out keeps
//! its count until the boot ends, so a disk only unread for a beat
//! goes on from it, and a stick put back, counting from nothing, is
//! one whose count went back.
//! Days are kept by count and not by the calendar, as the disks' least
//! are (`crate::least`): a clock far ahead for a beat lets go of one
//! day and not thirty, and the day it leaves is none the account says
//! until the calendar reaches it.
//! What is written between the last write of the file and a reboot is
//! lost to the day, ten minutes of it at the most, though not to the
//! disk's own count of its life.
//!
//! Keeping this asks the disk nothing: a beat reads the kernel's count
//! of each disk and of pages swapped out, small files of memory's own,
//! and the file is written at a day's first beat and then at most every
//! ten minutes.

use crate::disks::DiskStatus;
use crate::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::ops::Bound;
use std::path::{Path, PathBuf};

/// The file, in the machine's guard's state folder.
pub const FILE: &str = "written.json";

/// How many days are kept, the newest among them.
pub const KEPT: u64 = 30;

/// The longest the file goes unwritten while what it holds moves.
pub const SAVE_EVERY: f64 = 600.0;

/// What one disk was written in a day and last said of itself in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disk {
    /// Bytes written.
    pub written: u64,
    /// Bytes it was told to discard, where the kernel counts them.
    #[serde(default)]
    pub discarded: Option<u64>,
    /// The share of its rated life used, in percent, once it said.
    #[serde(default)]
    pub used_percent: Option<u8>,
    /// Bytes written in its life, once it said.
    #[serde(default)]
    pub written_in_life: Option<u64>,
    /// Hours it was powered on in its life, once it said.
    #[serde(default)]
    pub hours_on: Option<u64>,
}

/// One day: what was swapped out, and each disk by its kernel name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Day {
    /// Bytes of memory swapped out, which are among what the disks
    /// were written where swap is on a disk.
    #[serde(default)]
    pub swapped_out: u64,
    #[serde(default)]
    pub disks: BTreeMap<String, Disk>,
}

/// A disk's counts since boot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// Bytes written.
    pub written: u64,
    /// Bytes it was told to discard, where the kernel says.
    #[serde(default)]
    pub discarded: Option<u64>,
}

/// The days kept, and the counts they go on from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Written {
    /// The boot the counts are since, by the kernel's id of it; empty
    /// until a guard has kept a count.
    #[serde(default)]
    pub boot: String,
    /// Each disk's counts since that boot, as last read.
    #[serde(default)]
    pub counts: BTreeMap<String, Count>,
    /// Bytes swapped out since that boot, as last read.
    #[serde(default)]
    pub swapped_out: Option<u64>,
    /// Each day by the day in UTC, as `2026-12-10`.
    #[serde(default)]
    pub days: BTreeMap<String, Day>,
}

/// What the kernel says now.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading<'a> {
    /// The boot's id, which another boot never shares.
    pub boot: &'a str,
    /// Whether the boot began on the day read, in UTC: none where the
    /// kernel doesn't say how long it has been up.
    pub began_today: Option<bool>,
    /// Each disk's counts since boot, by its kernel name.
    pub counts: &'a BTreeMap<String, Count>,
    /// What the guard's status holds of each disk, its wear among it:
    /// a disk it doesn't hold keeps what it last said.
    pub said: &'a [DiskStatus],
    /// Bytes swapped out since boot, where the kernel says.
    pub swapped_out: Option<u64>,
}

/// The days in the state folder `state`: none when there's no file, or
/// one that won't read, since they're a signal and starting afresh
/// loses only what was kept.
pub fn load(state: &Path) -> Written {
    state::load(&state.join(FILE))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// What a count that reads `count` now adds to its day, going on from
/// `last`, the count as last read in this boot: what it rose by; the
/// whole of it where it went back, which is another disk under the
/// name; and, with no count before in this boot, the whole of it where
/// `fresh`, and nothing else.
fn risen(last: Option<u64>, count: u64, fresh: bool) -> u64 {
    match last {
        Some(last) if count >= last => count - last,
        Some(_) => count,
        None if fresh => count,
        None => 0,
    }
}

/// Lets go, as a day begins on `today`, of the days past the newest
/// thirty up to it, and of the days after it past as many, which a
/// clock that ran ahead left and may leave again.
fn let_go(days: &mut BTreeMap<String, Day>, today: &str) {
    let kept = usize::try_from(KEPT).unwrap_or(usize::MAX);
    let day = |(day, _): (&String, &Day)| day.clone();
    let up_to = (Bound::Unbounded, Bound::Included(today));
    let past: Vec<String> = days.range::<str, _>(up_to).map(day).collect();
    for day in past.iter().rev().skip(kept) {
        days.remove(day);
    }
    let after = (Bound::Excluded(today), Bound::Unbounded);
    let ahead: Vec<String> = days.range::<str, _>(after).map(day).collect();
    for day in ahead.iter().skip(kept) {
        days.remove(day);
    }
}

/// Keeps `reading`, taken at `now`: adds what each count rose by to its
/// day, keeps what each disk last said of itself, and as a day begins
/// lets go of days past the thirty kept. Says whether a day began,
/// which is written at once; what else moved waits its ten minutes.
pub fn note(kept: &mut Written, now: f64, reading: &Reading) -> bool {
    let today = crate::swap::day(now);
    let began = !kept.days.contains_key(&today);
    if began {
        kept.days.insert(today.clone(), Day::default());
        let_go(&mut kept.days, &today);
    }
    // A boot's count is the day's only where a guard kept a count
    // before it and the boot began on the day: else it is days', and
    // the day goes on from the count as it is. A disk first seen in a
    // boot whose counts are kept came since the last beat, as a stick
    // does, and its count is the day's whole.
    let known = !kept.boot.is_empty();
    let same = kept.boot == reading.boot;
    if !same {
        reading.boot.clone_into(&mut kept.boot);
        kept.counts.clear();
        kept.swapped_out = None;
    }
    let fresh = known && reading.began_today == Some(true);
    let came = same || fresh;
    let day = kept.days.entry(today).or_default();
    for (name, &count) in reading.counts {
        let last = kept.counts.insert(name.clone(), count);
        let disk = day.disks.entry(name.clone()).or_default();
        let more = risen(last.map(|last| last.written), count.written, came);
        disk.written = disk.written.saturating_add(more);
        if let Some(discarded) = count.discarded {
            let last = last.and_then(|last| last.discarded);
            let more = risen(last, discarded, came);
            disk.discarded = Some(disk.discarded.unwrap_or(0).saturating_add(more));
        }
        if let Some(said) = reading.said.iter().find(|said| said.name == *name) {
            disk.used_percent = said.used_percent.or(disk.used_percent);
            disk.written_in_life = said.written_in_life.or(disk.written_in_life);
            disk.hours_on = said.hours_on.or(disk.hours_on);
        }
    }
    if let Some(swapped) = reading.swapped_out {
        let more = risen(kept.swapped_out.replace(swapped), swapped, fresh);
        day.swapped_out = day.swapped_out.saturating_add(more);
    }
    began
}

/// Bytes swapped out since boot, from the kernel's `vmstat`, whose
/// `pswpout` counts pages of `page` bytes.
#[must_use]
pub fn swapped_out(vmstat: &str, page: u64) -> Option<u64> {
    let pages: u64 = vmstat
        .lines()
        .find_map(|line| line.strip_prefix("pswpout "))?
        .trim()
        .parse()
        .ok()?;
    pages.checked_mul(page)
}

/// Whether a boot up for `uptime`, as the kernel's `uptime` file says
/// it in seconds, began on the day `now` falls on in UTC.
#[must_use]
pub fn began_today(uptime: &str, now: f64) -> Option<bool> {
    let up: f64 = uptime.split_whitespace().next()?.parse().ok()?;
    Some(crate::swap::day(now - up) == crate::swap::day(now))
}

/// A page of memory, in bytes.
fn page() -> u64 {
    // SAFETY: sysconf only reads a constant.
    let bytes = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    // One the kernel won't say is taken as the 4 KiB nearly every
    // machine has.
    u64::try_from(bytes)
        .ok()
        .filter(|&bytes| bytes > 0)
        .unwrap_or(4096)
}

/// Keeps each day as the machine's guard's heartbeat calls it.
pub struct Keeper {
    state: PathBuf,
    processes: PathBuf,
    block: PathBuf,
    kept: Written,
    /// When the file was last written, in wall seconds.
    saved: Option<f64>,
    /// Whether what is kept moved since the file was written.
    unsaved: bool,
}

impl Keeper {
    /// A keeper writing to the state folder `state` what it reads under
    /// `processes`, the kernel's `/proc`, and `block`, its `/sys/block`,
    /// going on from what the last guard kept.
    #[must_use]
    pub fn new(state: PathBuf, processes: PathBuf, block: PathBuf) -> Keeper {
        let kept = load(&state);
        Keeper {
            state,
            processes,
            block,
            kept,
            saved: None,
            unsaved: false,
        }
    }

    /// Keeps what each disk was written by `now`, with what `said`,
    /// the guard's status's disks, hold of its wear.
    pub fn beat(&mut self, now: f64, said: &[DiskStatus]) {
        let boot = self.processes.join("sys/kernel/random/boot_id");
        // A Mac has no such file, nor disks read here, and there no day
        // is kept.
        let Ok(boot) = fs::read_to_string(boot) else {
            return;
        };
        let counts: BTreeMap<String, Count> = crate::disks::counts(&self.block)
            .into_iter()
            .map(|count| {
                let (written, discarded) = (count.written, count.discarded);
                (count.name, Count { written, discarded })
            })
            .collect();
        if counts.is_empty() {
            return;
        }
        // Either file unread leaves its part out: a day is kept of the
        // disks all the same.
        let uptime = fs::read_to_string(self.processes.join("uptime")).ok();
        // Unread, no swap is added to the day, which its disks still are.
        let vmstat = fs::read_to_string(self.processes.join("vmstat")).ok();
        let reading = Reading {
            boot: boot.trim(),
            began_today: uptime.and_then(|uptime| began_today(&uptime, now)),
            counts: &counts,
            said,
            swapped_out: vmstat.and_then(|vmstat| swapped_out(&vmstat, page())),
        };
        let before = self.kept.clone();
        let began = note(&mut self.kept, now, &reading);
        self.unsaved |= self.kept != before;
        // A clock set back writes too, rather than wait out the time
        // it was set back by.
        let due = self
            .saved
            .is_none_or(|at| now - at >= SAVE_EVERY || now < at);
        if !self.unsaved || !(began || due) {
            return;
        }
        self.saved = Some(now);
        // For every account to read, as the disks' least is, and
        // unflushed: the heartbeat's thread never waits on a disk. One
        // that fails is tried again in ten minutes, not at each beat
        // of a disk too full to take it.
        match state::share_unflushed(&self.state.join(FILE), &self.kept) {
            Ok(()) => self.unsaved = false,
            Err(error) => say!("disk-guard: keeping what the disks were written: {error}"),
        }
    }
}
