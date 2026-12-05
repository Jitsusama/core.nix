//! The node's index of the quests its machine's store holds, as the
//! kind [`KIND`]: one record a quest, saying what its README's front
//! matter and first heading say of it and naming each of its documents
//! with its size. No body is held or said, so the index tells a reader
//! what there is to ask for and nothing of what any of it says.
//!
//! A forage is a cell's and goes with it; a hypha is the quest itself,
//! there while its folder is, whether or not any cell works on it. A
//! quest is a folder of the store whose name is a plain one and whose
//! `README.md` is a regular file. Its documents are that README, its
//! `JOURNEY.md`, and each `.md` file plainly named in `plans/`,
//! `research/`, `briefs/` and `reports/`. Attachments, scratch,
//! sessions and memory are no documents and are never named. Nothing is
//! read through a link: a quest's folder is opened as a folder, and
//! its README, its documents' folders and their files are each looked
//! at and opened from the folder that holds them, never by a path, so
//! one swapped for a link while the store is looked at leads nowhere.
//!
//! Every word a record says is the README's own writing, so each is
//! bounded: a title is drawn on one line and cut, and a status, a
//! priority or a parent that isn't one plain word says nothing. Nor
//! does any of the four that is shaped like a token, nor is a folder
//! or a file so named a quest or a document
//! ([`document::shape_of`]): a README holding one is kept when it is
//! asked for, and its record is listed to every reader, so the record
//! says no more of it than the document would. A
//! README is read only as far as [`README_READ`], and only when its
//! length or time changed since it was last read; a document is never
//! opened, only measured. What a look costs is bounded too, since
//! whoever writes the store decides how much there is to walk: the
//! entries of the store and of a quest's folders it walks, the names
//! it holds, and the bytes of READMEs it reads, each have a most.
//!
//! The node runs on one thread, so the store is looked at off it: before
//! a get or a list takes its turn, where it wasn't within a
//! [`LOOKED_EVERY`], and each [`ROUND`] while anything watches the
//! kind. A node nobody asks reads nothing. One look is made at a time:
//! a reader asking while the store is being looked at is answered with
//! what the look before it found, so no reader waits on a slow store
//! but the first. A store that can't be read leaves the index as it
//! stood. The kind is the node's own socket's: the worker socket lists
//! no kind of it, and answers a session that reads the realm by an ask
//! of its own ([`super::worker`]), a page of records at a time
//! ([`Hyphae::after`]) or one ([`Hyphae::record`]).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::ops::Bound;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rustix::fs::{AtFlags, Dir, DirEntry, FileType, Mode, OFlags};
use rustix::io::Errno;
use serde_json::{Value, json};
use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore, watch};

use self::readme::{Quieted, README_READ, Readme, read_readme};
use super::{Shared, document};
use crate::daemon;
use crate::forage;
use crate::store::Store;

mod readme;
#[cfg(test)]
mod tests;

/// The kind of record that is one quest this machine's store holds.
pub(super) const KIND: &str = "hypha";

/// The fields of a hypha that move while it stands.
pub(super) const LIVE: [&str; 6] = ["title", "status", "priority", "parent", "documents", "more"];

/// How often the store is looked at while anything watches the kind.
const ROUND: Duration = Duration::from_secs(5);

/// The least time between two looks at the store, so readers asking one
/// after another share a look.
const LOOKED_EVERY: Duration = Duration::from_secs(1);

/// How long a reader waits on the first look at a store, which holds
/// nothing to answer it with meanwhile; after it, a reader is answered
/// with nothing sooner than hold a thread on a store that doesn't
/// answer.
const FIRST_WAIT: Duration = Duration::from_secs(5);

/// The most quests held, the first by id: a guard against a store
/// written wrong, some ten times the 1,676 Joel's held on 1 December.
const MOST_HELD: usize = 16_384;

/// The most entries of the store a look walks, quests or not, four
/// times those it holds; a store past it is indexed as far as the walk
/// reached.
const MOST_SEEN: usize = 4 * MOST_HELD;

