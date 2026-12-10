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
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

/// Each disk the status `beaten` holds, with what it had in use as the
/// last beat measured it: none until this guard has a status of its
/// own, which names the disks it watches.
fn in_use(beaten: &Mutex<Option<Status>>) -> Vec<(PathBuf, u64)> {
    let beaten = beaten.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(status) = beaten.as_ref() else {
        return Vec::new();
    };
    let disks = status.filesystems.iter();
    disks.map(|disk| (disk.path.clone(), disk.used)).collect()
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
            // that won't say has no day to keep. A place whose disk was
            // unmounted since the status named it is a folder on the
            // disk beneath, which says that disk's number: its reading
            // is kept as that disk's, beside the days of its own.
            let disks = in_use(&beaten).into_iter().filter_map(|(path, used)| {
                let disk = crate::pool::pool(&path).ok()?;
                Some((path, disk, used))
            });
            least.beat(now, disks);
            if let Some(swap) = swap.as_mut() {
                swap.beat(now);
            }
        })
    }
}
