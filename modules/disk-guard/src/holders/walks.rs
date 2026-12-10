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
//!
//! A rest is of the folder that was walked and not of its path, ends
//! with any clear of the guard's own that took from the place since,
//! and holds on no disk that is nearly full, where which place grew is
//! worth every walk. The day bounds which measure may still take the
//! size, so the size a holder says is older by the wait for the next
//! measure, and it says the day and minute it is of.

use crate::anchor::{Counted, Dir, Ended};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// What walks an open place for its size, until told to stop.
pub type Walk<'a> = dyn Fn(&Dir, &mut Counted, &dyn Fn() -> bool) -> Result<u64, Ended> + 'a;

/// The walk a measure makes of a place: its size as `Dir::size_until`
/// gives it.
pub fn size(dir: &Dir, counted: &mut Counted, stop: &dyn Fn() -> bool) -> Result<u64, Ended> {
    dir.size_until(counted, stop)
}

/// Why a walk gave its place no size, or one short of what lies there,
/// in words for the guard's log; none where it sized the place whole. A
/// place whose own folder won't list is said to hold nothing until a
/// measure lists it, and one short by a folder is said at that size, so
/// the log is where either shows.
#[must_use]
pub fn short(bytes: &io::Result<u64>, counted: &Counted) -> Option<String> {
    match (bytes, counted.faults()) {
        (Err(error), _) => Some(format!("its own folder wouldn't list: {error}")),
        (Ok(_), Some((1, first))) => Some(format!("it left out {first}")),
        (Ok(_), Some((faults, first))) => {
            Some(format!("it left out {faults} names, the first {first}"))
        }
        (Ok(_), None) => None,
    }
}

/// What the guard's log says of a measure's places that weren't sized
/// whole: how many, and the first with why; none where each was. Said
/// there alone: a place's size says nothing of what a fault hid from
/// its walk, and a walk's line counts none.
#[must_use]
pub fn left_short(short: &[(PathBuf, String)]) -> Option<String> {
    let (place, why) = short.first()?;
    Some(format!(
        "the measure of what holds the disks couldn't size {} of its places whole; the \
         first, {}: {why}",
        short.len(),
        place.display()
    ))
}

/// How much a walk read from the disk, in bytes, from which its place is
/// costly and rests. A walk reads only what the page cache doesn't hold,
/// so one that read little is cheap to make again whatever lies there.
pub const COSTLY: u64 = 16 << 20;

/// How long a costly place's size stands before it is walked again, in
/// seconds: a day, within which the ledger reads a day's growth.
pub const RESTS: f64 = 86_400.0;

/// How many of a measure's costliest walks the journal names.
pub const SAID: usize = 3;

/// How long a walk whose reads can't be told takes, in seconds, from
/// which the journal names it: as on a Mac, which tells no reads.
pub const SLOW: f64 = 5.0;

/// The most paths clears took from that are kept. Past it the root
/// stands for them all, and no place rests on an older walk.
pub const CLEARS: usize = 4096;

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
/// disk, or none where that can't be told, why its size isn't kept by
/// a stamp, where it isn't, and the device and inode of the folder it
/// walked, or none in a file kept before they were.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LastWalk {
    pub at: f64,
    pub bytes: u64,
    pub seconds: f64,
    pub read: Option<u64>,
    pub unkept: Option<Unkept>,
    #[serde(default)]
    pub folder: Option<(u64, u64)>,
}

impl LastWalk {
    /// Whether its size still stands at `now`, in wall seconds: it read
    /// `COSTLY` or more, gave a whole size, and is under `RESTS` old. A
    /// walk whose reads can't be told never rests, as on a Mac, nor one
    /// kept from ahead of now, the clock set back since. A clock set
    /// back by less than the walk's age lengthens the rest by as much:
    /// nothing kept across boots tells time that only goes on.
    #[must_use]
    pub fn rests(&self, now: f64) -> bool {
        let whole = !matches!(self.unkept, Some(Unkept::Missed | Unkept::Failed));
        let costly = self.read.is_some_and(|read| read >= COSTLY);
        whole && costly && (0.0..RESTS).contains(&(now - self.at))
    }

    /// Whether the folder now at its place, of the device and inode
    /// `here`, is the one it walked: one removed and made again by
    /// anything is another folder, whatever its path. A disk that
    /// hands a freed inode's number to the next folder made can have
    /// the two taken for one, until the day ends.
    #[must_use]
    pub fn walked(&self, here: Option<(u64, u64)>) -> bool {
        here.is_some() && self.folder == here
    }

    /// Whether the journal names it: it read `COSTLY` or more, or took
    /// `SLOW` or longer where its reads can't be told.
    #[must_use]
    pub fn said(&self) -> bool {
        self.read
            .map_or(self.seconds >= SLOW, |read| read >= COSTLY)
    }
}

/// Each path a clear of the guard's own took from, with when it last
/// did, in wall seconds.
pub type Clears = BTreeMap<PathBuf, f64>;

/// Notes in `clears` that a clear took from `path` at `at`, by where
/// the path lies with its links resolved, as a place's is. A command's
/// candidate is named for its folder and its source (`survey::named`),
/// so the folder is noted beside the name as it stands.
pub fn took(clears: &mut Clears, path: &Path, at: f64) {
    let folder = unnamed(path);
    for taken in std::iter::once(path).chain(folder.as_deref()) {
        if clears.len() >= CLEARS {
            // Every place lies under the root.
            let newest = clears.values().copied().fold(at, f64::max);
            *clears = Clears::from([(PathBuf::from("/"), newest)]);
        }
        let known = clears.entry(resolved(taken)).or_insert(at);
        *known = known.max(at);
    }
}

