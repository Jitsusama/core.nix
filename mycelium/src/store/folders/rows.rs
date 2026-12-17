//! The machine rows of the claims folder, kept between asks.
//!
//! A node asks for every machine's row many times a turn, and each ask
//! listed the claims folder and parsed every row afresh: over a quarter
//! of all one node did, measured where some seventy machines link. So
//! the names listed and the rows parsed are kept, each by the stamp the
//! system gives its file, and read again only where that moved.
//!
//! A row is kept by the stamp of the file its name reaches, links
//! followed, since that is the file a read opens: where it lies, its
//! length, its mode and both its times, taken from the file as opened.
//! Whatever writes a row moves one of them, a rename into place and a
//! write in place alike, but two writes in one tick of the clock leave
//! one stamp. So a row read too soon after its last change is read
//! again at the next ask, and only one read later than that is kept.
//! What didn't parse is kept as no machine, by the same stamp; what
//! couldn't be opened or read is not kept, and is tried at each ask.
//!
//! The names are kept by the folder's own stamp, which every file made,
//! renamed or taken away there moves, the claims and staged writes
//! beside the rows among them: a listing then, with no row opened whose
//! stamp stands. A name made in the tick the folder was last listed in
//! leaves its stamp as it was, so a folder listed too soon after its
//! last change is listed again at the next ask, as a row is read,
//! and only a listing made later than that is kept. An entry the
//! system can't say is passed over, and that listing is not kept.
//!
//! Too soon is judged by the stamp's own modified time, a row's or
//! the folder's each by its own. One with no part of a second may be
//! of a file system that keeps whole seconds, so [`FRESH`] is waited;
//! one that shows a part of a second is of a file system that ticks at
//! a jiffy or finer, so [`FRESH_FINE`] is. Either sets this machine's
//! clock against the times its disk stamps, and the short one forgives
//! no skew between two clocks: it rests on every store lying on its
//! own machine's disk, never one another machine stamps. A stamp ahead
//! of the clock counts as changed just now.
//!
//! Nothing here holds a mark the node laid on a machine: the store lays
//! those on what this answers, at each ask.
//!
//! The files of another ending are kept the same way, by a keeping
//! of their own: the sessions gone are kept so ([`super::gone`]).
//!
//! A keeping may read each row with something laid over it that no
//! file of its own holds, as what a machine's record says since it
//! was written whole is ([`super::together`]). Its asker gives each
//! row's a number that moves where what is laid does, and such a row
//! is read again where that number moved as where its stamp did.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read as _};
use std::path::Path;
#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use rustix::fs::Stat;

use super::plain_at;
use crate::facts::Machine;

/// How long after a file's last change, in nanoseconds, a reading of it
/// may still miss a write, where its modified time shows no part of a
/// second: longer than the tick of a file system that keeps whole
/// seconds, or two.
const FRESH: i128 = 2_000_000_000;

/// The same where its modified time shows a part of a second, which
/// only a file system that ticks finer says: five times the slowest
/// jiffy and how far the clock it stamps from may trail this one.
const FRESH_FINE: i128 = 100_000_000;

#[cfg(test)]
thread_local! {
    /// How much later than the clock says this thread's asks are taken
    /// to come, as a test asks.
    static LATER: std::cell::Cell<std::time::Duration> =
        const { std::cell::Cell::new(std::time::Duration::ZERO) };
    /// When this thread's asks are taken to come, in nanoseconds since
    /// the epoch, where a test says so outright.
    static ASKED: std::cell::Cell<Option<i128>> =
        const { std::cell::Cell::new(None) };
    /// How many machine rows this thread's asks were handed copies of
    /// ([`super::marked`]).
    pub(crate) static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Now, in nanoseconds since the epoch, as a file's times are counted.
/// A clock that can't say reads as the epoch, before any file's times,
/// so nothing is kept by it.
pub(super) fn now() -> i128 {
    #[cfg(test)]
    if let Some(asked) = ASKED.get() {
        return asked;
    }
    let now = SystemTime::now();
    #[cfg(test)]
    let now = now + LATER.get();
    now.duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i128::try_from(since.as_nanos()).ok())
        .unwrap_or(0)
}

/// A time a file's stat says, in nanoseconds since the epoch. The
/// nanoseconds' type is each platform's own, so it is taken as whatever
/// widens without loss.
fn moment(seconds: i64, nanos: impl Into<i128>) -> i128 {
    i128::from(seconds) * 1_000_000_000 + nanos.into()
}

