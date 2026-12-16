//! Counting a disk that keeps no trees a count could read, as a Mac's
//! does: each class's roots walked a folder at a time, and every file's
//! bytes laid to the class whose root is nearest above it.
//!
//! A file made as a clone of another shares its bytes with it until
//! either is written. The filesystem says of each file what it holds
//! alone and which clone it is a copy of, so what a clone's copies share
//! is counted once, in the class and the item whose copy is met first.
//! Classes are walked in their names' order and a folder's entries in
//! theirs, so the same copy is the first one every night. A file with
//! more than one name is counted at the first one met.
//!
//! So a class is said to hold what the walk met, once: bytes a file
//! shares with a clone under no root are counted too, and what deleting
//! a class would give back isn't answered. A root that can't be read is
//! said so and its class left out, never said to hold nothing.

pub mod records;

#[cfg(target_os = "macos")]
mod bulk;
#[cfg(target_os = "macos")]
pub use bulk::disk;

use crate::accounting::{Class, Item};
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
    /// Every entry of `folder`.
    fn list(&self, folder: &Self::Folder) -> io::Result<Vec<Entry>>;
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
}

/// How deep beneath a root a walk goes: each folder on the way down is
/// held open, and no tree a class counts is deeper.
const DEEPEST: usize = 256;

/// What every walk says of its figures.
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

/// What of a class couldn't be read beneath its roots.
#[derive(Default)]
struct Unread {
    folders: u64,
    first: Option<(PathBuf, String)>,
}

struct Walk<'a, F: Folders> {
    folders: &'a F,
    /// Every class's roots: a walk stops at another root, which is
    /// walked for its own class.
    roots: BTreeSet<&'a Path>,
    stop: &'a dyn Fn() -> bool,
    places: Vec<Place>,
    /// Each clone met, by the place its first copy lies in and the most
    /// any copy of it shares.
    clones: HashMap<u64, (usize, u64)>,
    /// The files of more than one name met, by filesystem and number.
    named: HashSet<(u64, u64)>,
    unread: Vec<Unread>,
    files: u64,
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

    /// Lays a file's bytes to `place`, what it shares with its clone's
    /// other copies only so far as no copy met before shared as much.
    fn tally(&mut self, device: u64, entry: &Entry, place: usize) {
        if entry.links > 1 && !self.named.insert((device, entry.id)) {
            return;
        }
        self.files += 1;
        let Some(clone) = entry.clone else {
            self.places[place].bytes += entry.allocated;
            return;
        };
        let private = entry
            .private
            .map_or(entry.allocated, |private| private.min(entry.allocated));
        self.places[place].bytes += private;
        let shares = entry.allocated - private;
        let (first, most) = self.clones.entry(clone).or_insert((place, 0));
        if shares > *most {
            self.places[*first].bytes += shares - *most;
            *most = shares;
        }
    }

    fn missed(&mut self, class: usize, path: PathBuf, why: String) {
        let unread = &mut self.unread[class];
        unread.folders += 1;
        unread.first.get_or_insert((path, why));
    }

    /// Walks `folder`, which `path` names, laying what it holds to
    /// `place`, or to an item each for the folders straight in it where
    /// `each` says so.
    fn walk(
        &mut self,
        folder: &F::Folder,
        path: &Path,
        place: usize,
        each: bool,
        depth: usize,
    ) -> Result<(), Stopped> {
        if (self.stop)() {
            return Err(Stopped);
        }
        let class = self.places[place].class;
        let mut entries = match self.folders.list(folder) {
            Ok(entries) => entries,
            Err(error) => {
                self.missed(class, path.to_owned(), error.to_string());
                return Ok(());
            }
        };
        entries.sort_by(|one, other| one.name.cmp(&other.name));
        let device = self.folders.device(folder);
        for entry in entries {
            let child = path.join(&entry.name);
            if self.roots.contains(child.as_path()) {
                continue;
            }
            match entry.kind {
                Kind::File => self.tally(device, &entry, place),
                Kind::Other => {}
                Kind::Unread(error) => {
                    let why = io::Error::from_raw_os_error(error).to_string();
                    self.missed(class, child, why);
                }
                Kind::Folder if depth >= DEEPEST => {
                    self.missed(class, child, "too deep to walk".to_owned());
                }
                Kind::Folder => match self.folders.open(folder, &entry.name) {
                    // Another filesystem's bytes are another disk's.
                    Ok(inner) if self.folders.device(&inner) != device => {}
                    Ok(inner) => {
                        let place = if each {
                            let name = entry.name.to_string_lossy().into_owned();
                            self.place(class, Some(name))
                        } else {
                            place
                        };
                        self.walk(&inner, &child, place, false, depth + 1)?;
                    }
                    Err(error) => self.missed(class, child, error.to_string()),
                },
            }
        }
        Ok(())
    }
}

