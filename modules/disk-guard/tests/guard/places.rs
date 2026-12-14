//! Which place a file's runs are counted in, found from a made-up
//! filesystem's trees: a home subvolume holding a folder of work trees,
//! each a subvolume, and a folder of quests' scratch, beside a swap
//! file's subvolume. The same filesystem serves `counting.rs`.

use disk_guard::places::{Entry, Mark, PLACES, Placing, REMEMBERED, Subvolume, Trees};
use disk_guard::runs::{Part, Place};
use disk_guard::tree_search::{Lies, Root, TOP};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::io;

/// The filesystem's first subvolume, and the ones this one holds: home,
/// the swap file's, two work trees and one nested in the first of them.
pub(crate) const FIRST: u64 = 5;
pub(crate) const HOME: u64 = 257;
pub(crate) const SWAP: u64 = 258;
pub(crate) const TREE_A: u64 = 260;
pub(crate) const TREE_B: u64 = 261;
pub(crate) const NESTED: u64 = 262;

/// Home's folders, by inode: the account's own, its work trees, its
/// quests' scratch with one quest's and a folder within that, and its
/// caches.
pub(crate) const ACCOUNT: u64 = 300;
pub(crate) const TREES: u64 = 301;
pub(crate) const SCRATCH: u64 = 302;
pub(crate) const QUEST: u64 = 303;
pub(crate) const DEEP: u64 = 304;
pub(crate) const CACHE: u64 = 305;

/// The swap file's inode in its subvolume.
pub(crate) const SWAPFILE: u64 = 257;

/// The classes by number, as a count names them: 0 is no class.
pub(crate) const CLASSES: [&str; 5] = ["", "home", "trees", "scratch", "swap files"];

/// A file: its inode, the folder it lies in, its name and its runs,
/// then each part it reads of a run it reads no more of.
pub(crate) struct File {
    pub(crate) inode: u64,
    pub(crate) folder: u64,
    pub(crate) name: &'static str,
    pub(crate) runs: Vec<(u64, u64)>,
    pub(crate) partly: Vec<(u64, u64, Part)>,
}

/// A filesystem's trees, made up, which notes each search asked of it.
#[derive(Default)]
pub(crate) struct Disk {
    pub(crate) subvolumes: Vec<Subvolume>,
    folders: HashMap<(u64, u64), (u64, OsString)>,
    pub(crate) files: BTreeMap<u64, Vec<File>>,
    /// The subvolumes searched whole, in order, and how many folders
    /// were asked where they lie.
    pub(crate) scans: RefCell<Vec<u64>>,
    pub(crate) asked: Cell<usize>,
    /// The subvolume whose search sets `stopped` as it begins.
    pub(crate) stops_in: Cell<Option<u64>>,
    pub(crate) stopped: Cell<bool>,
    /// A subvolume deleted since it was listed: its search finds none,
    /// and neither does asking where a folder of it lies.
    pub(crate) gone: Cell<Option<u64>>,
    /// The subvolume whose search finds the disk moved as it begins,
    /// and how many moves the disk's own tree for them has stamped.
    pub(crate) moved_in: Cell<Option<u64>>,
    pub(crate) moves: Cell<u64>,
    /// A change to that tree not yet committed, as a relocation over
    /// before the count leaves: stamped at the next commit, which the
    /// count asks for or which lands as the first subvolume is read.
    pub(crate) pending: Cell<bool>,
    /// A folder each search removes as it begins, as something taking
    /// the count's own files from under it would.
    pub(crate) removes: RefCell<Option<std::path::PathBuf>>,
}