/// The most documents named of one quest, the first by name; how many
/// more there are is said as `more`.
const MOST_DOCUMENTS: usize = 128;

/// The most entries of one quest's documents' folders a look walks. A
/// quest past it names its README and journey alone and says `more` as
/// this many, since which are first by name can't be known without
/// walking them all.
const MOST_WALKED: usize = 4_096;

/// The most entries of every quest's documents' folders one look
/// walks, the first by their quests' ids. A quest past it names its
/// README and journey alone, as one past its own most does.
const MOST_WALKED_IN_ALL: usize = 4 * MOST_NAMED;

/// The most documents named across the whole index, the first by
/// their quests' ids. Every name held is copied for each reader of a
/// list, so this bounds what a store written wrong weighs on them: some
/// 8 MB, where each quest's own most would let it reach 200 MB.
const MOST_NAMED: usize = 4 * MOST_HELD;

/// The most bytes of READMEs one look reads. One changed past it keeps
/// what was last read of it, and one never read waits, until the next
/// look, so a look's length isn't its store's writer's to choose.
const LOOK_READS: u64 = 64 * 1024 * 1024;

/// How many looks made for the worker socket's readers run or wait at
/// once ([`Hyphae::turn`]); a reader past them is answered with what
/// is held.
const LOOKING_AT_ONCE: usize = 2;

/// The most lines a minute the log says of one reader of the index,
/// each once ([`Hyphae::told_of`]).
const TOLD_MOST: usize = 64;

/// How long a line said of a reader is left unsaid after.
const TOLD_AGAIN: Duration = Duration::from_secs(60);

/// The most quests one look names in the log as saying a word shaped
/// like a token.
const QUIETED_NAMED: usize = 8;

/// What a look is held to, each a most of its own, so a test can hold
/// one to less than the node does.
#[derive(Debug, Clone, Copy)]
pub(super) struct Most {
    /// The quests held ([`MOST_HELD`]).
    held: usize,
    /// The entries of the store walked ([`MOST_SEEN`]).
    seen: usize,
    /// The documents named of one quest ([`MOST_DOCUMENTS`]).
    documents: usize,
    /// The entries of one quest's documents' folders walked
    /// ([`MOST_WALKED`]).
    walked: usize,
    /// The entries of every quest's documents' folders walked
    /// ([`MOST_WALKED_IN_ALL`]).
    walked_in_all: usize,
    /// The documents named across the index ([`MOST_NAMED`]).
    named: usize,
    /// The bytes of READMEs read ([`LOOK_READS`]).
    reads: u64,
}

/// What the node holds a look to.
pub(super) const MOST: Most = Most {
    held: MOST_HELD,
    seen: MOST_SEEN,
    documents: MOST_DOCUMENTS,
    walked: MOST_WALKED,
    walked_in_all: MOST_WALKED_IN_ALL,
    named: MOST_NAMED,
    reads: LOOK_READS,
};

/// How long a file is and when it last changed, in nanoseconds since
/// the epoch.
type Stamp = (u64, i128);

/// Each quest's README as last read, by the quest's id, with the stamp
/// it was read at, so one unchanged isn't read again.
pub(super) type Read = BTreeMap<String, (Stamp, Readme)>;

/// How a folder is opened from the one holding it: as a folder, never
/// through a link.
const AS_FOLDER: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// Whether `error` says a name isn't what was looked for there: absent,
/// a link, no folder, or not this account's to read. Any other says
/// the store can't be read now, which is no word on what it holds.
fn isnt_there(error: Errno) -> bool {
    matches!(
        error,
        Errno::NOENT
            | Errno::NOTDIR
            | Errno::LOOP
            | Errno::MLINK
            | Errno::ACCESS
            | Errno::PERM
            | Errno::NAMETOOLONG
    )
}

