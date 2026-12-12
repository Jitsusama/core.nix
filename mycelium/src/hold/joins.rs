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
//! writer of when a terminal left. A mark let go that says no time
//! yet still reads as a terminal lost, since when its join began,
//! which the mark's own file tells: the node's time only makes it
//! exact, so no wait that fails hides a loss.

use std::collections::HashSet;
use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rustix::fs::{FlockOperation, flock};
use tokio::sync::mpsc;

use super::Held;

/// How a mark's name ends.
pub(super) const MARK: &str = "join";

/// How the name ends of a time being written, before it is named as
/// the mark it is of.
const WRITING: &str = "left";

/// The most marks one watch waits on at a time, a thread and an open
/// file each. A mark past it is counted all the same, waited on as a
/// wait ahead of it ends, and asked at each change of the folder,
/// without waiting, whether its join has gone ([`gone`]): an open
/// and a try at its lock for each such mark at each change, and for
/// one found gone a listing of the folder and a reading of its
/// hold's marks besides ([`says`]); each time so said is a change of
/// the folder itself. One given a place only after its join left
/// says the time the place was given.
const WAITS_MOST: usize = 256;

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
/// nothing but the join holds its lock past that instant. The lock
/// is asked for without waiting: nothing else holds a file made new
/// under a name no reader opens, and a join waits on nothing here.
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
    let named = flock(&mark, FlockOperation::NonBlockingLockExclusive)
        .map_err(io::Error::from)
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
    /// Its join has gone: its lock was given. At the time the node
    /// wrote in it, or, where it says none yet, since the mark
    /// itself was made, which is when its join began.
    Left(jiff::Timestamp),
    /// It can't be read, so nothing is known of its join: it won't
    /// open, is no plain file, or its lock ends in an error.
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
/// link and only from a plain file, as a record is. A lock given is
/// knowledge: the join has gone, whether or not the node has yet
/// said when.
fn stands(path: &Path) -> Stands {
    let Ok(mark) = super::open_small(path) else {
        return Stands::Unsaid;
    };
    let Some(looked) = mark.metadata().ok().filter(fs::Metadata::is_file) else {
        return Stands::Unsaid;
    };
    match flock(&mark, FlockOperation::NonBlockingLockShared) {
        Err(rustix::io::Errno::WOULDBLOCK) => Stands::Joined,
        Err(_) => Stands::Unsaid,
        Ok(()) => said(mark)
            .or_else(|| jiff::Timestamp::try_from(looked.modified().ok()?).ok())
            .map_or(Stands::Unsaid, Stands::Left),
    }
}

/// The time `mark` says its join left, where the node has written
/// one in it.
fn said(mark: fs::File) -> Option<jiff::Timestamp> {
    super::said_small(mark)?.trim().parse().ok()
}

/// What marks standing as `marks` do count: as many terminals as
/// joins live; nobody, since the latest time a join left, where none
/// lives and each has gone; and no count where there is no mark, or
/// where one can't be read, which is not known and never read as
/// nobody there.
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
#[derive(Clone)]
pub(super) struct Tell {
    dir: PathBuf,
    changed: mpsc::UnboundedSender<()>,
    waited: Arc<Mutex<Waited>>,
    /// How many waits run now.
    waiting: Arc<AtomicUsize>,
}

/// The marks a watch has taken up.
#[derive(Default)]
struct Waited {
    /// Those whose end is waited for, or was and is said.
    on: HashSet<PathBuf>,
    /// Those of them whose wait ended with no time written, which
    /// only a change in the folder has waited on again.
    failed: HashSet<PathBuf>,
}

