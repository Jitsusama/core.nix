//! Who runs, as a step reads them, and the disks their open files
//! lie on.

use super::Guard;
use super::status::{Asking, Beaten, held_as_out};
use crate::pool::Lookup;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Who runs, as a step reads them: where their processes are
/// listed, and how the disk a file of theirs lies on is looked up
/// and held as out (`Guard::running`).
pub(super) struct Running {
    pub(super) processes: PathBuf,
    pub(super) lookup: Lookup,
    pub(super) beaten: Arc<Mutex<Beaten>>,
}

impl Running {
    /// The filesystems process `pid` has a file open on, by one walk of
    /// its files: asked of each disk in turn, a writer was walked whole
    /// once for every disk it has nothing open on.
    pub(super) fn open_on(&self, pid: u32) -> BTreeSet<u64> {
        self.open_until(pid, |_| false)
    }

    /// The filesystems process `pid` has a file open on, its files
    /// walked no further than the first on one that is `enough`: a
    /// freeze is what a full disk waits for, and walked whole first,
    /// a file past that one, on a disk that wouldn't answer, held
    /// the freeze off for as long. A file whose lookup fails is on
    /// no disk the guard can name, and the walk goes on past it.
    pub(super) fn open_until(&self, pid: u32, enough: impl Fn(u64) -> bool) -> BTreeSet<u64> {
        let mut open = BTreeSet::new();
        let Ok(files) = fs::read_dir(self.processes.join(pid.to_string()).join("fd")) else {
            return open;
        };
        for file in files.filter_map(Result::ok) {
            if let Some(device) = self.lies(&file.path()) {
                open.insert(device);
                if enough(device) {
                    break;
                }
            }
        }
        open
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
    /// another namespace's. A link that names no path, as a
    /// socket's or a pipe's, is looked up held by nothing.
    fn lies(&self, link: &Path) -> Option<u64> {
        let look = || (self.lookup)(link);
        let found = match fs::read_link(link) {
            Ok(named) if named.is_absolute() => {
                held_as_out(&self.beaten, (&named, Asking::Place), look)
            }
            _ => look(),
        };
        found.ok()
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
mod tests {
    use super::Running;
    use crate::daemon::status::{Asking, Beaten};
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::{fs, io};

    /// Each look a walk made, in order: the link asked, and what
    /// the step was held as out on as it was.
    type Looked = Arc<Mutex<Vec<(PathBuf, Vec<(PathBuf, Asking)>)>>>;

    /// Process 700 listed under `home`, each of `open` a link among
    /// its files to what it names, and each look of one answered
    /// as `answers` says of the link's own name.
    fn writer(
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
        let held = home.path().join("held");
        let open = [("3", held.as_path()), ("4", Path::new("pipe:[9]"))];
        let (running, looked) = writer(home.path(), &open, |link| {
            Ok(if link == "3" { 1 } else { 2 })
        });
        let on = running.open_on(700);
        let mut looked = std::mem::take(&mut *looked.lock().unwrap());
        looked.sort_by(|one, other| one.0.cmp(&other.0));
        let files = home.path().join("proc/700/fd");
        let after = running.beaten.lock().unwrap().out_on();
        assert_eq!(
            (on, looked, after),
            (
                BTreeSet::from([1, 2]),
                vec![
                    (files.join("3"), vec![(held, Asking::Place)]),
                    (files.join("4"), Vec::new())
                ],
                Vec::new()
            ),
            "a writer's two files weren't read as on the disks their lookups \
             answered; or a file wasn't looked up through its link with the step \
             held as out on the file the link names, as a lookup; or a pipe's link, \
             which names no path, was held as out on; or the step was held as out \
             past the walk"
        );
    }

    // A freeze is what a full disk waits for. Walked whole first, a
    // file past the first on that disk, on a disk that wouldn't
    // answer, held the freeze off for as long as it didn't.
    #[test]
    fn a_walk_ends_at_the_first_file_on_a_disk_that_is_enough() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("file");
        let open = ["3", "4", "5"].map(|link| (link, file.as_path()));
        let (running, looked) = writer(home.path(), &open, |_| Ok(7));
        let until = running.open_until(700, |device| device == 7);
        let looks = std::mem::take(&mut *looked.lock().unwrap()).len();
        let whole = running.open_until(700, |device| device == 8);
        assert_eq!(
            (until, looks, whole, looked.lock().unwrap().len()),
            (BTreeSet::from([7]), 1, BTreeSet::from([7]), 3),
            "a walk for a disk the writer's every file lies on looked up more than \
             the first; or one for a disk none lies on didn't look up all three"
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
        let (running, looked) = writer(home.path(), &open, |link| match link {
            "4" => Err(io::Error::other("stale")),
            _ => Ok(2),
        });
        let on = running.open_on(700);
        let after = running.beaten.lock().unwrap().out_on();
        assert_eq!(
            (on, looked.lock().unwrap().len(), after),
            (BTreeSet::from([2]), 3, Vec::new()),
            "a writer with a file whose lookup failed wasn't read as on the disk \
             of its two others; or the walk ended at the failure; or the step was \
             held as out on that file still"
        );
    }
}
