//! Counting a disk that keeps no trees a count could read, as a Mac's
//! keeps none and a Linux machine's ext4: each class's roots walked a
//! folder at a time, and every file's bytes laid to the class whose root
//! is nearest above it.
//!
//! A file made as a clone of another shares its bytes with it until
//! either is written. The filesystem says of each file what it holds
//! alone and which clone it is a copy of, so what a clone's copies share
//! is counted once, in the class and the item whose copy is met first.
//! Classes are walked in their names' order and a folder's entries in
//! theirs, so the same copy is the first one every night. A file with
//! more than one name is counted at the first one met.
//!
//! A copy written to is a clone of its own from then on, and still
//! shares what wasn't written with the file it was copied from: both
//! say they hold less alone than they take, and nothing says with whom
//! they share the rest. That rest is laid to no class, since laid to
//! each it would be counted twice, and its class says how much it is.
//!
//! So a class is said to hold what the walk met, once: bytes a file
//! shares with a clone under no root are counted too, and what deleting
//! a class would give back isn't answered. A root that can't be read is
//! said so and its class left out, never said to hold nothing.
//!
//! Which disk a root is on is asked of the folder the walk holds open,
//! never of its path: a root on another disk is another count's, and
//! nothing put in a path's place between the asking and the walk is
//! counted as this disk's.
//!
//! A folder is known by its filesystem and its number there, never by
//! its name: one filesystem mounted at two places, as a home folder a
//! machine also keeps beneath its data disk, gives every folder in it
//! two names. A walk goes into each folder once, where it first meets
//! it, and stops at another class's root by whichever name it comes to
//! it. A root is opened once, before any is walked, so what a walk
//! stops at and what it walks is the one folder, whatever is put at
//! its path meanwhile.
//!
//! A walk keeps only so much at once (`Most`), so that no tree an
//! account can make beneath a root grows the guard without end: what
//! it keeps in mind of files of several names, clones and folders, and
//! the entries of the folders it holds listed, which are a root's and
//! each folder's on the way down from it, a root at a time. What lies
//! past either is laid to no class and said, never counted twice.

pub mod records;

#[cfg(target_os = "macos")]
mod bulk;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod opened;
mod roots;
#[cfg(target_os = "linux")]
mod stat;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use opened::disk;

use crate::accounting::{Class, Item};
use roots::{Root, root_of};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

/// What an entry of a folder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    /// A link, a socket or whatever else holds no bytes to count.
    Other,
    /// One the filesystem wouldn't say anything of, and the error it gave.
    Unread(i32),
    /// A folder another filesystem is mounted on, where a listing says
    /// so. What is mounted is asked after by its place and the folder
    /// is never opened: an open of a mount whose server is gone waits
    /// as long as the mount does.
    Mounted,
}

/// One entry of a folder, as its filesystem says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: OsString,
    pub kind: Kind,
    /// The number the filesystem knows it by, the same under each of a
    /// file's names.
    pub id: u64,
    /// How many names it has.
    pub links: u32,
    /// The bytes it takes of the disk.
    pub allocated: u64,
    /// Of those, what no clone shares; none where the filesystem
    /// doesn't say.
    pub private: Option<u64>,
    /// Which clone it is a copy of, where another copy stands.
    pub clone: Option<u64>,
}

