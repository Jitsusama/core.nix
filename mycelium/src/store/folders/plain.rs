//! The plain files of a folder that are read by their path, and the
//! names a folder holds: how a file is opened, and what is kept of
//! each between asks.
//!
//! A link asks for a machine's marks, the asks for its claim, its
//! endings and its tally, and for the names each way in keeps, many
//! times a second, and each ask opened and read its file afresh: a
//! node at rest was counted opening them some 26,000 times a minute.
//! So what each file held is kept by the stamp the system gives it,
//! as a machine's row is ([`super::rows`]): an ask stats the path,
//! and the file is opened only where its stamp moved since it was
//! kept, or where it was read too soon after its last change to be
//! sure of. Where the stat finds nothing, nothing is opened and what
//! was kept of that path is let go; what can't be opened or read, or
//! is no plain file, is not kept and is tried at each ask.
//!
//! The bytes are kept, not what they say, so each reader reads them
//! as it did. A file longer than [`KEPT_LARGEST`] is never kept, and
//! where [`KEPT_MOST`] are kept the next empties the keeping before
//! it is kept itself, so each is opened once more: the keeping holds
//! memory to a bound whatever a hand lays in the folder.
//!
//! A folder's names are kept the same way, by the folder's own
//! stamp, which every name made, renamed or taken away there moves:
//! the store asks which ways in the claims folder keeps at each ask
//! for a way, and the share asks who was given what many times a
//! second. A listing that met an entry the system couldn't say is
//! answered with that fault and is not kept, and no more folders'
//! names are kept than files.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use serde::de::DeserializeOwned;

use super::rows::{Stamp, now};

pub(super) mod at_end;

/// How many files are kept at the most, and how many folders'
/// names: several times what a hundred machines' marks, asks,
/// endings, tallies and ways come to.
const KEPT_MOST: usize = 4_096;

/// The longest file kept, in bytes: past what a day of a link that
/// drops each minute writes of its endings, the longest of them.
const KEPT_LARGEST: usize = 32 * 1024;

#[cfg(test)]
thread_local! {
    /// How many files this thread has tried to open to read, for the
    /// tests that hold a reader to few.
    pub(crate) static OPENED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// How many folders this thread has listed for their names, for
    /// the same tests.
    pub(crate) static LISTED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The plain file at `path`, opened to be read, a link followed. It is
/// opened without waiting, so a FIFO in its place never holds the
/// reader for a writer, and anything but a plain file reads as garbled.
pub(super) fn plain_at(path: &Path) -> io::Result<fs::File> {
    use rustix::fs::{Mode, OFlags};
    #[cfg(test)]
    OPENED.set(OPENED.get() + 1);
    let file = fs::File::from(rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is no plain file", path.display()),
        ));
    }
    Ok(file)
}

/// The file at `path`, opened to be read as [`fs::read`] opens one: a
/// link followed, and whatever stands there waited on as the system
/// waits on it.
fn any_at(path: &Path) -> io::Result<fs::File> {
    #[cfg(test)]
    OPENED.set(OPENED.get() + 1);
    fs::File::open(path)
}

/// What the plain file at `path` holds ([`plain_at`]), read afresh.
pub(super) fn read_plain(path: &Path) -> io::Result<Vec<u8>> {
    let mut file = plain_at(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The names a folder held as it was listed.
#[derive(Debug, Default)]
pub(crate) struct Named {
    /// Each name in it.
    pub(crate) names: BTreeSet<OsString>,
    /// The first fault met at an entry the system couldn't say, by
    /// its kind and its words: none where it said every one.
    pub(crate) unsaid: Option<(io::ErrorKind, String)>,
}

impl Named {
    /// The names that are words, in their order.
    pub(crate) fn said(&self) -> impl Iterator<Item = &str> {
        self.names.iter().filter_map(|name| name.to_str())
    }
}

/// The names in `folder`, listed afresh: an entry the system can't
/// say is passed over and its fault kept beside the rest.
///
/// # Errors
///
/// When the folder can't be listed at all.
pub(crate) fn listed(folder: &Path) -> io::Result<Named> {
    #[cfg(test)]
    LISTED.set(LISTED.get() + 1);
    let mut named = Named::default();
    for entry in fs::read_dir(folder)? {
        match entry {
            Ok(entry) => {
                named.names.insert(entry.file_name());
            }
            Err(error) if named.unsaid.is_none() => {
                named.unsaid = Some((error.kind(), error.to_string()));
            }
            Err(_) => {}
        }
    }
    Ok(named)
}

/// What is kept of one path.
#[derive(Debug)]
struct Last<T> {
    /// Its stamp as it was read.
    stamp: Stamp,
    /// Whether it was read while fresh, so it is read again.
    fresh: bool,
    /// What it held.
    held: T,
}

/// What each of some paths last held, by the stamp the system gives
/// it: [`KEPT_MOST`] of them at the most.
#[derive(Debug)]
struct Kept<T> {
    /// Held while a path is read, so whoever asks beside waits and
    /// takes that reading: a link asks away from the node's one thread.
    paths: Mutex<BTreeMap<PathBuf, Last<T>>>,
}

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Self {
            paths: Mutex::new(BTreeMap::new()),
        }
    }
}