/// What the system says of a file or a folder, by which one state of it
/// is told from another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stamp {
    /// The device it lies on, which with its inode says which file it
    /// is: a link may come to lead to another.
    device: i128,
    /// Which file of that device it is.
    inode: u64,
    /// How many bytes it holds.
    len: i64,
    /// Its kind, and who may read or write it.
    mode: u64,
    /// When its bytes, or a folder's names, last changed.
    modified: i128,
    /// When anything of it last changed, the time above set by hand
    /// among them: no hand sets this one.
    changed: i128,
}

/// What a stamp says of a file's writing, which a rename leaves as
/// it was: its device, inode, length and when its bytes last
/// changed. A file renamed over another, or written in place, says
/// otherwise than the one it took the place of.
pub(super) type Written = (i128, u64, i64, i128);

/// What the file at `path` says of its writing.
pub(super) fn written_at(path: &Path) -> io::Result<Written> {
    let stamp = Stamp::of(&rustix::fs::stat(path)?);
    Ok((stamp.device, stamp.inode, stamp.len, stamp.modified))
}

impl Stamp {
    /// The stamp a stat says.
    pub(super) fn of(stat: &Stat) -> Self {
        Self {
            device: i128::from(stat.st_dev),
            inode: stat.st_ino,
            len: stat.st_size,
            mode: u64::from(stat.st_mode),
            modified: moment(stat.st_mtime, stat.st_mtime_nsec),
            changed: moment(stat.st_ctime, stat.st_ctime_nsec),
        }
    }

    /// Whether it last changed within [`FRESH`] of `now`, within
    /// [`FRESH_FINE`] where its modified time shows a part of a second,
    /// or after `now`: so lately that another change may bear the same
    /// stamp.
    pub(super) fn fresh(&self, now: i128) -> bool {
        let within = if self.modified % 1_000_000_000 == 0 {
            FRESH
        } else {
            FRESH_FINE
        };
        now - self.modified.max(self.changed) < within
    }
}

/// What is kept of one row's file.
#[derive(Debug)]
struct Row<T> {
    /// The file's stamp as it was opened.
    stamp: Stamp,
    /// The number of what was laid over it as it was read, where its
    /// asker said one.
    laid: Option<u64>,
    /// Whether it was read while fresh, so it is read again.
    fresh: bool,
    /// What its bytes said, a machine in a row; none where they
    /// didn't parse.
    said: Option<T>,
}

/// What is kept of the claims folder's listing.
#[derive(Debug)]
struct Listed {
    /// The folder's stamp, taken before it was listed.
    stamp: Stamp,
    /// Whether it was listed while fresh, or not whole, so it is
    /// listed again.
    fresh: bool,
    /// The names of its rows.
    names: BTreeSet<String>,
}

/// What was last read of the claims folder.
#[derive(Debug)]
struct Kept<T> {
    /// Its listing; none where it was never listed, or last couldn't be.
    listed: Option<Listed>,
    /// Each row read, by its file's name.
    rows: BTreeMap<String, Row<T>>,
}

/// The files of one ending in a claims folder, kept between asks: its
/// machine rows, or what else is read as they are.
#[derive(Debug)]
pub(super) struct Rows<T = Machine> {
    /// Held while the folder is read, so whoever asks beside waits and
    /// takes that reading: a link asks away from the node's one thread.
    kept: Mutex<Kept<T>>,
    /// Each listing of the folder, for the tests that hold it to few.
    #[cfg(test)]
    listed: AtomicU64,
    /// Each row opened to be read.
    #[cfg(test)]
    opened: AtomicU64,
}

impl<T> Default for Rows<T> {
    fn default() -> Self {
        let (listed, rows) = (None, BTreeMap::new());
        Self {
            kept: Mutex::new(Kept { listed, rows }),
            #[cfg(test)]
            listed: AtomicU64::new(0),
            #[cfg(test)]
            opened: AtomicU64::new(0),
        }
    }
}

impl<T> Rows<T> {
    /// Hands `each` what every file of `claims` whose name ends with
    /// `ending` now says, as `parse` reads its bytes, with its name,
    /// in the order of the names; nothing where the folder can't be
    /// listed.
    pub(super) fn each(
        &self,
        at: (&Path, &str),
        parse: impl Fn(&[u8]) -> Option<T>,
        each: impl FnMut(&str, &T),
    ) {
        self.each_laid(at, None, |_| None, |_, bytes| parse(bytes), each);
    }

