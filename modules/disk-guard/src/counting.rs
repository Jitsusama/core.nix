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
//! file placed as it is read, and is read again when the classes change.

use crate::places::{Entry, Mark, Placing, Subvolume, Trees};
use crate::runs::{self, Kept, Place, Run, Source, Tally};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// How many runs of one subvolume are held before they're written as a
/// file of their own: 24 MB of them.
const FILE_RUNS: usize = 1 << 20;

/// The note of what was read, in the folder the runs are kept in.
const READ: &str = "read.json";

/// The file a count holds locked while it reads and writes the folder,
/// so the guard's by night and one asked for never write it together.
const LOCK: &str = "lock";

/// What was read of one subvolume.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
    /// Whether to stop, asked between files' runs: a writers' hold began.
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
    last.is_none_or(|last| now - last >= EVERY)
}

/// A number for `text` that is the same on every run: FNV-1a.
#[must_use]
pub fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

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

/// One subvolume being read: its runs gathered, and written a file at a
/// time under a name that marks them unfinished.
struct Reading<'a> {
    folder: &'a Path,
    tree: u64,
    marked: bool,
    runs: Vec<Run>,
    files: u32,
}

impl Reading<'_> {
    fn unfinished(&self, index: u32) -> PathBuf {
        file(self.folder, self.tree, index).with_extension("new")
    }

    /// Writes the runs gathered as the next file, with `places` where
    /// each file was placed.
    fn write(&mut self, places: &[Place]) -> io::Result<()> {
        let path = self.unfinished(self.files);
        runs::write(&path, self.marked.then_some(places), &mut self.runs)?;
        self.runs.clear();
        self.files += 1;
        Ok(())
    }

    /// Lets go of what was written, the read having stopped or failed.
    fn abandon(&self) {
        for index in 0..=self.files {
            // One that isn't there was never written.
            let _ = fs::remove_file(self.unfinished(index));
        }
    }

    /// Puts what was written in place of the files kept before, of
    /// which there were `before`.
    fn keep(&self, before: u32) -> io::Result<()> {
        for index in 0..self.files {
            fs::rename(self.unfinished(index), file(self.folder, self.tree, index))?;
        }
        for index in self.files..before {
            // One already gone leaves nothing to remove.
            let _ = fs::remove_file(file(self.folder, self.tree, index));
        }
        Ok(())
    }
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
    let mut reading = Reading {
        folder: asked.folder,
        tree,
        marked,
        runs: Vec::new(),
        files: 0,
    };
    let places = |placing: &Placing<T>| -> Vec<Place> {
        let all = 0..u32::try_from(placing.places().len()).unwrap_or(u32::MAX);
        all.map(|place| placing.named(place, asked.classes))
            .collect()
    };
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
            Entry::Run { inode, at, bytes } => {
                let place = match last {
                    _ if !marked => 0,
                    Some((of, place)) if of == inode => place,
                    // A file with no name left, as one deleted while
                    // open, lies in no folder: in no class.
                    _ if current.0 != inode => 0,
                    _ => placing.of_file(tree, inode, current.1, &current.2)?,
                };
                last = Some((inode, place));
                reading.runs.push(Run { at, bytes, place });
                if reading.runs.len() >= FILE_RUNS {
                    reading.write(&places(placing))?;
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
        reading.write(&places(placing))?;
        reading.keep(before)?;
        Ok(Some(reading.files))
    });
    if !matches!(written, Ok(Some(_))) {
        reading.abandon();
    }
    written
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

/// Whether what was read of a subvolume still says what it holds.
fn fresh(read: &Read, subvolume: &Subvolume, marked: bool, asked: &Asked) -> bool {
    let tree = subvolume.root.id;
    read.generation == subvolume.root.generation
        && read.at == subvolume.root.at
        && read.marked == marked
        && (!marked || read.declared == asked.declared)
        && (0..read.files).all(|index| file(asked.folder, tree, index).exists())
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
        let before = kept.get(&tree).copied();
        if before.is_some_and(|read| fresh(&read, subvolume, marked, asked)) {
            continue;
        }
        if (asked.stop)() {
            return Ok(None);
        }
        let had = before.map_or(0, |read| read.files);
        let Some(files) = read(trees, &mut placing, asked, tree, had)? else {
            return Ok(None);
        };
        placing.forget();
        let now = Read {
            generation: subvolume.root.generation,
            at: subvolume.root.at,
            files,
            marked,
            declared: asked.declared,
        };
        kept.insert(tree, now);
        // Kept after each, so a count stopped later goes on from here.
        crate::state::save_unflushed(&note, &kept)?;
        read_now += 1;
        tree_bytes += subvolume.root.tree_bytes;
    }
    crate::state::save_unflushed(&note, &kept)?;
    sweep(asked.folder, &kept)?;
    let mut sources = Vec::new();
    let mut kept_bytes = 0;
    for (&tree, read) in &kept {
        for index in 0..read.files {
            let path = file(asked.folder, tree, index);
            kept_bytes += fs::metadata(&path)?.len();
            let kept = Kept::open(&path)?;
            let places = match &kept.places {
                Some(named) => named
                    .iter()
                    .map(|place| placing.number_of(place, asked.classes))
                    .collect(),
                None => vec![placing.of_subvolume(tree)?],
            };
            sources.push(Source { kept, places });
        }
    }
    let places = placing.places().to_vec();
    let class_of: Vec<u32> = places.iter().map(|(class, _)| *class).collect();
    let tally = runs::tally(sources, &class_of, asked.classes.len())?;
    Ok(Some(Count {
        tally,
        places,
        subvolumes: subvolumes.len(),
        read: read_now,
        tree_bytes,
        kept_bytes,
    }))
}