impl<T: Clone> Kept<T> {
    /// What `path` holds: what is kept of it where its stamp stands,
    /// and else what `read` finds. `read` is handed the stamp a stat
    /// of the path said, and answers the stamp to keep its finding
    /// by, the finding, and whether it is one to keep. Where the stat
    /// finds nothing its own error says so, nothing is read, and what
    /// was kept of the path is let go.
    fn of(
        &self,
        path: &Path,
        read: impl FnOnce(Stamp) -> io::Result<(Stamp, T, bool)>,
    ) -> io::Result<T> {
        let mut paths = self.paths.lock().unwrap_or_else(PoisonError::into_inner);
        let stamp = match rustix::fs::stat(path) {
            Ok(stat) => Stamp::of(&stat),
            Err(error) => {
                paths.remove(path);
                return Err(error.into());
            }
        };
        if let Some(kept) = paths.get(path)
            && !kept.fresh
            && kept.stamp == stamp
        {
            return Ok(kept.held.clone());
        }
        paths.remove(path);
        let (stamp, held, keep) = read(stamp)?;
        if keep {
            if paths.len() >= KEPT_MOST {
                paths.clear();
            }
            let (fresh, held) = (stamp.fresh(now()), held.clone());
            paths.insert(path.to_path_buf(), Last { stamp, fresh, held });
        }
        Ok(held)
    }
}

/// What the files of a folder read by their path last held, and the
/// names of each folder asked for, which every clone of a store
/// reads and keeps between asks.
#[derive(Debug, Default)]
pub(crate) struct Files {
    /// What each file held.
    bytes: Kept<Vec<u8>>,
    /// The names each folder held.
    names: Kept<Arc<Named>>,
}

impl Files {
    /// What the plain file at `path` holds, as [`read_plain`] reads
    /// it: from what is kept where its stamp stands, and else read
    /// and kept. Where nothing is there the stat's own error says
    /// so, as an open's would.
    ///
    /// # Errors
    ///
    /// When the file can't be looked at, opened or read, or is no
    /// plain file.
    pub(super) fn bytes(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.read_by(path, plain_at)
    }

    /// What the file at `path` holds, as [`fs::read`] reads it, kept
    /// as [`Self::bytes`] keeps: for a file whose readers have always
    /// opened it so, whatever stands in its place.
    ///
    /// # Errors
    ///
    /// When the file can't be looked at, opened or read.
    pub(crate) fn bytes_of_any(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.read_by(path, any_at)
    }

    /// What the file at `path` holds, opened by `open`: from what is
    /// kept where its stamp stands, and else read and kept.
    fn read_by(&self, path: &Path, open: fn(&Path) -> io::Result<fs::File>) -> io::Result<Vec<u8>> {
        self.bytes.of(path, |_| {
            let mut file = open(path)?;
            // Of the file as opened, and before it is read: one written
            // as it is read then bears a later stamp than the one kept.
            let stamp = Stamp::of(&rustix::fs::fstat(&file)?);
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            let keep = bytes.len() <= KEPT_LARGEST;
            Ok((stamp, bytes, keep))
        })
    }

    /// The names `folder` holds ([`listed`]): from what is kept where
    /// its stamp stands, and else listed and kept, by the stamp it
    /// bore before it was listed, so one changed as it is listed
    /// bears a later one than is kept. A listing that met a fault at
    /// an entry is not kept.
    ///
    /// # Errors
    ///
    /// When the folder can't be looked at or listed.
    pub(crate) fn names(&self, folder: &Path) -> io::Result<Arc<Named>> {
        self.names.of(folder, |stamp| {
            let named = listed(folder)?;
            let keep = named.unsaid.is_none();
            Ok((stamp, Arc::new(named), keep))
        })
    }

    /// The file at `path` read as `T`, or nothing where it is gone,
    /// half-written or not of this kind.
    pub(super) fn read<T: DeserializeOwned>(&self, path: &Path) -> Option<T> {
        serde_json::from_slice(&self.bytes(path).ok()?).ok()
    }

    /// The mark of a time the file at `path` holds, if it holds one.
    pub(super) fn mark(&self, path: &Path) -> Option<i64> {
        let bytes = self.bytes(path).ok()?;
        std::str::from_utf8(&bytes).ok()?.trim().parse().ok()
    }
}

#[cfg(test)]
mod tests {
    mod kept;
    mod named;
}