    /// Hands `each` those files as [`Self::each`] does, each read as
    /// `parse` reads its bytes under its name, and read again where
    /// the number `over` gives its name moved since it was kept. Where
    /// `only` names files, those alone are handed, in its order, and
    /// the folder is not listed nor anything asked of another file: an
    /// asker of one row among the many kept pays for that one.
    pub(super) fn each_laid(
        &self,
        (claims, ending): (&Path, &str),
        only: Option<&[String]>,
        over: impl Fn(&str) -> Option<u64>,
        parse: impl Fn(&str, &[u8]) -> Option<T>,
        mut each: impl FnMut(&str, &T),
    ) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let Kept { listed, rows } = &mut *kept;
        let now = now();
        let every = if only.is_some() {
            None
        } else {
            // Listed where its stamp moved since it last was, or where
            // it was last listed while fresh.
            let stamp = stamp_at(claims);
            let moved = |last: &Listed| last.fresh || Some(last.stamp) != stamp;
            if listed.as_ref().is_none_or(moved) {
                *listed = stamp.and_then(|stamp| {
                    #[cfg(test)]
                    self.listed.fetch_add(1, Ordering::Relaxed);
                    list(claims, ending, stamp, now)
                });
                if let Some(listed) = listed {
                    rows.retain(|name, _| listed.names.contains(name));
                }
            }
            let Some(listed) = listed.as_ref() else {
                return;
            };
            Some(&listed.names)
        };
        for name in (only.into_iter().flatten()).chain(every.into_iter().flatten()) {
            let path = claims.join(name);
            // Read where its file's stamp moved since it was kept, or
            // what is laid over it did, or where it was read while
            // fresh. One gone is kept no more.
            let stamp = stamp_at(&path);
            let laid = over(name);
            let anew = |row: &Row<T>| row.fresh || Some(row.stamp) != stamp || row.laid != laid;
            if rows.get(name).is_none_or(anew) {
                let read = stamp.and_then(|_| {
                    #[cfg(test)]
                    self.opened.fetch_add(1, Ordering::Relaxed);
                    let row = open(&path, now, |bytes| parse(name, bytes))?;
                    Some(Row { laid, ..row })
                });
                match read {
                    Some(row) => rows.insert(name.clone(), row),
                    None => rows.remove(name),
                };
            }
            if let Some(said) = rows.get(name).and_then(|row| row.said.as_ref()) {
                each(name, said);
            }
        }
    }

    /// How often a file was opened to be read here.
    #[cfg(test)]
    pub(super) fn opened(&self) -> u64 {
        self.opened.load(Ordering::Relaxed)
    }
}

/// The stamp of what `path` reaches, a link followed as an open follows
/// it: of the file a read would reach, never of a link that leads to
/// it. None where nothing is reached.
fn stamp_at(path: &Path) -> Option<Stamp> {
    rustix::fs::stat(path).ok().map(|stat| Stamp::of(&stat))
}

/// The names in `claims` that end with `ending`, a row's as the rows
/// are listed. Its stamp was `stamp` before it was listed, so a folder
/// changed as it is listed bears a later one than is kept. An entry
/// the system can't say is passed over, the rest answered, and the
/// listing counts as fresh, so the folder is listed again at the next
/// ask. None where it can't be listed at all.
fn list(claims: &Path, ending: &str, stamp: Stamp, now: i128) -> Option<Listed> {
    let mut whole = true;
    let names = fs::read_dir(claims)
        .ok()?
        .filter_map(|entry| {
            whole &= entry.is_ok();
            entry.ok()
        })
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(ending))
        .collect();
    Some(Listed {
        stamp,
        fresh: !whole || stamp.fresh(now),
        names,
    })
}

/// The row at `path` read anew, its bytes as `parse` reads them: none
/// where it can't be opened or read.
fn open<T>(path: &Path, now: i128, parse: impl Fn(&[u8]) -> Option<T>) -> Option<Row<T>> {
    let mut file = plain_at(path).ok()?;
    // Of the file as opened, and before it is read: one written as it
    // is read then bears a later stamp than the one kept.
    let stamp = Stamp::of(&rustix::fs::fstat(&file).ok()?);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    Some(Row {
        stamp,
        laid: None,
        fresh: stamp.fresh(now),
        said: parse(&bytes),
    })
}

#[cfg(test)]
impl super::Folders {
    /// How often this store, or any clone of it, listed the claims
    /// folder for its machine rows.
    fn rows_listed(&self) -> u64 {
        self.rows.listed.load(Ordering::Relaxed)
    }

    /// How often this store, or any clone of it, opened a machine row
    /// to read it.
    fn rows_opened(&self) -> u64 {
        self.rows.opened.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
pub(crate) mod tests;