/// The folders of a filesystem, read a folder at a time and never
/// through a link.
pub trait Folders {
    type Folder;
    /// Opens the folder `path` names, neither it nor any folder on the
    /// way to it a link.
    fn root(&self, path: &Path) -> io::Result<Self::Folder>;
    /// Opens the folder `name` in `parent`, itself no link.
    fn open(&self, parent: &Self::Folder, name: &OsStr) -> io::Result<Self::Folder>;
    /// The filesystem `folder` is on.
    fn device(&self, folder: &Self::Folder) -> u64;
    /// The number its filesystem knows `folder` by: with the
    /// filesystem, what it is by whatever name it is reached.
    fn id(&self, folder: &Self::Folder) -> u64;
    /// The disk `folder` is on, as its free space is shared: one for
    /// every filesystem that shares it.
    fn disk(&self, folder: &Self::Folder) -> io::Result<u64>;
    /// Every entry of `folder`, where it holds no more than `room`:
    /// one that holds more answers `wide` and lists none, since a
    /// folder is listed whole to be walked in its names' order.
    fn list(&self, folder: &Self::Folder, room: usize) -> io::Result<Vec<Entry>>;
    /// The disk what is mounted on `name` in `parent` shares its room
    /// with, none where it shares with no other: asked of the mounts
    /// the machine lists, and never of the mount.
    ///
    /// # Errors
    ///
    /// Where the machine lists no mount there, or lists none at all.
    fn mounted(&self, _parent: &Self::Folder, _name: &OsStr) -> io::Result<Option<u64>> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
    /// How much a walk of these folders keeps at once.
    fn most(&self) -> Most {
        MOST
    }
    /// What a walk of these folders says of its figures: a filesystem
    /// that doesn't say which files share bytes says so in its own.
    fn says(&self) -> &'static str {
        ONCE
    }
}

/// What a walk found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Walked {
    /// Each class a root of which was read, with what it holds in
    /// `own`: nothing is said as shared, since a clone's bytes lie
    /// where its first copy does.
    pub classes: Vec<Class>,
    /// What the walk has to say of its figures and of what it couldn't
    /// read.
    pub notes: Vec<String>,
    /// How many files it counted, and how many roots it was given and
    /// read.
    pub files: u64,
    pub roots: usize,
    pub read: usize,
    /// Whether it read every root and all beneath each, with room in
    /// mind for all it met: where not, a class holds more than is said.
    pub whole: bool,
}

/// How much a walk keeps at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Most {
    /// The files of several names, clones and folders it keeps in
    /// mind, so that each is counted once: some twenty to seventy
    /// bytes each, as the table that keeps them stands.
    pub minded: usize,
    /// The entries of the folders it holds listed at once: those of
    /// the root it walks and of each folder on the way down from it,
    /// some ninety bytes each and its name.
    pub listed: usize,
}

/// What this machine's walk keeps at once. Both count entries and not
/// bytes: some hundreds of megabytes on a disk as disks are, and past
/// a gigabyte only where every entry kept is a clone or bears a name
/// as long as names go, where a count of two million files kept some
/// twenty megabytes.
pub const MOST: Most = Most {
    minded: 8_000_000,
    listed: 2_000_000,
};

/// Why a folder that holds more entries than the room a walk has left
/// to list it in isn't walked: the room, which is all a walk lists at
/// once less what the folders above it hold listed.
#[derive(Debug)]
struct Wide(usize);

impl std::fmt::Display for Wide {
    fn fmt(&self, said: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let room = self.0;
        write!(
            said,
            "it holds more entries than the {room} a walk had room left to list at once"
        )
    }
}

impl std::error::Error for Wide {}

/// The error a folder's listing ends with where it holds more than the
/// `room` given it.
#[must_use]
pub fn wide(room: usize) -> io::Error {
    io::Error::other(Wide(room))
}

/// Whether `error` is a listing's of a folder that holds more than its
/// room.
fn is_wide(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|inner| inner.downcast_ref::<Wide>().is_some())
}

/// Counts one more folder a walk passed by, and keeps the first.
fn passed(met: &mut (u64, Option<PathBuf>), path: &Path) {
    met.0 += 1;
    met.1.get_or_insert_with(|| path.to_owned());
}

/// Why a folder met with as much in mind as a walk keeps isn't walked
/// into: forgotten, one reached again by another name would be counted
/// twice.
const MINDFUL: &str = "the walk had as many files of several names, clones and folders \
                       in mind as it keeps, and one it forgot could be counted twice";

