//! What wakes a read of a node's links files ahead of the next by
//! the clock: a change to one of them.
//!
//! A links file was read by the clock alone, so a machine whose line
//! was just written waited up to a whole beat to be dialled, which a
//! machine started for a session spends before its first act. The
//! folder of each file is watched for changes that name it, and one
//! wakes a read a moment after, once whoever writes it has had time
//! to end the write. However often a file changes, such reads stand
//! a second apart at the least. The reads by the clock go on as they
//! were, and where a folder can't be watched they alone find a
//! change. A file whose folder isn't there as its following begins
//! has no watch made for it.

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode};
use tokio::sync::mpsc;
use tokio::time::Instant;

/// How long after a change its file is read, so a write made in a
/// few steps is over by then.
const SETTLES: Duration = Duration::from_millis(200);

/// How far apart two reads a change wakes stand at the least.
const APART: Duration = Duration::from_secs(1);

/// The changes to a node's links files, as they wake a read.
pub(super) struct Woken {
    /// What hears them, kept for as long as they are waited on:
    /// dropped, it hears nothing more. None where no folder could be
    /// watched.
    _watcher: Option<RecommendedWatcher>,
    /// A change not yet read for. One waiting is all there is to
    /// keep: the files are read whole, for what they hold then.
    changes: mpsc::Receiver<()>,
    /// When a change last woke a read.
    last: Option<Instant>,
}

impl Woken {
    /// The changes to `files`, each heard through its folder, so a
    /// file moved in whole over the one before is heard as one
    /// written in place is.
    pub(super) fn of<'a>(files: impl Iterator<Item = &'a Path>) -> Self {
        let (mut names, mut folders) = (HashSet::<OsString>::new(), HashSet::<PathBuf>::new());
        for file in files {
            let Some(name) = file.file_name() else {
                continue;
            };
            let folder = file
                .parent()
                .filter(|folder| !folder.as_os_str().is_empty());
            let folder = folder.unwrap_or_else(|| Path::new("."));
            // One that isn't there stops the rest being watched.
            if folder.is_dir() {
                names.insert(name.to_owned());
                folders.insert(folder.to_owned());
            }
        }
        let (wakes, changes) = mpsc::channel(1);
        let hears = move |event: notify::Result<notify::Event>| {
            // A change that can't be read may be one of theirs.
            let ours = event.map_or(true, |event| {
                let one_of =
                    |path: &PathBuf| path.file_name().is_some_and(|name| names.contains(name));
                event.paths.iter().any(one_of)
            });
            if ours {
                // One waits already, or nothing waits on them now.
                let _ = wakes.try_send(());
            }
        };
        let new: Vec<(PathBuf, RecursiveMode)> = folders
            .into_iter()
            .map(|folder| (folder, RecursiveMode::NonRecursive))
            .collect();
        // None is made where no folder is there to watch: a watch is
        // a thread of its own, and one made for nothing ends hearing
        // nothing and wakes whoever waits on it from that thread.
        let watcher = if new.is_empty() {
            None
        } else {
            crate::watching::watcher(hears).ok()
        };
        let watcher = watcher.and_then(|mut watcher| {
            let took = crate::watching::watch_all(&mut watcher, &[], &new);
            took.contains(&true).then_some(watcher)
        });
        Self {
            _watcher: watcher,
            changes,
            last: None,
        }
    }

    /// Waits for a change to one of the files, then until it is
    /// [`SETTLES`] old and the read the last one woke [`APART`]
    /// behind. Never over where nothing is watched. Dropped part-way,
    /// it loses no change its caller doesn't then read for: the file
    /// is read after it either way.
    pub(super) async fn heard(&mut self) {
        if self.changes.recv().await.is_none() {
            return std::future::pending().await;
        }
        let settled = Instant::now() + SETTLES;
        let apart = self.last.map_or(settled, |last| last + APART);
        tokio::time::sleep_until(settled.max(apart)).await;
        // What changed meanwhile is read with it.
        while self.changes.try_recv().is_ok() {}
        self.last = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::Woken;

    // A watch is a thread of its own. Made for a file with no folder
    // to watch, it hears nothing and ends, and its ending wakes
    // whoever waits on it from that thread.
    #[test]
    fn a_file_whose_folder_is_not_there_has_no_watch_made_for_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("not-there").join("vias");
        let before = crate::watching::made();

        let _woken = Woken::of(std::iter::once(file.as_path()));

        assert_eq!(
            crate::watching::made() - before,
            0,
            "no watch is made where there is no folder to watch"
        );
    }
}
