//! One look at the quest store: which of its folders are quests and
//! which of their files documents, each README read where it changed,
//! and the record made of each, every part of it held to a most.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rustix::fs::{AtFlags, Dir, DirEntry, FileType, Mode, OFlags};
use rustix::io::Errno;
use serde_json::{Value, json};

use super::super::document;
use super::KIND;
use super::readme::{Quieted, README_READ, Readme, read_within};
use crate::daemon;
use crate::forage;

/// The most quests held, the first by id: a guard against a store
/// written wrong, some ten times the 1,676 Joel's held on 1 December.
const MOST_HELD: usize = 16_384;

/// The most entries of the store a look walks, quests or not, four
/// times those it holds; a store past it is indexed as far as the walk
/// reached.
const MOST_SEEN: usize = 4 * MOST_HELD;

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

/// The most folders one look leaves out for a fault of the disk
/// under them ([`of_one_quest`]). One more is no one quest's fault
/// but the store's, which stops the look: a disk that fails under
/// every quest says nothing of which there are, and each fault may
/// be one the disk was slow to say. So is a look that left any out
/// and read no quest, however few its store holds ([`none_read`]).
/// It bounds what a look spends on folders it leaves out and
/// charges to no most, too: a README whose read failed part way
/// and the entries walked before a fault, of these and of the one
/// more that stops it. A README read whole is charged as any is.
const MOST_LEFT_OUT: usize = 8;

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
pub(super) type Stamp = (u64, i128);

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
/// a link, no folder, or not this account's to read. Any other is a
/// fault, which is no word on what is there ([`of_one_quest`]).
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

