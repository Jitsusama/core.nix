//! The lock a node holds on a quest while it writes a file of its
//! record: the file `.quest.lock` in the quest's folder.
//!
//! Its record is the one a session of the harness writes under this
//! name: the holder's process, when it was taken, and the pid
//! namespace the holder runs in where the system names one. Whoever
//! meets it waits for it, five seconds and then gives up, and takes
//! it as left where what stands is no plain file, where its date is
//! thirty seconds old or more than a second ahead of the clock, or
//! where its holder is gone. A holder is judged gone only by one in
//! the very namespace the record names, which alone could see it. So
//! a session judges one too, by the harness's `io.ts` as read on 11
//! December 2026, but that it counts a lock naming its own process
//! as left, where this counts it held ([`alive`]).
//!
//! KNOWN WRONG: the node waits here only on what holds this file. By
//! that reading a session takes it only in a folder another account
//! can write, and elsewhere holds a lock of its own and only waits
//! for this one, so there the node's write can land between a
//! session's read and its write. And what the node writes was
//! settled by a look made before it took the lock, so a file a
//! session wrote while the node waited for it is written over.

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use rustix::fs::{CWD, Mode, OFlags, RenameFlags};
use rustix::process::Pid;

/// The lock's name, in the quest's folder.
pub(super) const LOCK: &str = ".quest.lock";

/// How long to wait for a holder of a quest's lock.
const LOCK_WITHIN: Duration = Duration::from_secs(5);

/// How long between tries for a held lock.
pub(super) const LOCK_RETRY: Duration = Duration::from_millis(25);

/// How old a lock's date is, in milliseconds, before it is taken as
/// left by a holder that died.
const LOCK_STALE: i64 = 30_000;

/// How far ahead of the clock a lock's date reads, in milliseconds,
/// before it is taken as left: no holder dates one ahead.
const LOCK_AHEAD: i64 = 1_000;

/// The most of a lock's record that is read. One a holder writes is
/// under a hundred bytes.
const RECORD_MOST: u64 = 4096;

/// Counts the locks this process moved aside, so no two share a name.
static ASIDE: AtomicU64 = AtomicU64::new(0);

/// The lock on a quest, held until dropped.
pub(super) struct QuestLock {
    path: PathBuf,
    /// The file this holder made, which is all it frees. It is kept
    /// open, so its number is given to no other file meanwhile.
    made: fs::File,
}