/// What tells of changes in `dir`, and what hears it. It waits on
/// nothing until it is asked to ([`Tell::waits`]), which whatever
/// watches the folder does once its watch stands, so no mark named
/// between the two is missed. A time left half written by a node
/// that died writing it is removed here.
pub(super) fn telling(dir: &Path) -> (Tell, mpsc::UnboundedReceiver<()>) {
    let (changed, told) = mpsc::unbounded_channel();
    for left in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = left.file_name();
        let dotted = name.to_str().is_some_and(|name| name.starts_with('.'));
        if dotted && left.path().extension().is_some_and(|ext| ext == WRITING) {
            let _ = fs::remove_file(left.path());
        }
    }
    let tell = Tell {
        dir: dir.to_owned(),
        changed,
        waited: Arc::default(),
        waiting: Arc::default(),
    };
    (tell, told)
}

impl Tell {
    /// Says the folder changed, where it `changed`, and waits on any
    /// mark new to it. The node has stopped hearing once nothing
    /// receives this.
    pub(super) fn heard(&self, changed: bool) {
        if changed {
            self.waits();
            let _ = self.changed.send(());
        }
    }

    /// Starts a wait on each mark not yet waited on, as the folder
    /// changes or is first watched, and on each whose wait ended
    /// with no time written, which is tried again here alone: the
    /// marks already there are waited on from the first call, so
    /// one whose join went while nothing watched is stamped then,
    /// later than it left.
    pub(super) fn waits(&self) {
        self.takes_up(true);
    }

    /// Starts a wait on each mark not yet waited on, up to
    /// [`WAITS_MOST`] at a time: a thread that asks for its lock and
    /// is given it as its join goes. A mark of a hold that lies
    /// there no more is removed instead, whatever it says. One whose
    /// wait failed is waited on only where it is taken up `again`,
    /// which no wait's end does, or two that fail at once would
    /// start each other without end (KP0L6A on #2037). A thread that
    /// can't be started leaves its mark to the next call. A mark
    /// left without a place is asked once, where the folder changed,
    /// whether its join has gone, and where its time is said then
    /// it is waited on no more: so the most bounds the threads and
    /// never which join's end is said, though as many locks held
    /// for good fill every place (HBZALA, 9 December 2026).
    fn takes_up(&self, again: bool) {
        // Read once the lock is had, so of two that look at once
        // neither forgets a wait by what the other read before it.
        let mut waited = self.waited.lock().unwrap_or_else(PoisonError::into_inner);
        let Waited { on: waited, failed } = &mut *waited;
        if again {
            for path in failed.drain() {
                waited.remove(&path);
            }
        }
        let mut marks = marks(&self.dir);
        marks.retain(|(id, path)| {
            let gone = matches!(super::lies(&self.dir, id), Ok(false));
            if gone {
                let _ = fs::remove_file(path);
            }
            !gone
        });
        waited.retain(|path| marks.iter().any(|(_, mark)| mark == path));
        failed.retain(|path| waited.contains(path));
        for (id, path) in marks {
            if waited.contains(&path) {
                continue;
            }
            if self.waiting.load(Ordering::Acquire) >= WAITS_MOST {
                if again && gone(&self.dir, &id, &path) {
                    waited.insert(path);
                }
                continue;
            }
            waited.insert(path.clone());
            self.waiting.fetch_add(1, Ordering::AcqRel);
            let (tell, at) = (self.clone(), path.clone());
            let waiting = std::thread::Builder::new()
                .name("a join's end".to_owned())
                .spawn(move || {
                    let said = ended(&tell.dir, &id, &at);
                    tell.waited_for(&at, said);
                });
            if waiting.is_err() {
                waited.remove(&path);
                self.waiting.fetch_sub(1, Ordering::AcqRel);
            }
        }
    }

    /// Ends the wait on the mark at `path`, which `said` its time or
    /// didn't, gives its place to a mark never waited on, one past
    /// the most, and tells of it. One that didn't say its time is
    /// kept as failed, for the folder's next change to wait on
    /// again and no wait's end.
    fn waited_for(&self, path: &Path, said: bool) {
        self.waiting.fetch_sub(1, Ordering::AcqRel);
        if !said {
            let mut waited = self.waited.lock().unwrap_or_else(PoisonError::into_inner);
            waited.failed.insert(path.to_owned());
        }
        self.takes_up(false);
        let _ = self.changed.send(());
    }
}

