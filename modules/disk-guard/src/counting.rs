//! Counting a Btrfs disk: every subvolume's runs read from its tree,
//! each placed in a class, and all of them tallied once each, so the
//! account says what each class and each of its items holds in the
//! disk's own bytes.
//!
//! Reading a subvolume's tree reads its metadata, never a file. A
//! subvolume nothing has changed since it was last read isn't read
//! again: the tree of roots says the transaction that last changed each
//! and where its tree's top block is, and both stand still exactly while
//! the subvolume does. What was read is kept as files of runs
//! (`crate::runs`) beside a note of each subvolume's stamp, so a count
//! that is stopped, as for a writers' hold, goes on from the subvolumes
//! it finished.
//!
//! A subvolume no root lies in is one place whole, and its file keeps no
//! places: where it lies is asked afresh at every count, so a tree moved
//! or a class declared anew costs no read. One a root lies in has each
//! file placed as it is read, and is read again when the classes change
//! or the subvolume comes to lie in another place, whose its files under
//! no root of its own are.

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod either;
mod reading;
pub mod rests;
pub mod said;
pub mod stalls;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use either::{of_any_kind, of_any_kind_until};

use crate::places::{Entry, Mark, Placing, Subvolume, Trees};
use crate::runs::{self, Kept, Partly, Run, Source, Tally};
use reading::Reading;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The note of what was read, in the folder the runs are kept in.
const READ: &str = "read.json";

/// The file a count holds locked while it reads and writes the folder,
/// so the guard's by night and one asked for never write it together.
const LOCK: &str = "lock";

/// What was read of one subvolume.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Read {
    /// Its stamp then: the transaction that last changed it, and where
    /// its tree's top block was.
    generation: u64,
    at: u64,
    /// How many files its runs are kept in.
    files: u32,
    /// Whether a root lay in it, so each file was placed as it was read,
    /// and under which declaration of the classes.
    marked: bool,
    declared: u64,
    /// Where a marked one lay, by a number for that place's name: its
    /// files under no root of its own are that place's.
    lay: u64,
    /// The classes, by number, an item of which its runs were kept as
    /// the class alone, every number a count gives being taken as it
    /// was read: so they stay until it is read again, and each count
    /// until then says so.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    unnamed: Vec<u32>,
    /// Which layout its files of runs were written in
    /// (`runs::LAYOUT`): 0 for one read before a note said.
    #[serde(default)]
    layout: u32,
}

/// What a count is asked.
pub struct Asked<'a> {
    /// The classes' names by number; 0 is no class.
    pub classes: &'a [String],
    /// Each root, by the subvolume and the inode it is.
    pub marks: HashMap<(u64, u64), Mark>,
    /// A number that changes when the classes' declaration does.
    pub declared: u64,
    /// Where this disk's runs are kept.
    pub folder: &'a Path,
    /// Whether to stop, asked between files' runs and through the
    /// tally: a writers' hold began, the night's hours ended, power ran
    /// low, a disk came to be nearly full, or the disk was moved.
    pub stop: &'a dyn Fn() -> bool,
}

/// A disk counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Count {
    pub tally: Tally,
    /// Every place met, by its number: its class's number and its item.
    pub places: Vec<(u32, Option<String>)>,
    /// How many subvolumes stand, how many of them were read, and what
    /// the trees of those read take: about what reading them read.
    pub subvolumes: usize,
    pub read: usize,
    pub tree_bytes: u64,
    /// What the files of runs take.
    pub kept_bytes: u64,
    /// The classes, by number, that had an item counted with no name of
    /// its own, since a count names only so many.
    pub unnamed: Vec<u32>,
}

/// How long after one count began the next may: most of a day, so one
/// is made each night whenever in its hours the last one ended.
const EVERY: f64 = 20.0 * 3600.0;

/// Whether a count may go, or go on, at `now` in wall seconds: within
/// its hours, where it has any, and with no writers' hold standing.
#[must_use]
pub fn may_go(hours: Option<&crate::hours::Hours>, now: f64, held: bool) -> bool {
    !held && hours.is_none_or(|hours| hours.hold_at(now))
}

