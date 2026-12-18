//! Who runs under a cgroup, walked once a pass for all that ask, over a
//! tree of cgroups listed again only where it changed and read through
//! files kept open.
//!
//! On 18 December the sorter took 95 CPU s an hour on a machine with 1,068
//! processes in 173 cgroups under jobs.slice: 11,300 reads a second, two
//! thirds of its time in the kernel. A pass walked that slice for the door,
//! and every fifth pass walked it seven times more: twice for each cgroup
//! real time is taken from, once for what goes first when memory runs out
//! and once for the sessions found in jobs. Walking was a third of the
//! sorter's time, and listing the directories four tenths of a walk, since
//! a cgroup's directory holds some sixty files beside its sub-cgroups.
//!
//! So what one ask walked answers every later ask of that cgroup, or of one
//! under it, until [`Census::begin`] says the processes may have moved. And
//! a directory is listed again only when its link count moved, which on
//! cgroup2 is two more than its sub-cgroups, or when a cgroup it listed
//! can't be read, which is one removed: one added as another went leaves
//! the count as it was, and is found by the one that went. A directory
//! whose count isn't two or more counts nothing, as on a filesystem that
//! keeps none, and is listed every time. Every [`RELIST`] walks of a cgroup
//! the whole of it is listed anyway, so a kernel that counted otherwise
//! would leave a new cgroup unseen that long at most.
//!
//! Asking each directory its count at every walk was itself a sixth of
//! what the sorter asked the kernel once the rest was cut. So each
//! directory is watched (`src/census/stirs.rs`), and one the kernel has said
//! nothing of since it was listed stands as listed, unasked; one it says
//! stirred is listed again whatever it counts. A directory that can't be
//! watched is asked its count at every walk, as all were, and so is every
//! directory of a census that says counts of its own, as a case's does.
//!
//! A cgroup's processes are read at every walk: the kernel says nothing
//! when one starts, ends or is moved. With the directories no longer
//! listed, that read was still a quarter of the sorter's time, most of it
//! the kernel finding each cgroup's files again by a path nine names deep.
//! So each cgroup's directory and its list of processes stay open from one
//! walk to the next, and a walk asks each for its count and its list where
//! it stands. A cgroup removed fails that read, or counts no links on a
//! filesystem that keeps a removed file readable, and is forgotten with
//! what it held open; one made again under its name is opened anew. A
//! cgroup whose files can't be opened, as with too many open, is read by
//! its path each walk, as all were.
//!
//! The kernel hands a list over a page at a time, each a whole number of
//! lines, so a read that comes back with room to spare for many more
//! ([`kept::SPARE`]) has reached the list's end, and no second read is made to
//! be told so: that second read was a third of what a walk asked the
//! kernel. Every [`RELIST`] walks each list is read until the kernel says
//! it has ended, so one that answered short otherwise would leave a
//! process unseen that long at most.
//!
//! What a walk found is shared by all who ask of the cgroup walked, and
//! one asking of a cgroup under it is given its part a cgroup at a time:
//! copying a thousand processes for each ask, and matching each one's
//! path name by name, was a fifth of a walk.

use std::fs::{self, File};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub mod stirs;

use crate::kept;
use stirs::Stirs;

/// How many walks of a cgroup go by before every directory under it is
/// listed again whatever its link count and whatever the kernel said of
/// it: a minute of the door's, which walks each second.
pub const RELIST: u32 = 60;

/// A process and the cgroup that lists it, whose path every process in it
/// shares: a walk a second over a thousand processes copied each one's
/// three times.
pub type Found = (u32, Rc<Path>);

/// What says a directory's link count from the one its filesystem gave,
/// or none for one that can't be read.
type Links = Box<dyn Fn(&Path, Option<u64>) -> Option<u64>>;

/// One cgroup: its files kept open, and the cgroups right under it as
/// last listed.
struct Node {
    path: Rc<Path>,
    /// Its directory, which says its link count, or none when it couldn't
    /// be opened.
    dir: Option<File>,
    /// Its list of processes, or none when it couldn't be opened.
    procs: Option<File>,
    /// Its link count when the cgroups under it were last listed whole, or
    /// none when they're to be listed again.
    listed: Option<u64>,
    /// What its directory is watched by, or none when it isn't.
    watched: Option<i32>,
    /// The drain of what the kernel said at which it was last listed.
    drain: u64,
    below: Vec<Node>,
}

