//! What a machine's disks lay on it and what a disk filling costs it:
//! its home's disk as its disk guard bands it, and its work disk,
//! where it says one, as its size and what is free of it read.

use super::{DISK_FILLING, DISK_FULL, Machine, Weights};
use crate::declared::{Effect, Taint};
use crate::disk::Band;
use crate::facts::WorkDisk;

/// The hundredths of its work disk used from which a machine would
/// rather not take work, so it goes after those that read under
/// ([`free_past_its_line`]): the
/// figure of the cell that keeps the machines' disks (LS2S9R), which
/// clears a work disk from here, well short of [`WORK_DISK_FULL_AT`].
pub const WORK_DISK_FILLS_AT: u64 = 63;

/// The GiB of its work disk free under which a machine would rather
/// not take work, whatever share of it is used: that cell's figure
/// too (LS2S9R), room for the builds a machine's sessions lay on it
/// before its keeper next clears it.
pub const WORK_DISK_KEEPS_FREE: u64 = 150;

/// The hundredths of its work disk used from which a machine takes no
/// new work: the person's line (Joel's, that a disk is never 70%
/// used), as the cell that rules placing held it (GEC99M).
pub const WORK_DISK_FULL_AT: u64 = 70;

/// The taints `machine`'s disks lay on it. Its home's disk past
/// healthy, as its disk guard bands it, lays [`DISK_FILLING`], and
/// critically full [`DISK_FULL`] too. Its work disk, where it says
/// one ([`Machine::work_disk`]), lays the same keys in words of its
/// own, each only where the guard doesn't lay it, so no key is laid
/// twice: [`DISK_FILLING`] from [`WORK_DISK_FILLS_AT`] hundredths
/// used or under [`WORK_DISK_KEEPS_FREE`] GiB free, which orders it
/// after ([`free_past_its_line`]) and refuses nothing, since a keeper
/// clears such a disk and a refusal would have a machine made for
/// want of it; and
/// [`DISK_FULL`] from [`WORK_DISK_FULL_AT`] hundredths used. A
/// machine that says no work disk, as one does whose home and work
/// are one disk and one built before the key, is held by its guard's
/// band alone.
pub(super) fn laid(machine: &Machine) -> Vec<Taint> {
    let mut taints = Vec::new();
    let work = machine.work_disk.and_then(Read::of);
    let band = match machine.disk_band {
        Some(Band::Filling) => Some("filling"),
        Some(Band::NearlyFull) => Some("nearly full"),
        Some(Band::CriticallyFull) => Some("critically full"),
        Some(Band::Healthy) | None => None,
    };
    let filling = |why| Taint {
        key: DISK_FILLING.to_owned(),
        effect: Effect::PreferNot,
        why,
    };
    if let Some(band) = band {
        taints.push(filling(format!("its disk guard says its disk is {band}")));
    } else if let Some(Read { used, free }) = work.filter(Read::fills) {
        taints.push(filling(format!(
            "its work disk is filling, {used}% used with {free} GiB free"
        )));
    }
    let full = |why| Taint {
        key: DISK_FULL.to_owned(),
        effect: Effect::Never,
        why,
    };
    if machine.disk_band == Some(Band::CriticallyFull) {
        taints.push(full(format!(
            "its disk guard says its disk is critically full, so what it starts would \
             fail to write (work that frees it may tolerate {DISK_FULL})"
        )));
    } else if let Some(Read { used, .. }) = work.filter(Read::full) {
        taints.push(full(format!(
            "its work disk is {used}% used and takes no new work from {WORK_DISK_FULL_AT}% \
             (work that frees it may tolerate {DISK_FULL})"
        )));
    }
    taints
}

/// The bytes free of `machine`'s work disk where it is past its
/// first line, [`WORK_DISK_FILLS_AT`] hundredths used or under
/// [`WORK_DISK_KEEPS_FREE`] GiB free: what orders a machine heard
/// with room after every one whose work disk reads under, and the
/// fullest of them last. None where it says no work disk or one that
/// reads under both.
pub(super) fn free_past_its_line(machine: &Machine) -> Option<u64> {
    let disk = machine.work_disk?;
    Read::of(disk).filter(Read::fills).map(|_| disk.free)
}

/// What `taint`, which would rather not have the work, costs
/// `machine`. A disk filling costs the less ([`Weights::filling`])
/// only where it is its home's disk that fills and its work disk
/// doesn't: a guard clearing what has waited a while lightens
/// nothing of a work disk past its line.
pub(super) fn costs(machine: &Machine, taint: &Taint, weights: &Weights) -> f64 {
    let work_fills = (machine.work_disk.and_then(Read::of)).is_some_and(|work| work.fills());
    if taint.key == DISK_FILLING && machine.disk_band == Some(Band::Filling) && !work_fills {
        weights.filling
    } else {
        weights.rather_not
    }
}

/// The key a session's return to `machine` tolerates for its disks:
/// [`DISK_FULL`] where its work disk alone lays it. A session that
/// stood there is no new session, and a work disk at its line still
/// takes what it writes. None where its disk guard says its home's
/// disk critically full, where what a session writes would fail, a
/// returning one's too.
#[must_use]
pub fn a_return_tolerates(machine: &Machine) -> Option<String> {
    let guards = machine.disk_band == Some(Band::CriticallyFull);
    let full = (machine.work_disk.and_then(Read::of)).is_some_and(|work| work.full());
    (full && !guards).then(|| DISK_FULL.to_owned())
}

/// What a work disk reads.
#[derive(Clone, Copy)]
struct Read {
    /// The hundredths of it used, rounded down, so a disk a byte
    /// short of a line never reads as at it: what isn't free to its
    /// node's account of its size, what a filesystem keeps for root
    /// counting as used.
    used: u64,
    /// The GiB of it free, rounded down.
    free: u64,
}

impl Read {
    /// What `disk` reads, or none of a disk of no size or with more
    /// free than it holds, which no node says and no record reads
    /// ([`WorkDisk`]).
    fn of(disk: WorkDisk) -> Option<Self> {
        let taken = u128::from(disk.size.checked_sub(disk.free)?) * 100;
        let used = taken.checked_div(u128::from(disk.size))?;
        Some(Self {
            used: u64::try_from(used).ok()?,
            free: disk.free >> 30,
        })
    }

    /// Whether it is past either line a machine would rather not
    /// take work from.
    fn fills(&self) -> bool {
        self.used >= WORK_DISK_FILLS_AT || self.free < WORK_DISK_KEEPS_FREE
    }

    /// Whether it is past the line a machine takes no new work from.
    fn full(&self) -> bool {
        self.used >= WORK_DISK_FULL_AT
    }
}