/// Whether a count is due at `now`, the last one that ran to its end
/// having begun at `last`.
#[must_use]
pub fn due(last: Option<f64>, now: f64) -> bool {
    // A count begun after now was kept by a clock that ran ahead, and
    // is as none to the guard that kept it as to one started since:
    // the count then made reads only what changed.
    last.is_none_or(|last| !(0.0..EVERY).contains(&(now - last)))
}

/// A number for `text` that is the same on every run: FNV-1a.
#[must_use]
pub fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Told apart from what a count was declared as in what is kept of a
/// subvolume a root lies in, so runs kept by a build whose every file
/// named each place its count had met are read again, once.
const NAMES_ITS_OWN: u64 = 1;

/// The file the `index`th lot of a subvolume's runs is kept in.
fn file(folder: &Path, tree: u64, index: u32) -> PathBuf {
    folder.join(format!("{tree}.{index}.runs"))
}

/// The subvolume a file of runs in the folder is of, and which of its
/// files it is, by its name; none for any other file.
fn named(name: &str) -> Option<(u64, u32)> {
    let mut parts = name.strip_suffix(".runs")?.split('.');
    let found = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    parts.next().is_none().then_some(found)
}

/// Reads the subvolume `tree` into files of runs. Gives how many files,
/// or none where `asked.stop` said to stop.
fn read<T: Trees>(
    trees: &T,
    placing: &mut Placing<T>,
    asked: &Asked,
    tree: u64,
    before: u32,
) -> io::Result<Option<u32>> {
    let marked = placing.marked(tree);
    let mut reading = Reading::of(asked.folder, tree, marked);
    // The file being read: its inode, the folder its first name lies in
    // and that name, and its place once a run of it asked.
    let mut current: (u64, u64, OsString) = (0, 0, OsString::new());
    let mut last: Option<(u64, u32)> = None;
    let mut stopped = false;
    let scanned = trees.scan(tree, &mut |entry| {
        match entry {
            Entry::Named {
                inode,
                folder,
                name,
            } => {
                if marked && current.0 != inode {
                    current.0 = inode;
                    current.1 = folder;
                    current.2.clear();
                    current.2.push(name);
                }
            }
            Entry::Run {
                inode,
                at,
                bytes,
                part,
            } => {
                let place = match last {
                    _ if !marked => 0,
                    Some((of, place)) if of == inode => place,
                    // A file with no name left, as one deleted while
                    // open, lies in no folder: in no class.
                    _ if current.0 != inode => 0,
                    _ => placing.of_file(tree, inode, current.1, &current.2)?,
                };
                last = Some((inode, place));
                let run = Run { at, bytes, place };
                match part {
                    Some(part) => reading.partly.push(Partly { run, part }),
                    None => reading.runs.push(run),
                }
                if reading.full() {
                    let named = |place| placing.named(place, asked.classes);
                    reading.write(&named).map_err(|error| keeping(&error))?;
                }
            }
        }
        stopped = (asked.stop)();
        Ok(!stopped)
    });
    let written = scanned.and_then(|()| {
        if stopped {
            return Ok(None);
        }
        let named = |place| placing.named(place, asked.classes);
        reading.write(&named).map_err(|error| keeping(&error))?;
        reading.keep(before).map_err(|error| keeping(&error))?;
        Ok(Some(reading.files))
    });
    if !matches!(written, Ok(Some(_))) {
        reading.abandon();
    }
    written
}

/// A failure to keep the runs a count read, said as that: its folder
/// taken from under it is no subvolume deleted, which is left out.
fn keeping(error: &io::Error) -> io::Error {
    io::Error::other(format!("keeping the runs read of a subvolume: {error}"))
}