impl Node {
    /// The cgroup at `path`, watched by `stirs` before anything lists it,
    /// so one made under it as it's listed is said after.
    fn open(path: PathBuf, stirs: Option<&Stirs>) -> Self {
        Self {
            watched: stirs.and_then(|stirs| stirs.watch(&path)),
            drain: 0,
            // One that can't be opened is asked by its path at each walk.
            dir: File::open(&path).ok(),
            // One that can't be opened is read by its path at each walk.
            procs: File::open(path.join("cgroup.procs")).ok(),
            path: Rc::from(path),
            listed: None,
            below: Vec::new(),
        }
    }

    /// The link count its filesystem gives it now, or none when it can't
    /// be read.
    fn links(&self) -> Option<u64> {
        match &self.dir {
            // A directory that can't be asked counts nothing, and is
            // listed at each walk.
            Some(dir) => dir.metadata().ok().map(|dir| dir.nlink()),
            // The same of one asked by its path.
            None => fs::metadata(&self.path).ok().map(|dir| dir.nlink()),
        }
    }

    /// Reads its list of processes into `text`, saying whether it could,
    /// and when `whole` until the kernel says the list has ended.
    fn read(&self, text: &mut Vec<u8>, whole: bool) -> bool {
        match &self.procs {
            Some(procs) => kept::read(procs, text, whole),
            // One that can't be read has gone, as the walk takes it.
            None => fs::read(self.path.join("cgroup.procs")).is_ok_and(|read| {
                *text = read;
                true
            }),
        }
    }

    /// Forgets how each directory in it was listed, so all are listed
    /// again.
    fn forget_listings(&mut self) {
        self.listed = None;
        for child in &mut self.below {
            child.forget_listings();
        }
    }

    /// Adds the processes in it and below it to what `walk` found, and
    /// says whether it could be read itself.
    fn walk(&mut self, walk: &mut Walk) -> bool {
        let watched = walk.stirs.zip(self.watched);
        let stirred = watched.is_some_and(|(stirs, watched)| stirs.since(watched, self.drain));
        // What the kernel said nothing of since it was listed counts what
        // it did then.
        let real = if watched.is_some() && !stirred && self.listed.is_some() {
            self.listed
        } else {
            self.links()
        };
        // A removed directory an ordinary filesystem keeps readable.
        if real == Some(0) || !self.read(walk.text, walk.whole) {
            return false;
        }
        let Walk {
            links,
            text,
            found,
            stirs,
            drain,
            ..
        } = walk;
        found.extend(
            text.split(|byte| *byte == b'\n')
                .filter_map(|pid| std::str::from_utf8(pid).ok()?.parse().ok())
                .map(|pid| (pid, Rc::clone(&self.path))),
        );
        let count = links(&self.path, real).filter(|count| *count >= 2);
        // One made as another went leaves the count as it was, and the
        // kernel says both.
        let remembered = count.is_some() && self.listed == count && !stirred;
        if !remembered {
            self.drain = *drain;
            let listed = sub_cgroups(&self.path);
            self.below
                .retain(|child| listed.iter().any(|path| **path == *child.path));
            for path in listed {
                if self.below.iter().all(|child| *child.path != *path) {
                    self.below.push(Node::open(path, *stirs));
                }
            }
        }
        let before = self.below.len();
        self.below.retain_mut(|child| child.walk(walk));
        let mut whole = self.below.len() == before;
        if !whole && remembered {
            // One it remembered has gone, so another may have come in its
            // place with the count as it was, even under its name.
            whole = true;
            for path in sub_cgroups(&self.path) {
                if self.below.iter().any(|child| *child.path == *path) {
                    continue;
                }
                let mut child = Node::open(path, walk.stirs);
                if child.walk(walk) {
                    self.below.push(child);
                } else {
                    whole = false;
                }
            }
        }
        self.listed = if whole { count } else { None };
        true
    }
}

/// What one walk of a cgroup reads with and adds to.
struct Walk<'a> {
    /// How a directory's link count is said.
    links: &'a Links,
    /// What a list of processes is read into.
    text: &'a mut Vec<u8>,
    found: &'a mut Vec<Found>,
    /// Whether each list is read until the kernel says it has ended.
    whole: bool,
    /// What the kernel says of each directory watched, where any is.
    stirs: Option<&'a Stirs>,
    /// The drain of what it said that this walk follows.
    drain: u64,
}

