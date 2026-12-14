//! Measuring what a pass took: when it settles the disk to see what came
//! free, what that teaches of each kind, and which groups it counts as
//! stalled. Apart from the pass itself so neither file passes 800 lines.

use super::{Disk, Learned, Report, STALL_BATCHES, STALL_FLOOR, STALL_SHARE};
use crate::band::{Space, Thresholds};
use crate::plan::{Candidate, Group};
use crate::units::float;
use std::collections::{BTreeMap, BTreeSet};
use std::io;

/// Stalled batches running, by group, and the groups given up on.
#[derive(Default)]
pub(super) struct Stalls {
    running: BTreeMap<Group, usize>,
    pub(super) given_up: BTreeSet<Group>,
}

impl Stalls {
    /// Counts a stalled batch against each of its groups, giving up on a
    /// group once it has stalled `STALL_BATCHES` times running.
    fn count(&mut self, groups: Vec<Group>) {
        for group in groups {
            let count = self.running.entry(group).or_default();
            *count += 1;
            if *count >= STALL_BATCHES {
                self.given_up.insert(group);
            }
        }
    }
}

/// What a pass has taken and not yet measured. A pass reaching for room
/// plans its next batch by what the last freed, so it measures each. A
/// routine pass takes all that's due whatever a measure says, and each
/// measure waits out a commit of the filesystem's, so it measures once
/// what it took predicts `STALL_FLOOR`, under which a measure is of
/// whoever else writes, or as it ends. On 13 December a laptop's upkeep
/// took 285 temp folders in 1,257 s, 569 s of it settling 21 batches of
/// 6 MiB each, with 12,000 more folders offered, 1,326 of them due by
/// the next pass's count. What it holds is taught as
/// one, each kind by its share of the listed size, as the kinds of one
/// batch always were: a routine pass teaches the more coarsely where
/// two kinds meet under the floor, and a pass reaching for room, which
/// plans by what is taught, still measures every batch.
#[derive(Default)]
pub(super) struct Unmeasured {
    /// The free space before the first of them was taken.
    before: u64,
    pub(super) predicted: u64,
    taken: Vec<Candidate>,
    groups: Vec<Group>,
    /// How many batches it holds. Only one that predicted `STALL_FLOOR`
    /// by itself counts as stalled where it frees little, and `take`
    /// keeps a take that predicts it from joining others: smaller
    /// batches measured together are swamped by a writer as each was.
    /// One that follows held takes ends where they reach the floor
    /// together, so it can pass the floor by under a take, uncounted.
    batches: usize,
}

impl Unmeasured {
    pub(super) fn is_empty(&self) -> bool {
        self.taken.is_empty()
    }

    /// The listed size of all it holds.
    pub(super) fn listed(&self) -> u64 {
        self.taken.iter().map(|taken| taken.size).sum()
    }

    /// Takes in a batch of `groups` that the plan `predicted` to free so
    /// much, taken from a disk with the space `before` it.
    pub(super) fn add(
        &mut self,
        before: &Space,
        predicted: u64,
        batch: &[&Candidate],
        groups: Vec<Group>,
    ) {
        if self.taken.is_empty() {
            self.before = before.free;
        }
        self.predicted += predicted;
        self.batches += 1;
        self.taken.extend(batch.iter().map(|&taken| taken.clone()));
        for group in groups {
            if !self.groups.contains(&group) {
                self.groups.push(group);
            }
        }
    }

    /// Settles the disk and measures what this holds, where it holds
    /// anything, leaving it empty: what came free is counted in `report`
    /// and taught to `learned`, unless it was so little that the batch
    /// stalled, which `stalls` then counts.
    ///
    /// # Errors
    ///
    /// When the disk won't settle or say its space, all this held
    /// being said in `report` as taken and unmeasured.
    pub(super) fn measure(
        &mut self,
        disk: &mut impl Disk,
        thresholds: &Thresholds,
        report: &mut Report,
        learned: &mut Learned,
        stalls: &mut Stalls,
    ) -> io::Result<()> {
        if self.is_empty() {
            return Ok(());
        }
        let whole = std::mem::take(self);
        let after = match settled(disk, report) {
            Ok(space) => space,
            Err(error) => {
                report.unmeasured = whole.listed();
                return Err(error);
            }
        };
        // A disk can fill under what a pass takes, and this is the
        // last measure of one that ends waiting.
        report.found(thresholds, &after);
        let freed = after.free.saturating_sub(whole.before);
        report.freed += freed;
        let stalling = float(freed) < float(whole.predicted) * STALL_SHARE;
        if stalling {
            // A stalled batch teaches nothing.
            if whole.batches == 1 && whole.predicted >= STALL_FLOOR {
                stalls.count(whole.groups);
            }
            return Ok(());
        }
        for group in whole.groups {
            stalls.running.remove(&group);
        }
        credit(learned, &whole.taken, freed);
        Ok(())
    }
}

/// The disk's space once it has settled what a pass took, the settle
/// and its wait counted in `report`, or why it wouldn't settle or say.
fn settled(disk: &mut impl Disk, report: &mut Report) -> io::Result<Space> {
    let began = disk.now();
    let settled = disk.settle();
    report.settles += 1;
    report.settled += disk.now() - began;
    settled.and_then(|()| disk.space())
}

/// Teaches what a measured batch freed, each kind credited its share of the
/// batch's logical bytes.
fn credit(learned: &mut Learned, batch: &[Candidate], freed: u64) {
    let logical: u64 = batch.iter().map(|candidate| candidate.size).sum();
    for candidate in batch {
        let share = float(candidate.size) / float(logical.max(1));
        learned.learn(candidate.class, float(candidate.size), float(freed) * share);
    }
}