/// `found`, or none where it [`isnt_there`].
fn if_there<T>(found: Result<T, Errno>) -> Result<Option<T>, Errno> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(error) if isnt_there(error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// How long the regular file `name` in `folder` is and when it last
/// changed, looked at without following it; none where it is no
/// regular file.
fn stamp_in(folder: &impl AsFd, name: &str) -> Result<Option<Stamp>, Errno> {
    let stat = if_there(rustix::fs::statat(folder, name, AtFlags::SYMLINK_NOFOLLOW))?;
    Ok(stat
        .filter(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile)
        .map(|stat| {
            let changed =
                i128::from(stat.st_mtime) * 1_000_000_000 + i128::from(stat.st_mtime_nsec);
            (u64::try_from(stat.st_size).unwrap_or(0), changed)
        }))
}

/// The folder `name` in `folder`, opened never through a link; none
/// where it is no folder.
fn folder_in(folder: &impl AsFd, name: &str) -> Result<Option<OwnedFd>, Errno> {
    if_there(rustix::fs::openat(folder, name, AS_FOLDER, Mode::empty()))
}

/// The name of `entry` where it is text and names something a folder
/// holds, which its own `.` and `..` don't.
fn named(entry: &DirEntry) -> Option<&str> {
    entry
        .file_name()
        .to_str()
        .ok()
        .filter(|name| !matches!(*name, "." | ".."))
}

/// Whether `name` is a plain one that is shaped like no token, as a
/// quest's folder and a document's file each are named.
fn names(name: &str) -> bool {
    forage::is_quest_id(name) && document::shape_of(name).is_none()
}

/// Names one more document among `named`, which keeps the first `most`
/// by name: how many it then left out, one or none.
fn name(named: &mut BTreeMap<String, Stamp>, most: usize, name: String, stamp: Stamp) -> usize {
    named.insert(name, stamp);
    usize::from(named.len() > most && named.pop_last().is_some())
}

/// The documents of the quest in `folder`, by name, each with its
/// stamp, the first `most` by name, and how many more there are: its
/// README and journey, and each `.md` file plainly named in its
/// documents' folders, none through a link. Where those folders hold
/// more than `most_walked` entries, its README and journey alone, and
/// that many more.
fn documents(
    folder: &impl AsFd,
    (most, most_walked): (usize, usize),
) -> Result<(BTreeMap<String, Stamp>, usize), Errno> {
    let mut own = BTreeMap::new();
    let mut more = 0;
    for file in ["README.md", "JOURNEY.md"] {
        if let Some(stamp) = stamp_in(folder, file)? {
            more += name(&mut own, most, file.to_owned(), stamp);
        }
    }
    let mut all = own.clone();
    let mut all_more = more;
    let mut walked = 0;
    for kind in forage::DOCUMENTS {
        let Some(holding) = folder_in(folder, kind)? else {
            continue;
        };
        for entry in Dir::read_from(&holding)? {
            let entry = entry?;
            let Some(file) = named(&entry) else {
                continue;
            };
            walked += 1;
            if walked > most_walked {
                return Ok((own, more + most_walked));
            }
            let plain = file.strip_suffix(".md").is_some_and(names);
            // Some file systems say nothing of an entry in the listing,
            // so the name itself is looked at, never followed.
            let may_be = matches!(entry.file_type(), FileType::RegularFile | FileType::Unknown);
            if let (true, true, Some(stamp)) = (plain, may_be, stamp_in(&holding, file)?) {
                all_more += name(&mut all, most, format!("{kind}/{file}"), stamp);
            }
        }
    }
    Ok((all, all_more))
}

/// The record of quest `id`, as `readme` and its `documents` say it,
/// `more` of them left unnamed: heard when the newest of its documents
/// last changed, or `now`, in milliseconds since the epoch, where one
/// says it changed later than that.
fn record(
    id: &str,
    readme: &Readme,
    (documents, more): (&BTreeMap<String, Stamp>, usize),
    now: i64,
) -> Value {
    let heard = documents
        .values()
        .filter_map(|(_, changed)| i64::try_from(changed / 1_000_000).ok())
        .max()
        .unwrap_or(0)
        .clamp(0, now);
    let listed: Vec<Value> = documents
        .iter()
        .map(|(name, (size, _))| json!({"name": name, "size": size}))
        .collect();
    let mut fields = json!({
        "id": id,
        "title": readme.title,
        "status": readme.status,
        "priority": readme.priority,
        "parent": readme.parent,
        "documents": listed,
    });
    // Few quests hold more documents than are named, so most say none.
    if more > 0 {
        fields["more"] = json!(more);
    }
    daemon::record(KIND, id, heard, fields)
}

/// What a look at a store found.
#[derive(Debug, Default)]
pub(super) struct Indexed {
    /// The record of each quest held, keyed as the daemon interface
    /// keys them.
    pub(super) records: BTreeMap<String, daemon::Record>,
    /// How many quests past the most held the store holds, among the
    /// entries walked.
    pub(super) past: usize,
    /// Whether the store holds more entries than the most walked.
    pub(super) cut: bool,
    /// How many quests are in no list for want of bytes to read their
    /// READMEs in this look.
    pub(super) unread: usize,
    /// How many quests name their README and journey alone for want
    /// of entries to walk in this look.
    pub(super) unwalked: usize,
    /// Each quest whose README, read in this look, says a word shaped
    /// like a token, which its record leaves unsaid.
    quieted: Vec<(String, Quieted)>,
}

/// The plainly named entries of the store opened as `root` that may be
/// folders, among the first `most` it lists, and whether it holds
/// more.
fn seen(root: &impl AsFd, most: usize) -> Result<(BTreeSet<String>, bool), Errno> {
    let mut ids = BTreeSet::new();
    let mut walked = 0;
    for entry in Dir::read_from(root)? {
        let entry = entry?;
        let Some(id) = named(&entry) else {
            continue;
        };
        walked += 1;
        if walked > most {
            return Ok((ids, true));
        }
        let may_be = matches!(entry.file_type(), FileType::Directory | FileType::Unknown);
        if may_be && names(id) {
            ids.insert(id.to_owned());
        }
    }
    Ok((ids, false))
}

/// The record of each quest `store` holds, held to `most`. `read` is
/// what was read of each README before, and is left as what was read
/// of each now.
///
/// # Errors
///
/// When the store is there and can't be read now, which says nothing
/// of what it holds: `read` is then left as it was.
pub(super) fn index(store: &Path, read: &mut Read, most: &Most) -> io::Result<Indexed> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let root = match rustix::fs::open(store, flags, Mode::empty()) {
        Ok(root) => root,
        // A store that isn't there holds no quest.
        Err(Errno::NOENT) => {
            read.clear();
            return Ok(Indexed::default());
        }
        Err(error) => return Err(error.into()),
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_millis()).ok())
        .unwrap_or(i64::MAX);
    let (ids, cut) = seen(&root, most.seen)?;
    let mut found = Indexed {
        cut,
        ..Indexed::default()
    };
    let mut kept = Read::new();
    let (mut names_left, mut reads_left) = (most.named, most.reads);
    for id in ids {
        let Some(folder) = folder_in(&root, &id)? else {
            continue;
        };
        let Some(stamp) = stamp_in(&folder, "README.md")? else {
            continue;
        };
        // Only the first by id are held, however many the store holds.
        if found.records.len() == most.held {
            found.past += 1;
            continue;
        }
        let cost = stamp.0.min(README_READ);
        let (stamp, readme) = match read.get(&id) {
            Some((was, readme)) if *was == stamp || cost > reads_left => (*was, readme.clone()),
            None if cost > reads_left => continue,
            _ => {
                reads_left -= cost;
                let Some(readme) = read_readme(&folder)? else {
                    continue;
                };
                let quieted = readme.unsaid.iter().map(|word| (id.clone(), *word));
                found.quieted.extend(quieted);
                (stamp, readme)
            }
        };
        let (documents, more) = documents(&folder, (most.documents.min(names_left), most.walked))?;
        names_left -= documents.len();
        let made = record(&id, &readme, (&documents, more), now);
        found.records.insert(daemon::key(KIND, &id), made.into());
        kept.insert(id, (stamp, readme));
    }
    *read = kept;
    Ok(found)
}