/// Why a root wasn't walked, where it is there to walk: none for one
/// that isn't there, which holds nothing.
fn refused(error: &io::Error) -> Option<String> {
    (error.kind() != io::ErrorKind::NotFound).then(|| error.to_string())
}

/// Counts `classes` through `folders`, as `who` (the guard that walks):
/// none where `stop` said to stop before the walk's end.
pub fn count<F: Folders>(
    folders: &F,
    classes: &BTreeMap<String, crate::config::Class>,
    who: &str,
    stop: &dyn Fn() -> bool,
) -> Option<Walked> {
    let mut walk = Walk {
        folders,
        roots: classes
            .values()
            .flat_map(|class| class.roots.iter().map(PathBuf::as_path))
            .collect(),
        stop,
        places: Vec::new(),
        clones: HashMap::new(),
        named: HashSet::new(),
        unread: classes.values().map(|_| Unread::default()).collect(),
        files: 0,
    };
    let mut notes = vec![ONCE.to_owned()];
    let mut counted = Vec::new();
    let (mut given, mut read) = (0, 0);
    for (number, (name, class)) in classes.iter().enumerate() {
        let place = walk.place(number, None);
        // A class that names no root holds nothing, and says so.
        let mut any = class.roots.is_empty();
        for root in &class.roots {
            given += 1;
            match root_of(folders, root) {
                Ok(Root::Folder(folder)) => {
                    walk.walk(&folder, root, place, class.each, 0).ok()?;
                }
                Ok(Root::File(device, entry)) => walk.tally(device, &entry, place),
                Ok(Root::Nothing) => {}
                Err(error) => {
                    if let Some(why) = refused(&error) {
                        let root = root.display();
                        notes.push(format!("{name}'s root {root} wasn't read by {who}: {why}"));
                        continue;
                    }
                }
            }
            read += 1;
            any = true;
        }
        counted.push(any);
    }
    let files = walk.files;
    Some(Walked {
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
/// what of each couldn't be read beneath its roots.
fn said<F: Folders>(
    classes: &BTreeMap<String, crate::config::Class>,
    walk: Walk<'_, F>,
    counted: &[bool],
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
        if !counted {
            notes.push(format!(
                "{} is left out, none of its roots read: what it holds is in what no \
                 class counted",
                class.name
            ));
        }
    }
    let mut kept = counted.iter();
    said.retain(|_| kept.next().is_some_and(|counted| *counted));
    said
}

/// What a root is.
enum Root<F> {
    Folder(F),
    /// A file, on the filesystem its folder is.
    File(u64, Entry),
    /// Gone since it was asked for: it holds nothing.
    Nothing,
}

/// Why a root that is neither a folder nor a file isn't read: a link
/// could lead anywhere, and whatever else it is holds nothing a class
/// was declared for.
const NEITHER: &str = "it is a link or the like, and a count walks through none";

/// Opens the root `path`: a folder by itself, a file through the
/// folder it is in.
fn root_of<F: Folders>(folders: &F, path: &Path) -> io::Result<Root<F::Folder>> {
    match folders.root(path) {
        Ok(folder) => return Ok(Root::Folder(folder)),
        Err(error) if error.kind() != io::ErrorKind::NotADirectory => return Err(error),
        Err(_) => {}
    }
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Ok(Root::Nothing);
    };
    let within = folders.root(parent)?;
    let found = folders
        .list(&within)?
        .into_iter()
        .find(|entry| entry.name == name);
    match found {
        None => Ok(Root::Nothing),
        Some(entry) if entry.kind == Kind::File => Ok(Root::File(folders.device(&within), entry)),
        Some(Entry {
            kind: Kind::Unread(error),
            ..
        }) => Err(io::Error::from_raw_os_error(error)),
        Some(_) => Err(io::Error::other(NEITHER)),
    }
}
