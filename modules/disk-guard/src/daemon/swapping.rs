//! What a guard's own thread does at each beat: its status's heartbeat,
//! and besides it the least of each disk it watches that was in use
//! each day (`crate::least`), for the machine's guard what each disk
//! was written each day (`crate::written`) and, for the account's
//! guard, the read of
//! swap that keeps each day's most (`crate::swap`). One keeper of swap
//! is enough for a machine, and the account's guard is the one whose
//! state its own account can read; a disk's least is kept by each guard
//! that watches it, since a home on a disk of its own is watched by the
//! account's alone: by each that writes a status, which is what names
//! the disks it watches, so a guard run with none keeps no day.

use super::status::{Beaten, By};
use super::{Guard, wall_now};
use crate::config::Scope;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

/// Each place the status `beaten` holds: none until this guard has a
/// status of its own, which names the disks it watches.
fn watched(beaten: &Mutex<Beaten>) -> Vec<PathBuf> {
    let beaten = beaten.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(status) = beaten.status.as_ref() else {
        return Vec::new();
    };
    let disks = status.filesystems.iter();
    disks.map(|disk| disk.path.clone()).collect()
}

/// What the status `beaten` holds of each disk, its wear among it:
/// nothing until this guard has a status of its own.
fn disks(beaten: &Mutex<Beaten>) -> Vec<crate::disks::DiskStatus> {
    let beaten = beaten.lock().unwrap_or_else(PoisonError::into_inner);
    let status = beaten.status.as_ref();
    status.map_or_else(Vec::new, |status| status.disks.clone())
}

/// What a beat's measures read of each place it measured: the disk
/// it is on and what it has in use, or none where either won't say.
type Read = Arc<Mutex<Vec<crate::least::Watched>>>;

/// A measure that keeps in `read`, beside what `measure` answers of
/// a place, the disk it is on and what it has in use, read of one
/// disk (`least::of_one_disk`). The heartbeat's thread keeps each
/// disk's day from the measure its beat makes: asked again for the
/// day, a disk that a beat is out on held this thread too, and no
/// beat was left to stamp the status.
fn reading(measure: crate::filesystem::Measure, read: Read) -> crate::filesystem::Measure {
    Arc::new(move |path: &Path| {
        let disk = || crate::pool::pool(path).ok();
        let mut found = None;
        let space = || {
            let space = measure(path);
            let said = space.as_ref().ok().map(|space| (space.total, space.free));
            found = Some(space);
            said
        };
        let day = crate::least::of_one_disk(disk, space);
        let mut read = read.lock().unwrap_or_else(PoisonError::into_inner);
        read.push((path.to_owned(), day));
        drop(read);
        // Unasked where the place wouldn't say which disk it is on.
        found.unwrap_or_else(|| measure(path))
    })
}

impl Guard {
    /// The beat `beat_always`'s thread makes every `HEARTBEAT_EVERY`.
    pub fn beats(&self) -> Box<dyn FnMut() + Send> {
        let (beaten, read) = (Arc::clone(&self.beaten), Read::default());
        let state = self.state().to_owned();
        let measure = reading(Arc::clone(&self.measure), Arc::clone(&read));
        let mut beat = self.beating_by(measure, By::Heartbeat);
        // The machine's is for every account to read; an account's
        // guard keeps its own to its account, as it does swap's most.
        let shared = self.config.scope == Scope::System;
        let mut least = crate::least::Keeper::new(self.state().to_owned(), shared);
        let meminfo = self.processes.join("meminfo");
        let mut swap = (self.config.scope == Scope::User)
            .then(|| crate::swap::Keeper::new(self.state().to_owned(), meminfo));
        // The machine's guard is the one that asks the disks' health,
        // which only root may. The disks are the kernel's, in the `sys`
        // beside its `proc`.
        let mut written = shared.then(|| {
            let block = self.processes.with_file_name("sys").join("block");
            crate::written::Keeper::new(self.state().to_owned(), self.processes.clone(), block)
        });
        Box::new(move || {
            // What a beat that unwound read is no reading of this
            // one's: left, the place's older reading was found
            // first and kept as this beat's day.
            (read.lock().unwrap_or_else(PoisonError::into_inner)).clear();
            beat();
            // A place is asked which disk it is on with the status let
            // go, about the beat's own measure of it. One that won't
            // say, or that the beat left to another's measure, has no
            // day to keep at this beat, and is watched all the same. A
            // place whose disk was unmounted since the status named it
            // is a folder on the disk beneath, which says that disk's
            // number: its reading is kept as that disk's, beside the
            // days of its own.
            let read = std::mem::take(&mut *read.lock().unwrap_or_else(PoisonError::into_inner));
            let places: Vec<_> = watched(&beaten)
                .into_iter()
                .map(|path| {
                    let day = read.iter().find(|(place, _)| *place == path);
                    let day = day.and_then(|(_, day)| *day);
                    (path, day)
                })
                .collect();
            let said = written.as_ref().map(|_| disks(&beaten));
            // The step out, nothing is kept either; and what is
            // kept is held as out on the guard's state until the
            // last keeper has written. Held once the status is
            // read, which a write of the step's can hold: held
            // before, this thread's wait for the status read as
            // a write into the state that nobody had made.
            let Some(_kept) = Beaten::keeps(&beaten, &state) else {
                return;
            };
            let now = wall_now();
            least.beat(now, places);
            if let (Some(written), Some(said)) = (written.as_mut(), said) {
                written.beat(now, &said);
            }
            if let Some(swap) = swap.as_mut() {
                swap.beat(now);
            }
        })
    }
}