/// Removes every file in the folder that isn't one of a subvolume's
/// kept runs: those of a subvolume gone, and what a read left behind.
fn sweep(folder: &Path, kept: &BTreeMap<u64, Read>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let wanted = name == READ
            || name == LOCK
            || named(&name).is_some_and(|(tree, index)| {
                kept.get(&tree).is_some_and(|read| index < read.files)
            });
        if !wanted {
            // One gone between the listing and now is as wanted.
            let _ = fs::remove_file(entry.path());
        }
    }
    Ok(())
}

/// Whether what was read of a subvolume still says what it holds: it
/// stands as it stood, is placed as it was, and every file of its runs
/// is there and whole.
fn fresh(read: &Read, subvolume: &Subvolume, now: &Read, asked: &Asked) -> bool {
    let tree = subvolume.root.id;
    read.generation == now.generation
        && read.layout == now.layout
        && read.at == now.at
        && read.marked == now.marked
        && (!now.marked || (read.declared == now.declared && read.lay == now.lay))
        && (0..read.files).all(|index| Kept::open(&file(asked.folder, tree, index)).is_ok())
}

/// Whether an error says the thing asked of is gone, as a subvolume
/// deleted since the count listed it is.
fn gone(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
}

/// Counts the filesystem `trees` reads. None where `asked.stop` said to
/// stop: what was read by then is kept, and the next count goes on from
/// it.
pub fn count<T: Trees>(trees: &T, asked: &Asked) -> io::Result<Option<Count>> {
    fs::create_dir_all(asked.folder)?;
    let note = asked.folder.join(READ);
    // A note that won't read is as none: every subvolume is read again.
    let mut kept: BTreeMap<u64, Read> =
        crate::state::load(&note).ok().flatten().unwrap_or_default();
    let subvolumes = trees.subvolumes()?;
    kept.retain(|tree, _| {
        subvolumes
            .iter()
            .any(|subvolume| subvolume.root.id == *tree)
    });
    let mut placing = Placing::new(trees, &subvolumes, asked.marks.clone());
    let (mut read_now, mut tree_bytes) = (0, 0);
    for subvolume in &subvolumes {
        let tree = subvolume.root.id;
        let marked = placing.marked(tree);
        let before = kept.get(&tree).cloned();
        // One deleted since the listing is counted no more.
        let lay = match lies(&mut placing, asked, tree, marked) {
            Ok(lay) => lay,
            Err(error) if gone(&error) => {
                kept.remove(&tree);
                continue;
            }
            Err(error) => return Err(error),
        };
        let mut now = Read {
            generation: subvolume.root.generation,
            at: subvolume.root.at,
            files: 0,
            marked,
            declared: asked.declared ^ NAMES_ITS_OWN,
            lay,
            unnamed: Vec::new(),
            layout: runs::LAYOUT,
        };
        if let Some(read) = &before
            && fresh(read, subvolume, &now, asked)
        {
            continue;
        }
        if (asked.stop)() {
            return Ok(None);
        }
        let had = before.map_or(0, |read| read.files);
        // What was cut short before this read is found again at every
        // count; what is cut short in it is kept with its runs.
        placing.cut_short();
        now.files = match read(trees, &mut placing, asked, tree, had) {
            Ok(Some(files)) => files,
            Ok(None) => return Ok(None),
            Err(error) if gone(&error) => {
                kept.remove(&tree);
                continue;
            }
            Err(error) => return Err(error),
        };
        placing.forget();
        now.unnamed = placing.cut_short();
        kept.insert(tree, now);
        // Kept after each, so a count stopped later goes on from here.
        crate::state::save_unflushed(&note, &kept)?;
        read_now += 1;
        tree_bytes += subvolume.root.tree_bytes;
    }
    crate::state::save_unflushed(&note, &kept)?;
    sweep(asked.folder, &kept)?;
    let tallied = tallied(&mut placing, asked, &kept);
    if tallied
        .as_ref()
        .is_err_and(|error| error.kind() == io::ErrorKind::InvalidData)
    {
        // Runs that won't read are let go, so the next count reads
        // every subvolume again rather than failing as this one did.
        let _ = fs::remove_file(&note);
    }
    let Some((tally, kept_bytes)) = tallied? else {
        return Ok(None);
    };
    // Those cut short at this count, and those the runs kept of a
    // subvolume read before still hold so.
    let mut unnamed: Vec<u32> = placing.unnamed().collect();
    unnamed.extend(kept.values().flat_map(|read| &read.unnamed));
    unnamed.sort_unstable();
    unnamed.dedup();
    Ok(Some(Count {
        tally,
        places: placing.places().to_vec(),
        unnamed,
        subvolumes: subvolumes.len(),
        read: read_now,
        tree_bytes,
        kept_bytes,
    }))
}

