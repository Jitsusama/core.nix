//! Who runs under a cgroup, walked once a pass for all that ask, over a
//! tree of cgroups listed again only where it changed.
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
//! A cgroup's processes are read at every walk: the kernel says nothing
//! when one starts, ends or is moved.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// How many walks of a cgroup go by before every directory under it is
/// listed again whatever its link count: a minute of the door's, which
/// walks each second.
pub const RELIST: u32 = 60;

/// A process and the cgroup that lists it.
pub type Found = (u32, PathBuf);

/// What reads a directory's link count, or none for one that can't be
/// read.
type Links = Box<dyn Fn(&Path) -> Option<u64>>;

/// What was walked, and each directory as it was last listed.
pub struct Census {
    /// How a directory's link count is read.
    links: Links,
    /// Each cgroup's sub-cgroups as last listed, with its link count then.
    below: HashMap<PathBuf, (u64, Vec<PathBuf>)>,
    /// The cgroups walked since [`Census::begin`], each with what it found.
    walked: Vec<(PathBuf, Vec<Found>)>,
    /// How many walks each cgroup asked of has had since its last whole
    /// listing.
    walks: HashMap<PathBuf, u32>,
}

impl Default for Census {
    fn default() -> Self {
        Self::counting(|dir| fs::metadata(dir).ok().map(|dir| dir.nlink()))
    }
}

impl Census {
    /// A census that reads each directory's link count with `links`.
    pub fn counting(links: impl Fn(&Path) -> Option<u64> + 'static) -> Self {
        Self {
            links: Box::new(links),
            below: HashMap::new(),
            walked: Vec::new(),
            walks: HashMap::new(),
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
    pub fn under(&mut self, dir: &Path) -> Vec<Found> {
        if let Some((_, found)) = self.walked.iter().find(|(root, _)| dir.starts_with(root)) {
            return found
                .iter()
                .filter(|(_, cgroup)| cgroup.starts_with(dir))
                .cloned()
                .collect();
        }
        let walks = self.walks.entry(dir.to_path_buf()).or_insert(0);
        *walks += 1;
        if *walks >= RELIST {
            *walks = 0;
            self.below.retain(|listed, _| !listed.starts_with(dir));
        }
        let mut found = Vec::new();
        let mut seen = HashSet::new();
        self.walk(dir, &mut found, &mut seen);
        // A cgroup that has gone is forgotten, so one made again under its
        // name is listed anew.
        self.below
            .retain(|listed, _| !listed.starts_with(dir) || seen.contains(listed));
        self.walked.push((dir.to_path_buf(), found.clone()));
        found
    }

    /// The pids alone of [`Census::under`].
    pub fn pids_under(&mut self, dir: &Path) -> Vec<u32> {
        self.under(dir).into_iter().map(|(pid, _)| pid).collect()
    }

    /// Adds the processes in `dir` and below it to `found` and each cgroup
    /// walked to `seen`, saying whether `dir` itself could be read.
    fn walk(&mut self, dir: &Path, found: &mut Vec<Found>, seen: &mut HashSet<PathBuf>) -> bool {
        let procs = fs::read_to_string(dir.join("cgroup.procs"));
        if let Ok(text) = &procs {
            found.extend(
                text.lines()
                    .filter_map(|pid| Some((pid.parse().ok()?, dir.to_path_buf()))),
            );
        }
        seen.insert(dir.to_path_buf());
        let links = (self.links)(dir).filter(|links| *links >= 2);
        let kept = match (self.below.get(dir), links) {
            (Some((then, below)), Some(now)) if *then == now => Some(below.clone()),
            _ => None,
        };
        let remembered = kept.is_some();
        let mut below = kept.unwrap_or_else(|| sub_cgroups(dir));
        let gone: Vec<PathBuf> = below
            .iter()
            .filter(|child| !self.walk(child, found, seen))
            .cloned()
            .collect();
        let mut whole = gone.is_empty();
        if !whole && remembered {
            // One it remembered has gone, so another may have come in its
            // place with the count as it was.
            let listed = sub_cgroups(dir);
            whole = true;
            for child in &listed {
                if gone.contains(child) {
                    whole = false;
                } else if !below.contains(child) {
                    whole &= self.walk(child, found, seen);
                }
            }
            below = listed;
        }
        match links {
            Some(links) if whole => {
                self.below.insert(dir.to_path_buf(), (links, below));
            }
            _ => {
                self.below.remove(dir);
            }
        }
        procs.is_ok()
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

    fn sorted(mut found: Vec<Found>) -> Vec<Found> {
        found.sort();
        found
    }

    /// A census whose every directory's link count is what `count` holds,
    /// as a cgroup's would stay through one made as another went.
    fn counted(count: &Rc<RefCell<u64>>) -> Census {
        let count = Rc::clone(count);
        Census::counting(move |_| Some(*count.borrow()))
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
        assert_eq!(shared, vec![(8, work.clone())]);
        assert_eq!(other, vec![(9, timed)]);
        assert_eq!(anew, vec![(80, work)]);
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
        assert_eq!(found, vec![(8, work)]);
    }

    #[test]
    fn a_directory_is_listed_again_only_when_its_link_count_moves() {
        let root = tree("links");
        let first = root.join("work-1.scope");
        let second = root.join("work-2.scope");
        cgroup(&root, "");
        cgroup(&first, "8\n");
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
        assert_eq!(census.under(&root), Vec::new());
        cgroup(&scope, "10\n");
        *count.borrow_mut() = 4;
        census.begin();
        let found = census.under(&root);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            found,
            vec![(10, scope)],
            "what the old one held below it isn't walked"
        );
    }

    #[test]
    fn a_directory_that_counts_nothing_is_listed_every_time() {
        let root = tree("uncounted");
        let first = root.join("work-1.scope");
        let second = root.join("work-2.scope");
        cgroup(&root, "");
        cgroup(&first, "8\n");
        let mut census = Census::counting(|_| Some(1));
        census.under(&root);
        cgroup(&second, "9\n");
        census.begin();
        let found = sorted(census.under(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, vec![(8, first), (9, second)]);
    }

    #[test]
    fn the_whole_tree_is_listed_again_within_a_minute_of_walks() {
        let root = tree("relist");
        let first = root.join("work-1.scope");
        let second = root.join("work-2.scope");
        cgroup(&root, "");
        cgroup(&first, "8\n");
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
    fn a_cgroup_that_cannot_be_read_holds_nothing() {
        let root = tree("unread");
        let found = Census::default().under(&root.join("gone.slice"));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, Vec::new());
    }
}
