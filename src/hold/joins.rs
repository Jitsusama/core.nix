//! What a join counts where its holder can't. A holder counts the
//! terminals joined to it only from the build that brought the count,
//! and runs as the program it was started as for as long as its
//! session lives, so a session held since before then says no count,
//! whatever its node runs now. A join is a new process each time, of
//! the build on the path then, so it keeps the count itself: a mark
//! beside the hold's record, a file named `ID.NONCE.join`, locked
//! whole for as long as the join lives. The kernel lets the lock go
//! the moment the join dies, however it died, so nothing is asked of
//! a process and nothing waits on a clock.
//!
//! A mark is made only of a hold whose record says no count, and read
//! only of one ([`counting`]): a holder that counts stays the one
//! word. The join writes nothing in its mark. The node, which watches
//! the folder ([`telling`]), waits on each mark's lock and, as it is
//! let go, leaves in the mark's place one that says the time: the one
//! writer of when a terminal left.

use std::collections::HashSet;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use rustix::fs::{FlockOperation, flock};
use tokio::sync::mpsc;

use super::Held;

/// How a mark's name ends.
pub(super) const MARK: &str = "join";

/// Marks the hold whose holder serves `socket` as joined by this
/// process, where its record says no count: the mark, kept open and
/// locked until it is dropped or this process dies. None where its
/// holder counts, where its record can't be read, and where no mark
/// can be made, each of which leaves the hold counted as it was.
///
/// The mark is made under a dotted name, which no reader takes for
/// one, locked, and only then named, so it is never seen unlocked
/// while its join lives. It is opened as every file here is, closed
/// in whatever this process starts as that runs its own program, so
/// nothing but the join holds its lock past that instant.
pub(super) fn mark(socket: &Path) -> Option<fs::File> {
    let dir = socket.parent()?;
    let id = socket.file_stem()?.to_str()?;
    if !super::is_an_id(id) {
        return None;
    }
    let held = super::recorded(&dir.join(format!("{id}.json")))?;
    if held.joined.is_some() {
        return None;
    }
    let name = format!("{id}.{}.{MARK}", super::new_id());
    let making = dir.join(format!(".{name}"));
    let mark = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&making)
        .ok()?;
    let named = flock(&mark, FlockOperation::LockExclusive)
        .map_err(std::io::Error::from)
        .and_then(|()| fs::rename(&making, dir.join(name)));
    if named.is_err() {
        // One that couldn't be locked or named says nothing.
        let _ = fs::remove_file(&making);
        return None;
    }
    Some(mark)
}

/// How a mark stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stands {
    /// Its join lives: its lock is held.
    Joined,
    /// Its join has gone, at the time the node wrote in it.
    Left(jiff::Timestamp),
    /// Its join has gone and nothing says when yet, or it can't be
    /// read.
    Unsaid,
}

/// The marks in `dir`: the id of the hold each is of, and where it
/// lies. A name that is no mark's, a dotted one among them, is none.
fn marks(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let (id, nonce) = name
                .to_str()?
                .strip_suffix(MARK)?
                .strip_suffix('.')?
                .split_once('.')?;
            (super::is_an_id(id) && super::is_an_id(nonce)).then(|| (id.to_owned(), entry.path()))
        })
        .collect()
}

/// How the mark at `path` stands, read without waiting, through no
/// link and only from a plain file, as a record is.
fn stands(path: &Path) -> Stands {
    let Ok(mark) = super::open_small(path) else {
        return Stands::Unsaid;
    };
    if !mark.metadata().is_ok_and(|looked| looked.is_file()) {
        return Stands::Unsaid;
    }
    match flock(&mark, FlockOperation::NonBlockingLockShared) {
        Err(rustix::io::Errno::WOULDBLOCK) => Stands::Joined,
        Err(_) => Stands::Unsaid,
        Ok(()) => super::said_small(mark)
            .and_then(|said| said.trim().parse().ok())
            .map_or(Stands::Unsaid, Stands::Left),
    }
}

/// What marks standing as `marks` do count: as many terminals as
/// joins live; nobody, since the last time a join left, where none
/// lives and each says when it left; and no count where there is no
/// mark, or where one that has gone doesn't say when yet, which is
/// not known and never read as nobody there.
fn counted(marks: &[Stands]) -> (Option<u32>, Option<String>) {
    let live = marks.iter().filter(|one| **one == Stands::Joined).count();
    if live > 0 {
        return (Some(u32::try_from(live).unwrap_or(u32::MAX)), None);
    }
    let left: Option<Vec<jiff::Timestamp>> = marks
        .iter()
        .map(|one| match one {
            Stands::Left(at) => Some(*at),
            Stands::Joined | Stands::Unsaid => None,
        })
        .collect();
    match left.and_then(|left| left.into_iter().max()) {
        Some(last) => (Some(0), Some(last.to_string())),
        None => (None, None),
    }
}

