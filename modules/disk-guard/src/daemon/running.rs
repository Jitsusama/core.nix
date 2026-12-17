//! Who runs, as a step reads them, and the disks their open files
//! lie on.

use super::status::{Asking, Beaten, held_as_out};
use super::{Guard, Watched};
use crate::pool::Lookup;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::{fs, io};

/// The filesystems a walk of a process's open files found one on,
/// and why it may have more open than those, where a fault of the
/// moment kept the walk from a file.
pub(super) type Walked = (BTreeSet<u64>, Option<String>);

/// Who runs, as a step reads them: where their processes are
/// listed, and how the disk a file of theirs lies on is looked up
/// and held as out (`Guard::running`).
pub(super) struct Running {
    pub(super) processes: PathBuf,
    pub(super) lookup: Lookup,
    pub(super) beaten: Arc<Mutex<Beaten>>,
}

impl Running {
    /// Which of the disks `watched` process `pid` has a file open
    /// on, by one walk of its files that ends once one is found on
    /// each: asked of each disk in turn, a writer was walked whole
    /// once for every disk it has nothing open on, and walked whole
    /// whatever it found, a file past the last it needed, on a disk
    /// that wouldn't answer, held a thaw off. With no disk watched
    /// there is none to find, and no file is looked up.
    pub(super) fn open_on(&self, pid: u32, watched: &BTreeMap<u64, Watched>) -> BTreeSet<u64> {
        self.walked_on(pid, watched).0
    }

    /// As [`Self::open_on`], with why the process may have a file
    /// open on another of them, where it may (`Self::walk`).
    pub(super) fn walked_on(&self, pid: u32, watched: &BTreeMap<u64, Watched>) -> Walked {
        self.walk(pid, |open| watched.keys().all(|disk| open.contains(disk)))
    }

    /// The filesystems process `pid` has a file open on, its files
    /// walked no further than where those found are `enough`, and
    /// not at all where the empty set already is: a
    /// freeze is what a full disk waits for, and walked whole first,
    /// a file past the one it is frozen for, on a disk that wouldn't
    /// answer, held the freeze off for as long. A file before that
    /// one still does. A file whose lookup fails is on no disk the
    /// guard can name, and the walk goes on past it.
    pub(super) fn open_until(
        &self,
        pid: u32,
        enough: impl Fn(&BTreeSet<u64>) -> bool,
    ) -> BTreeSet<u64> {
        self.walk(pid, enough).0
    }

    /// The walk [`Self::open_until`] makes, and why the process may
    /// have a file open on a filesystem it didn't find: a fault of
    /// the moment, as `parks::passing` tells one, kept it from the
    /// folder of the process's files, from an entry of it or from
    /// the disk a file lies on, and what it found isn't `enough`. A
    /// guard out of open files reads no folder at all, and a writer
    /// read so had nothing open anywhere. Why names the folder and
    /// not the file, which is another at each try.
    fn walk(&self, pid: u32, enough: impl Fn(&BTreeSet<u64>) -> bool) -> Walked {
        let folder = self.processes.join(pid.to_string()).join("fd");
        let passing = |error: &io::Error| {
            let why = || format!("{}: {error}", crate::quoted(&folder));
            crate::parks::passing(error).then(why)
        };
        let (mut open, mut unread) = (BTreeSet::new(), None);
        match fs::read_dir(&folder) {
            Ok(files) => {
                for file in files {
                    if enough(&open) {
                        break;
                    }
                    match file.and_then(|file| self.lies(&file.path())) {
                        Ok(disk) => _ = open.insert(disk),
                        Err(error) => unread = unread.or_else(|| passing(&error)),
                    }
                }
            }
            Err(error) => unread = passing(&error),
        }
        let unread = unread.filter(|_| !enough(&open));
        (open, unread)
    }