impl QuestLock {
    /// Takes the lock in `folder`, waiting for whoever holds it and
    /// taking one left by a holder that is gone.
    pub(super) fn take(folder: &Path) -> io::Result<Self> {
        let path = folder.join(LOCK);
        let until = Instant::now() + LOCK_WITHIN;
        let mut late = false;
        loop {
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(made) => {
                    // Dropped where its record can't be written, which
                    // frees the file: left, it would hold the quest for
                    // as long as a lock may stand.
                    let held = Self { path, made };
                    // Handed over whole, so a reader seldom meets half.
                    (&held.made).write_all(holder().to_string().as_bytes())?;
                    return Ok(held);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
            let met = moved_aside(&path);
            let freed = matches!(met, Met::Freed);
            let over = Instant::now() >= until;
            // A name freed as the wait ends is tried for once more,
            // and only once: the folder's other writers could lay a
            // left lock there again and again.
            if over && (late || !freed) {
                return Err(met.refused(&path));
            }
            late = over;
            if !freed {
                std::thread::sleep(LOCK_RETRY);
            }
        }
    }
}

impl Drop for QuestLock {
    fn drop(&mut self) {
        // Held open since it was made, its number is no other file's:
        // what stands at the name under that number is this holder's.
        let own = self.made.metadata().ok();
        let stands = fs::symlink_metadata(&self.path).ok();
        if own
            .zip(stands)
            .is_some_and(|(own, stands)| same(&own, &stands))
        {
            let _ = fs::remove_file(&self.path);
            return;
        }
        // Moved from its name: by one that took it as left, whose own
        // lock may stand there by now, or by one that moved it in
        // error and may yet put it back. Emptied and dated as left, so
        // that put back it holds nobody.
        let _ = self.made.set_len(0);
        let _ = self.made.set_modified(SystemTime::UNIX_EPOCH);
    }
}

/// Whether two looks are of one file, by its number on its disk. That
/// is the file's own only while it stands or is held open: once it is
/// gone the next file made may be given its number.
fn same(one: &fs::Metadata, other: &fs::Metadata) -> bool {
    one.dev() == other.dev() && one.ino() == other.ino()
}

/// What a lock's file says of this holder: its process, when it took
/// the lock, and the pid namespace it runs in where the system names
/// one, as it does on Linux.
fn holder() -> serde_json::Value {
    let mut holder = serde_json::json!({
        "pid": std::process::id(),
        "startedAt": jiff::Timestamp::now().as_millisecond(),
    });
    if let Some(named) = namespace() {
        holder["pidns"] = named.into();
    }
    holder
}

/// The pid namespace this process runs in, or none where the system
/// names none, as on a Mac.
fn namespace() -> Option<String> {
    let named = fs::read_link("/proc/self/ns/pid").ok()?;
    named.to_str().map(str::to_owned)
}

/// What a try for a lock's name met under it.
enum Met {
    /// Nothing by now, or one left and moved aside: the name may be
    /// free for the next try.
    Freed,
    /// A lock that is held, or one moved in error and put back.
    Held,
    /// One left that couldn't be moved aside, and why.
    Stuck(io::Error),
}

impl Met {
    /// The refusal of a take that met this as its wait ended.
    fn refused(self, path: &Path) -> io::Error {
        let lock = path.display();
        let why = match self {
            Self::Stuck(error) => format!(
                "{lock} was left there and couldn't be moved aside within {LOCK_WITHIN:?}: \
                 {error}"
            ),
            Self::Freed | Self::Held => format!("{lock} was held past {LOCK_WITHIN:?}"),
        };
        io::Error::new(io::ErrorKind::TimedOut, why)
    }
}

/// Moves what stands at a lock's name aside where it is left.
///
/// Moved, not removed by name: between the judging and the taking
/// another may have taken the lock over and made its own, which a
/// removal by name would free. What was moved is looked at, and one
/// that is not the one judged is put back ([`put_back`]).
fn moved_aside(path: &Path) -> Met {
    let Ok(stood) = fs::symlink_metadata(path) else {
        // Let go since the try that met it.
        return Met::Freed;
    };
    // A plain file is opened before it is judged and held open until
    // it is dealt with, so its number is given to no other file and
    // what is moved is known for the one judged or for one made
    // since. What can't be opened is known by its number, its kind
    // and its date together.
    let opened = if stood.is_file() {
        open_plain(path)
    } else {
        None
    };
    let pinned = opened.as_ref().and_then(|file| file.metadata().ok());
    let judged = pinned.as_ref().unwrap_or(&stood);
    if !left(judged, opened.as_ref()) {
        return Met::Held;
    }
    let count = ASIDE.fetch_add(1, Ordering::Relaxed);
    let mut aside = path.as_os_str().to_owned();
    aside.push(format!(".stale-{}-{count}", std::process::id()));
    let aside = PathBuf::from(aside);
    match fs::rename(path, &aside) {
        Ok(()) => {}
        // Another took it first, whose lock the next try meets.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Met::Freed,
        Err(error) => return Met::Stuck(error),
    }
    let moved = fs::symlink_metadata(&aside).ok();
    let the_one = moved.is_some_and(|moved| {
        same(&moved, judged) && (pinned.is_some() || dated_alike(&moved, judged))
    });
    if the_one {
        // Never walked into: a folder that holds anything stays aside,
        // which frees the lock's name all the same.
        let _ = fs::remove_file(&aside).or_else(|_| fs::remove_dir(&aside));
        return Met::Freed;
    }
    put_back(&aside, path);
    Met::Held
}

/// Whether two looks, of one number, show one kind of thing last
/// written at one moment: all that tells a thing that was never held
/// open from another made since under its number.
fn dated_alike(one: &fs::Metadata, other: &fs::Metadata) -> bool {
    one.file_type() == other.file_type()
        && one.mtime() == other.mtime()
        && one.mtime_nsec() == other.mtime_nsec()
}

/// Puts a lock that was moved aside in error back under its name
/// where nothing stands there by then, and takes its other name away.
/// Where a third stands by then it is left standing and the moved
/// one goes, so its holder and the third both write: a taker in that
/// moment is held off by nothing here. So too where neither way of
/// putting it back is the file system's to give.
fn put_back(aside: &Path, path: &Path) {
    // By a link, which is made only where nothing stands. Where no
    // link may be made to it, as to another account's file where the
    // system guards links, by a rename that replaces nothing.
    let linked = fs::hard_link(aside, path);
    let unmade = linked.is_err_and(|error| error.kind() != io::ErrorKind::AlreadyExists);
    if unmade && rustix::fs::renameat_with(CWD, aside, CWD, path, RenameFlags::NOREPLACE).is_ok() {
        return;
    }
    let _ = fs::remove_file(aside);
}

/// Whether what stands at a lock's name is left: anything but a
/// plain file, which no holder makes; a date thirty seconds old or
/// more than a second ahead; or a holder that is gone, where its
/// record names this very namespace. With no record that reads, as
/// in the moment between a lock's making and its record's writing,
/// or where the file can't be opened, the date is the file's own.
fn left(judged: &fs::Metadata, opened: Option<&fs::File>) -> bool {
    if !judged.is_file() {
        return true;
    }
    let dated = || {
        let date = judged.mtime().saturating_mul(1000);
        (date.saturating_add(judged.mtime_nsec() / 1_000_000), false)
    };
    let held = |record: Record| (record.started, record.here && !alive(record.pid));
    let (date, gone) = opened.and_then(record).map_or_else(dated, held);
    let now = jiff::Timestamp::now().as_millisecond();
    gone || now.saturating_sub(date) >= LOCK_STALE || date > now.saturating_add(LOCK_AHEAD)
}

/// What a lock's record says of its holder.
struct Record {
    pid: i64,
    /// When it was taken, in milliseconds.
    started: i64,
    /// Whether its process is one this process could look for: one
    /// in the pid namespace the record names, where that is this one.
    /// A record that names none says nothing by its process: another
    /// program wrote it, and may run where this one's pids mean
    /// nothing.
    here: bool,
}

/// Opens the plain file at a lock's name to read, or none where it
/// can't be or is no plain file by then. Never through a link, and
/// never waiting on a pipe: a session can write the quest's folder,
/// and an open that waited would hold the node's write for good.
fn open_plain(path: &Path) -> Option<fs::File> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = fs::File::from(rustix::fs::open(path, flags, Mode::empty()).ok()?);
    file.metadata().ok()?.is_file().then_some(file)
}

/// Reads a lock's record from its file, or none where it names no
/// process or no date, or runs past what is read of one.
fn record(file: &fs::File) -> Option<Record> {
    let mut text = String::new();
    file.take(RECORD_MOST).read_to_string(&mut text).ok()?;
    let said: serde_json::Value = serde_json::from_str(&text).ok()?;
    let named = said.get("pidns").and_then(serde_json::Value::as_str);
    Some(Record {
        pid: said.get("pid")?.as_i64()?,
        started: said.get("startedAt")?.as_i64()?,
        here: named.is_some_and(|named| Some(named) == namespace().as_deref()),
    })
}

/// Whether a process of that number stands in this pid namespace.
/// This process's own counts as standing, where the harness counts
/// its own as gone: a lock that names it may be one another of its
/// writes still holds, so it is judged by its date.
fn alive(pid: i64) -> bool {
    let pid = i32::try_from(pid).ok().filter(|pid| *pid > 0);
    let Some(pid) = pid.and_then(Pid::from_raw) else {
        return false;
    };
    rustix::process::test_kill_process(pid) != Err(rustix::io::Errno::SRCH)
}
