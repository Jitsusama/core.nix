//! The plain files of the claims folder that are read by their path:
//! how one is opened, and what is kept of each between asks.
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

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::de::DeserializeOwned;

use super::rows::{Stamp, now};

/// How many files are kept at the most: several times what a
/// hundred machines' marks, asks, endings, tallies and ways come to.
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

/// What is kept of one file.
#[derive(Debug)]
struct File {
    /// Its stamp as it was opened.
    stamp: Stamp,
    /// Whether it was read while fresh, so it is read again.
    fresh: bool,
    /// What it held.
    held: Vec<u8>,
}

/// What the files of a claims folder read by their path last held,
/// which every clone of a store reads and keeps between asks.
#[derive(Debug, Default)]
pub(super) struct Files {
    /// Held while a file is read, so whoever asks beside waits and
    /// takes that reading: a link asks away from the node's one thread.
    kept: Mutex<BTreeMap<PathBuf, File>>,
}

impl Files {
    /// What the plain file at `path` holds, as [`read_plain`] reads
    /// it: from what is kept where its stamp stands, and else read
    /// and kept. Where nothing is there the stat's own error says
    /// so, as an open's would.
    pub(super) fn bytes(&self, path: &Path) -> io::Result<Vec<u8>> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let stamp = match rustix::fs::stat(path) {
            Ok(stat) => Stamp::of(&stat),
            Err(error) => {
                kept.remove(path);
                return Err(error.into());
            }
        };
        if let Some(file) = kept.get(path)
            && !file.fresh
            && file.stamp == stamp
        {
            return Ok(file.held.clone());
        }
        kept.remove(path);
        let mut file = plain_at(path)?;
        // Of the file as opened, and before it is read: one written
        // as it is read then bears a later stamp than the one kept.
        let stamp = Stamp::of(&rustix::fs::fstat(&file)?);
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        if bytes.len() <= KEPT_LARGEST {
            if kept.len() >= KEPT_MOST {
                kept.clear();
            }
            let (fresh, held) = (stamp.fresh(now()), bytes.clone());
            kept.insert(path.to_path_buf(), File { stamp, fresh, held });
        }
        Ok(bytes)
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