    /// The disk the file a process has open at `link` lies on, held
    /// as out as a lookup of the file the link names: it is looked
    /// up where it lies, and on a disk that won't answer it holds
    /// the step there, which held as out by nothing left the
    /// heartbeat's thread stamping the status of a guard that did
    /// nothing. Held at each file and as the file named, so the
    /// line a beat says names what the step waits on and a lookup
    /// that fails is said as failed: held once for the walk, as
    /// the folder of the process's files, the line named a folder
    /// that lies on no disk, and a file that failed read as a
    /// folder that had answered. Looked up through the link all
    /// the same, as the kernel follows it: the name may be gone, or
    /// another namespace's, which is why it is held as a writer's
    /// open file and not as a folder of the guard's. A link whose
    /// name is no absolute path, as a socket's or a pipe's, lies
    /// on no disk that can hold the step, and is looked up held by
    /// nothing. One whose name won't read may lie on any, and is
    /// held as the link itself.
    fn lies(&self, link: &Path) -> io::Result<u64> {
        let look = || (self.lookup)(link);
        let held = |named: &Path| held_as_out(&self.beaten, (named, Asking::Open), look);
        match fs::read_link(link) {
            Ok(named) if named.is_absolute() => held(&named),
            Ok(_) => look(),
            Err(_) => held(link),
        }
    }
}