/// Where the subvolume `tree` lies, as a number for that place's name,
/// where it is `marked`; nothing where it isn't, since it is then placed
/// afresh at every count.
fn lies<T: Trees>(
    placing: &mut Placing<T>,
    asked: &Asked,
    tree: u64,
    marked: bool,
) -> io::Result<u64> {
    if !marked {
        return Ok(0);
    }
    let place = placing.of_subvolume(tree)?;
    let named = placing.named(place, asked.classes);
    Ok(fingerprint(&format!("{named:?}")))
}

/// Tallies the runs kept of every subvolume in `kept`, and gives what
/// their files take beside it. None where `asked.stop` said to stop.
fn tallied<T: Trees>(
    placing: &mut Placing<T>,
    asked: &Asked,
    kept: &BTreeMap<u64, Read>,
) -> io::Result<Option<(Tally, u64)>> {
    let mut sources = Vec::new();
    let mut kept_bytes = 0;
    for (&tree, read) in kept {
        for index in 0..read.files {
            let path = file(asked.folder, tree, index);
            kept_bytes += fs::metadata(&path)?.len();
            let mut kept = Kept::open(&path)?;
            let places = match kept.places.take() {
                Some(named) => named
                    .iter()
                    .map(|place| placing.number_of(place, asked.classes))
                    .collect(),
                // One whose holder went since the listing lies nowhere.
                None => vec![match placing.of_subvolume(tree) {
                    Err(error) if gone(&error) => 0,
                    place => place?,
                }],
            };
            sources.push(Source { kept, places });
        }
    }
    let class_of: Vec<u32> = placing.places().iter().map(|(class, _)| *class).collect();
    let tally = runs::tally(sources, &class_of, asked.classes.len(), asked.stop)?;
    Ok(tally.map(|tally| (tally, kept_bytes)))
}

/// The classes a count found, by the names it numbered them under:
/// each with what it holds, what the machine declared of it and its
/// items, the one holding most first. A class that holds nothing and
/// was never declared is left out.
#[must_use]
pub fn by_class(
    names: &[String],
    declared: &BTreeMap<String, crate::config::Class>,
    swaps: &[PathBuf],
    count: &Count,
) -> Vec<crate::accounting::Class> {
    use crate::accounting::{Class, Item, NO_CLASS, SWAP};
    let mut classes: Vec<Class> = names
        .iter()
        .zip(&count.tally.classes)
        .zip(&count.tally.unread.classes)
        .map(|((name, held), unread)| {
            let declared = declared.get(name);
            let roots = match declared {
                Some(class) => class.roots.clone(),
                None if name == SWAP => swaps.to_vec(),
                None => Vec::new(),
            };
            let name = if name.is_empty() { NO_CLASS } else { name };
            Class {
                name: name.to_owned(),
                own: held.own,
                shared: held.shared,
                unread: Some(*unread),
                roots,
                made_by: declared.map_or_else(String::new, |class| class.made_by.clone()),
                what_for: declared.map_or_else(String::new, |class| class.what_for.clone()),
                part: declared.map_or_else(String::new, |class| class.part.clone()),
                items: Vec::new(),
            }
        })
        .collect();
    let held = count.tally.places.iter().zip(&count.tally.unread.places);
    for ((class, item), (held, unread)) in count.places.iter().zip(held) {
        if let (Some(name), Some(class)) = (item, classes.get_mut(*class as usize)) {
            class.items.push(Item {
                name: name.clone(),
                own: held.own,
                shared: held.shared,
                unread: Some(*unread),
            });
        }
    }
    for class in &mut classes {
        class
            .items
            .sort_by(|one, other| other.own.cmp(&one.own).then(one.name.cmp(&other.name)));
    }
    // Swap files marked are a class though they hold nothing, so the
    // account doesn't count them again from the kernel's list.
    classes.retain(|class| {
        class.own + class.shared > 0
            || declared.contains_key(&class.name)
            || (class.name == SWAP && !class.roots.is_empty())
    });
    classes
}

