//! What a session's work trees hold on its machine's disk, as the
//! machine's disk guard last counted them.
//!
//! A node walks no tree. A machine's disk guard counts by night
//! what each class of files it was declared holds, and keeps the
//! counts in one file any account reads
//! ([`crate::facts::DiskUses`]). A class may count each folder
//! straight in its root apart, by the folder's name, and may
//! declare the part it is of: the classes of the part `trees` are
//! the work trees'. The sessions' harness records each tree its
//! broker cut, with the sessions holding it. A reading joins the
//! two: a session's trees are those the records name it a holder
//! of, and each is the folder counted apart that is the tree or
//! holds it, as a checkout below a tree's own folder is held. Their
//! bytes are summed, a folder once however many of the session's
//! trees lie in it, and a tree several sessions hold is each one's.
//!
//! The bytes are those its guard says the folder holds of its own:
//! where the guard counts apart what folders share, what a tree
//! shares with the checkout it was cut from is in no session's
//! figure. The figure is dated by the oldest count that holds one
//! of the session's trees, and is a floor, said as not whole, where
//! a count says it isn't whole, where a tree is in no count, as one
//! cut since is, and where the broker's records name less than is
//! there. The records are the word of the account the sessions run
//! as, which any session of it may write: the figure is shown, and
//! nothing is to be decided by it.
//!
//! The guard's file runs to megabytes and the records to thousands
//! of files, while a list is asked many times a second where a view
//! polls, so a reading is joined once as it is made, kept for
//! [`KEPT_FOR`] and said again to each list inside it. A reading
//! opens paths the sessions' account names, and a list may be
//! answered on the thread every link of the node shares, so each is
//! made on a thread of its own: the list that finds none young
//! waits [`WAITS`] for it at most and else says the last one again,
//! as every list does until it is made. Like the scope's counts it
//! is laid on the list as it is answered, and never on a session
//! the node holds.

use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::facts::DiskUses;
use crate::record::Session;

/// How long a reading of the guard's counts and the broker's
/// records is kept: a list asked inside it says that reading again.
/// The counts move by night, so only a tree cut or let go shows
/// this much late, and one cut since the count is in none.
pub const KEPT_FOR: Duration = Duration::from_secs(60);

/// How long the list that finds no young reading waits for the one
/// it has made, before it says the last again: a reading takes far
/// less where the disk answers, and a disk that doesn't costs a
/// list no more than this.
#[cfg(not(test))]
const WAITS: Duration = Duration::from_millis(250);

/// [`WAITS`] in the crate's own tests, whose machine may be busier
/// than any a node runs on: a case waits on its reading, and no
/// reading there is on a disk that doesn't answer.
#[cfg(test)]
const WAITS: Duration = Duration::from_secs(60);

/// The part a class of work trees declares it is of.
const PART: &str = "trees";

/// What a session's work trees hold on its machine's disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trees {
    /// When the oldest count that holds one of its trees ended, as
    /// an RFC 3339 time; of a session no count holds a tree of, the
    /// oldest count of trees read.
    pub at: String,
    /// The bytes its trees hold of their own, each folder once.
    pub bytes: u64,
    /// False where that is a floor: a count says it isn't whole, a
    /// tree of its is in no count, or the records name less than is
    /// there.
    pub whole: bool,
}

/// The work trees the broker's records name, as a node reads them.
#[derive(Debug, Default)]
pub struct Recorded {
    /// Each tree by its resolved path, with the sessions holding it.
    pub trees: Vec<(PathBuf, Vec<String>)>,
    /// Whether the records name every tree there and its holders.
    pub all: bool,
}

/// One disk as a guard counted it, as far as this reads it.
#[derive(Deserialize)]
struct Counted {
    /// When the count ended, in seconds since the epoch.
    at: f64,
    #[serde(default)]
    classes: Vec<Class>,
    /// Said only as false, of a count that met less than it was
    /// asked of.
    #[serde(default)]
    whole: Option<bool>,
}