impl Disk {
    /// The filesystem the module's opening describes, with no files.
    pub(crate) fn new() -> Disk {
        let mut disk = Disk::default();
        disk.subvolume(FIRST, None);
        disk.subvolume(HOME, Some((FIRST, TOP, "@home")));
        disk.subvolume(SWAP, Some((FIRST, TOP, "@swap")));
        disk.subvolume(TREE_A, Some((HOME, TREES, "tree-a")));
        disk.subvolume(TREE_B, Some((HOME, TREES, "tree-b")));
        disk.subvolume(NESTED, Some((TREE_A, TOP, "nested")));
        disk.folder(HOME, ACCOUNT, TOP, "u");
        disk.folder(HOME, TREES, ACCOUNT, "trees");
        disk.folder(HOME, SCRATCH, ACCOUNT, "scratch");
        disk.folder(HOME, QUEST, SCRATCH, "quest-a");
        disk.folder(HOME, DEEP, QUEST, "deep");
        disk.folder(HOME, CACHE, ACCOUNT, ".cache");
        disk
    }

    pub(crate) fn subvolume(&mut self, id: u64, lies: Option<(u64, u64, &str)>) {
        self.subvolumes.push(Subvolume {
            root: Root {
                id,
                generation: 1,
                at: id * 16_384,
                tree_bytes: 16_384,
            },
            lies: lies.map(|(tree, folder, name)| Lies {
                tree,
                folder,
                name: OsString::from(name),
            }),
        });
    }

    pub(crate) fn folder(&mut self, tree: u64, inode: u64, above: u64, name: &str) {
        self.folders
            .insert((tree, inode), (above, OsString::from(name)));
    }

    pub(crate) fn file(
        &mut self,
        tree: u64,
        inode: u64,
        folder: u64,
        name: &'static str,
        runs: &[(u64, u64)],
    ) {
        self.files.entry(tree).or_default().push(File {
            inode,
            folder,
            name,
            runs: runs.to_vec(),
            partly: Vec::new(),
        });
    }

    /// Changes the subvolume `tree` as a committed write would: a later
    /// transaction, and its tree's top block somewhere else.
    pub(crate) fn touch(&mut self, tree: u64) {
        let subvolume = self
            .subvolumes
            .iter_mut()
            .find(|subvolume| subvolume.root.id == tree)
            .unwrap();
        subvolume.root.generation += 1;
        subvolume.root.at += 16_384;
    }

    /// The roots a machine might declare: home whole, each work tree
    /// and each quest's scratch apart, and the swap file.
    pub(crate) fn marks() -> HashMap<(u64, u64), Mark> {
        let mark = |class, each| Mark { class, each };
        HashMap::from([
            ((HOME, TOP), mark(1, false)),
            ((HOME, TREES), mark(2, true)),
            ((HOME, SCRATCH), mark(3, true)),
            ((SWAP, SWAPFILE), mark(4, false)),
        ])
    }
}

impl Disk {
    /// Stamps what was pending, as a commit does.
    fn commit(&self) {
        if self.pending.take() {
            self.moves.set(self.moves.get() + 1);
        }
    }
}

impl Trees for Disk {
    fn subvolumes(&self) -> io::Result<Vec<Subvolume>> {
        Ok(self.subvolumes.clone())
    }

    fn moves(&self) -> io::Result<(u64, u64)> {
        Ok((self.moves.get(), 0))
    }

    fn settle(&self) -> io::Result<()> {
        self.commit();
        Ok(())
    }