/// How long a disk's runs and its count are kept after it was last
/// counted: one gone that long is let go.
pub const KEPT_FOR: std::time::Duration = std::time::Duration::from_hours(30 * 24);

/// Removes from `account`, the folder every disk's runs are kept under,
/// the runs of each disk but `ours` whose note was last written thirty
/// days or more before `now`, unless a count of it is under way.
pub fn let_go(account: &Path, ours: &Path, now: std::time::SystemTime) {
    // One with no note yet may be a disk's first count, under way.
    let old = |folder: &Path| {
        let noted = fs::metadata(folder.join(READ)).and_then(|note| note.modified());
        noted.is_ok_and(|noted| {
            now.duration_since(noted)
                .is_ok_and(|since| since >= KEPT_FOR)
        })
    };
    let_go_where(account, ours, &old);
}

/// As `let_go`, with `old` saying whether a disk's folder is one to let
/// go: asked as each is met, and again once its lock is held.
pub fn let_go_where(account: &Path, ours: &Path, old: &dyn Fn(&Path) -> bool) {
    // A folder that won't list holds nothing this could let go.
    let Ok(disks) = fs::read_dir(account) else {
        return;
    };
    for disk in disks.flatten() {
        let folder = disk.path();
        if folder == ours || !old(&folder) {
            continue;
        }
        // One whose lock won't open or is held is left to its count. The
        // lock is held while the rest goes and is itself left standing,
        // an empty file in a folder: removed with the rest, a count of
        // that disk could make another and begin on runs being removed.
        let Ok(lock) = fs::File::open(folder.join(LOCK)) else {
            continue;
        };
        let asked = rustix::fs::FlockOperation::NonBlockingLockExclusive;
        // Asked again once the lock is held: a count of that disk that
        // ended between the first look and the lock left a fresh note
        // and fresh runs, which are no longer old.
        if rustix::fs::flock(&lock, asked).is_err() {
            continue;
        }
        // Let go as a count lets its own disk go.
        let held = Alone { folder, lock };
        if old(&held.folder) {
            emptied(&held.folder);
        }
    }
}

/// Removes all in a disk's `folder` but its lock: its runs, the
/// folder a save leaves its unfinished files in, and its note last and
/// only once the rest went, since a folder with no note is never looked
/// at again. What stays is so tried again after the next count.
fn emptied(folder: &Path) {
    // A folder that won't list holds nothing this could let go.
    let Ok(kept) = fs::read_dir(folder) else {
        return;
    };
    let mut rest_went = true;
    for entry in kept {
        // One the listing couldn't name is one that didn't go.
        let Ok(entry) = entry else {
            rest_went = false;
            continue;
        };
        let name = entry.file_name();
        if name == LOCK || name == READ {
            continue;
        }
        // A folder here is the one a save writes through, which may
        // hold what a guard stopped as it saved left behind.
        let went = match entry.file_type() {
            Ok(kind) if kind.is_dir() => fs::remove_dir_all(entry.path()),
            _ => fs::remove_file(entry.path()),
        };
        rest_went &= went.is_ok();
    }
    if rest_went {
        // One that stays is asked of again, old as it is.
        let _ = fs::remove_file(folder.join(READ));
    }
}

/// A disk held for one count of it, until this is dropped.
pub struct Alone {
    /// The disk's own folder beneath the account's, which the count's
    /// working files are kept in.
    pub folder: PathBuf,
    lock: fs::File,
}