/// How deep beneath a root a walk goes: each folder on the way down is
/// held open, and a Mac lets a command hold 256 files open.
const DEEPEST: usize = 128;

/// Why a folder on another filesystem of the disk counted isn't walked
/// into: its bytes are this disk's, and no class was declared for it.
const VOLUME: &str = "it is on another volume of this disk, which a walk doesn't cross: \
                      declare it as a root";

/// What a root that is a link, or lies past one, is said to be.
const LINKED: &str = "it is a link or reached through one, and a count walks through \
                      none: declare the path the link leads to";

/// What a walk says of its figures where the filesystem says which
/// files share bytes.
pub const ONCE: &str = "each class holds what a walk of its roots met, the bytes a clone's \
                        copies share counted once where the first copy lies: bytes shared \
                        with a file under no root are counted too, and what deleting a \
                        class would give back isn't said";

/// Where bytes are laid: a class, and the item of it where it counts
/// each folder in a root apart.
struct Place {
    class: usize,
    item: Option<String>,
    bytes: u64,
}

/// What of a class couldn't be read beneath its roots, and what of it
/// couldn't be laid.
#[derive(Default)]
struct Unread {
    folders: u64,
    first: Option<(PathBuf, String)>,
    /// The bytes its files share with files that are no copies of
    /// their clone, each file's counted: at most this much lies in no
    /// class.
    shared: u64,
}

struct Walk<'a, F: Folders> {
    folders: &'a F,
    /// The disk counted.
    on: u64,
    /// Every class's roots as declared: a walk passes one by, read or
    /// not, which is its own class's to say.
    roots: BTreeSet<&'a Path>,
    /// Every root read, a folder or a file, by filesystem and number,
    /// with the last root declared that is it: a walk stops at one by
    /// whatever name it comes to it.
    stops: HashMap<(u64, u64), &'a Path>,
    /// Each swap file the kernel lists, by filesystem and number: the
    /// account says them as a class of their own, so a walk lays one
    /// to no class by whatever name it comes to it.
    swapped: HashSet<(u64, u64)>,
    /// Every folder walked into beneath a root, by filesystem and
    /// number: some twenty to forty bytes a folder, so that one
    /// reached again by another name is walked once.
    entered: HashSet<(u64, u64)>,
    /// How many folders were reached again, and the first.
    again: (u64, Option<PathBuf>),
    stop: &'a dyn Fn() -> bool,
    places: Vec<Place>,
    /// Each clone met, by filesystem and number, with the place its
    /// first copy lies in and the most any copy of it shares.
    clones: HashMap<(u64, u64), (usize, u64)>,
    /// The files of more than one name met, by filesystem and number.
    named: HashSet<(u64, u64)>,
    unread: Vec<Unread>,
    files: u64,
    most: Most,
    /// How many entries of folders are held listed now.
    listed: usize,
    /// How often a file of several names or a clone's copy was met
    /// with as much in mind as a walk keeps, and the most those hold or
    /// share: laid to no class.
    forgot: (u64, u64),
    /// The folders not walked into with as much in mind as a walk
    /// keeps, and those wider than the room left to list them, each
    /// with its first: said apart from what else a class couldn't
    /// read, whose first reason may be another.
    unwalked: (u64, Option<PathBuf>),
    unlisted: (u64, Option<PathBuf>),
}

/// A walk stopped before its end.
struct Stopped;

