//! What is held in a folder, listed once and kept for as long as
//! nothing it was read of has moved.
//!
//! A listing ([`super::held`]) opens and reads every record in the
//! folder, looks for each one's socket and asks whether its holder
//! runs. A node asks what is held at every judgement of its
//! sessions, for every reading of presence a link's end takes and
//! each time it measures its machine: one at rest listed a folder of
//! twenty-one holds seven times a second, ten thousand opens a
//! minute, while nothing was held or let go in half an hour. Those
//! readers ask here.
//!
//! A listing stands, and is answered with nothing opened, while all
//! it was read of is as it was:
//!
//! - the folder's own stamp, which a name made, taken away or
//!   renamed in it moves: a record, a socket, a join's mark;
//! - each record's stamp, which a record written over where it lies
//!   moves, though a holder only ever renames one into place;
//! - whether each record's holder runs, asked as the listing asks
//!   it, since a holder killed where it stands writes nothing;
//! - and which boot the system says this is, as far as it has said
//!   ([`passed::boot_said`]).
//!
//! Two kinds of listing are never kept, and are made again at the
//! next ask as every listing was. One holding a record that says no
//! count of its joins, a holder's from before the count: its joins
//! are counted by the locks on their marks, which a join's end lets
//! go with no file written. And one made within [`SETTLES`] of the
//! last write it read of: a write sets a file's time by a clock that
//! ticks, so a write after the listing but inside the same tick
//! would leave the stamp as the listing read it. A listing made
//! later than that is told apart from every write after it, since
//! each sets a later time. What is left unseen is what the store's
//! own stamp leaves ([`crate::store::folder::Stamp`]): two changes
//! that move no written time, of a mode or a link, inside one tick
//! with the listing between them; and a folder not on a local disk,
//! where a stat may answer from a cache.
//!
//! A reader that keeps what it made of a listing asks whether that
//! listing stands yet ([`stands`]), which lists nothing: it does
//! while no name in the folder came or went, no record was written
//! and no holder ended, so whatever else the reader read beside the
//! holds there, by name, stands with it.
//!
//! A reader of another folder, as of the markers a harness lays for
//! its parked sessions, keeps what it read by the same stamps and
//! the same bound ([`Looked`]): the folder's own and each file's it
//! read, looked at before it read them.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use super::{Held, passed};

/// How long after the last write it read of a listing must be made
/// to be kept: past a tick of any clock a file system stamps by, the
/// coarsest of which counts in twos of seconds.
const SETTLES: Duration = Duration::from_secs(2);

/// What moves whenever a file or a folder is written or its standing
/// changes, read without opening it.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    /// The file system it lies in and its number there: a file
    /// renamed into place is another.
    file: (u64, u64),
    /// Its length and its mode.
    shape: (u64, u32),
    /// When it was last written: for a folder, when a name in it
    /// last came, went or changed.
    written: SystemTime,
    /// When anything of it last changed, as the system counts it.
    changed: (i64, i64),
}

impl Stamp {
    /// The stamp `looked` says; none where the look failed or says
    /// no time.
    fn of(looked: io::Result<fs::Metadata>) -> Option<Self> {
        let looked = looked.ok()?;
        Some(Self {
            file: (looked.dev(), looked.ino()),
            shape: (looked.len(), looked.mode()),
            written: looked.modified().ok()?,
            changed: (looked.ctime(), looked.ctime_nsec()),
        })
    }

    /// Whether it was last written more than [`SETTLES`] before
    /// `began`.
    fn settled_by(&self, began: SystemTime) -> bool {
        (self.written.checked_add(SETTLES)).is_some_and(|settled| settled < began)
    }
}

/// A folder and the files in it a reader chose, as they were looked
/// at before that reader read them: by their stamps, whether a file
/// came to the folder, went from it or was written since.
pub struct Looked {
    /// The folder looked at.
    dir: PathBuf,
    /// Its stamp, looked at before its names were.
    folder: Stamp,
    /// Each file chosen there, by its path, and its stamp.
    files: Vec<(PathBuf, Stamp)>,
}

impl Looked {
    /// Looks at `dir` and at each file in it that `chosen` takes,
    /// for a reader about to read them. None where what it reads
    /// can't be kept by the look: the folder or a file can't be
    /// looked at, as one that isn't there, or either was written
    /// within [`SETTLES`] of the look, when a write after it could
    /// leave a stamp as it was.
    #[must_use]
    pub fn at(dir: &Path, chosen: impl Fn(&Path) -> bool) -> Option<Self> {
        let began = SystemTime::now();
        let folder = Stamp::of(fs::metadata(dir))?;
        let mut files = Vec::new();
        for entry in fs::read_dir(dir).ok()? {
            let path = entry.ok()?.path();
            if chosen(&path) {
                let stamp = Stamp::of(fs::symlink_metadata(&path))?;
                files.push((path, stamp));
            }
        }
        let settled =
            folder.settled_by(began) && files.iter().all(|(_, stamp)| stamp.settled_by(began));
        settled.then(|| Self {
            dir: dir.to_owned(),
            folder,
            files,
        })
    }