impl Drop for Alone {
    fn drop(&mut self) {
        // Unlocked, and not left to the closing of the file: a command
        // started while the count ran holds a copy of every file its
        // starter had open until it becomes its program, and a count
        // asked next would find the disk still held.
        let _ = rustix::fs::flock(&self.lock, rustix::fs::FlockOperation::Unlock);
    }
}

/// Holds the disk numbered `disk` for one count of it, in the folder
/// of its own beneath `account`: held until what is answered is
/// dropped, and let go by the kernel however its holder ends. A disk
/// another count holds is answered as under way, of whichever kind
/// either count is.
///
/// # Errors
///
/// Where another count holds the disk, or the folder or its lock
/// can't be made.
pub fn alone(account: &Path, disk: u64) -> io::Result<Alone> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let folder = account.join(format!("{disk:016x}"));
    // The state folder above is any account's to pass through, to the
    // counts kept there for all to read: made so where a count is the
    // first to need it, since made with the rest it would be closed.
    if let Some(state) = account.parent().filter(|state| !state.exists()) {
        let open = fs::Permissions::from_mode(0o711);
        fs::DirBuilder::new().recursive(true).create(state)?;
        fs::set_permissions(state, open)?;
    }
    // The guard's own working files, which nothing else reads: made
    // the machine's alone, and one made otherwise closed.
    let mut closed = fs::DirBuilder::new();
    closed.recursive(true).mode(0o700).create(&folder)?;
    fs::set_permissions(account, fs::Permissions::from_mode(0o700))?;
    let lock = fs::File::create(folder.join(LOCK))?;
    // One another count holds is said as that, since a file a writer
    // holds a lease on refuses its open with the same error.
    let locked = rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive);
    locked.map_err(|held| match held {
        rustix::io::Errno::WOULDBLOCK => said::under_way(),
        other => other.into(),
    })?;
    Ok(Alone { folder, lock })
}

/// What the class roots and swap files of one disk are on it.
#[cfg(target_os = "linux")]
struct Marked {
    marks: BTreeMap<(u64, u64), Mark>,
    /// The swap files on this disk.
    swaps: Vec<PathBuf>,
    /// What the account says beside the count: each root left unmarked
    /// that its machine would expect counted.
    notes: Vec<String>,
    /// Whether a root was left out as a link, counting nothing.
    linked: bool,
}

/// Marks each root of `declared` and each of `swaps` that is on `disk`.
/// `number` gives a class's number by its name.
#[cfg(target_os = "linux")]
fn marked(
    disk: u64,
    declared: &BTreeMap<String, crate::config::Class>,
    swaps: &[PathBuf],
    number: &dyn Fn(&str) -> u32,
) -> io::Result<Marked> {
    use crate::linux::Rooted;
    let mut found = Marked {
        marks: BTreeMap::new(),
        swaps: Vec::new(),
        notes: Vec::new(),
        linked: false,
    };
    let roots = declared.iter().flat_map(|(name, class)| {
        let roots = class.roots.iter();
        roots.map(move |root| (root, number(name), class.each, false))
    });
    let swapped = swaps
        .iter()
        .map(|swap| (swap, number(crate::accounting::SWAP), false, true));
    for (root, class, each, swap) in roots.chain(swapped) {
        // A root that isn't there marks nothing, as one on another
        // disk or another kind of filesystem doesn't.
        match crate::linux::rooted(root) {
            Ok(Rooted::At { pool, tree, inode }) if pool == disk => {
                let mark = Mark { class, each };
                let other = found.marks.insert((tree, inode), mark);
                // One class naming a root twice, by two paths to it,
                // marks it as the same both times.
                if other.is_some_and(|other| other.class != class) {
                    found.notes.push(said::twice(root, swap));
                }
                if swap {
                    found.swaps.push(root.clone());
                }
            }
            Ok(Rooted::Linked) => {
                found.linked = true;
                found.notes.push(said::root_linked(root));
            }
            Ok(Rooted::Unsaid) => {
                return Err(io::Error::other(
                    "this kernel doesn't say which subvolume a folder is in, which Linux \
                     does from 6.10, so no class could be placed",
                ));
            }
            _ => {}
        }
    }
    Ok(found)
}