/// Counts each hold in `dir` whose record says no count by the marks
/// its joins keep there, and leaves one whose holder counts as it is.
/// The folder is read once, and only if a hold needs it.
pub(super) fn counting(dir: &Path) -> impl FnMut(Held) -> Held {
    let mut read: Option<Vec<(String, Stands)>> = None;
    move |mut one| {
        if one.joined.is_some() {
            return one;
        }
        let all = read.get_or_insert_with(|| {
            marks(dir)
                .into_iter()
                .map(|(id, path)| (id, stands(&path)))
                .collect()
        });
        let its: Vec<Stands> = all
            .iter()
            .filter(|(id, _)| *id == one.id)
            .map(|(_, stands)| *stands)
            .collect();
        (one.joined, one.unjoined_since) = counted(&its);
        one
    }
}

/// What tells whoever watches a folder of holds that it changed, and
/// waits on the marks in it.
pub(super) struct Tell {
    dir: PathBuf,
    changed: mpsc::UnboundedSender<()>,
    /// The marks whose end is waited for, or was.
    waited: Arc<Mutex<HashSet<PathBuf>>>,
}

/// What tells of changes in `dir`, and what hears it. The marks
/// already there are waited on from now: one whose join went while
/// nothing watched is stamped now, later than it left and after any
/// start, so its hold reads as having lost a terminal.
pub(super) fn telling(dir: &Path) -> (Tell, mpsc::UnboundedReceiver<()>) {
    let (tell, told) = mpsc::unbounded_channel();
    let tell = Tell {
        dir: dir.to_owned(),
        changed: tell,
        waited: Arc::default(),
    };
    tell.waits();
    (tell, told)
}

impl Tell {
    /// Says the folder changed, and waits on any mark new to it.
    /// The node has stopped hearing once nothing receives this.
    pub(super) fn heard(&self) {
        self.waits();
        let _ = self.changed.send(());
    }

    /// Starts a wait on each mark not yet waited on: a thread that
    /// asks for its lock and is given it as its join goes. A thread
    /// that can't be started leaves its mark to the next change.
    fn waits(&self) {
        let marks = marks(&self.dir);
        let mut waited = self.waited.lock().unwrap_or_else(PoisonError::into_inner);
        waited.retain(|path| marks.iter().any(|(_, mark)| mark == path));
        for (id, path) in marks {
            if !waited.insert(path.clone()) {
                continue;
            }
            let (dir, tell, at) = (self.dir.clone(), self.changed.clone(), path.clone());
            let waiting = std::thread::Builder::new()
                .name("a join's end".to_owned())
                .spawn(move || {
                    ended(&dir, &id, &at);
                    let _ = tell.send(());
                });
            if waiting.is_err() {
                waited.remove(&path);
            }
        }
    }
}

/// Waits until the join that keeps the mark at `path`, of the hold
/// `id` in `dir`, has gone, then says the time in it where it says
/// none. A mark of a hold that lies there no more is removed instead,
/// and so is each older mark of this hold that says when its join
/// left, which the newer time says all of.
///
/// The lock asked for is one any number hold together, so a reader
/// never finds a mark locked by what waits on it and takes it for
/// joined. The time is written whole beside the mark and named in
/// its place, so two that wait on one mark each leave a time and
/// never the halves of two.
fn ended(dir: &Path, id: &str, path: &Path) {
    let Ok(mark) = super::open_small(path) else {
        return;
    };
    if !mark.metadata().is_ok_and(|looked| looked.is_file())
        || flock(&mark, FlockOperation::LockShared).is_err()
    {
        return;
    }
    if matches!(super::lies(dir, id), Ok(false)) {
        let _ = fs::remove_file(path);
        return;
    }
    let said = super::said_small(mark).and_then(|said| said.trim().parse().ok());
    let Some(left) = said.or_else(|| stamped(dir, path)) else {
        return;
    };
    for (other, older) in marks(dir) {
        let earlier =
            matches!(stands(&older), Stands::Left(at) if (at, older.as_path()) < (left, path));
        if other == id && earlier {
            let _ = fs::remove_file(older);
        }
    }
}

/// Leaves the time now in the place of the mark at `path` in `dir`,
/// answering it: none where it can't be written, which leaves the
/// mark saying nothing, as it did.
fn stamped(dir: &Path, path: &Path) -> Option<jiff::Timestamp> {
    let now = jiff::Timestamp::now();
    // Dotted, and no mark's name, so nothing reads it half written;
    // and this mark's own, so one left by a node that died writing
    // it is written over and holds nothing up.
    let writing = dir.join(format!(".{}.left", path.file_name()?.to_str()?));
    let written = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .mode(0o600)
        .open(&writing)
        .and_then(|mut file| file.write_all(now.to_string().as_bytes()))
        .and_then(|()| fs::rename(&writing, path));
    if written.is_err() {
        let _ = fs::remove_file(&writing);
        return None;
    }
    Some(now)
}