    /// Whether the folder and each file chosen in it are as they
    /// were looked at: no name came to the folder or went from it,
    /// and no chosen file was written. It lists and opens nothing.
    #[must_use]
    pub fn stands(&self) -> bool {
        Stamp::of(fs::metadata(&self.dir)) == Some(self.folder)
            && (self.files.iter())
                .all(|(path, was)| Stamp::of(fs::symlink_metadata(path)) == Some(*was))
    }
}

/// All a listing was read of, by which it stands or doesn't.
struct Read {
    /// The folder's stamp, looked at before its names were.
    folder: Stamp,
    /// Each record there, by its path, and its stamp.
    records: Vec<(PathBuf, Stamp)>,
    /// The holder each record that read names, and whether it ran.
    holders: Vec<(u32, bool)>,
    /// Which boot the system had said this is.
    boot: (bool, bool),
}

impl Read {
    /// Whether all the listing of `dir` was read of is as it was.
    fn stands(&self, dir: &Path) -> bool {
        Stamp::of(fs::metadata(dir)) == Some(self.folder)
            && (self.records.iter())
                .all(|(path, was)| Stamp::of(fs::symlink_metadata(path)) == Some(*was))
            && (self.holders.iter()).all(|(holder, ran)| super::runs(*holder) == *ran)
            && passed::boot_said() == self.boot
    }
}

/// What was last listed in a folder, and what it was read of where
/// it is kept.
struct Kept {
    held: Arc<Vec<Held>>,
    read: Option<Read>,
}

impl Kept {
    /// Whether this listing of `dir` is kept and stands.
    fn stands(&self, dir: &Path) -> bool {
        self.read.as_ref().is_some_and(|read| read.stands(dir))
    }
}

/// What is kept of one folder: locked while it is listed, so readers
/// that ask together share one listing.
type Folder = Arc<Mutex<Option<Kept>>>;

/// What is kept of each folder asked of.
static FOLDERS: LazyLock<Mutex<HashMap<PathBuf, Folder>>> = LazyLock::new(Mutex::default);

/// Every session held in `dir` whose holder still runs, oldest
/// first, as [`super::held`] would list them now: the listing kept
/// where it stands, and one made now where it doesn't.
#[must_use]
pub fn held(dir: &Path) -> Arc<Vec<Held>> {
    let folder = {
        let mut folders = FOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(folders.entry(dir.to_owned()).or_default())
    };
    let mut kept = folder.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(kept) = &*kept
        && kept.stands(dir)
    {
        return Arc::clone(&kept.held);
    }
    let (held, read) = listed(dir);
    let held = Arc::new(held);
    *kept = Some(Kept {
        held: Arc::clone(&held),
        read,
    });
    held
}

/// Whether `held` is the listing kept of `dir` and stands yet: a
/// listing now would be read of all it was read of, unmoved. Not of
/// a listing that was never kept, nor of one made again since.
#[must_use]
pub fn stands(dir: &Path, held: &Arc<Vec<Held>>) -> bool {
    let folder = {
        let folders = FOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
        folders.get(dir).map(Arc::clone)
    };
    folder.is_some_and(|folder| {
        let kept = folder.lock().unwrap_or_else(PoisonError::into_inner);
        (kept.as_ref()).is_some_and(|kept| Arc::ptr_eq(&kept.held, held) && kept.stands(dir))
    })
}

/// What is held in `dir`, listed now, and what that was read of
/// where the listing may be kept. The stamps are looked at before
/// anything is read, so a change that comes while it is read moves
/// one of them from what is kept here.
fn listed(dir: &Path) -> (Vec<Held>, Option<Read>) {
    let began = SystemTime::now();
    let boot = passed::boot_said();
    let folder = Stamp::of(fs::metadata(dir));
    let records: Option<Vec<(PathBuf, Stamp)>> = (super::records(dir).into_iter())
        .map(|path| {
            let stamp = Stamp::of(fs::symlink_metadata(&path))?;
            Some((path, stamp))
        })
        .collect();
    let (mut holders, mut counted) = (Vec::new(), true);
    let held = super::held_seeing(dir, |one, runs| {
        holders.push((one.holder, runs));
        counted &= one.joined.is_some();
    });
    let read = folder.zip(records).and_then(|(folder, records)| {
        let settled =
            folder.settled_by(began) && (records.iter()).all(|(_, stamp)| stamp.settled_by(began));
        (counted && settled).then_some(Read {
            folder,
            records,
            holders,
            boot,
        })
    });
    (held, read)
}