/// One class of what a disk stores, as far as this reads it.
#[derive(Deserialize)]
struct Class {
    /// The part it declares it is of, where it declares one.
    #[serde(default)]
    part: Option<String>,
    /// Where it is.
    #[serde(default)]
    roots: Vec<PathBuf>,
    /// Each folder straight in its root, where it counts them apart.
    #[serde(default)]
    items: Vec<Item>,
}

/// One folder a class counts apart.
#[derive(Deserialize)]
struct Item {
    /// The folder's name in its class's root.
    name: String,
    /// The bytes only it holds.
    own: u64,
}

/// One folder counted apart, as its disk's count says it.
#[derive(Debug, Clone, Copy)]
struct Folder {
    /// The bytes only it holds.
    bytes: u64,
    /// When its disk's count ended, in seconds since the epoch.
    ended: f64,
    /// Whether that count met all it was asked.
    whole: bool,
}

/// What a guard's counts say of the work trees: each folder a class
/// of trees counts apart, by its path.
#[derive(Debug)]
struct Counts {
    /// When the oldest count that holds a class of trees ended.
    oldest: f64,
    /// Each root a class of trees counts the folders of apart.
    roots: Vec<PathBuf>,
    folders: HashMap<PathBuf, Folder>,
}

/// The folders counted apart that one session's trees are or lie
/// in, each once by its path.
struct Joined<'counts> {
    folders: BTreeMap<&'counts Path, &'counts Folder>,
    /// Whether they are all its trees: none of its is in no count,
    /// and the records name every tree there.
    whole: bool,
}

impl Counts {
    /// What `counted`, a guard's counts of each disk, say of the
    /// work trees, or none where no count holds a class of the part
    /// `trees`.
    ///
    /// A folder is its class's root, resolved where it resolves,
    /// and the one name its item says. A class of several roots
    /// says of no item which root it lies in, so none of its
    /// folders is read; neither is an item whose name is no one
    /// folder's, or a count that ended at no time. Of a folder two
    /// counts name, the one that ended last is believed.
    fn of(mut counted: Vec<Counted>) -> Option<Self> {
        counted.retain(|disk| DiskUses::ended(disk.at).is_some());
        counted.sort_by(|one, other| one.at.total_cmp(&other.at));
        let (mut roots, mut folders) = (Vec::new(), HashMap::new());
        let mut oldest = None;
        for disk in &counted {
            let trees = |class: &&Class| class.part.as_deref() == Some(PART);
            for class in disk.classes.iter().filter(trees) {
                oldest.get_or_insert(disk.at);
                let [root] = class.roots.as_slice() else {
                    continue;
                };
                let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.clone());
                for item in class.items.iter().filter(|item| plain(&item.name)) {
                    let folder = Folder {
                        bytes: item.own,
                        ended: disk.at,
                        whole: disk.whole != Some(false),
                    };
                    folders.insert(root.join(&item.name), folder);
                }
                if !roots.contains(&root) {
                    roots.push(root);
                }
            }
        }
        Some(Self {
            oldest: oldest?,
            roots,
            folders,
        })
    }

    /// The folder counted apart that `tree`, a tree's resolved
    /// path, is or lies in: the one named for the first folder
    /// below a root the tree is under, and the deepest such where
    /// one root lies in another. A tree's path is as long and as
    /// deep as whoever records it likes, so it is read once a root
    /// and no folder above it is looked up.
    fn folder_of(&self, tree: &Path) -> Option<(&Path, &Folder)> {
        let under = |root: &PathBuf| {
            let below = tree.strip_prefix(root).ok()?.components().next()?;
            let (folder, counted) = self.folders.get_key_value(&root.join(below))?;
            Some((folder.as_path(), counted))
        };
        let deep = |(folder, _): &(&Path, &Folder)| folder.as_os_str().len();
        self.roots.iter().filter_map(under).max_by_key(deep)
    }

    /// What the counts say the folders `of` joined hold, summed
    /// once each: dated by the oldest count that holds one, or of
    /// none by the oldest count of trees.
    fn said(&self, of: &Joined<'_>) -> Option<Trees> {
        let folders = || of.folders.values();
        let oldest = folders().map(|folder| folder.ended).reduce(f64::min);
        Some(Trees {
            at: DiskUses::ended(oldest.unwrap_or(self.oldest))?,
            bytes: folders().fold(0_u64, |sum, folder| sum.saturating_add(folder.bytes)),
            whole: of.whole && folders().all(|folder| folder.whole),
        })
    }
}