impl<F: Folders> Walk<'_, F> {
    fn place(&mut self, class: usize, item: Option<String>) -> usize {
        self.places.push(Place {
            class,
            item,
            bytes: 0,
        });
        self.places.len() - 1
    }

    /// Lays a file's bytes to `place`: what it holds alone, and what it
    /// shares with its clone's other copies only so far as no copy met
    /// before shared as much. What it shares with no copy of its clone
    /// is laid nowhere.
    fn tally(&mut self, device: u64, entry: &Entry, place: usize) {
        if entry.links > 1 {
            let known = (device, entry.id);
            if self.named.contains(&known) {
                return;
            }
            if self.mindful() {
                self.forgot.0 += 1;
                self.forgot.1 += entry.allocated;
                return;
            }
            self.named.insert(known);
        }
        self.files += 1;
        let private = entry
            .private
            .map_or(entry.allocated, |private| private.min(entry.allocated));
        self.places[place].bytes += private;
        let shares = entry.allocated - private;
        let Some(clone) = entry.clone else {
            self.unread[self.places[place].class].shared += shares;
            return;
        };
        if !self.clones.contains_key(&(device, clone)) && self.mindful() {
            self.forgot.0 += 1;
            self.forgot.1 += shares;
            return;
        }
        let (first, most) = self.clones.entry((device, clone)).or_insert((place, 0));
        if shares > *most {
            self.places[*first].bytes += shares - *most;
            *most = shares;
        }
    }

    /// Lists `folder` in the room the folders held listed leave, and
    /// holds what it lists until its walk ends.
    fn list(&mut self, folder: &F::Folder) -> io::Result<Vec<Entry>> {
        let room = self.most.listed.saturating_sub(self.listed);
        let entries = self.folders.list(folder, room)?;
        self.listed += entries.len();
        Ok(entries)
    }

    /// Whether the walk has as much in mind as it keeps.
    fn mindful(&self) -> bool {
        self.named.len() + self.clones.len() + self.entered.len() >= self.most.minded
    }

    fn missed(&mut self, class: usize, path: PathBuf, why: String) {
        let unread = &mut self.unread[class];
        unread.folders += 1;
        unread.first.get_or_insert((path, why));
    }

    /// Why the folder `inner`, on another filesystem than the one it
    /// lies in, isn't walked into, where its bytes are this disk's.
    fn crossed(&self, inner: &F::Folder) -> Option<String> {
        match self.folders.disk(inner) {
            Ok(disk) if disk == self.on => Some(VOLUME.to_owned()),
            // Another disk's bytes are another count's.
            Ok(_) => None,
            Err(error) => Some(error.to_string()),
        }
    }

    /// Opens and lists the folder `name` in `folder`, on the filesystem
    /// `device`, as `path` names it; or why it isn't walked into, none
    /// where nothing of it goes unsaid: it is another disk's, a root by
    /// another name, walked into already, or gone since it was listed.
    fn enter(
        &mut self,
        folder: &F::Folder,
        name: &OsStr,
        path: &Path,
        device: u64,
    ) -> Result<(F::Folder, Vec<Entry>), Option<String>> {
        // A folder gone since it was listed holds nothing, as a root
        // that isn't there: nothing of it goes unsaid.
        let gone = io::ErrorKind::NotFound;
        let unread = |error: io::Error| (error.kind() != gone).then(|| error.to_string());
        let inner = self.folders.open(folder, name).map_err(unread)?;
        if self.folders.device(&inner) != device {
            return Err(self.crossed(&inner));
        }
        let known = known(self.folders, &inner);
        if self.stops.contains_key(&known) {
            return Err(None);
        }
        if self.entered.contains(&known) {
            passed(&mut self.again, path);
            return Err(None);
        }
        if self.mindful() {
            passed(&mut self.unwalked, path);
            return Err(Some(MINDFUL.to_owned()));
        }
        self.entered.insert(known);
        match self.list(&inner) {
            Ok(entries) => Ok((inner, entries)),
            Err(error) => {
                if is_wide(&error) {
                    passed(&mut self.unlisted, path);
                }
                Err(unread(error))
            }
        }
    }

    /// Walks `folder`, which `path` names and which holds `entries`,
    /// laying what it holds to `place`, or to an item each for the
    /// folders straight in it where `each` says so.
    fn walk(
        &mut self,
        (folder, mut entries): (&F::Folder, Vec<Entry>),
        path: &Path,
        place: usize,
        each: bool,
        depth: usize,
    ) -> Result<(), Stopped> {
        if (self.stop)() {
            return Err(Stopped);
        }
        let class = self.places[place].class;
        let listed = entries.len();
        entries.sort_by(|one, other| one.name.cmp(&other.name));
        let device = self.folders.device(folder);
        for entry in entries {
            let child = path.join(&entry.name);
            if self.roots.contains(child.as_path()) {
                continue;
            }
            let known = (device, entry.id);
            match entry.kind {
                Kind::File if self.stops.contains_key(&known) => {}
                Kind::File if self.swapped.contains(&known) => {}
                Kind::File => self.tally(device, &entry, place),
                Kind::Other => {}
                Kind::Mounted => match self.folders.mounted(folder, &entry.name) {
                    Ok(Some(disk)) if disk == self.on => {
                        self.missed(class, child, VOLUME.to_owned());
                    }
                    // Another disk's bytes are another count's.
                    Ok(_) => {}
                    Err(error) => self.missed(class, child, error.to_string()),
                },
                Kind::Unread(error) => {
                    let why = io::Error::from_raw_os_error(error).to_string();
                    self.missed(class, child, why);
                }
                Kind::Folder if depth >= DEEPEST => {
                    self.missed(class, child, "too deep to walk".to_owned());
                }
                Kind::Folder => match self.enter(folder, &entry.name, &child, device) {
                    Ok((inner, entries)) => {
                        let place = if each {
                            let name = entry.name.to_string_lossy().into_owned();
                            self.place(class, Some(name))
                        } else {
                            place
                        };
                        self.walk((&inner, entries), &child, place, false, depth + 1)?;
                    }
                    Err(None) => {}
                    Err(Some(why)) => self.missed(class, child, why),
                },
            }
        }
        // Walked, it is held listed no more.
        self.listed = self.listed.saturating_sub(listed);
        Ok(())
    }

    /// Walks the root `found`, which the class `name` declares as
    /// `root`, laying what it holds to `place`: the error its listing
    /// ended with, where it is a folder that won't list.
    fn root(
        &mut self,
        found: Root<F::Folder>,
        (name, root): (&str, &Path),
        place: usize,
        each: bool,
        notes: &mut Vec<String>,
    ) -> Result<io::Result<()>, Stopped> {
        let known = found.known(self.folders);
        let kept = self.stops.get(&known).copied();
        match (kept.filter(|kept| !std::ptr::eq(*kept, root)), found) {
            _ if self.swapped.contains(&known) => {
                notes.push(crate::counting::said::twice(root, true));
            }
            (Some(kept), _) => notes.push(renamed(name, root, kept)),
            (None, Root::Folder(folder)) => match self.list(&folder) {
                Ok(entries) => self.walk((&folder, entries), root, place, each, 0)?,
                Err(error) => return Ok(Err(error)),
            },
            (None, Root::File(device, entry)) => self.tally(device, &entry, place),
        }
        Ok(Ok(()))
    }
}

