//! The most swap the machine used each day, kept for thirty days.
//!
//! A swap file is real disk whether it's used or not: 137 GB of a 1 TB
//! disk on 9 December, sized by a guess. What it needs to be is answered
//! only by how much of it was in use at its most, over weeks, and nothing
//! kept that: the kernel says what's in use now and no more. So the
//! account's guard reads it at each heartbeat and keeps each day's most,
//! both of swap in use and of the part truly written to the disk, which
//! leaves out what zswap still holds compressed in memory.
//!
//! What a swap file must hold at its most is a hibernation: every page
//! of programs' memory is by then either swapped or in the image, and
//! the image is written to the file too. So each day's most of programs'
//! memory, in RAM and swapped at one moment with each page counted once,
//! is kept beside the other two. It isn't the whole of what the file
//! must hold: the image keeps other pages beside, the page cache and the
//! kernel's own, which the kernel holds to its `image_size`, two fifths
//! of memory unless set, where it can free down to that, and to half of
//! memory at the most.

use crate::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The file, in a guard's state folder.
pub const FILE: &str = "swap.json";

/// How many days' peaks are kept, the newest among them.
const KEPT: i64 = 30;

/// How far a reading must pass a day's most before it replaces it, so a
/// slow climb writes the file a few times rather than at every beat.
pub const STEP: u64 = 64 << 20;

/// What the kernel says of swap now, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Swap in use: its total less what's free.
    pub used: u64,
    /// The part of that written to the disk: zswap keeps the rest
    /// compressed in memory, though each page of it has its place in swap.
    pub on_disk: u64,
    /// Programs' memory, each page once: what is in RAM, which the kernel
    /// lists as anonymous and tmpfs's is among, and swap in use, less
    /// the swap cache, whose pages are in both. None where the kernel
    /// doesn't say all three.
    pub programs: Option<u64>,
}

/// What `/proc/meminfo` says of swap, or none where it has none, or isn't
/// one the kernel wrote.
#[must_use]
pub fn reading(meminfo: &str) -> Option<Reading> {
    let bytes = |name: &str| -> Option<u64> {
        meminfo
            .lines()
            .find_map(|line| {
                let kib = line.strip_prefix(name)?.strip_prefix(':')?;
                kib.trim().strip_suffix("kB")?.trim().parse::<u64>().ok()
            })?
            .checked_mul(1024)
    };
    let total = bytes("SwapTotal").filter(|&total| total > 0)?;
    let used = total.checked_sub(bytes("SwapFree")?)?;
    // A kernel without zswap says nothing of it, and writes all it swaps.
    let held = bytes("Zswapped").unwrap_or(0);
    // A page read back from swap keeps its place there while it sits in
    // memory, and the kernel counts it in both: a hibernation holds it
    // once, so the swap cache comes off the sum.
    let in_memory = bytes("Active(anon)").zip(bytes("Inactive(anon)"));
    let programs = in_memory
        .zip(bytes("SwapCached"))
        .and_then(|((active, inactive), cached)| {
            let both = active.checked_add(inactive)?.checked_add(used)?;
            Some(both.saturating_sub(cached))
        });
    Some(Reading {
        used,
        on_disk: used.saturating_sub(held),
        programs,
    })
}

/// One day's most, in bytes, each the most of its own moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peak {
    pub used: u64,
    pub on_disk: u64,
    /// None for a day a guard from before it was read kept.
    #[serde(default)]
    pub programs: Option<u64>,
}

/// Each day's most, by the day in UTC as `2026-12-09`.
pub type Peaks = BTreeMap<String, Peak>;

/// The day `at`, in wall seconds, falls on in UTC.
#[must_use]
pub fn day(at: f64) -> String {
    // A wall clock's seconds since 1970 are never negative here, and
    // fit; one past what fits names no day anyone kept.
    let seconds = i64::try_from(crate::units::whole(at)).unwrap_or(i64::MAX);
    let mut day = terminal_kit::time::rfc3339(seconds);
    day.truncate(10);
    day
}

/// The peaks in the state folder `state`: none when there's no file, or
/// one that won't read, since they're a signal and starting afresh loses
/// only what was kept.
pub fn load(state: &Path) -> Peaks {
    state::load(&state.join(FILE))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Keeps `reading`, taken at `now`, where it's a day's first or passes
/// that day's most by `STEP`, and lets go of days past the thirty kept.
/// Says whether anything changed, so only then is the file written.
pub fn note(peaks: &mut Peaks, now: f64, reading: Reading) -> bool {
    let today = day(now);
    let oldest = day(now - crate::units::float(KEPT.unsigned_abs() - 1) * 86_400.0);
    let before = peaks.len();
    peaks.retain(|kept, _| *kept >= oldest);
    let mut changed = peaks.len() != before;
    let first = !peaks.contains_key(&today);
    let peak = peaks.entry(today).or_default();
    for (kept, read) in [
        (&mut peak.used, reading.used),
        (&mut peak.on_disk, reading.on_disk),
    ] {
        if first || read >= kept.saturating_add(STEP) {
            *kept = read;
            changed = true;
        }
    }
    if let Some(read) = reading.programs
        && peak
            .programs
            .is_none_or(|kept| read >= kept.saturating_add(STEP))
    {
        peak.programs = Some(read);
        changed = true;
    }
    changed
}

/// Keeps each day's most as a guard's heartbeat calls it.
pub struct Keeper {
    state: PathBuf,
    meminfo: PathBuf,
    peaks: Peaks,
}

impl Keeper {
    /// A keeper writing to the state folder `state` what it reads from
    /// `meminfo`, the kernel's `/proc/meminfo`, going on from what the
    /// last guard kept.
    #[must_use]
    pub fn new(state: PathBuf, meminfo: PathBuf) -> Keeper {
        let peaks = load(&state);
        Keeper {
            state,
            meminfo,
            peaks,
        }
    }

    /// Reads swap at `now` and keeps it where it's a day's most.
    pub fn beat(&mut self, now: f64) {
        // A Mac keeps no such file, and there no peak is kept.
        let Ok(meminfo) = fs::read_to_string(&self.meminfo) else {
            return;
        };
        let Some(reading) = reading(&meminfo) else {
            return;
        };
        if !note(&mut self.peaks, now, reading) {
            return;
        }
        // Unflushed: a peak lost with the machine is read again at the
        // next beat, while swap is still in use.
        if let Err(error) = state::save_unflushed(&self.state.join(FILE), &self.peaks) {
            say!("disk-guard: keeping swap's most: {error}");
        }
    }
}