/// Whether `error`, a fault met at a step of one quest's read, is of
/// the disk under that quest and says nothing of the rest. Every
/// fault a look meets at a quest is in one of two lists, so the next
/// one met is put in one on purpose:
///
/// - Of the disk under the quest, whose folder is left out of the
///   look, and the look goes on: `EIO`, what it holds can't be read,
///   and `ESTALE`, it is no longer what the file system that served
///   it holds.
/// - Of the node's own, which stops the look so the index stands as
///   it was: `EMFILE`, `ENFILE` and `ENOMEM`, since the node can't
///   read now and that says nothing of the quest; and any fault not
///   yet named in either list, until it is. `EUCLEAN` and `EBADMSG`,
///   which some file systems say of a folder gone bad, are not yet.
fn of_one_quest(error: Errno) -> bool {
    matches!(error, Errno::IO | Errno::STALE)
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

/// Whether `entry` is something its folder holds, which its own `.`
/// and `..` aren't. One named in no text is, and is walked as one.
fn held(entry: &DirEntry) -> bool {
    !matches!(entry.file_name().to_bytes(), b"." | b"..")
}

/// The name of `entry`, where it is text.
fn named(entry: &DirEntry) -> Option<&str> {
    entry.file_name().to_str().ok()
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

/// What walking one quest's folders found.
pub(super) struct Walked {
    /// Its documents by name, each with its stamp.
    documents: BTreeMap<String, Stamp>,
    /// How many more it holds than are named.
    more: usize,
    /// How many entries of its documents' folders were walked, one
    /// more than the most where they hold more.
    entries: usize,
}

/// The documents of the quest in `folder`, by name, each with its
/// stamp, the first `most` by name, and how many more there are: its
/// README and journey, and each `.md` file plainly named in its
/// documents' folders, none through a link. Where those folders hold
/// more than `most_walked` entries, its README and journey alone, and
/// that many more, one at least, so a list that was cut says so. A
/// folder of them that opens and can't be listed is
/// passed over as one that isn't there, so one quest's folder stops
/// no look at the rest.
fn documents(folder: &impl AsFd, (most, most_walked): (usize, usize)) -> Result<Walked, Errno> {
    let mut own = BTreeMap::new();
    let mut more = 0;
    for file in ["README.md", "JOURNEY.md"] {
        if let Some(stamp) = stamp_in(folder, file)? {
            more += name(&mut own, most, file.to_owned(), stamp);
        }
    }
    let mut all = own.clone();
    let mut all_more = more;
    let mut entries = 0;
    for kind in forage::DOCUMENTS {
        let Some(holding) = folder_in(folder, kind)? else {
            continue;
        };
        let Some(listed) = if_there(Dir::read_from(&holding))? else {
            continue;
        };
        for entry in listed {
            let Some(entry) = if_there(entry)? else {
                break;
            };
            if !held(&entry) {
                continue;
            }
            entries += 1;
            if entries > most_walked {
                return Ok(Walked {
                    documents: own,
                    more: more + most_walked.max(1),
                    entries,
                });
            }
            let plain = named(&entry).filter(|file| file.strip_suffix(".md").is_some_and(names));
            // Some file systems say nothing of an entry in the listing,
            // so the name itself is looked at, never followed, and only
            // where it may name a document.
            let may_be = matches!(entry.file_type(), FileType::RegularFile | FileType::Unknown);
            if let Some(file) = plain.filter(|_| may_be)
                && let Some(stamp) = stamp_in(&holding, file)?
            {
                all_more += name(&mut all, most, format!("{kind}/{file}"), stamp);
            }
        }
    }
    Ok(Walked {
        documents: all,
        more: all_more,
        entries,
    })
}

/// The record of quest `id`, as `readme` and its `documents` say it,
/// `more` of them left unnamed: heard when the newest of its documents
/// last changed, in milliseconds since the epoch. One that says it
/// changed later than `now` isn't counted until the clock reaches it,
/// so a record stands still from look to look; `now` is read after
/// the documents were measured, so one written while the look was
/// under way is dated no later. Where every one is dated ahead it is
/// heard at nought. It says `shared` where the look could tell
/// whether the node keeps a ledger of the quest.
fn record(
    id: &str,
    readme: &Readme,
    (documents, more): (&BTreeMap<String, Stamp>, usize),
    (shared, now): (Option<bool>, i64),
) -> Value {
    let heard = documents
        .values()
        .filter_map(|(_, changed)| i64::try_from(changed / 1_000_000).ok())
        .filter(|changed| *changed <= now)
        .max()
        .unwrap_or(0)
        .max(0);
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
    // Left out where the look couldn't tell, which is no word that
    // the node keeps none.
    if let Some(shared) = shared {
        fields["shared"] = json!(shared);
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
    /// Each folder left out since the disk under it couldn't be read
    /// in this look ([`of_one_quest`]), by id, with the fault: at
    /// most [`MOST_LEFT_OUT`].
    pub(super) left_out: Vec<(String, Errno)>,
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
        if !held(&entry) {
            continue;
        }
        walked += 1;
        if walked > most {
            return Ok((ids, true));
        }
        let may_be = matches!(entry.file_type(), FileType::Directory | FileType::Unknown);
        if let Some(id) = named(&entry).filter(|id| may_be && names(id)) {
            ids.insert(id.to_owned());
        }
    }
    Ok((ids, false))
}

/// A look under way: what it is held to, what it has left of each
/// most that runs across quests, and what it has found so far.
struct Look<'a> {
    most: &'a Most,
    /// What it reads each quest by.
    disk: &'a dyn Disk,
    /// What was read of each README before this look.
    read: &'a Read,
    /// The quests the node keeps a ledger of, in the order of their
    /// ids, where the look could list them ([`index_sharing`]).
    shared: Option<&'a [String]>,
    /// The documents it may yet name ([`MOST_NAMED`]).
    names_left: usize,
    /// The bytes of READMEs it may yet read ([`LOOK_READS`]).
    reads_left: u64,
    /// The entries of quests' folders it may yet walk
    /// ([`MOST_WALKED_IN_ALL`]).
    walk_left: usize,
    found: Indexed,
    /// What it read of each README, or kept as read before.
    kept: Read,
}

impl Look<'_> {
    /// Indexes the quest `id` of the store opened as `root`; nothing
    /// where it is no quest, or is past what the look holds or reads.
    fn quest(&mut self, root: &impl AsFd, id: &str) -> Result<(), Errno> {
        let Some(folder) = self.disk.folder(root.as_fd(), id)? else {
            return Ok(());
        };
        let folder = folder.as_fd();
        let Some(stamp) = self.disk.stamp(folder, id)? else {
            return Ok(());
        };
        // Only the first by id are held, however many the store holds.
        if self.found.records.len() == self.most.held {
            self.found.past += 1;
            return Ok(());
        }
        let cost = stamp.0.min(README_READ);
        let (stamp, readme) = match self.read.get(id) {
            Some((was, readme)) if *was == stamp || cost > self.reads_left => {
                (*was, readme.clone())
            }
            None if cost > self.reads_left => {
                self.found.unread += 1;
                return Ok(());
            }
            _ => {
                // Read as far as it measured and no further, so one
                // that grew since costs no more than it is charged.
                let Some(readme) = self.disk.readme(folder, id, cost)? else {
                    return Ok(());
                };
                // Charged once it is read, so one that can't be
                // opened costs the READMEs after it nothing.
                self.reads_left -= cost;
                let quieted = readme.unsaid.iter().map(|word| (id.to_owned(), *word));
                self.found.quieted.extend(quieted);
                (stamp, readme)
            }
        };
        // Kept before its documents are walked, so a fault met at
        // them has its README read no more than this once.
        self.kept.insert(id.to_owned(), (stamp, readme));
        let readme = &self.kept[id].1;
        let walk = self.most.walked.min(self.walk_left);
        let named = self.most.documents.min(self.names_left);
        let walked = self.disk.documents(folder, id, (named, walk))?;
        // One cut short of a quest's own most was cut for the look's.
        self.found.unwalked += usize::from(walked.entries > walk && walk < self.most.walked);
        self.walk_left -= walked.entries.min(walk);
        self.names_left -= walked.documents.len();
        let among = |ledgers: &[String]| ledgers.binary_search_by(|held| held.as_str().cmp(id));
        let shared = self.shared.map(|ledgers| among(ledgers).is_ok());
        let made = record(
            id,
            readme,
            (&walked.documents, walked.more),
            (shared, now()),
        );
        self.found
            .records
            .insert(daemon::key(KIND, id), made.into());
        Ok(())
    }

    /// Leaves the folder `id` out of what it found, for `fault`. What
    /// was read of its README is kept, as this look read it or as
    /// the one before did, so the look that reads its folder again
    /// lists it without reading that again.
    fn leave_out(&mut self, id: String, fault: Errno) {
        if let Some(was) = self.read.get(&id)
            && !self.kept.contains_key(&id)
        {
            self.kept.insert(id.clone(), was.clone());
        }
        self.found.left_out.push((id, fault));
    }
}

