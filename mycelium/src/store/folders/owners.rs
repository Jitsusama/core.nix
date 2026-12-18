//! Whose process each of this machine's sessions is, handed to the
//! watch of processes' ends ([`Ends`]) by the look that reads it.
//!
//! A session's end is told by its process's, so the process a
//! presence names must reach that watch. Every store with a watch,
//! in every process on a machine, hears every write in the presence
//! folder, and a look parses each file that moved once. Were the
//! store's watch to learn the process from the file at each event
//! that names it, it would open the mesh's root and the presence
//! folder, judged, and read and parse the file on its own thread,
//! twice a whole write, ahead of the look that reads the same
//! file. At the far end of a worker's link every file written is
//! another machine's and names no process here; the watch thread
//! there, reading each so among its work, took two fifths of the
//! end's processor time, two thirds of that in the system.
//!
//! So the look hands on what it parses: each presence it reads
//! anew that says no machine carries its session, whose owner
//! lives, has its process watched from then, for as long as the
//! store's watch stands ([`Folders::hands`]). A reader told of a
//! change looks, so a process is watched by the first look after
//! its presence is written: one that ended before that look is
//! judged ended at it, as every session's is, and one that ends
//! after is told at once. An end is told only to the store's
//! readers, so a store nobody reads has none to tell. Where a
//! process can't be watched, as on a Mac, the watch of ends judges
//! every session on its own timer and takes nothing of what it is
//! handed.
//!
//! The watch itself reads every presence only as it begins, and
//! again once it may have missed a change
//! ([`Folders::watch_ends`]): what a look parsed before the watch
//! stood was handed to none.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use super::super::ends::Ends;
use super::{Facts, Folders, boot_id, records_in};

/// The watch of processes' ends that a store's one watch keeps, for
/// a look to hand a process to while that watch stands.
#[derive(Debug, Default)]
pub(super) struct Owners(Mutex<Weak<Ends>>);

impl Owners {
    /// Has every look hand its processes to `ends` from here on,
    /// until `ends` is let go.
    pub(super) fn stand(&self, ends: &Arc<Ends>) {
        // Whole whether or not its thread went on.
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(ends);
    }

    /// The watch of ends that stands, where one does.
    fn standing(&self) -> Option<Arc<Ends>> {
        let ends = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ends.upgrade()
    }
}

/// Watches the process `facts` name as their session's, where they
/// say no machine carries it and the process lives in this `boot`,
/// so its end is told by `ends`.
fn watches(ends: &Ends, facts: &Facts, boot: Option<&str>) {
    let owner = facts.owner.as_ref().filter(|_| facts.machine.is_none());
    if let Some(owner) = owner.filter(|owner| owner.lives(boot)) {
        ends.watch(owner.pid, || owner.lives(boot));
    }
}

impl Folders {
    /// Hands the process `facts` name, as a look parsed them anew
    /// from a presence, to the watch of ends this store's watch
    /// keeps, where one stands. A far session's names no process
    /// here, and is weighed first.
    pub(super) fn hands(&self, facts: &Facts) {
        if facts.machine.is_some() || facts.owner.is_none() {
            return;
        }
        if let Some(ends) = self.owners.standing() {
            watches(&ends, facts, boot_id().as_deref());
        }
    }

    /// Watches by `ends` the process of each living session of this
    /// machine's whose presence stands in the mesh this store keeps,
    /// each answered from what the last look kept where that stands
    /// at its file's stamp ([`Self::facts_of`]).
    pub(super) fn watch_ends(&self, ends: &Ends) {
        let Ok(presence) = self.folder("presence") else {
            return;
        };
        let boot = boot_id();
        for name in records_in(&presence) {
            if let Some(facts) = self.facts_of(&presence, &name) {
                watches(ends, &facts, boot.as_deref());
            }
        }
    }
}