/// Why a root wasn't walked, where it is there to walk: none for one
/// that isn't there, which holds nothing.
fn refused(error: &io::Error) -> Option<String> {
    if error.raw_os_error() == Some(libc::ELOOP) {
        return Some(LINKED.to_owned());
    }
    (error.kind() != io::ErrorKind::NotFound).then(|| error.to_string())
}

/// What a walk made of a class.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// A root of it was read, or it names none: it is said.
    Counted,
    /// It has roots on this disk, and none was read.
    Unread,
    /// Every root of it is on another disk, whose count says it.
    Elsewhere,
}

/// What a folder is by whatever name it is reached: its filesystem
/// and its number there.
fn known<F: Folders>(folders: &F, folder: &F::Folder) -> (u64, u64) {
    (folders.device(folder), folders.id(folder))
}

/// What is said of a root that is the root `kept` again, which is
/// declared after it: by another name, or by the same one twice.
fn renamed(name: &str, root: &Path, kept: &Path) -> String {
    if root == kept {
        let root = root.display();
        return format!("{name}'s root {root} is declared twice, and is counted once");
    }
    format!(
        "{name}'s root {} is {} by another name, and is counted there: declare it once",
        root.display(),
        kept.display()
    )
}

/// What is said of the swap file `swap`, whose folder a walk had no
/// room to list, so that it couldn't be known among the files there.
fn unswapped(swap: &Path, why: &io::Error) -> String {
    format!(
        "the swap file {} wasn't found in its folder: {why}: it is counted in the class \
         it lies beneath as well as with the swap files",
        swap.display()
    )
}