/// The time now, in milliseconds since the epoch.
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_millis()).ok())
        .unwrap_or(i64::MAX)
}

/// What looks at a store for the index: the walk of its folders, or
/// what a test puts in its place to hold a look open or stop it.
pub(super) trait Walk: Send + Sync {
    /// The record of each quest `store` holds, as [`index`] says it.
    ///
    /// # Errors
    ///
    /// As [`index`]'s.
    fn index(&self, store: &Path, read: &mut Read, most: &Most) -> io::Result<Indexed>;
}

/// The walk of a store's folders on this machine's disk.
pub(super) struct OnDisk;

impl Walk for OnDisk {
    fn index(&self, store: &Path, read: &mut Read, most: &Most) -> io::Result<Indexed> {
        index(store, read, most)
    }
}

/// What a look reads one quest by, a step at a time: this machine's
/// disk, or what a test puts in its place to have a step of one
/// quest's read fail as no test can make a disk fail.
pub(super) trait Disk {
    /// The folder of the quest `id` in the store opened as `root`,
    /// as [`folder_in`] opens it; none where it is no folder.
    ///
    /// # Errors
    ///
    /// When it can't be told whether the folder is there.
    fn folder(&self, root: BorrowedFd<'_>, id: &str) -> Result<Option<OwnedFd>, Errno>;

    /// The stamp of the README in `folder`, the quest `id`'s, as
    /// [`stamp_in`] measures it; none where it holds none.
    ///
    /// # Errors
    ///
    /// When it can't be told whether the README is there.
    fn stamp(&self, folder: BorrowedFd<'_>, id: &str) -> Result<Option<Stamp>, Errno>;

    /// The README in `folder`, the quest `id`'s, read as far as
    /// `cost`, as [`read_within`] reads it.
    ///
    /// # Errors
    ///
    /// When it is there and can't be read.
    fn readme(&self, folder: BorrowedFd<'_>, id: &str, cost: u64) -> Result<Option<Readme>, Errno>;

    /// The documents `folder` holds, the quest `id`'s, held to
    /// `most`, as [`documents`] walks them.
    ///
    /// # Errors
    ///
    /// When one of its folders or files can't be looked at.
    fn documents(
        &self,
        folder: BorrowedFd<'_>,
        id: &str,
        most: (usize, usize),
    ) -> Result<Walked, Errno>;
}

impl Disk for OnDisk {
    fn folder(&self, root: BorrowedFd<'_>, id: &str) -> Result<Option<OwnedFd>, Errno> {
        folder_in(&root, id)
    }

    fn stamp(&self, folder: BorrowedFd<'_>, _: &str) -> Result<Option<Stamp>, Errno> {
        stamp_in(&folder, "README.md")
    }

    fn readme(&self, folder: BorrowedFd<'_>, _: &str, cost: u64) -> Result<Option<Readme>, Errno> {
        read_within(&folder, cost)
    }

    fn documents(
        &self,
        folder: BorrowedFd<'_>,
        _: &str,
        most: (usize, usize),
    ) -> Result<Walked, Errno> {
        documents(&folder, most)
    }
}

/// `error` as what stopped a look at the quest `id`, so the log names
/// where it stopped. Where it is a fault that would have left one
/// more folder out than a look does, it names those `left_out`
/// before it too, since that is where the disk is failing.
fn stopped_at(id: &str, error: Errno, left_out: &[(String, Errno)]) -> io::Error {
    let past = if of_one_quest(error) {
        let ids: Vec<&str> = left_out.iter().map(|(id, _)| id.as_str()).collect();
        format!(
            ", past the {MOST_LEFT_OUT} folders a look leaves out for a fault of the disk under \
             them ({})",
            ids.join(", ")
        )
    } else {
        String::new()
    };
    let error = io::Error::from(error);
    io::Error::new(error.kind(), format!("at {id}{past}: {error}"))
}

/// What stopped a look that left each of `left_out` out and read no
/// quest: nothing then tells one bad folder from a bad disk, so it
/// is the store's own fault, each folder named with its own.
fn none_read(left_out: &[(String, Errno)]) -> io::Error {
    let named: Vec<String> = left_out
        .iter()
        .map(|(id, fault)| format!("{id} ({})", io::Error::from(*fault)))
        .collect();
    io::Error::other(format!(
        "no hypha was read, each folder left out for a fault of the disk under it: {}",
        named.join(", ")
    ))
}

/// The record of each quest `store` holds, held to `most`. `read` is
/// what was read of each README before, and is left as what was read
/// of each now.
///
/// # Errors
///
/// When the store is there and can't be read now, which says nothing
/// of what it holds: `read` is then left as it was, so a README a
/// look read before it stopped is read again by the next, as far as
/// a look reads, since the word it leaves unsaid is the log's to say
/// at the look that keeps it. A fault of the
/// disk under one quest leaves its folder out and stops no look, as
/// far as [`MOST_LEFT_OUT`] of them ([`of_one_quest`]) and where the
/// look read a quest beside them ([`none_read`]); where any other
/// fault met at a quest stopped the look, the error names the quest.
pub(super) fn index(store: &Path, read: &mut Read, most: &Most) -> io::Result<Indexed> {
    index_by(&OnDisk, store, read, most)
}

/// As [`index`], each quest read by `disk`.
///
/// # Errors
///
/// As [`index`]'s.
pub(super) fn index_by(
    disk: &dyn Disk,
    store: &Path,
    read: &mut Read,
    most: &Most,
) -> io::Result<Indexed> {
    index_sharing(disk, None, store, read, most)
}

/// As [`index_by`], each record saying whether its quest is among
/// `shared`, the quests the node keeps a ledger of, in the order of
/// their ids; with none, no record says either, since a look that
/// couldn't list them can't tell.
///
/// # Errors
///
/// As [`index`]'s.
pub(super) fn index_sharing(
    disk: &dyn Disk,
    shared: Option<&[String]>,
    store: &Path,
    read: &mut Read,
    most: &Most,
) -> io::Result<Indexed> {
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
    let (ids, cut) = seen(&root, most.seen)?;
    let mut look = Look {
        most,
        disk,
        read,
        shared,
        names_left: most.named,
        reads_left: most.reads,
        walk_left: most.walked_in_all,
        found: Indexed {
            cut,
            ..Indexed::default()
        },
        kept: Read::new(),
    };
    for id in ids {
        match look.quest(&root, &id) {
            Ok(()) => {}
            Err(fault) if of_one_quest(fault) && look.found.left_out.len() < MOST_LEFT_OUT => {
                look.leave_out(id, fault);
            }
            Err(error) => return Err(stopped_at(&id, error, &look.found.left_out)),
        }
    }
    if look.found.records.is_empty() && !look.found.left_out.is_empty() {
        return Err(none_read(&look.found.left_out));
    }
    let Look { found, kept, .. } = look;
    *read = kept;
    Ok(found)
}