/// What the log is told of a store a look found past a most or
/// couldn't read; none where it is neither.
fn stands(found: &io::Result<Indexed>) -> Option<String> {
    let found = match found {
        Ok(found) => found,
        Err(error) => {
            return Some(format!(
                "mycelium: the quest store can't be read, so its index stands as it was: {error}"
            ));
        }
    };
    let cut = found.cut.then(|| {
        format!(
            "holds more entries than the {MOST_SEEN} the node walks, so it indexes those it \
             reached"
        )
    });
    let past = (found.past > 0).then(|| {
        format!(
            "holds {} more quests than the {MOST_HELD} the node indexes, so those last by id \
             are in no list",
            found.past
        )
    });
    let said: Vec<String> = cut.into_iter().chain(past).collect();
    (!said.is_empty()).then(|| format!("mycelium: the quest store {}", said.join(", and ")))
}

/// What the log is told of the READMEs a look read that say a word
/// shaped like a token: which quests' which words, and each shape,
/// since a record that says no title reads as a README with none.
fn unsaid(quieted: &[(String, Quieted)]) -> Option<String> {
    let named: Vec<String> = quieted
        .iter()
        .take(QUIETED_NAMED)
        .map(|(id, (word, shape))| format!("{id}'s {word} ({shape})"))
        .collect();
    let more = match quieted.len().saturating_sub(QUIETED_NAMED) {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    (!named.is_empty()).then(|| {
        format!(
            "mycelium: a quest's README says a word shaped like a token, which its record \
             leaves unsaid: {}{more}",
            named.join(", ")
        )
    })
}

/// How what is held stands to the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reading {
    /// No look has ended, so nothing held says nothing of the store.
    NotYet = 0,
    /// The last look read the store: what is held is what it held.
    Read = 1,
    /// The last look couldn't read the store, so what is held is what
    /// an earlier one found, or nothing.
    Cant = 2,
}

