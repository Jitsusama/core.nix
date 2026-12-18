//! What a quest's README said of keeping its documents home, and of
//! being its node's realm's, when it was last read ([`Said`]), kept
//! by the stamp the file had, so a README nothing wrote since is
//! looked at and not opened. A node at rest was asked the mark of
//! every quest it holds at each round its links judged in, by each
//! chemosense, and by its share and its own answers besides, and
//! read each README whole to say what it said the time before.
//!
//! A stamp tells one writing of a file from another but for two
//! within one tick of the file system's clock that leave it its
//! inode and its length. So what a README said is kept only where
//! the file had stood a while when it was read ([`SETTLED`]): one
//! read sooner after it was written is answered and read again at
//! the next ask, as each was before any was kept.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustix::fs::{AtFlags, FileType, Stat};
use rustix::io::Errno;

use super::folders::if_there;
use super::front::{Said, beginning, realm_of, said_by};
use super::{Missing, file_in, folder_in, root_at};

/// How long a README has stood unchanged, when it is read, for what
/// it said to be kept: longer than the tick any local file system
/// stamps a file by, the coarsest two seconds, so no second writing
/// in the tick of the one read can pass for it. A clock set back
/// makes a file read as written later than it is asked, which keeps
/// nothing of it.
const SETTLED: Duration = Duration::from_secs(2);

/// The most quests of one store of which what the README said is
/// kept, past which all kept of the store is let go and each read
/// afresh: four times what the index holds of a store at the most,
/// so no store the node lists has what is kept of it let go at
/// every pass over it, and some eight megabytes where a store is
/// that large.
const MOST: usize = 65_536;

/// What moves whenever a plain file is written: written whole by
/// rename it is a new inode, written in place its length or its time
/// moves, and its change time moves with either and can't be set.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    inode: u64,
    len: i64,
    modified: i128,
    changed: i128,
}

impl Stamp {
    /// The stamp a stat says, or none where it is of no plain file.
    fn of(stat: &Stat) -> Option<Self> {
        let plain = matches!(FileType::from_raw_mode(stat.st_mode), FileType::RegularFile);
        plain.then(|| Self {
            inode: stat.st_ino,
            len: stat.st_size,
            modified: moment(stat.st_mtime, stat.st_mtime_nsec),
            changed: moment(stat.st_ctime, stat.st_ctime_nsec),
        })
    }

    /// Whether the file had stood unchanged for [`SETTLED`] at `now`,
    /// a time read before the file was looked at: no writing after
    /// the look then shares the stamp.
    fn settled(&self, now: SystemTime) -> bool {
        let nanos = |since: Duration| i128::try_from(since.as_nanos()).ok();
        let now = now.duration_since(UNIX_EPOCH).ok().and_then(nanos);
        let stood = now.and_then(|now| now.checked_sub(self.changed));
        (stood.zip(nanos(SETTLED))).is_some_and(|(stood, settled)| stood > settled)
    }
}

/// A time a file's stat says, in nanoseconds since the epoch. Its
/// parts' types are each platform's own, so each is taken as
/// whatever widens without loss.
fn moment(seconds: impl Into<i128>, nanos: impl Into<i128>) -> i128 {
    seconds.into() * 1_000_000_000 + nanos.into()
}

/// What each quest's README said when last read, and the stamp it
/// had, by the store that holds it.
type Kept = BTreeMap<PathBuf, BTreeMap<String, (Stamp, Said)>>;

/// What the READMEs of each store this process reads said
/// ([`asked`]), no more than [`MOST`] quests of a store.
static SAID: Mutex<Kept> = Mutex::new(BTreeMap::new());

/// How a quest's README was answered ([`asked`]), each saying what
/// it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    /// With no README read: by what the README said when it was last
    /// read, where it stands as it stood, or because none could be
    /// read, which keeps its quest's documents home.
    Unread(Said),
    /// By its README, read to say so.
    Read(Said),
}

impl Asked {
    /// What the quest's README says.
    pub(super) fn said(self) -> Said {
        let (Self::Unread(said) | Self::Read(said)) = self;
        said
    }