/// Whether `name` is one folder's name: a single part of a path
/// that names no folder above and none by a root.
fn plain(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(_)), None)
    )
}

/// One reading of a guard's counts and the broker's records, joined:
/// what it keeps is bounded by the sessions the records name, and
/// by no path of theirs.
struct Reading {
    /// What the trees of each session a record names hold, by its
    /// id.
    held: HashMap<String, Trees>,
    /// What a session no record names holds: nought.
    none: Trees,
}

impl Reading {
    /// What the counts kept in the file `counts` say beside what
    /// `recorded` names, or none where the guard keeps no count of
    /// trees there. The records are read only where it does, and
    /// each tree they name is joined to its folder once, however
    /// many records and sessions name it.
    fn made(counts: &Path, recorded: impl FnOnce() -> Recorded) -> Option<Self> {
        let counts = Counts::of(DiskUses::kept(counts)?)?;
        let Recorded { trees, all } = recorded();
        let unjoined = || Joined {
            folders: BTreeMap::new(),
            whole: all,
        };
        let mut found = HashMap::new();
        let mut joined: HashMap<&str, Joined<'_>> = HashMap::new();
        for (tree, sessions) in &trees {
            let folder = || counts.folder_of(tree);
            let counted = *found.entry(tree.as_path()).or_insert_with(folder);
            for session in sessions {
                let of = joined.entry(session.as_str()).or_insert_with(unjoined);
                if let Some((folder, counted)) = counted {
                    of.folders.insert(folder, counted);
                } else {
                    of.whole = false;
                }
            }
        }
        let none = counts.said(&unjoined())?;
        let said = |(session, of): (&str, Joined<'_>)| {
            let trees = counts.said(&of)?;
            Some((session.to_owned(), trees))
        };
        let held = joined.into_iter().filter_map(said).collect();
        Some(Self { held, none })
    }

    /// What the work trees of `session` hold.
    fn of(&self, session: &str) -> Trees {
        self.held.get(session).unwrap_or(&self.none).clone()
    }
}

/// What a reading is made of: the file a guard keeps its counts in
/// and the folder of the broker's records.
type Of = (PathBuf, PathBuf);

/// What is kept of the readings of one guard's file and one
/// folder of records.
#[derive(Default)]
struct Kept {
    /// When the last reading made began, by a clock that never runs
    /// back, or none before the first is made.
    began: Option<Instant>,
    /// What it said, or none where the guard kept no count of trees.
    reading: Option<Arc<Reading>>,
    /// Whether the next is being made.
    making: bool,
}

/// What is kept of each reading, by what it was made of.
static KEPT: LazyLock<Mutex<HashMap<Of, Kept>>> = LazyLock::new(Mutex::default);

/// What is kept of each reading, held only as long as it takes to
/// look one up or keep one: never while one is made.
fn readings() -> MutexGuard<'static, HashMap<Of, Kept>> {
    KEPT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The reading of `of` to say now: the one kept where it is younger
/// than [`KEPT_FOR`] or the next is being made, and else one made
/// now on a thread of its own, `recorded` asked for the records
/// there, and waited [`WAITS`] for. One that takes longer is kept
/// when it is made and said by a later asking, the last said until
/// then, as it is where the machine has no thread to give.
fn read(of: &Of, recorded: impl FnOnce() -> Recorded + Send + 'static) -> Option<Arc<Reading>> {
    let began = now();
    {
        let mut kept = readings();
        let last = kept.entry(of.clone()).or_default();
        let young = |read: Instant| began.saturating_duration_since(read) < KEPT_FOR;
        if last.making || last.began.is_some_and(young) {
            return last.reading.clone();
        }
        last.making = true;
    }
    let (done, waited) = mpsc::sync_channel(1);
    let make = {
        let of = of.clone();
        move || {
            let reading = Reading::made(&of.0, recorded).map(Arc::new);
            let next = Kept {
                began: Some(began),
                reading,
                making: false,
            };
            readings().insert(of, next);
            // Its asker may have said the last one and gone.
            let _ = done.send(());
        }
    };
    let named = std::thread::Builder::new().name("reads-trees".to_owned());
    if named.spawn(make).is_ok() {
        // One still being made is said by a later asking.
        let _ = waited.recv_timeout(WAITS);
    } else if let Some(last) = readings().get_mut(of) {
        last.making = false;
    }
    readings().get(of).and_then(|last| last.reading.clone())
}