/// The quests this machine's store holds, as last looked at.
pub(super) struct Hyphae {
    /// The quest store, if the node has one.
    store: Option<PathBuf>,
    /// What a look is held to.
    most: Most,
    /// How long a reader waits on a look under way.
    patience: Duration,
    /// Held through a look, so one is made at a time.
    looking: Mutex<Looking>,
    /// The record of each quest, by its key.
    held: Mutex<BTreeMap<String, daemon::Record>>,
    /// Told as what is held changes.
    told: watch::Sender<u64>,
    /// Woken as a watch of the kind begins, which looks at once.
    asked: Notify,
    /// Whether a look at the store has ended, and what wakes those
    /// waiting on the first.
    looked: (Mutex<bool>, Condvar),
    /// How the last look stood to the store, as a [`Reading`].
    read: AtomicU8,
    /// The turns [`LOOKING_AT_ONCE`] gives out.
    turns: Arc<Semaphore>,
    /// What the log was told of each reader of the index within the
    /// last minute, and since when.
    told_of: Mutex<BTreeMap<String, (Instant, BTreeSet<String>)>>,
}

/// What a look keeps for the next.
#[derive(Default)]
struct Looking {
    /// Each README as last read.
    read: Read,
    /// When the last look at the store ended.
    at: Option<Instant>,
    /// Since when a look is under way, while one is.
    under_way: Option<Instant>,
    /// What the log was last told of how the store stands, where it is
    /// past a most or can't be read, so it is said once while it stays
    /// so.
    said: Option<String>,
}

impl Hyphae {
    /// Nothing looked at yet, the quests to be read from `store`; with
    /// none, no quest is ever held.
    pub(super) fn at(store: Option<PathBuf>) -> Self {
        Self::held_to(store, MOST, FIRST_WAIT)
    }

    /// Nothing looked at yet, the quests to be read from `store` by
    /// looks held to `most`, a reader waiting on one no longer than
    /// `patience`.
    fn held_to(store: Option<PathBuf>, most: Most, patience: Duration) -> Self {
        Self {
            store,
            most,
            patience,
            looking: Mutex::default(),
            held: Mutex::default(),
            told: watch::Sender::new(0),
            asked: Notify::new(),
            looked: (Mutex::new(false), Condvar::new()),
            read: AtomicU8::new(Reading::NotYet as u8),
            turns: Arc::new(Semaphore::new(LOOKING_AT_ONCE)),
            told_of: Mutex::default(),
        }
    }

