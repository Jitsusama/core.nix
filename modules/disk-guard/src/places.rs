//! Which place a file's runs are counted in: the class whose root lies
//! nearest above it, and within a class that counts each folder in its
//! roots apart, that folder. A disk's account is divided this way, so
//! every byte stored is some class's, and a work tree or a quest's
//! scratch is told apart from the next.
//!
//! A place is found from the filesystem's own trees, never by a path: a
//! file names the folder it lies in, a folder the one above, and a
//! subvolume the folder it lies in, in the subvolume that holds it. The
//! roots are marked once, by the subvolume and inode each path is, and a
//! file is placed by climbing from its folder to the first mark. What
//! was found for a folder is kept, so the files beside one climb once.

use crate::runs::{Part, Place};
use crate::tree_search::{Lies, Root, TOP};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::io;

/// A subvolume: its root, and where it lies, which only the
/// filesystem's first subvolume doesn't.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subvolume {
    pub root: Root,
    pub lies: Option<Lies>,
}

/// What a search of one subvolume's tree gives of a file, in the order
/// of its inode: its names first, then its runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry<'a> {
    /// A name of the file `inode`, in `folder`.
    Named {
        inode: u64,
        folder: u64,
        name: &'a OsStr,
    },
    /// A run of the disk a part of the file `inode` is kept in, and
    /// what the part reads of it where that is less than all of it.
    Run {
        inode: u64,
        at: u64,
        bytes: u64,
        part: Option<Part>,
    },
}

/// A filesystem's trees, as a count reads them.
pub trait Trees {
    /// Every subvolume that stands.
    fn subvolumes(&self) -> io::Result<Vec<Subvolume>>;
    /// The stamp of the tree the kernel moves the disk's runs through
    /// (`crate::tree_search::MOVES`): another once a balance or the like
    /// has begun to move a block of the disk, however briefly.
    fn moves(&self) -> io::Result<(u64, u64)>;
    /// Has the disk commit what it has pending, so a stamp read after
    /// is of all that was done by then. The kernel stamps a tree only
    /// as it commits, and a relocation's last change to the tree of
    /// moves, letting go of the file it made there, waits for the next
    /// commit: up to half a minute after the disk's own line says
    /// nothing moves it.
    fn settle(&self) -> io::Result<()>;
    /// The folder `inode` lies in, in the subvolume `tree`, and its name
    /// there, or none where it has no name left.
    fn folder_of(&self, tree: u64, inode: u64) -> io::Result<Option<(u64, OsString)>>;
    /// Gives `each` every name and run in the subvolume `tree`, until it
    /// answers false.
    fn scan(&self, tree: u64, each: &mut dyn FnMut(Entry) -> io::Result<bool>) -> io::Result<()>;
}

/// A class's root, by what it is on the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The class, by its number: 0 is no class.
    pub class: u32,
    /// Whether each folder in it is counted apart.
    pub each: bool,
}

/// What lies in a folder is counted as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Inside {
    /// Each thing in it is an item of this class, by its own name.
    Each(u32),
    /// All of it is this place.
    Is(u32),
}

/// How far a climb goes before it gives up on a tree whose folders name
/// each other in a ring, which only damage makes.
const DEEPEST: usize = 4096;

/// How many folders a climb remembers at most: 6 MB of them. Past it,
/// all are let go and climbed afresh, so a subvolume of millions of
/// folders takes no more memory than a small one, and since a folder's
/// files are read together few are climbed twice.
pub const REMEMBERED: usize = 1 << 18;

/// How many places a count names at most. Past it, a class that counts
/// each folder in its roots apart counts the next ones as itself, so a
/// root of a million folders grows neither the count's memory nor what
/// it keeps without end.
pub const PLACES: usize = 1 << 15;

/// The places of one count, and the climb that finds a file's.
pub struct Placing<'a, T: Trees> {
    trees: &'a T,
    marks: HashMap<(u64, u64), Mark>,
    lies: HashMap<u64, Lies>,
    /// What was found for each folder climbed through.
    found: HashMap<(u64, u64), Inside>,
    /// Every place met, by its number: its class and its item.
    places: Vec<(u32, Option<String>)>,
    numbers: HashMap<(u32, Option<String>), u32>,
    /// The classes an item of which was given no number of its own,
    /// and those of them cut short since last asked.
    unnamed: std::collections::BTreeSet<u32>,
    cut: std::collections::BTreeSet<u32>,
}