/// Lays on each of `sessions` that says what its hold uses
/// ([`super::lay`]) what its work trees hold, as this machine's disk
/// guard last counted them and the broker's records in the folder
/// `records` name them: the reading of the two to say now
/// ([`read`]), `recorded` asked for the records where one is made.
/// A session that holds no tree says nought. None is said, which is
/// not nought, where the machine's guard keeps no count of trees or
/// no reading is made yet, and a session that says no `uses` says
/// nothing of its trees either.
pub fn lay(
    sessions: &mut [Session],
    records: &Path,
    recorded: impl FnOnce() -> Recorded + Send + 'static,
) {
    if sessions.iter().all(|session| session.uses.is_none()) {
        return;
    }
    let Some(counts) = counts_here() else {
        return;
    };
    let Some(reading) = read(&(counts, records.to_owned()), recorded) else {
        return;
    };
    for session in sessions {
        if let Some(uses) = &mut session.uses {
            uses.trees = Some(reading.of(&session.id));
        }
    }
}

/// The file this machine's disk guard keeps its counts in, where
/// one is looked for: where a measure of the machine looks
/// ([`crate::facts::Sources::disk_account`]), found once.
#[cfg(not(test))]
fn counts_here() -> Option<PathBuf> {
    static KEPT_AT: LazyLock<Option<PathBuf>> =
        LazyLock::new(|| crate::facts::Sources::here().disk_account);
    KEPT_AT.clone()
}

/// The file a guard keeps its counts in, in the crate's own tests:
/// only where one had its thread look ([`look_at`]), since the
/// machine that builds them may keep a guard's counts of its own.
#[cfg(test)]
fn counts_here() -> Option<PathBuf> {
    LOOKS_AT.with_borrow(Clone::clone)
}

/// Now, by a clock that never runs back.
#[cfg(not(test))]
fn now() -> Instant {
    Instant::now()
}

/// Now, in the crate's own tests: one instant, read once, and as
/// far past it as a test has its thread read the clock ([`later`]).
/// No time that passes on the machine ages a reading there, so a
/// busy one says what a quiet one does.
#[cfg(test)]
fn now() -> Instant {
    static FIRST: LazyLock<Instant> = LazyLock::new(Instant::now);
    *FIRST + AHEAD.get()
}

#[cfg(test)]
thread_local! {
    /// Where a test has this thread look for a guard's counts.
    static LOOKS_AT: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
    /// How far ahead a test has this thread read the clock.
    static AHEAD: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

/// Has every laying on this thread look for the guard's counts in
/// the file `kept`, for as long as what it answers is kept.
#[cfg(test)]
#[must_use = "the thread looks there only while this is kept"]
pub(crate) fn look_at(kept: PathBuf) -> Looking {
    LOOKS_AT.set(Some(kept));
    Looking
}

/// A test's thread looking for a guard's counts where the test said
/// ([`look_at`]), until this is dropped.
#[cfg(test)]
pub(crate) struct Looking;

#[cfg(test)]
impl Drop for Looking {
    fn drop(&mut self) {
        LOOKS_AT.set(None);
    }
}

/// Has this thread read the clock `by` further ahead from now on:
/// the only way a reading ages in the crate's own tests ([`now`]).
#[cfg(test)]
pub(crate) fn later(by: Duration) {
    AHEAD.set(AHEAD.get() + by);
}
