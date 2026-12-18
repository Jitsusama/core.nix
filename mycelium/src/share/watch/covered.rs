//! The records' store heard by one root, in the place of a path a
//! record.
//!
//! macOS's file-events stream is told to watch each path's own root, and
//! for as long as it runs it holds open a descriptor for the path and
//! for every folder above it. A watch of one path a record so held some
//! twelve descriptors a record a link, which took a Mac's node past the
//! 10,240 its system counts to as it starts a program with a pipe:
//! nothing the node started so began. A stream hears everything under a
//! path it is given at no cost a folder, so on a Mac the store is given
//! once, whole, and a record under it costs the watcher nothing.
//!
//! The root hears every record of the machine, this end's or not. What
//! it hears of a record this end doesn't watch is let go as the watcher
//! tells of it, by the first name of its path under the store, before
//! anything is kept of it. A record that is a link out of the store is
//! not under the root as the system sees it, so it is watched by its
//! own path, and said. Linux's watch holds no descriptor a path, and a
//! root there would hear every record of the machine for nothing, so it
//! names each record, as it did.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use notify::{EventKind, Watcher};

use super::Watch;

/// The records one root hears for a watch, which the watcher's own
/// thread reads to let the rest go.
pub(super) struct Wanted {
    /// The store, as the watch names it.
    root: PathBuf,
    /// The store with every link in it resolved, once it is there.
    resolved: Option<PathBuf>,
    /// The records this end watches, by their quests' ids.
    records: BTreeSet<String>,
}

impl Wanted {
    /// The `records` wanted of the store at `root`, which the system
    /// may name as `resolved`.
    pub(super) fn holding(root: PathBuf, resolved: Option<PathBuf>, records: &[&str]) -> Self {
        Self {
            root,
            resolved,
            records: records.iter().map(|id| (*id).to_owned()).collect(),
        }
    }

    /// Whether a change of `kind` at `path` is let go unheard.
    pub(super) fn drops(&self, _path: &Path, _kind: EventKind) -> bool {
        false
    }
}

#[cfg(test)]
impl Watch {
    /// A watch that hears `records` by one root whatever the machine,
    /// by `counting`, as [`Watch::counted`] makes one.
    pub(in crate::share) fn counted_under_one_root(
        scratch: PathBuf,
        records: PathBuf,
        counting: impl Watcher + Send + 'static,
    ) -> Self {
        Self::counted(scratch, records, counting)
    }

    /// A watch that hears `records` by one root whatever the machine,
    /// by the system's own watcher.
    pub(in crate::share) fn under_one_root(scratch: PathBuf, records: PathBuf) -> Self {
        Self::new(scratch, records)
    }
}