/// What was walked, and each cgroup asked of as it was last found.
pub struct Census {
    /// How a directory's link count is said.
    links: Links,
    /// Each cgroup asked of, with how many walks it has had since its
    /// last whole listing.
    roots: Vec<(Node, u32)>,
    /// The cgroups walked since [`Census::begin`], each with what it found.
    walked: Vec<(PathBuf, Rc<[Found]>)>,
    /// What a list of processes is read into.
    text: Vec<u8>,
    /// What the kernel says of each directory, or none where nothing is
    /// watched.
    stirs: Option<Stirs>,
}

impl Default for Census {
    /// A census that watches each directory, and asks the count its
    /// filesystem gives only of one that stirred or can't be watched.
    fn default() -> Self {
        Self {
            stirs: Stirs::new(),
            ..Self::counting(|_, real| real)
        }
    }
}

impl Census {
    /// A census that says each directory's link count with `links`, from
    /// its path and the count its filesystem gives, asked at every walk:
    /// it watches nothing.
    pub fn counting(links: impl Fn(&Path, Option<u64>) -> Option<u64> + 'static) -> Self {
        Self {
            links: Box::new(links),
            roots: Vec::new(),
            walked: Vec::new(),
            text: Vec::new(),
            stirs: None,
        }
    }

    /// Forgets what was walked, since processes may have started, ended or
    /// moved; what each directory listed is kept.
    pub fn begin(&mut self) {
        self.walked.clear();
    }

    /// Every process in `dir` and in the cgroups below it, each with the
    /// cgroup that lists it: as a walk since [`Census::begin`] of it or of
    /// a cgroup above it found them, or else walked now.
    pub fn under(&mut self, dir: &Path) -> Rc<[Found]> {
        if let Some((root, found)) = self.walked.iter().find(|(root, _)| dir.starts_with(root)) {
            if root == dir {
                return Rc::clone(found);
            }
            // A walk says a cgroup's processes together, each sharing its
            // path, so a path is matched once for all that hold it.
            return found
                .chunk_by(|one, next| Rc::ptr_eq(&one.1, &next.1))
                .filter(|listed| listed[0].1.starts_with(dir))
                .flatten()
                .cloned()
                .collect();
        }
        let drain = self.stirs.as_mut().map_or(0, Stirs::drain);
        let stirs = self.stirs.as_ref();
        let place = self
            .roots
            .iter()
            .position(|(root, _)| &*root.path == dir)
            .unwrap_or_else(|| {
                self.roots.push((Node::open(dir.to_path_buf(), stirs), 0));
                self.roots.len() - 1
            });
        let (root, walks) = &mut self.roots[place];
        *walks += 1;
        let whole = *walks >= RELIST;
        if whole {
            *walks = 0;
            root.forget_listings();
        }
        let mut found = Vec::new();
        let mut walk = Walk {
            links: &self.links,
            text: &mut self.text,
            found: &mut found,
            whole,
            stirs,
            drain,
        };
        if !root.walk(&mut walk) {
            // One that can't be read is opened anew at the next ask, as
            // one made since would need.
            self.roots.swap_remove(place);
        }
        let found: Rc<[Found]> = found.into();
        self.walked.push((dir.to_path_buf(), Rc::clone(&found)));
        found
    }

    /// The pids alone of [`Census::under`].
    pub fn pids_under(&mut self, dir: &Path) -> Vec<u32> {
        self.under(dir).iter().map(|(pid, _)| *pid).collect()
    }
}