    /// Whether the quest keeps its documents home.
    pub(crate) fn home(self) -> bool {
        self.said().home
    }

    /// Whether its README was read to say so, for a test that
    /// counts what a walk reads.
    #[cfg(test)]
    pub(crate) fn read(self) -> bool {
        matches!(self, Self::Read(_))
    }
}

/// What the README of the quest `quest` in `store` says
/// ([`said_by`]): read where the file was written since it was last
/// read, or was read too soon after it was written to be kept
/// ([`SETTLED`]), and else answered as it was then. The README is
/// found as an answer opens one, each name from the folder holding
/// it and never through a link; none where the store holds no such
/// quest or the quest no plain README.
pub(super) fn asked(store: &Path, quest: &str) -> Result<Option<Asked>, Missing> {
    // The clock is read before the file is looked at: a stall
    // between the two makes a README seem nearer its writing,
    // never longer stood.
    let now = SystemTime::now();
    let Some(root) = root_at(store)? else {
        return Ok(None);
    };
    let Some(folder) = folder_in(&root, quest)? else {
        return Ok(None);
    };
    Ok(asked_in((store, &folder), quest, now)?)
}

/// As [`asked`], of the quest whose folder in `store` is opened as
/// `folder`, for a reader that holds it open and read the clock as
/// `now` before it looked. A README that opens and can't be read is
/// answered as one that keeps its quest's documents home, and
/// nothing of it is kept.
pub(super) fn asked_in(
    (store, folder): (&Path, &fs::File),
    quest: &str,
    now: SystemTime,
) -> Result<Option<Asked>, Errno> {
    let looked = rustix::fs::statat(folder, "README.md", AtFlags::SYMLINK_NOFOLLOW);
    let Some(stamp) = if_there(looked)?.as_ref().and_then(Stamp::of) else {
        return Ok(None);
    };
    if let Some(said) = stood(store, quest, stamp) {
        return Ok(Some(Asked::Unread(said)));
    }
    let Some(readme) = file_in(folder, "README.md")? else {
        return Ok(None);
    };
    let realm = realm_of(store);
    let Ok(front) = beginning(&readme) else {
        return Ok(Some(Asked::Unread(Said::UNREAD)));
    };
    let said = said_by(&front, realm.as_deref());
    if stamp.settled(now) {
        keep(store, quest, (stamp, said), realm.as_deref());
    }
    Ok(Some(Asked::Read(said)))
}

/// What `quest`'s README in `store` said when it was last read, where
/// its stamp then was `stamp`.
fn stood(store: &Path, quest: &str, stamp: Stamp) -> Option<Said> {
    let kept = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    let (was, said) = kept.get(store)?.get(quest)?;
    (*was == stamp).then_some(*said)
}

/// Keeps what `quest`'s README in `store` `said` at its stamp, read
/// for a node of `realm`: nothing where the node that keeps the
/// store is of another realm by now, whose saying let go what was
/// kept ([`forget`]) and may have done so before this was.
fn keep(store: &Path, quest: &str, said: (Stamp, Said), realm: Option<&str>) {
    let mut kept = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    if realm_of(store).as_deref() != realm {
        return;
    }
    let quests = kept.entry(store.to_owned()).or_default();
    if quests.len() >= MOST {
        quests.clear();
    }
    quests.insert(quest.to_owned(), said);
}

/// Lets go what is kept of each quest of `store` that is none of
/// `held`, the quests its index holds, so what is kept goes with
/// the quests it is of.
pub(super) fn only(store: &Path, held: &BTreeSet<&str>) {
    let mut kept = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(quests) = kept.get_mut(store) {
        quests.retain(|quest, _| held.contains(quest.as_str()));
    }
}

/// Lets go what the READMEs of `store` said: what one says is
/// weighed with the realm of the node that keeps the store
/// ([`super::front::kept_in`]), so none read before a realm was
/// said answers after.
pub(super) fn forget(store: &Path) {
    let mut kept = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    kept.remove(store);
}