/// Counts the Btrfs disk `path` is on by the classes `declared`, with
/// each of `swaps`, the swap files the kernel lists, its own class's
/// where it is on this disk. The runs read are kept beneath the state
/// folder `state`. None where `stop` said to stop; unsupported where
/// the disk isn't Btrfs, and busy where an operation is moving it
/// (`crate::moving`), each before anything is made. Busy too where the
/// disk was moved while it was read, as `crate::moving::watched` finds:
/// a run may then have been read where it was and again where it went,
/// so nothing is tallied.
#[cfg(target_os = "linux")]
pub fn disk(
    path: &Path,
    declared: &BTreeMap<String, crate::config::Class>,
    swaps: &[PathBuf],
    state: &Path,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<crate::accounting::Counted>> {
    use crate::accounting::{Counted, SWAP};
    let walk = crate::disk_reads::Walk::start();
    // One handle says the disk's pool, its sysfs folder and the folder
    // its trees are searched through, so the disk watched, marked and
    // read is one, whatever a name on the way is aimed at meanwhile.
    let Some(held) = crate::linux::held_disk(path)? else {
        return Err(said::another_kind(path));
    };
    let watch = crate::moving::Watch::on(&held.sysfs)?;
    if let Some(operation) = watch.ended() {
        return Err(crate::moving::moved(&operation));
    }
    let disk = held.pool;
    // Asked of the disk, through the handle its trees are read through,
    // and not of the mount: a writable disk reached through a read-only
    // mount takes its commit. One that won't say is taken as writable.
    let read_only = crate::linux::held_read_only(&held.folder);
    // Class 0 is no class; swap files are a class though none declares
    // them, since the kernel says where each is.
    let mut names = vec![String::new()];
    names.extend(declared.keys().cloned());
    if !declared.contains_key(SWAP) {
        names.push(SWAP.to_owned());
    }
    let number = |name: &str| {
        let found = names.iter().position(|class| class == name);
        u32::try_from(found.unwrap_or_default()).unwrap_or_default()
    };
    let Marked {
        marks,
        swaps,
        notes,
        linked,
    } = marked(disk, declared, swaps, &number)?;
    // The roots as the disk names them, so one moved or made anew has
    // the subvolumes placed file by file read again.
    let declared_as = fingerprint(&format!("{names:?} {marks:?}"));
    let account = state.join("account");
    // Held until this returns.
    let ours = alone(&account, disk)?;
    // Any folder of the disk serves a search, so a root that is a
    // file is searched through the folder it was found in. It is held
    // to the file's disk besides: one on another disk would have that
    // disk's trees counted as this one's.
    let trees = crate::tree_search::Search::held(held.folder);
    if trees.disk()? != disk {
        let moved = format!("{} came to be on another disk", path.display());
        return Err(io::Error::other(moved));
    }
    let asked = Asked {
        classes: &names,
        marks: marks.into_iter().collect(),
        declared: declared_as,
        folder: &ours.folder,
        stop,
    };
    let Some(count) = crate::moving::watched(&trees, &asked, &watch)? else {
        return Ok(None);
    };
    let_go(&account, &ours.folder, std::time::SystemTime::now());
    let classes = by_class(&names, declared, &swaps, &count);
    let mut notes = notes;
    notes.extend(said::cut_short(&names, &count.unnamed));
    notes.extend(read_only.then(|| said::READ_ONLY.to_owned()));
    let walked = walk.end();
    Ok(Some(Counted {
        disk,
        at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |since| since.as_secs_f64()),
        classes,
        between: count.tally.between,
        unread: Some(count.tally.unread.disk),
        runs: count.tally.runs,
        subvolumes: count.subvolumes,
        read: count.read,
        seconds: walked.seconds,
        disk_read: walked.read,
        kept_bytes: count.kept_bytes,
        notes,
        walked_of: None,
        whole: !(linked || read_only),
    }))
}