    /// Told as what is held changes. A watch begins by asking this, so
    /// the store is looked at then, and what its first answer lacked
    /// follows as a change.
    pub(super) fn told(&self) -> watch::Receiver<u64> {
        self.asked.notify_one();
        self.told.subscribe()
    }

    /// The record of each quest held, as last looked at. It reads no
    /// file, so it holds no reader up.
    pub(super) fn records(&self) -> BTreeMap<String, daemon::Record> {
        self.held().clone()
    }

    /// The record of the quest `id`, as last looked at, and no other
    /// copied for it.
    pub(super) fn record(&self, id: &str) -> Option<daemon::Record> {
        self.held().get(&daemon::key(KIND, id)).cloned()
    }

    /// The records after the quest `after` by id, or from the first:
    /// at most `most` of them and `bytes` of them, whole records only
    /// and the first whatever its length, and how many more follow
    /// those. No record past the page is copied for it.
    pub(super) fn after(
        &self,
        after: Option<&str>,
        (most, bytes): (usize, usize),
    ) -> (Vec<daemon::Record>, usize) {
        let from = after.map_or(Bound::Unbounded, |after| {
            Bound::Excluded(daemon::key(KIND, after))
        });
        let held = self.held();
        let mut rest = held.range((from, Bound::Unbounded)).peekable();
        let (mut page, mut left) = (Vec::new(), bytes);
        while let Some((_, record)) = rest.peek() {
            let length = record.as_str().len();
            if page.len() == most || (!page.is_empty() && length > left) {
                break;
            }
            left = left.saturating_sub(length);
            page.push((*record).clone());
            rest.next();
        }
        (page, rest.count())
    }

    /// How what is held stands to the store. A node with no store
    /// holds none, which is read.
    pub(super) fn reading(&self) -> Reading {
        match self.read.load(Ordering::Relaxed) {
            _ if self.store.is_none() => Reading::Read,
            0 => Reading::NotYet,
            1 => Reading::Read,
            _ => Reading::Cant,
        }
    }

    /// A turn to look at the store for a reader on the worker socket,
    /// held until the look ends; none while [`LOOKING_AT_ONCE`] are
    /// out, so readers asking at once hold that many threads and no
    /// more, and the rest are answered with what is held.
    pub(super) fn turn(&self) -> Option<OwnedSemaphorePermit> {
        Arc::clone(&self.turns).try_acquire_owned().ok()
    }

    /// Says on the node's log that `who` `read` of the index: a line
    /// once a minute, and of one reader at most [`TOLD_MOST`] lines a
    /// minute, the next saying only that more was read. Whoever asks
    /// picks the quest a line names, so how long the log grows isn't
    /// theirs to choose.
    pub(super) fn told_of(&self, who: &str, read: &str) {
        let mut told = self.told_of.lock().unwrap_or_else(PoisonError::into_inner);
        told.retain(|_, (since, _)| since.elapsed() < TOLD_AGAIN);
        let (_, said) = told
            .entry(who.to_owned())
            .or_insert_with(|| (Instant::now(), BTreeSet::new()));
        if said.len() > TOLD_MOST || said.contains(read) {
            return;
        }
        if said.len() == TOLD_MOST {
            said!("{who} read more of the quests than the log names in a minute");
        } else {
            said!("{who} {read}");
        }
        said.insert(read.to_owned());
    }