impl Guard {
    /// Who runs, as this guard reads them.
    pub(super) fn running(&self) -> Running {
        Running {
            processes: self.processes.clone(),
            lookup: Arc::clone(&self.lookup),
            beaten: Arc::clone(&self.beaten),
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::Running;
    use crate::band::Band;
    use crate::daemon::status::{Asking, Beaten};
    use crate::daemon::tests::{looks_of, watched_at, watching};
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::{fs, io};

    /// Each look a walk made, in order: the link asked, and what
    /// the step was held as out on as it was.
    pub(in crate::daemon) type Looked = Arc<Mutex<Vec<(PathBuf, Vec<(PathBuf, Asking)>)>>>;

    /// Process 700 listed under `home`, each of `open` a link among
    /// its files to what it names, and each look of one answered
    /// as `answers` says of the link's own name.
    pub(in crate::daemon) fn writer(
        home: &Path,
        open: &[(&str, &Path)],
        answers: fn(&str) -> io::Result<u64>,
    ) -> (Running, Looked) {
        let files = home.join("proc/700/fd");
        fs::create_dir_all(&files).unwrap();
        for (link, names) in open {
            std::os::unix::fs::symlink(names, files.join(link)).unwrap();
        }
        let (looked, beaten) = (Looked::default(), Arc::<Mutex<Beaten>>::default());
        let (noted, held) = (Arc::clone(&looked), Arc::clone(&beaten));
        let lookup = move |link: &Path| {
            let out = held.lock().unwrap().out_on();
            noted.lock().unwrap().push((link.to_owned(), out));
            answers(link.file_name().unwrap().to_str().unwrap())
        };
        let running = Running {
            processes: home.join("proc"),
            lookup: Arc::new(lookup),
            beaten,
        };
        (running, looked)
    }

    // Each file a writer has open is looked up where it lies, on
    // whatever disk that is: one that won't answer holds the step
    // there, and held as out by nothing, the heartbeat's thread
    // stamped the status of a guard that did nothing. Held as the
    // folder of the writer's files, the line named a folder that
    // lies on no disk.
    #[test]
    fn each_file_a_writer_has_open_is_held_as_out_as_a_lookup_of_the_file_it_names() {
        let home = tempfile::tempdir().unwrap();
        let (held, gone) = (home.path().join("held"), Path::new("/gone (deleted)"));
        let open = [
            ("3", held.as_path()),
            ("4", Path::new("pipe:[9]")),
            ("5", gone),
        ];
        let (running, looked) = writer(home.path(), &open, |link| {
            Ok(if link == "3" { 1 } else { 2 })
        });
        // One whose name won't read: no link, as none can be made
        // that reads so.
        let files = home.path().join("proc/700/fd");
        fs::write(files.join("6"), "").unwrap();
        let on = running.open_until(700, |_| false);
        let mut looked = std::mem::take(&mut *looked.lock().unwrap());
        looked.sort_by(|one, other| one.0.cmp(&other.0));
        let after = running.beaten.lock().unwrap().out_on();
        let as_open = |named: &Path| vec![(named.to_owned(), Asking::Open)];
        assert_eq!(
            (on, looked, after),
            (
                BTreeSet::from([1, 2]),
                vec![
                    (files.join("3"), as_open(&held)),
                    (files.join("4"), Vec::new()),
                    (files.join("5"), as_open(gone)),
                    (files.join("6"), as_open(&files.join("6")))
                ],
                Vec::new()
            ),
            "a writer's files weren't read as on the disks their lookups answered; \
             or a file, one gone among them, wasn't looked up through its link with \
             the step held as out on the file the link names, as a writer's open \
             file; or a pipe's link, which names no path, was held as out on; or \
             one whose name won't read wasn't held as the link itself; or the step \
             was held as out past the walk"
        );
    }

    // A guard's own walk holds the guard's own step as out, which
    // is what its heartbeat's thread reads. Held in a status of
    // the walk's own, every case of the walk passed and the
    // heartbeat went on stamping.
    #[test]
    fn a_guards_walk_of_a_writers_files_holds_its_own_step_as_out() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = watching(home.path());
        let looks = looks_of(&mut guard);
        let files = home.path().join("proc/700/fd");
        fs::create_dir_all(&files).unwrap();
        std::os::unix::fs::symlink(home.path().join("held"), files.join("3")).unwrap();
        drop(std::mem::take(&mut *looks.lock().unwrap()));
        guard.running().open_until(700, |_| false);
        assert_eq!(
            *looks.lock().unwrap(),
            [(files.join("3"), true)],
            "a guard's walk of a writer's one file didn't look it up, or looked it \
             up with the guard's own step held as out by nothing"
        );
    }

    // A take and a thaw need only which watched disks a writer is
    // on. Walked whole whatever it found, a file past the last it
    // needed, on a disk that wouldn't answer, held the thaw off;
    // and walked with no disk watched, a writer's first file, on a
    // disk that wouldn't answer, held a step with nothing to find.
    #[test]
    fn a_walk_for_the_watched_disks_ends_once_a_file_is_found_on_each() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("file");
        let open = ["3", "4", "5"].map(|link| (link, file.as_path()));
        let (running, looked) = writer(home.path(), &open, |_| Ok(7));
        let disk = || watched_at("/seven", Band::Healthy, None);
        let on = running.open_on(700, &[(7, disk())].into());
        let looks = std::mem::take(&mut *looked.lock().unwrap()).len();
        let both = running.open_on(700, &[(7, disk()), (8, disk())].into());
        let whole = std::mem::take(&mut *looked.lock().unwrap()).len();
        let none = running.open_on(700, &BTreeMap::new());
        assert_eq!(
            (on, looks, both, whole, none, looked.lock().unwrap().len()),
            (
                BTreeSet::from([7]),
                1,
                BTreeSet::from([7]),
                3,
                BTreeSet::new(),
                0
            ),
            "a walk for the one watched disk, which the writer's every file lies on, \
             looked up more than the first; or one for two, of which it has nothing \
             open on the second, didn't look up all three; or one for no disk \
             looked a file up"
        );
    }

    // A file whose lookup fails is on no disk the guard can name.
    // Ending the walk there, a writer with one such file read as
    // having nothing open past it, on the full disk or any other.
    #[test]
    fn a_file_whose_lookup_fails_is_on_no_disk_and_the_walk_goes_on() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("file");
        let open = ["3", "4", "5"].map(|link| (link, file.as_path()));
        // Two of the three fail, so one fails before the last is
        // reached in whatever order the folder lists them.
        let (running, looked) = writer(home.path(), &open, |link| match link {
            "4" => Ok(2),
            _ => Err(io::Error::other("stale")),
        });
        let on = running.open_until(700, |_| false);
        let after = running.beaten.lock().unwrap().out_on();
        assert_eq!(
            (on, looked.lock().unwrap().len(), after),
            (BTreeSet::from([2]), 3, Vec::new()),
            "a writer with two files whose lookups failed wasn't read as on the \
             disk of its other; or the walk ended at a failure; or the step was \
             held as out on such a file still"
        );
    }
}