/// The classes a count found, by the names it numbered them under:
/// each with what it holds, what the machine declared of it and its
/// items, the one holding most first. A class that holds nothing and
/// was never declared is left out.
#[cfg(target_os = "linux")]
fn classes_counted(
    names: &[String],
    declared: &BTreeMap<String, crate::config::Class>,
    swaps: &[PathBuf],
    count: &Count,
) -> Vec<crate::accounting::Class> {
    use crate::accounting::{Class, Item, NO_CLASS, SWAP};
    let mut classes: Vec<Class> = names
        .iter()
        .zip(&count.tally.classes)
        .map(|(name, held)| {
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
                roots,
                made_by: declared.map_or_else(String::new, |class| class.made_by.clone()),
                what_for: declared.map_or_else(String::new, |class| class.what_for.clone()),
                items: Vec::new(),
            }
        })
        .collect();
    for ((class, item), held) in count.places.iter().zip(&count.tally.places) {
        if let (Some(name), Some(class)) = (item, classes.get_mut(*class as usize)) {
            class.items.push(Item {
                name: name.clone(),
                own: held.own,
                shared: held.shared,
            });
        }
    }
    for class in &mut classes {
        class
            .items
            .sort_by(|one, other| other.own.cmp(&one.own).then(one.name.cmp(&other.name)));
    }
    classes.retain(|class| class.own + class.shared > 0 || declared.contains_key(&class.name));
    classes
}

/// Counts the Btrfs disk `path` is on by the classes `declared`, with
/// each of `swaps`, the swap files the kernel lists, its own class's.
/// The runs read are kept beneath the state folder `state`. None where
/// `stop` said to stop.
#[cfg(target_os = "linux")]
pub fn disk(
    path: &Path,
    declared: &BTreeMap<String, crate::config::Class>,
    swaps: &[PathBuf],
    state: &Path,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<crate::accounting::Counted>> {
    use crate::accounting::{Counted, SWAP};
    use std::os::unix::fs::PermissionsExt;
    let walk = crate::disk_reads::Walk::start();
    let disk = crate::pool::pool(path)?;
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
    let mut marks = BTreeMap::new();
    let mut mark = |root: &Path, class: u32, each: bool| {
        // A root that isn't there, or lies on another disk, marks
        // nothing here.
        if crate::pool::pool(root).is_ok_and(|on| on == disk)
            && let Ok(Some(named)) = crate::linux::named_in_tree(root)
        {
            marks.insert(named, Mark { class, each });
        }
    };
    for (name, class) in declared {
        for root in &class.roots {
            mark(root, number(name), class.each);
        }
    }
    for swap in swaps {
        mark(swap, number(SWAP), false);
    }
    // The roots as the disk names them, so one moved or made anew has
    // the subvolumes placed file by file read again.
    let declared_as = fingerprint(&format!("{names:?} {marks:?}"));
    let folder = state.join("account").join(format!("{disk:016x}"));
    fs::create_dir_all(&folder)?;
    // Its files name every quest and tree: the machine's alone to read.
    fs::set_permissions(state.join("account"), fs::Permissions::from_mode(0o700))?;
    let lock = fs::File::create(folder.join(LOCK))?;
    // Held until this returns; the kernel lets it go however that is.
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive)?;
    let trees = crate::tree_search::Search::through(path)?;
    let asked = Asked {
        classes: &names,
        marks: marks.into_iter().collect(),
        declared: declared_as,
        folder: &folder,
        stop,
    };
    let Some(count) = count(&trees, &asked)? else {
        return Ok(None);
    };
    let classes = classes_counted(&names, declared, swaps, &count);
    let walked = walk.end();
    Ok(Some(Counted {
        disk,
        at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |since| since.as_secs_f64()),
        classes,
        between: count.tally.between,
        runs: count.tally.runs,
        subvolumes: count.subvolumes,
        read: count.read,
        seconds: walked.seconds,
        disk_read: walked.read,
        kept_bytes: count.kept_bytes,
    }))
}