/// The directories right under `dir`, each a cgroup below it.
fn sub_cgroups(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// A stand-in tree under the temporary folder, named for the case.
    fn tree(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("census-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn cgroup(dir: &Path, pids: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("cgroup.procs"), pids).unwrap();
    }

    /// A tree named for the case whose one scope holds a process, with
    /// where a second scope would go: the tree, the scope, the second.
    fn scoped(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = tree(name);
        let first = root.join("work-1.scope");
        cgroup(&root, "");
        cgroup(&first, "8\n");
        let second = root.join("work-2.scope");
        (root, first, second)
    }

    /// What was found, each cgroup's path its own, so it's said beside
    /// the paths a case made.
    fn plain(found: impl AsRef<[Found]>) -> Vec<(u32, PathBuf)> {
        found
            .as_ref()
            .iter()
            .map(|(pid, cgroup)| (*pid, cgroup.to_path_buf()))
            .collect()
    }

    fn sorted(found: impl AsRef<[Found]>) -> Vec<(u32, PathBuf)> {
        let mut found = plain(found);
        found.sort();
        found
    }

    /// A census whose every directory's link count is what `count` holds,
    /// as a cgroup's would stay through one made as another went.
    fn counted(count: &Rc<RefCell<u64>>) -> Census {
        let count = Rc::clone(count);
        Census::counting(move |_, _| Some(*count.borrow()))
    }

    #[test]
    fn each_process_is_found_with_the_cgroup_that_lists_it() {
        let root = tree("found");
        let below = root.join("work-1.scope");
        let deep = below.join("inner");
        cgroup(&root, "7\n");
        cgroup(&below, "8\n9\n");
        cgroup(&deep, "10\n");
        let found = sorted(Census::default().under(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            found,
            vec![
                (7, root.clone()),
                (8, below.clone()),
                (9, below),
                (10, deep)
            ]
        );
    }

    #[test]
    fn a_process_that_starts_is_found_at_the_next_walk_though_nothing_is_listed_again() {
        let root = tree("starts");
        let below = root.join("work-1.scope");
        cgroup(&root, "");
        cgroup(&below, "8\n");
        let count = Rc::new(RefCell::new(3));
        let mut census = counted(&count);
        census.under(&root);
        census.begin();
        fs::write(below.join("cgroup.procs"), "8\n9\n").unwrap();
        let found = sorted(census.under(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, vec![(8, below.clone()), (9, below)]);
    }

    #[test]
    fn a_walk_answers_every_ask_under_it_until_the_next_begins() {
        let root = tree("shared");
        let work = root.join("jobs-work.slice");
        let timed = root.join("jobs-timed.slice");
        cgroup(&root, "");
        cgroup(&work, "8\n");
        cgroup(&timed, "9\n");
        let mut census = Census::default();
        census.under(&root);
        // Read again, this would find 80: what the walk found stands.
        fs::write(work.join("cgroup.procs"), "80\n").unwrap();
        let shared = census.under(&work);
        let other = census.under(&timed);
        census.begin();
        let anew = census.under(&work);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(plain(shared), vec![(8, work.clone())]);
        assert_eq!(plain(other), vec![(9, timed)]);
        assert_eq!(plain(anew), vec![(80, work)]);
    }

    #[test]
    fn a_cgroup_named_like_the_one_walked_is_not_under_it() {
        let root = tree("named");
        let work = root.join("jobs-work.slice");
        let like = root.join("jobs-work.slice.d");
        cgroup(&root, "");
        cgroup(&work, "8\n");
        cgroup(&like, "9\n");
        let mut census = Census::default();
        census.under(&root);
        let found = census.under(&work);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(plain(found), vec![(8, work)]);
    }

    #[test]
    fn a_directory_is_listed_again_only_when_its_link_count_moves() {
        let (root, first, second) = scoped("links");
        let count = Rc::new(RefCell::new(3));
        let mut census = counted(&count);
        census.under(&root);
        cgroup(&second, "9\n");
        census.begin();
        let unlisted = sorted(census.under(&root));
        *count.borrow_mut() = 4;
        census.begin();
        let listed = sorted(census.under(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            unlisted,
            vec![(8, first.clone())],
            "the count stood, so the directory wasn't listed"
        );
        assert_eq!(listed, vec![(8, first), (9, second)]);
    }

    #[test]
    fn a_watched_directory_is_listed_again_when_the_kernel_says_one_was_made_in_it() {
        let (root, first, second) = scoped("stirred");
        let count = Rc::new(RefCell::new(3));
        let mut census = Census {
            stirs: Stirs::new(),
            ..counted(&count)
        };
        census.under(&root);
        cgroup(&second, "9\n");
        census.begin();
        let made = sorted(census.under(&root));
        let inner = first.join("inner");
        cgroup(&inner, "10\n");
        census.begin();
        let below = sorted(census.under(&root));
        fs::remove_dir_all(&second).unwrap();
        census.begin();
        let removed = sorted(census.under(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            made,
            vec![(8, first.clone()), (9, second.clone())],
            "the count stood, and the kernel said one was made"
        );
        assert_eq!(
            below,
            vec![(8, first.clone()), (9, second), (10, inner.clone())],
            "one made under a cgroup found before"
        );
        assert_eq!(removed, vec![(8, first), (10, inner)]);
    }

    #[test]
    fn one_made_as_another_went_is_found_by_the_one_that_went() {
        let root = tree("swapped");
        let first = root.join("work-1.scope");
        let second = root.join("work-2.scope");
        cgroup(&root, "7\n");
        cgroup(&first, "8\n");
        let count = Rc::new(RefCell::new(3));
        let mut census = counted(&count);
        census.under(&root);
        fs::remove_dir_all(&first).unwrap();
        cgroup(&second, "9\n");
        census.begin();
        let found = sorted(census.under(&root));
        // And the listing it made then is the one it keeps.
        census.begin();
        let again = sorted(census.under(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, vec![(7, root.clone()), (9, second.clone())]);
        assert_eq!(again, vec![(7, root), (9, second)]);
    }

    #[test]
    fn a_cgroup_made_again_under_its_name_is_listed_anew() {
        let root = tree("again");
        let scope = root.join("work-1.scope");
        let inner = scope.join("inner");
        cgroup(&root, "");
        cgroup(&scope, "8\n");
        cgroup(&inner, "9\n");
        let count = Rc::new(RefCell::new(3));
        let mut census = counted(&count);
        census.under(&root);
        fs::remove_dir_all(&scope).unwrap();
        census.begin();
        assert_eq!(plain(census.under(&root)), Vec::new());
        cgroup(&scope, "10\n");
        *count.borrow_mut() = 4;
        census.begin();
        let found = census.under(&root);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            plain(found),
            vec![(10, scope)],
            "what the old one held below it isn't walked"
        );
    }

    #[test]
    fn a_directory_that_counts_nothing_is_listed_every_time() {
        let (root, first, second) = scoped("uncounted");
        let mut census = Census::counting(|_, _| Some(1));
        census.under(&root);
        cgroup(&second, "9\n");
        census.begin();
        let found = sorted(census.under(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, vec![(8, first), (9, second)]);
    }

    #[test]
    fn the_whole_tree_is_listed_again_within_a_minute_of_walks() {
        let (root, first, second) = scoped("relist");
        let count = Rc::new(RefCell::new(3));
        let mut census = counted(&count);
        census.under(&root);
        cgroup(&second, "9\n");
        let mut walks = 1;
        let found = loop {
            census.begin();
            walks += 1;
            let found = census.under(&root);
            if found.len() == 2 || walks > RELIST {
                break sorted(found);
            }
        };
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, vec![(8, first), (9, second)]);
        assert_eq!(walks, RELIST, "only the whole listing finds it");
    }

    #[test]
    fn a_list_longer_than_one_read_is_read_whole() {
        let root = tree("long");
        let pids: Vec<u32> = (100_000..102_000).collect();
        let lines: Vec<String> = pids.iter().map(u32::to_string).collect();
        let text = lines.join("\n") + "\n";
        assert!(
            text.len() > 3 * kept::CHUNK,
            "the list is over three reads long"
        );
        cgroup(&root, &text);
        let mut census = Census::default();
        let first = census.pids_under(&root);
        census.begin();
        let again = census.pids_under(&root);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(first, pids);
        assert_eq!(again, pids, "and from its start at the next walk");
    }

    #[test]
    fn a_list_that_shrinks_is_read_as_it_stands() {
        let root = tree("shrinks");
        cgroup(&root, "7\n8\n9\n");
        let mut census = Census::default();
        census.under(&root);
        fs::write(root.join("cgroup.procs"), "9\n").unwrap();
        census.begin();
        let found = census.pids_under(&root);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, [9]);
    }

    #[test]
    fn a_cgroup_made_after_it_was_asked_of_is_found_at_the_next_ask() {
        let root = tree("late");
        let late = root.join("late.slice");
        let mut census = Census::default();
        assert_eq!(plain(census.under(&late)), Vec::new());
        cgroup(&late, "7\n");
        census.begin();
        let found = census.under(&late);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(plain(found), vec![(7, late)]);
    }

    #[test]
    fn a_cgroup_that_cannot_be_read_holds_nothing() {
        let root = tree("unread");
        let found = Census::default().under(&root.join("gone.slice"));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(plain(found), Vec::new());
    }
}