impl<'a, T: Trees> Placing<'a, T> {
    /// Over `trees`, whose subvolumes are `subvolumes`, with each root
    /// marked by the subvolume and the inode it is.
    pub fn new(
        trees: &'a T,
        subvolumes: &[Subvolume],
        marks: HashMap<(u64, u64), Mark>,
    ) -> Placing<'a, T> {
        let lies = subvolumes
            .iter()
            .filter_map(|subvolume| Some((subvolume.root.id, subvolume.lies.clone()?)))
            .collect();
        let mut placing = Placing {
            trees,
            marks,
            lies,
            found: HashMap::new(),
            places: Vec::new(),
            numbers: HashMap::new(),
            unnamed: std::collections::BTreeSet::new(),
            cut: std::collections::BTreeSet::new(),
        };
        // Place 0 is no class at all, whatever else is met.
        placing.number(0, None);
        placing
    }

    /// The number of the place that is `item` of `class`, or the class
    /// itself where there's none.
    fn number(&mut self, class: u32, item: Option<String>) -> u32 {
        if let Some(&number) = self.numbers.get(&(class, item.clone())) {
            return number;
        }
        if item.is_some() && self.places.len() >= PLACES {
            self.unnamed.insert(class);
            self.cut.insert(class);
            return self.number(class, None);
        }
        let number = u32::try_from(self.places.len()).unwrap_or(u32::MAX);
        self.places.push((class, item.clone()));
        self.numbers.insert((class, item), number);
        number
    }

    /// Whether any root lies in the subvolume `tree`, its top included:
    /// then its files are placed one by one, and otherwise all of it is
    /// one place.
    pub fn marked(&self, tree: u64) -> bool {
        self.marks.keys().any(|&(marked, _)| marked == tree)
    }

    /// Every place met so far, by its number, each with its class's.
    pub fn places(&self) -> &[(u32, Option<String>)] {
        &self.places
    }

    /// The classes, by number, an item of which was counted as its
    /// class alone, every number a count gives being taken by then.
    pub fn unnamed(&self) -> impl Iterator<Item = u32> + '_ {
        self.unnamed.iter().copied()
    }

    /// The classes cut short so since this was last asked: what a
    /// count asks around one subvolume's read, whose kept runs then
    /// hold those items as their class for as long as they stand.
    pub fn cut_short(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.cut).into_iter().collect()
    }

    /// Lets go of the folders found, which a count does between
    /// subvolumes: the next one's are others.
    pub fn forget(&mut self) {
        self.found.clear();
    }

    /// What lies in `folder` of `tree` is counted as.
    fn inside(&mut self, tree: u64, folder: u64) -> io::Result<Inside> {
        if self.found.len() >= REMEMBERED {
            self.found.clear();
        }
        // Up from the folder to the first one known or marked, keeping
        // each one passed with its name in the one above.
        let mut passed: Vec<((u64, u64), OsString)> = Vec::new();
        let (mut tree, mut folder) = (tree, folder);
        let mut above = loop {
            if let Some(&known) = self.found.get(&(tree, folder)) {
                break known;
            }
            if let Some(&mark) = self.marks.get(&(tree, folder)) {
                let marked = if mark.each {
                    Inside::Each(mark.class)
                } else {
                    Inside::Is(self.number(mark.class, None))
                };
                self.found.insert((tree, folder), marked);
                break marked;
            }
            // A subvolume's top lies in a folder of the subvolume that
            // holds it; any other folder names the one above it.
            let up = if folder == TOP {
                self.lies
                    .get(&tree)
                    .map(|lies| (lies.tree, lies.folder, lies.name.clone()))
            } else {
                self.trees
                    .folder_of(tree, folder)?
                    .map(|(above, name)| (tree, above, name))
            };
            let Some((next_tree, next, name)) = up.filter(|_| passed.len() < DEEPEST) else {
                // The filesystem's top, or a folder with no name left:
                // above every root, so in no class.
                self.found.insert((tree, folder), Inside::Is(0));
                break Inside::Is(0);
            };
            passed.push(((tree, folder), name));
            (tree, folder) = (next_tree, next);
        };
        for (at, name) in passed.into_iter().rev() {
            if let Inside::Each(class) = above {
                let item = name.to_string_lossy().into_owned();
                above = Inside::Is(self.number(class, Some(item)));
            }
            self.found.insert(at, above);
        }
        Ok(above)
    }

    /// The place of the file `inode` of `tree`, which lies in `folder`
    /// as `name`.
    pub fn of_file(&mut self, tree: u64, inode: u64, folder: u64, name: &OsStr) -> io::Result<u32> {
        // A root may be a file, as a swap file is.
        if let Some(&mark) = self.marks.get(&(tree, inode)) {
            return Ok(self.number(mark.class, None));
        }
        Ok(match self.inside(tree, folder)? {
            Inside::Is(place) => place,
            Inside::Each(class) => self.number(class, Some(name.to_string_lossy().into_owned())),
        })
    }

    /// The one place all of the subvolume `tree` is, where no root lies
    /// in it.
    pub fn of_subvolume(&mut self, tree: u64) -> io::Result<u32> {
        Ok(match self.inside(tree, TOP)? {
            Inside::Is(place) => place,
            // Its top is a root that counts each folder apart, which
            // `marked` says of it: its files are placed one by one.
            Inside::Each(class) => self.number(class, None),
        })
    }

    /// The place `place` is, by name, as a file of runs keeps it.
    /// `classes` names each class by its number.
    pub fn named(&self, place: u32, classes: &[String]) -> Place {
        let (class, item) = self.places.get(place as usize).cloned().unwrap_or_default();
        Place {
            class: classes.get(class as usize).cloned().unwrap_or_default(),
            item,
        }
    }

    /// The number of the place a file of runs kept by name, where its
    /// class is still one of `classes`; otherwise no class.
    pub fn number_of(&mut self, place: &Place, classes: &[String]) -> u32 {
        match classes.iter().position(|class| *class == place.class) {
            Some(class) if class > 0 => {
                self.number(u32::try_from(class).unwrap_or_default(), place.item.clone())
            }
            _ => 0,
        }
    }
}
