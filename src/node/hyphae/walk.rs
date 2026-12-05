//! One look at the quest store: which of its folders are quests and
//! which of their files documents, each README read where it changed,
//! and the record made of each, every part of it held to a most.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rustix::fs::{AtFlags, Dir, DirEntry, FileType, Mode, OFlags};
use rustix::io::Errno;
use serde_json::{Value, json};

use super::super::document;
use super::KIND;
use super::readme::{Quieted, README_READ, Readme, read_readme};
use crate::daemon;
use crate::forage;

/// The most quests held, the first by id: a guard against a store
/// written wrong, some ten times the 1,676 Joel's held on 1 December.
pub(super) const MOST_HELD: usize = 16_384;

/// The most entries of the store a look walks, quests or not, four
/// times those it holds; a store past it is indexed as far as the walk
/// reached.
pub(super) const MOST_SEEN: usize = 4 * MOST_HELD;

/// The most documents named of one quest, the first by name; how many
/// more there are is said as `more`.
pub(super) const MOST_DOCUMENTS: usize = 128;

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

/// What a look is held to, each a most of its own, so a test can hold
/// one to less than the node does.
#[derive(Debug, Clone, Copy)]
pub(super) struct Most {
    /// The quests held ([`MOST_HELD`]).
    pub(super) held: usize,
    /// The entries of the store walked ([`MOST_SEEN`]).
    pub(super) seen: usize,
    /// The documents named of one quest ([`MOST_DOCUMENTS`]).
    pub(super) documents: usize,
    /// The entries of one quest's documents' folders walked
    /// ([`MOST_WALKED`]).
    pub(super) walked: usize,
    /// The entries of every quest's documents' folders walked
    /// ([`MOST_WALKED_IN_ALL`]).
    pub(super) walked_in_all: usize,
    /// The documents named across the index ([`MOST_NAMED`]).
    pub(super) named: usize,
    /// The bytes of READMEs read ([`LOOK_READS`]).
    pub(super) reads: u64,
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
pub(super) fn if_there<T>(found: Result<T, Errno>) -> Result<Option<T>, Errno> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(error) if isnt_there(error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// How long the regular file `name` in `folder` is and when it last
/// changed, looked at without following it; none where it is no
/// regular file.
pub(super) fn stamp_in(folder: &impl AsFd, name: &str) -> Result<Option<Stamp>, Errno> {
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
pub(super) fn folder_in(folder: &impl AsFd, name: &str) -> Result<Option<OwnedFd>, Errno> {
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
    pub(super) quieted: Vec<(String, Quieted)>,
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