    fn folder_of(&self, tree: u64, inode: u64) -> io::Result<Option<(u64, OsString)>> {
        self.asked.set(self.asked.get() + 1);
        if self.gone.get() == Some(tree) {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(self.folders.get(&(tree, inode)).cloned())
    }

    fn scan(&self, tree: u64, each: &mut dyn FnMut(Entry) -> io::Result<bool>) -> io::Result<()> {
        if self.gone.get() == Some(tree) {
            return Err(io::ErrorKind::NotFound.into());
        }
        self.scans.borrow_mut().push(tree);
        if let Some(folder) = &*self.removes.borrow() {
            // One already gone was removed at an earlier search.
            let _ = std::fs::remove_dir_all(folder);
        }
        if self.stops_in.get() == Some(tree) {
            self.stopped.set(true);
        }
        self.commit();
        if self.moved_in.get() == Some(tree) {
            self.moves.set(self.moves.get() + 1);
        }
        for file in self.files.get(&tree).into_iter().flatten() {
            let inode = file.inode;
            let name = OsString::from(file.name);
            // A file with no name left gives its runs alone.
            if !file.name.is_empty()
                && !each(Entry::Named {
                    inode,
                    folder: file.folder,
                    name: &name,
                })?
            {
                return Ok(());
            }
            let whole = file.runs.iter().map(|&(at, bytes)| (at, bytes, None));
            let partly = file.partly.iter();
            let partly = partly.map(|&(at, bytes, part)| (at, bytes, Some(part)));
            for (at, bytes, part) in whole.chain(partly) {
                let run = Entry::Run {
                    inode,
                    at,
                    bytes,
                    part,
                };
                if !each(run)? {
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}

fn classes() -> Vec<String> {
    CLASSES.iter().map(|&class| class.to_owned()).collect()
}

/// The place a number names, as its class and its item.
fn named(placing: &Placing<Disk>, place: u32) -> (String, Option<String>) {
    let Place { class, item } = placing.named(place, &classes());
    (class, item)
}

fn place(class: &str, item: Option<&str>) -> (String, Option<String>) {
    (class.to_owned(), item.map(str::to_owned))
}

#[test]
fn a_file_is_of_the_class_whose_root_lies_nearest_above_it() {
    let disk = Disk::new();
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    let own = placing
        .of_file(HOME, 900, ACCOUNT, "notes".as_ref())
        .unwrap();
    assert_eq!(
        named(&placing, own),
        place("home", None),
        "only home's root lies above the account's folder"
    );
    let cached = placing.of_file(HOME, 901, CACHE, "blob".as_ref()).unwrap();
    assert_eq!(
        cached, own,
        "a folder with no root of its own is home's too"
    );
    let scratch = placing.of_file(HOME, 902, DEEP, "log".as_ref()).unwrap();
    assert_eq!(
        named(&placing, scratch),
        place("scratch", Some("quest-a")),
        "the scratch root is nearer than home's, and each folder in it is counted apart"
    );
}

#[test]
fn a_root_within_another_roots_item_takes_what_lies_in_it_and_leaves_the_item_the_rest() {
    let disk = Disk::new();
    let mark = |class, each| Mark { class, each };
    // As a home's caches hold the quests' scratch two folders down, and
    // a program's folder that is a class of its own.
    let marks = HashMap::from([
        ((HOME, ACCOUNT), mark(1, true)),
        ((HOME, QUEST), mark(3, true)),
        ((HOME, CACHE), mark(2, false)),
    ]);
    let mut placing = Placing::new(&disk, &disk.subvolumes, marks);
    let beside = placing
        .of_file(HOME, 905, SCRATCH, "notes".as_ref())
        .unwrap();
    assert_eq!(
        named(&placing, beside),
        place("home", Some("scratch")),
        "the item holds what no nearer root takes"
    );
    let within = placing.of_file(HOME, 906, DEEP, "log".as_ref()).unwrap();
    assert_eq!(
        named(&placing, within),
        place("scratch", Some("deep")),
        "the root inside the item names what lies in it"
    );
    let again = placing
        .of_file(HOME, 907, SCRATCH, "more".as_ref())
        .unwrap();
    assert_eq!(again, beside, "and the item is the item still");
    let whole = placing.of_file(HOME, 908, CACHE, "blob".as_ref()).unwrap();
    assert_eq!(
        named(&placing, whole),
        place("trees", None),
        "a whole root straight in it is no item of it"
    );
}

#[test]
fn three_roots_each_counted_apart_one_straight_in_the_next_each_name_their_own() {
    let disk = Disk::new();
    let mark = |class| Mark { class, each: true };
    // As programs' state holds pi's, and pi's its work trees: a root
    // straight in a root, where the folder that would be the outer
    // class's item is the inner class's root, three in one line.
    let marks = HashMap::from([
        ((HOME, ACCOUNT), mark(1)),
        ((HOME, SCRATCH), mark(3)),
        ((HOME, QUEST), mark(2)),
    ]);
    let mut placing = Placing::new(&disk, &disk.subvolumes, marks);
    let mut placed = |inode, folder, name: &str| {
        let place = placing.of_file(HOME, inode, folder, name.as_ref()).unwrap();
        named(&placing, place)
    };
    assert_eq!(
        placed(910, DEEP, "log"),
        place("trees", Some("deep")),
        "the innermost names what lies two roots down"
    );
    assert_eq!(
        placed(911, SCRATCH, "notes"),
        place("scratch", Some("notes")),
        "the middle one keeps what lies beside the inner root, and is no item of the outer"
    );
    assert_eq!(
        placed(912, CACHE, "blob"),
        place("home", Some(".cache")),
        "the outermost names its other folders"
    );
}

#[test]
fn what_lies_straight_in_a_root_that_counts_each_apart_is_an_item_by_its_name() {
    let disk = Disk::new();
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    let loose = placing
        .of_file(HOME, 903, SCRATCH, "loose.txt".as_ref())
        .unwrap();
    assert_eq!(
        named(&placing, loose),
        place("scratch", Some("loose.txt")),
        "a file straight in the root is an item as a folder there is"
    );
    let within = placing.of_file(HOME, 904, QUEST, "a".as_ref()).unwrap();
    assert_eq!(named(&placing, within), place("scratch", Some("quest-a")));
    assert_ne!(loose, within, "each item is a place of its own");
}

#[test]
fn a_subvolume_is_placed_by_the_folder_it_lies_in_however_deep() {
    let disk = Disk::new();
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    let tree = placing.of_subvolume(TREE_A).unwrap();
    assert_eq!(
        named(&placing, tree),
        place("trees", Some("tree-a")),
        "a work tree lies in the trees' root by its own name"
    );
    assert_eq!(
        placing.of_subvolume(NESTED).unwrap(),
        tree,
        "a subvolume within a work tree is that tree's"
    );
    let other = placing.of_subvolume(TREE_B).unwrap();
    assert_eq!(named(&placing, other), place("trees", Some("tree-b")));
    assert!(!placing.marked(TREE_A), "no root lies in a work tree");
    assert!(placing.marked(HOME), "home holds roots");
    assert!(placing.marked(SWAP), "the swap file is a root in its own");
}

#[test]
fn what_lies_above_every_root_is_in_no_class() {
    let disk = Disk::new();
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    assert_eq!(
        placing.of_subvolume(FIRST).unwrap(),
        0,
        "the filesystem's first subvolume lies in nothing"
    );
    assert_eq!(
        placing.of_file(FIRST, 300, TOP, "stray".as_ref()).unwrap(),
        0
    );
    assert_eq!(named(&placing, 0), place("", None), "place 0 is no class");
    assert_eq!(
        placing.of_file(HOME, 905, 999, "orphan".as_ref()).unwrap(),
        0,
        "a folder with no name left lies under no root"
    );
}

#[test]
fn a_root_that_is_a_file_holds_that_file_alone() {
    let disk = Disk::new();
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    let swap = placing
        .of_file(SWAP, SWAPFILE, TOP, "swapfile".as_ref())
        .unwrap();
    assert_eq!(named(&placing, swap), place("swap files", None));
    assert_eq!(
        placing.of_file(SWAP, 258, TOP, "beside".as_ref()).unwrap(),
        0,
        "the file beside it is in no class"
    );
}

#[test]
fn a_folder_is_asked_where_it_lies_once_however_many_files_it_holds() {
    let disk = Disk::new();
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    let first = placing.of_file(HOME, 906, DEEP, "one".as_ref()).unwrap();
    let asked = disk.asked.get();
    assert_eq!(
        asked, 2,
        "the folder and the quest's above it, up to the root"
    );
    let second = placing.of_file(HOME, 907, DEEP, "two".as_ref()).unwrap();
    assert_eq!(second, first, "the file beside it is the same quest's");
    assert_eq!(disk.asked.get(), asked, "and climbs nowhere");
    placing.of_file(HOME, 908, QUEST, "three".as_ref()).unwrap();
    assert_eq!(disk.asked.get(), asked, "nor does one in a folder passed");
    placing.forget();
    placing.of_file(HOME, 909, DEEP, "four".as_ref()).unwrap();
    assert_eq!(disk.asked.get(), asked * 2, "until the folders are let go");
}

#[test]
fn folders_past_what_a_climb_remembers_are_let_go_and_climbed_afresh() {
    let mut disk = Disk::new();
    let folders = REMEMBERED as u64 + 2;
    for folder in 0..folders {
        disk.folder(HOME, 10_000 + folder, QUEST, "made");
    }
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    let first = placing.of_file(HOME, 1, 10_000, "file".as_ref()).unwrap();
    for folder in 1..folders {
        let place = placing
            .of_file(HOME, 1, 10_000 + folder, "file".as_ref())
            .unwrap();
        assert_eq!(place, first, "every folder of the quest's is the quest's");
    }
    let asked = disk.asked.get();
    placing.of_file(HOME, 2, 10_000, "other".as_ref()).unwrap();
    assert!(
        disk.asked.get() > asked,
        "the first folder was let go, so it is asked where it lies again"
    );
    assert_eq!(placing.places().len(), 2, "and no place is made twice");
}

#[test]
fn a_root_of_more_folders_than_a_count_names_counts_the_rest_as_the_class() {
    let disk = Disk::new();
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    let mut last = 0;
    for tree in 0..PLACES + 5 {
        let name = format!("tree-{tree}");
        last = placing.of_file(HOME, 1, TREES, name.as_ref()).unwrap();
    }
    assert_eq!(placing.places().len(), PLACES + 1, "no more are named");
    let unnamed: Vec<u32> = placing.unnamed().collect();
    assert_eq!(unnamed, [2], "and the class that was cut short is said");
    assert_eq!(
        named(&placing, last),
        place("trees", None),
        "one past them is its class's, with no name of its own"
    );
    let known = placing.of_file(HOME, 1, TREES, "tree-0".as_ref()).unwrap();
    assert_eq!(named(&placing, known), place("trees", Some("tree-0")));
}

#[test]
fn a_subvolume_whose_top_counts_each_apart_has_its_files_placed_one_by_one() {
    let disk = Disk::new();
    let mut marks = Disk::marks();
    marks.insert(
        (TREE_B, TOP),
        Mark {
            class: 3,
            each: true,
        },
    );
    let mut placing = Placing::new(&disk, &disk.subvolumes, marks);
    assert!(placing.marked(TREE_B), "its top is a root");
    let whole = placing.of_subvolume(TREE_B).unwrap();
    assert_eq!(named(&placing, whole), place("scratch", None));
    let file = placing
        .of_file(TREE_B, 257, TOP, "quest-b".as_ref())
        .unwrap();
    assert_eq!(named(&placing, file), place("scratch", Some("quest-b")));
}

#[test]
fn folders_that_name_each_other_in_a_ring_are_in_no_class_rather_than_climbed_forever() {
    let mut disk = Disk::new();
    disk.folder(HOME, 400, 401, "one");
    disk.folder(HOME, 401, 400, "other");
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    assert_eq!(
        placing.of_file(HOME, 910, 400, "lost".as_ref()).unwrap(),
        0,
        "only damage makes a ring, and it ends the climb"
    );
}

#[test]
fn a_place_kept_by_name_is_found_again_unless_its_class_is_no_longer_declared() {
    let disk = Disk::new();
    let mut placing = Placing::new(&disk, &disk.subvolumes, Disk::marks());
    let tree = placing.of_subvolume(TREE_A).unwrap();
    let kept = placing.named(tree, &classes());
    assert_eq!(
        kept,
        Place {
            class: "trees".to_owned(),
            item: Some("tree-a".to_owned())
        }
    );
    assert_eq!(placing.number_of(&kept, &classes()), tree, "by its name");
    let fewer = vec![String::new(), "home".to_owned()];
    assert_eq!(
        placing.number_of(&kept, &fewer),
        0,
        "a class the machine no longer declares holds nothing"
    );
    let none = Place {
        class: String::new(),
        item: None,
    };
    assert_eq!(
        placing.number_of(&none, &classes()),
        0,
        "no class is place 0"
    );
}