    /// Looks at the store for a reader that asked at `asked`, unless a
    /// look ended within a [`LOOKED_EVERY`] before, and holds what it
    /// finds, telling the kind's watchers where that changed. It reads
    /// the store's folders and the READMEs that changed, so it runs off
    /// the node's thread. One look is made at a time: a reader that
    /// finds one under way takes what the look before it found, and
    /// waits, no longer than a [`FIRST_WAIT`], only where there was
    /// none before. Where it didn't look since one just had, how long
    /// until it would.
    pub(super) fn ready(&self, asked: Instant) -> Option<Duration> {
        let store = self.store.as_ref()?;
        let mut looking = match self.looking.try_lock() {
            Ok(looking) => looking,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => {
                self.wait_for_the_first();
                return None;
            }
        };
        let fresh_until = looking.at.map(|at| at + LOOKED_EVERY);
        if let Some(wait) = fresh_until.and_then(|until| until.checked_duration_since(asked))
            && !wait.is_zero()
        {
            return Some(wait.min(LOOKED_EVERY));
        }
        let began = Instant::now();
        let found = index(store, &mut looking.read, &MOST);
        // A look takes as long as its store does, and the next is owed
        // a second after it ended, not after it was asked for.
        looking.at = Some(asked + began.elapsed());
        let stands = stands(&found);
        if let Some(line) = &stands
            && looking.said.as_ref() != Some(line)
        {
            said!("{line}");
        }
        looking.said = stands;
        let Ok(found) = found else {
            self.read.store(Reading::Cant as u8, Ordering::Relaxed);
            return self.looked();
        };
        if let Some(line) = unsaid(&found.quieted) {
            said!("{line}");
        }
        {
            let mut held = self.held();
            // Said while what is held is held shut, so a reader told
            // it has read finds what this look found.
            self.read.store(Reading::Read as u8, Ordering::Relaxed);
            if *held != found.records {
                *held = found.records;
                drop(held);
                self.told.send_modify(|said| *said += 1);
            }
        }
        self.looked()
    }

    /// Wakes whoever waits on the first look, which has ended.
    fn looked(&self) -> Option<Duration> {
        let (looked, first) = &self.looked;
        *looked.lock().unwrap_or_else(PoisonError::into_inner) = true;
        first.notify_all();
        None
    }

    /// Waits for the first look at the store to end, where none has, no
    /// longer than a [`FIRST_WAIT`].
    fn wait_for_the_first(&self) {
        let (looked, first) = &self.looked;
        let none_yet = looked.lock().unwrap_or_else(PoisonError::into_inner);
        let _waited = first.wait_timeout_while(none_yet, FIRST_WAIT, |looked| !*looked);
    }

    /// What a look keeps for the next, held shut.
    fn looking(&self) -> MutexGuard<'_, Looking> {
        self.looking.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn held(&self) -> MutexGuard<'_, BTreeMap<String, daemon::Record>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the index true to the store while anything watches it: a
    /// look as a watch begins, or once the look before it is a
    /// [`LOOKED_EVERY`] old, and one each `round` after while any
    /// stands, each on a thread of its own, for as long as it is
    /// polled. With no watch standing it waits on one beginning and on
    /// nothing else, so a node nobody asks neither reads nor wakes.
    pub(super) async fn keep(self: Arc<Self>, round: Duration) {
        loop {
            let begun = if self.told.receiver_count() == 0 {
                self.asked.notified().await;
                true
            } else {
                tokio::select! {
                    () = self.asked.notified() => true,
                    () = tokio::time::sleep(round) => false,
                }
            };
            if !begun && self.told.receiver_count() == 0 {
                continue;
            }
            let hyphae = Arc::clone(&self);
            let looked = tokio::task::spawn_blocking(move || hyphae.ready(Instant::now()));
            match looked.await {
                // A watch begun on a look made for another reader is
                // owed one of its own, since the store may have moved.
                Ok(Some(wait)) if begun => {
                    tokio::time::sleep(wait).await;
                    self.asked.notify_one();
                }
                Ok(_) => {}
                Err(error) => said!(
                    "mycelium: a look at the quest store stopped, so its index stands: {error}"
                ),
            }
        }
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Keeps the index of quests true to the store, a look each
    /// [`ROUND`] while anything watches it ([`Hyphae::keep`]), until the
    /// node ends.
    pub(super) async fn index_hyphae(self) {
        Arc::clone(&self.hyphae).keep(ROUND).await;
    }
}