/// What a walk says of the folders it didn't walk again, and of what
/// it met with as much in mind as it keeps.
fn passed_by<F: Folders>(walk: &Walk<'_, F>) -> Vec<String> {
    let mut notes = Vec::new();
    if let (met, Some(first)) = &walk.again {
        notes.push(format!(
            "{met} of the folders beneath the roots have the number of one walked before \
             and weren't walked again, the first {}: a folder mounted at two places is \
             counted where it was first met, and one that only shares a number is in no \
             class",
            first.display()
        ));
    }
    if let (met @ 1.., bytes) = walk.forgot {
        notes.push(format!(
            "{met} times a file of several names or a clone's copy was met with {} files, \
             clones and folders in mind, as many as a walk keeps: up to {} that such a \
             file holds or such a copy shares is laid to no class, since one forgotten \
             could be counted twice",
            walk.most.minded,
            crate::units::shown(bytes)
        ));
    }
    if let (met @ 1.., Some(first)) = &walk.unwalked {
        notes.push(format!(
            "{met} of the folders beneath the roots weren't walked into, the first {}: \
             {MINDFUL}",
            first.display()
        ));
    }
    if let (met @ 1.., Some(first)) = &walk.unlisted {
        notes.push(format!(
            "{met} of the folders beneath the roots weren't listed, the first {}: each \
             holds more entries than the walk had room left to list at once, the folders \
             above it held listed",
            first.display()
        ));
    }
    notes
}

