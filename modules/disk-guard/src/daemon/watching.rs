//! Which disks the guard watches: every one a source's folder, or the
//! store, lies on, and each for as long as that folder is there.

use super::{Guard, Watched};
use crate::band::Band;
use crate::clock::Tick;
use crate::config::Source;
use crate::decide::Fill;
use crate::pool::pool;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{fs, io};

/// The pool the folder `path` lies on. A path that isn't there, or is
/// no folder, lies on none. One that can't be looked up is an error:
/// a device that fails says so of its folders as readily as of its
/// room, and nothing then says the folder has left its disk.
fn lies_on(path: &Path) -> io::Result<Option<u64>> {
    let found = fs::metadata(path).and_then(|meta| {
        if meta.is_dir() {
            pool(path).map(Some)
        } else {
            Ok(None)
        }
    });
    match found {
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        found => found,
    }
}

/// Where the filesystem holding `path`, the pool `device`, is mounted:
/// the highest directory above it still on that pool, which is how a
/// person knows the disk, so a Btrfs pool is named by its topmost mount
/// rather than by whichever subvolume a source lies in. Failing that,
/// `path` itself.
fn mounted(path: &Path, device: u64) -> PathBuf {
    let Ok(mut top) = fs::canonicalize(path) else {
        return path.to_owned();
    };
    while let Some(above) = top.parent()
        && pool(above).is_ok_and(|above| above == device)
    {
        top = above.to_owned();
    }
    top
}

impl Guard {
    /// Notes every filesystem a source or the store lies on, keeping what
    /// was seen of those already watched, and those whose folder can't
    /// be looked up at this step. A user daemon watches the store
    /// when it looks after an account's generations, which free it.
    pub(super) fn watch(&mut self, tick: &Tick) {
        let mut seen: BTreeMap<u64, Watched> = BTreeMap::new();
        let lay_on: BTreeMap<PathBuf, u64> = self
            .watched
            .iter_mut()
            .flat_map(|(device, watched)| {
                let under = std::mem::take(&mut watched.under);
                under.into_iter().map(move |path| (path, *device))
            })
            .collect();
        let store = (self.config.system.is_some() || self.config.nix.profiles.is_some())
            .then_some(self.config.nix.store.as_path());
        for path in self
            .config
            .sources
            .values()
            .flat_map(Source::under)
            .chain(store)
        {
            // A folder that can't be looked up is held to lie where it
            // last did, so its disk stays watched with all that is
            // held of it, and the step's measure says what the disk
            // itself answers.
            let device = match lies_on(path) {
                Ok(Some(device)) => device,
                Ok(None) => continue,
                Err(_) => match lay_on.get(path) {
                    Some(device) => *device,
                    None => continue,
                },
            };
            if let Some(watched) = seen.get_mut(&device) {
                watched.under.insert(path.to_owned());
                continue;
            }
            let mut watched = self.watched.remove(&device).unwrap_or_else(|| {
                let at = mounted(path, device);
                let rest = self.emptied_before(tick, &at);
                Watched {
                    path: at,
                    band: Band::Healthy,
                    fill: Fill::default(),
                    space: None,
                    rest,
                    backing: crate::pool::backed_by(path),
                    reach: None,
                    measured_since: false,
                    left: None,
                    unmeasured: super::unmeasured::Failing::default(),
                    under: BTreeSet::new(),
                }
            });
            watched.under.insert(path.to_owned());
            seen.insert(device, watched);
        }
        // A guard started with spent builds unjudged knows only that some
        // disk holds them, so every disk it watches judges its own again;
        // a disk no longer watched has none left here to judge.
        if self.memory.spent_due && self.spent_on.is_empty() {
            self.spent_on = seen.keys().copied().collect();
        }
        self.spent_on.retain(|device| seen.contains_key(device));
        self.memory.spent_due = !self.spent_on.is_empty();
        self.watched = seen;
    }
}
