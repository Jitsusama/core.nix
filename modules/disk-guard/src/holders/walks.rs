//! What each place's last walk cost, kept beside its size, so a place
//! costly to walk is sized at most once a day and the costliest say
//! themselves in the journal.
//!
//! A place whose subvolume is as it was is sized from what's kept and
//! read no further. That spares the folders that are subvolumes of their
//! own, as a broker's trees are, and none of those that lie in a home's
//! one subvolume, which every write anywhere in the home moves: on 10
//! December a laptop's measure spared 821 places and still read 7.8 GB
//! walking the rest, four times a day. Nothing tells a guard without
//! root what changed inside a subvolume, so what it can go by is what
//! the walk cost the last time. A size a day old misleads nobody: no
//! clear is chosen by it, and the holder says when it is of.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// How much a walk read from the disk, in bytes, from which its place is
/// costly and rests. A walk reads only what the page cache doesn't hold,
/// so one that read little is cheap to make again whatever lies there.
pub const COSTLY: u64 = 16 << 20;

/// How long a costly place's size stands before it is walked again, in
/// seconds: a day, within which the ledger reads a day's growth.
pub const RESTS: f64 = 86_400.0;

/// How many of a measure's costliest walks the journal names.
pub const SAID: usize = 3;

/// Why a walk's size isn't kept by its subvolume's stamp, so the place
/// is spared no walk however still it lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unkept {
    /// Nothing told a subvolume's record there: not Btrfs, or a kernel
    /// that won't say.
    Unstamped,
    /// Its subvolume changed within `sizes::SETTLED` of the ask, too
    /// fresh to tell from a change to come.
    Unsettled,
    /// A fault had the walk leave something out, so its size is short.
    Missed,
    /// The walk failed, and gave no size.
    Failed,
}

/// A place's last walk: when the measure that made it began, in wall
/// seconds, the size it gave, how long it took, what it read from the
/// disk, or none where that can't be told, and why its size isn't kept
/// by a stamp, where it isn't.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LastWalk {
    pub at: f64,
    pub bytes: u64,
    pub seconds: f64,
    pub read: Option<u64>,
    pub unkept: Option<Unkept>,
}

impl LastWalk {
    /// Whether its size still stands at `now`, in wall seconds: it read
    /// `COSTLY` or more, gave a whole size, and is under `RESTS` old. A
    /// walk whose reads can't be told never rests, as on a Mac, nor one
    /// kept from ahead of now, the clock set back since.
    #[must_use]
    pub fn rests(&self, now: f64) -> bool {
        let whole = !matches!(self.unkept, Some(Unkept::Missed | Unkept::Failed));
        let costly = self.read.is_some_and(|read| read >= COSTLY);
        whole && costly && (0.0..RESTS).contains(&(now - self.at))
    }
}

/// Whether a clear took from `place`, by the paths clears `took` from:
/// one within it, or one holding it.
#[must_use]
pub fn cleared(took: &BTreeSet<PathBuf>, place: &Path) -> bool {
    took.iter()
        .any(|path| path.starts_with(place) || place.starts_with(path))
}

/// The `SAID` costliest of `walks`, by what each read and then by how
/// long it took, costliest first.
#[must_use]
pub fn costliest(mut walks: Vec<(PathBuf, LastWalk)>) -> Vec<(PathBuf, LastWalk)> {
    walks.sort_by(|(_, one), (_, other)| {
        (other.read, other.seconds)
            .partial_cmp(&(one.read, one.seconds))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    walks.truncate(SAID);
    walks
}