/// Counts what of `classes` lies on the disk `on` through `folders`,
/// as `who` (the guard that walks), `swaps` the swap files the kernel
/// lists, which no class is laid: none where `stop` said to stop
/// before the walk's end.
pub fn count<F: Folders>(
    folders: &F,
    classes: &BTreeMap<String, crate::config::Class>,
    swaps: &[PathBuf],
    on: u64,
    who: &str,
    stop: &dyn Fn() -> bool,
) -> Option<Walked> {
    let declared = || classes.values().flat_map(|class| &class.roots);
    let most = folders.most();
    // Each root is opened here and nowhere after. A folder among them
    // is listed only as its walk begins, so each has the room of a
    // walk that holds nothing listed, whatever the roots before it hold.
    let lone = |path: &PathBuf| root_of(folders, path, on, most.listed);
    let opened: Vec<_> = declared().map(lone).collect();
    let mut stops = HashMap::new();
    for (root, opened) in declared().zip(&opened) {
        if let Ok(Some(found)) = opened {
            stops.insert(found.known(folders), root.as_path());
        }
    }
    let mut notes = vec![folders.says().to_owned()];
    let swapped = swaps.iter().filter_map(|swap| match lone(swap) {
        Ok(found) => Some(found?.known(folders)),
        Err(error) => {
            if is_wide(&error) {
                notes.push(unswapped(swap, &error));
            }
            None
        }
    });
    let swapped = swapped.collect();
    let mut walk = Walk {
        folders,
        on,
        roots: declared().map(PathBuf::as_path).collect(),
        stops,
        swapped,
        entered: HashSet::new(),
        again: (0, None),
        stop,
        places: Vec::new(),
        clones: HashMap::new(),
        named: HashSet::new(),
        unread: classes.values().map(|_| Unread::default()).collect(),
        files: 0,
        most,
        listed: 0,
        forgot: (0, 0),
        unwalked: (0, None),
        unlisted: (0, None),
    };
    let mut opened = opened.into_iter();
    let mut counted = Vec::new();
    let (mut given, mut read) = (0, 0);
    for (number, (name, class)) in classes.iter().enumerate() {
        let place = walk.place(number, None);
        // A class that names no root holds nothing, and says so.
        let mut fate = if class.roots.is_empty() {
            Fate::Counted
        } else {
            Fate::Elsewhere
        };
        for (root, opened) in class.roots.iter().zip(opened.by_ref()) {
            let walked = match opened {
                Ok(None) => continue,
                Ok(Some(found)) => {
                    let named = (name.as_str(), root.as_path());
                    walk.root(found, named, place, class.each, &mut notes)
                        .ok()?
                }
                Err(error) => Err(error),
            };
            given += 1;
            if let Some(why) = walked.err().as_ref().and_then(refused) {
                let root = root.display();
                notes.push(format!("{name}'s root {root} wasn't read by {who}: {why}"));
                if fate == Fate::Elsewhere {
                    fate = Fate::Unread;
                }
                continue;
            }
            read += 1;
            fate = Fate::Counted;
        }
        counted.push(fate);
    }
    notes.extend(passed_by(&walk));
    let files = walk.files;
    let short = walk.forgot.0 + walk.unwalked.0 + walk.unlisted.0;
    let whole = read == given && short == 0 && walk.unread.iter().all(|of| of.first.is_none());
    Some(Walked {
        whole,
        classes: said(classes, walk, &counted, who, &mut notes),
        notes,
        files,
        roots: given,
        read,
    })
}

/// The classes as the account says them, each with what `walk` laid to
/// it and its items, the one holding most first; one none of whose
/// roots was read (`counted`) is left out, and `notes` says so, with
/// what of each couldn't be read beneath its roots; one that lies on
/// another disk is left out without a word.
fn said<F: Folders>(
    classes: &BTreeMap<String, crate::config::Class>,
    walk: Walk<'_, F>,
    counted: &[Fate],
    who: &str,
    notes: &mut Vec<String>,
) -> Vec<Class> {
    let mut said: Vec<Class> = classes
        .iter()
        .map(|(name, class)| Class {
            name: name.clone(),
            roots: class.roots.clone(),
            made_by: class.made_by.clone(),
            what_for: class.what_for.clone(),
            part: class.part.clone(),
            ..Class::default()
        })
        .collect();
    for place in walk.places {
        let class = &mut said[place.class];
        class.own += place.bytes;
        if let Some(name) = place.item {
            class.items.push(Item {
                name,
                own: place.bytes,
                shared: 0,
                unread: None,
            });
        }
    }
    for ((class, unread), counted) in said.iter_mut().zip(&walk.unread).zip(counted) {
        class
            .items
            .sort_by(|one, other| other.own.cmp(&one.own).then(one.name.cmp(&other.name)));
        if let Some((path, why)) = &unread.first {
            notes.push(format!(
                "{} of what lies beneath {}'s roots weren't read by {who}, the first {}: \
                 {why}: it holds more than is said",
                unread.folders,
                class.name,
                path.display()
            ));
        }
        if unread.shared > 0 && *counted == Fate::Counted {
            notes.push(format!(
                "up to {} more of {} is shared with files that are no copies of one clone \
                 any more, as a copy written to since isn't: it is laid to no class",
                crate::units::shown(unread.shared),
                class.name
            ));
        }
        if *counted == Fate::Unread {
            notes.push(format!(
                "{} is left out, none of its roots read: what it holds is in what no \
                 class counted",
                class.name
            ));
        }
    }
    let mut kept = counted.iter();
    said.retain(|_| kept.next() == Some(&Fate::Counted));
    said
}