/// The folder a command's candidate runs in, where `path` is named as
/// `survey::named` names one, its mark after the folder's own name:
/// none for a path with no such mark. A folder whose own name holds
/// the mark reads as one too, which is why `took` keeps the path
/// beside it.
fn unnamed(path: &Path) -> Option<PathBuf> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let bytes = path.as_os_str().as_bytes();
    let name = bytes.iter().rposition(|byte| *byte == b'/')?;
    let mark = bytes[name..].iter().rposition(|byte| *byte == b'#')?;
    let folder = bytes[..name + mark].to_vec();
    Some(PathBuf::from(std::ffi::OsString::from_vec(folder)))
}

/// Where `path` lies with every link above it resolved, the path
/// itself often gone: by the nearest folder above it that is there.
fn resolved(path: &Path) -> PathBuf {
    for above in path.ancestors() {
        if let Ok(real) = std::fs::canonicalize(above) {
            // What is left below it is of no folder there to resolve.
            let below = path.strip_prefix(above).unwrap_or(Path::new(""));
            return real.join(below);
        }
    }
    path.to_owned()
}

/// Lets go of each clear a day or more before `now`, which no walk
/// that still rests is older than.
pub fn forget(clears: &mut Clears, now: f64) {
    clears.retain(|_, at| now - *at < RESTS);
}

/// Whether a clear took from `place` at `since` or after, by the
/// `clears` kept: one of a path within it, or of one holding it.
#[must_use]
pub fn cleared(clears: &Clears, place: &Path, since: f64) -> bool {
    clears
        .iter()
        .any(|(path, at)| *at >= since && (path.starts_with(place) || place.starts_with(path)))
}

/// The `SAID` costliest of `walks` that the journal names, by what
/// each read and then by how long it took, costliest first: a walk
/// whose reads can't be told comes after every one whose can.
#[must_use]
pub fn costliest(mut walks: Vec<(PathBuf, LastWalk)>) -> Vec<(PathBuf, LastWalk)> {
    walks.retain(|(_, walk)| walk.said());
    walks.sort_by(|(_, one), (_, other)| {
        (other.read, other.seconds)
            .partial_cmp(&(one.read, one.seconds))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    walks.truncate(SAID);
    walks
}

#[cfg(test)]
mod tests {
    use super::{COSTLY, LastWalk, SAID, SLOW, costliest, left_short, short};
    use crate::anchor::Counted;
    use std::ffi::OsStr;
    use std::io::Error;
    use std::path::PathBuf;

    #[test]
    fn a_walk_a_fault_left_short_or_unsized_says_what_it_left_out_and_why() {
        let mut counted = Counted::default();
        assert_eq!(short(&Ok(7), &counted), None, "a place sized whole");
        let interrupted = || Error::from_raw_os_error(libc::EINTR);
        let unlisted = short(&Err(interrupted()), &counted).unwrap_or_default();
        assert!(
            unlisted.starts_with("its own folder wouldn't list: ")
                && unlisted.contains("os error 4"),
            "a place that wouldn't list doesn't say what its call answered: {unlisted}"
        );
        counted.miss(OsStr::new("Caches"), &interrupted());
        let one = short(&Ok(7), &counted).unwrap_or_default();
        assert!(
            one.starts_with("it left out Caches: ") && one.contains("os error 4"),
            "a size short by a folder doesn't name it and what its call answered: {one}"
        );
        counted.miss(OsStr::new("Logs"), &Error::from_raw_os_error(libc::EIO));
        let two = short(&Ok(7), &counted).unwrap_or_default();
        assert!(
            two.starts_with("it left out 2 names, the first Caches: "),
            "a size short by two folders doesn't count them and name the first: {two}"
        );
        assert_eq!(
            left_short(&[]),
            None,
            "a measure that sized each place whole"
        );
        let places = [
            (PathBuf::from("/home/a/Library"), unlisted),
            (PathBuf::from("/home/a/src"), two),
        ];
        let line = left_short(&places).unwrap_or_default();
        assert!(
            line.contains("couldn't size 2 of its places whole")
                && line.contains("the first, /home/a/Library: its own folder wouldn't list: ")
                && line.contains("os error 4"),
            "the log's line doesn't count the places and say the first with why: {line}"
        );
    }

    #[test]
    fn the_costliest_walks_go_by_reads_then_seconds_and_cheap_ones_are_left_unnamed() {
        let walk = |name: &str, read: Option<u64>, seconds: f64| {
            let walk = LastWalk {
                at: 0.0,
                bytes: 0,
                seconds,
                read,
                unkept: None,
                folder: None,
            };
            (PathBuf::from(name), walk)
        };
        let named = |walks: Vec<(PathBuf, LastWalk)>| -> Vec<String> {
            let said = costliest(walks).into_iter();
            said.map(|(path, _)| path.display().to_string()).collect()
        };
        // Told reads first, the more the sooner, then the longer; a walk
        // whose reads are untold after them, and only once it is slow.
        let walks = vec![
            walk("untold and slow", None, 90.0),
            walk("cheap", Some(COSTLY - 1), 600.0),
            walk("costly and short", Some(COSTLY), 1.0),
            walk("costly and long", Some(COSTLY), 2.0),
            walk("untold and quick", None, SLOW - 0.5),
            walk("costliest", Some(2 * COSTLY), 0.1),
        ];
        assert_eq!(
            named(walks),
            ["costliest", "costly and long", "costly and short"],
            "the {SAID} costliest, a longer walk of two that read as much first"
        );
        // As on a Mac, where no reads are told: by how long each took.
        let untold = vec![
            walk("slow", None, SLOW),
            walk("quick", None, SLOW - 0.1),
            walk("slowest", None, 60.0),
        ];
        assert_eq!(named(untold), ["slowest", "slow"], "by seconds alone");
    }
}
