//! How far apart the measures of what holds the disks are, for a guard
//! that keeps them to no hours: by how long the last took and how far
//! the disks' use has moved since, as the memory keeps it. Sizing
//! every holder reads millions of entries, and the disks at rest hold
//! what the last measure found.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The soonest what holds the disks is measured again, in seconds. Sizing
/// every folder the sources name reads millions of entries, so it's done on
/// a thread at idle priority, and not often.
pub const MEASURED_EVERY: f64 = 1800.0;

/// The longest a measure stands while the disks hold still, in seconds, so
/// the ledger still has one a few hours old to read a day's growth from.
pub const MEASURED_AT_LEAST: f64 = 6.0 * 3600.0;

/// How far the disks' use must move, in bytes, for a measure to be due
/// before `MEASURED_AT_LEAST`. Nothing a measure finds can have grown by
/// more than the disks it lies on have.
pub const MOVED: u64 = 1 << 30;

/// How many times its own length a measure waits before the next, so
/// sizing what holds the disks takes at most a hundredth of the day
/// however much there is to read, a quarter of an hour. At a twentieth a
/// laptop's guard read 98 GB for it in 19.5 hours on 8 December, a third
/// of all it read, and a measure made cheaper only came round sooner.
/// What a clear someone asked for left waits on this as any does on
/// disks that owed no measure, and is measured at once whatever this
/// says where a disk was short of room since the last whole one.
pub const SPARED: f64 = 100.0;

/// The longest a measure waits for its own length, in seconds, so the
/// ledger, which reads a day's growth from the measure nearest a day
/// old, has one however long a walk of everything takes: the first
/// after a boot.
pub const MEASURED_AT_MOST: f64 = 12.0 * 3600.0;

/// When what holds the disks was last measured, the bytes used on each
/// disk then, by device, and how long that measure took, in seconds, or
/// nothing while it's under way. Kept in the guard's memory, so a guard
/// started again measures only when one is due anyway.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LastMeasure {
    pub at: f64,
    pub used: BTreeMap<u64, u64>,
    pub took: f64,
    /// The names of the sources it sized, or none when a guard from before
    /// they were kept took it, so a source a switch adds, which shows
    /// unsized until a measure reaches it, is measured at once.
    #[serde(default)]
    pub sources: Option<std::collections::BTreeSet<String>>,
    /// Whether a clear someone asked for began it: unfinished as its
    /// guard ends, it is owed at once and not in the measure's hours.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asked: bool,
}

/// The least there is between the `last` measure's beginning and the
/// next's, in seconds, where a measure keeps to no hours.
pub fn spacing(last: &LastMeasure) -> f64 {
    MEASURED_EVERY.max((last.took * SPARED).min(MEASURED_AT_MOST))
}

/// Whether what holds the disks is due a measure at `now`, with `used` the bytes on each disk
/// now and a clear unread since the last, as `cleared` says, counted as the disks having moved.
/// At rest they hold still, and a walk that finds what the last one did costs a minute of a core.
pub fn due(last: Option<&LastMeasure>, now: f64, used: &BTreeMap<u64, u64>, cleared: bool) -> bool {
    let Some(last) = last else {
        return true;
    };
    let since = now - last.at;
    // A measure kept from ahead of now, its clock set back since, says
    // nothing of how long ago it was.
    if since < 0.0 {
        return true;
    }
    let wait = spacing(last);
    if since < wait {
        return false;
    }
    // Each disk's move counts apart, so one filling as another empties
    // doesn't read as stillness.
    let moved: u64 = last
        .used
        .keys()
        .chain(used.keys())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|disk| {
            let then = last.used.get(disk).copied().unwrap_or(0);
            then.abs_diff(used.get(disk).copied().unwrap_or(0))
        })
        .sum();
    cleared || moved >= MOVED || since >= MEASURED_AT_LEAST.max(wait)
}