/// Waits until the join that keeps the mark at `path`, of the hold
/// `id` in `dir`, has gone, then says so in it ([`says`]), and
/// answers whether nothing is left to wait for: the mark says a
/// time, or is gone.
///
/// The lock asked for is one any number hold together, so a reader
/// never finds a mark locked by what waits on it and takes it for
/// joined.
fn ended(dir: &Path, id: &str, path: &Path) -> bool {
    let mark = match super::open_small(path) {
        Ok(mark) => mark,
        Err(error) => return error.kind() == io::ErrorKind::NotFound,
    };
    if !mark.metadata().is_ok_and(|looked| looked.is_file()) {
        // No mark, whatever its name: nothing waits on it.
        return true;
    }
    loop {
        match flock(&mark, FlockOperation::LockShared) {
            Ok(()) => break,
            // A signal came: the wait goes on.
            Err(rustix::io::Errno::INTR) => {}
            Err(_) => return false,
        }
    }
    says(dir, id, path, mark)
}

/// Whether the join that keeps the mark at `path`, of the hold `id`
/// in `dir`, has gone and its mark says a time: asked without
/// waiting, of a mark no wait has a place for. The time it comes to
/// say is that of this asking, later than its join left, since a
/// join's own end changes nothing in the folder and so asks nothing.
/// One whose join lives, or that can't be read or written, is asked
/// again at the folder's next change.
fn gone(dir: &Path, id: &str, path: &Path) -> bool {
    let Ok(mark) = super::open_small(path) else {
        return false;
    };
    mark.metadata().is_ok_and(|looked| looked.is_file())
        && flock(&mark, FlockOperation::NonBlockingLockShared).is_ok()
        && says(dir, id, path, mark)
}

/// Says the time in `mark`, the one at `path` of the hold `id` in
/// `dir` whose join has gone, where it says none, and answers
/// whether it says one now or is gone. A mark of a hold that lies
/// there no more is removed instead, and so is each older mark of
/// this hold that says a time, which the newer time says all of: one
/// let go that says none yet is left to its own wait, whose time may
/// come to be the later of the two.
///
/// The time is written whole under a name of its own and then named
/// in the mark's place, so two that wait on one mark each leave a
/// time and never the halves of two.
fn says(dir: &Path, id: &str, path: &Path, mark: fs::File) -> bool {
    if matches!(super::lies(dir, id), Ok(false)) {
        let _ = fs::remove_file(path);
        return true;
    }
    let Some(left) = said(mark).or_else(|| stamped(dir, path)) else {
        return false;
    };
    for (other, older) in marks(dir) {
        if other == id
            && let Some(at) = left_at(&older)
            && (at, older.as_path()) < (left, path)
        {
            let _ = fs::remove_file(older);
        }
    }
    true
}

/// The time the mark at `path` says its join left, where its lock
/// is given and the node has written one in it.
fn left_at(path: &Path) -> Option<jiff::Timestamp> {
    let mark = super::open_small(path).ok()?;
    let plain = mark.metadata().is_ok_and(|looked| looked.is_file());
    let given = flock(&mark, FlockOperation::NonBlockingLockShared).is_ok();
    if plain && given { said(mark) } else { None }
}

/// Leaves the time now in the place of the mark at `path` in `dir`,
/// answering it: none where it can't be written, which leaves the
/// mark saying nothing, as it did.
fn stamped(dir: &Path, path: &Path) -> Option<jiff::Timestamp> {
    let now = jiff::Timestamp::now();
    // Dotted, and no mark's name, so nothing reads it half written;
    // and this writer's own, so no other's words are mixed with it.
    let name = path.file_name()?.to_str()?;
    let writing = dir.join(format!(".{name}.{}.{WRITING}", super::new_id()));
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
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
