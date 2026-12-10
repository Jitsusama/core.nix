//! What a guard's own thread does at each beat: its status's heartbeat,
//! and besides it the least of each disk it watches that was in use
//! each day (`crate::least`) and, for the account's guard, the read of
//! swap that keeps each day's most (`crate::swap`). One keeper of swap
//! is enough for a machine, and the account's guard is the one whose
//! state its own account can read; a disk's least is kept by each guard
//! that watches it, since a home on a disk of its own is watched by the
//! account's alone: by each that writes a status, which is what names
//! the disks it watches, so a guard run with none keeps no day.

use super::status::Status;
use super::{Guard, wall_now};
use crate::config::Scope;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

/// Each place the status `beaten` holds: none until this guard has a
/// status of its own, which names the disks it watches.
fn watched(beaten: &Mutex<Option<Status>>) -> Vec<PathBuf> {
    let beaten = beaten.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(status) = beaten.as_ref() else {
        return Vec::new();
    };
    let disks = status.filesystems.iter();
    disks.map(|disk| disk.path.clone()).collect()
}

/// The disk the place `path` is on and what it has in use, read of one
/// disk: the disk is asked before the measure and after, and where the
/// two differ, as when a mount lands between them, neither is kept,
/// since the bytes of one disk would be kept as a day of the other.
/// None where either won't say.
fn read(path: &Path) -> Option<(u64, u64)> {
    let disk = crate::pool::pool(path).ok()?;
    let space = crate::sys::space(path).ok()?;
    let still = crate::pool::pool(path).ok()? == disk;
    still.then(|| (disk, space.total.saturating_sub(space.free)))
}

impl Guard {
    /// The beat `beat_always`'s thread makes every `HEARTBEAT_EVERY`.
    pub fn beats(&self) -> Box<dyn FnMut() + Send> {
        let mut beat = self.beating();
        let beaten = Arc::clone(&self.beaten);
        // The machine's is for every account to read; an account's
        // guard keeps its own to its account, as it does swap's most.
        let shared = self.config.scope == Scope::System;
        let mut least = crate::least::Keeper::new(self.state().to_owned(), shared);
        let meminfo = self.processes.join("meminfo");
        let mut swap = (self.config.scope == Scope::User)
            .then(|| crate::swap::Keeper::new(self.state().to_owned(), meminfo));
        Box::new(move || {
            beat();
            let now = wall_now();
            // The lock is let go before a disk is asked which it is. One
            // that won't say has no day to keep, and is watched all the
            // same. A place whose disk was unmounted since the status
            // named it is a folder on the disk beneath, which says that
            // disk's number: its reading is kept as that disk's, beside
            // the days of its own.
            let disks = watched(&beaten).into_iter().map(|path| {
                let read = read(&path);
                (path, read)
            });
            least.beat(now, disks);
            if let Some(swap) = swap.as_mut() {
                swap.beat(now);
            }
        })
    }
}
