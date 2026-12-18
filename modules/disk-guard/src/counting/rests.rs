//! A count that rests while a file its machine names is held locked
//! (`account.rests_while_locked`), as a machine that runs work for
//! others keeps one locked for each run in hand, and the system one
//! for the length of its switch. A walk cut short keeps nothing and
//! begins again, so a count stopped for each run would never end on a
//! machine that has one in hand most of the time: resting, it reads
//! nothing while the lock is held and goes on from the folder it was
//! in. A lock is let go by the kernel with its last holder, so a rest
//! lasts exactly as long as the work does, with no age to judge a dead
//! holder by. The count opens none of the files and takes no lock to
//! ask: a lock it took, even for a moment, would refuse whoever asked
//! for the file without waiting.

use std::cell::Cell;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How many entries of a folder named for its locks are looked at: a
/// folder of the runs in hand holds a few, and one named by mistake,
/// as a store is, mustn't keep a count listing it.
#[cfg(target_os = "linux")]
const WIDEST: usize = 4096;

/// How long a count reads between two looks at the locks, however
/// often it asks, and how long it rests between two.
const EVERY: Duration = Duration::from_secs(1);

/// The files `declared` stand for, each with what the kernel's list of
/// locks names it by: a file as itself and a folder as every file
/// straight in it, neither through a link. One that isn't there, or
/// won't be looked at, stands for nothing.
#[cfg(target_os = "linux")]
fn files(declared: &[PathBuf]) -> Vec<(PathBuf, (u32, u32, u64))> {
    use std::os::unix::fs::MetadataExt;
    let named = |found: &std::fs::Metadata| {
        let device = found.dev();
        let (major, minor) = (rustix::fs::major(device), rustix::fs::minor(device));
        (major, minor, found.ino())
    };
    let mut files = Vec::new();
    for path in declared {
        let Ok(found) = std::fs::symlink_metadata(path) else {
            continue;
        };
        if found.is_file() {
            files.push((path.clone(), named(&found)));
        } else if found.is_dir()
            && let Ok(entries) = std::fs::read_dir(path)
        {
            for entry in entries.take(WIDEST).flatten() {
                if let Ok(found) = entry.metadata()
                    && found.is_file()
                {
                    files.push((entry.path(), named(&found)));
                }
            }
        }
    }
    files
}

/// The first of the files `declared` stand for that another holds
/// locked now, by the kernel's list of locks at `listing`, where one
/// is. The list is read only where a file stands to be asked after,
/// and once more where it names none of them: the kernel lists its
/// locks a page at a time, and one taken or let go elsewhere meanwhile
/// can leave a held lock out of a reading.
///
/// # Errors
///
/// Where a file stands to be asked after and the list won't read.
#[cfg(target_os = "linux")]
pub fn held(declared: &[PathBuf], listing: &Path) -> io::Result<Option<PathBuf>> {
    let files = files(declared);
    if files.is_empty() {
        return Ok(None);
    }
    let named: Vec<_> = files.iter().map(|(_, named)| *named).collect();
    for _ in 0..2 {
        let listed = std::fs::read_to_string(listing)?;
        if let Some(found) = crate::linux::locked(&listed, &named) {
            return Ok(files.into_iter().nth(found).map(|(path, _)| path));
        }
    }
    Ok(None)
}

/// A Mac's kernel lists no locks, so a machine that names some there
/// is told that a count rests for none.
///
/// # Errors
///
/// Where the machine names a file at all.
#[cfg(target_os = "macos")]
pub fn held(declared: &[PathBuf], _listing: &Path) -> io::Result<Option<PathBuf>> {
    if declared.is_empty() {
        return Ok(None);
    }
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "a Mac's kernel lists no locks",
    ))
}

/// What a look at the locks finds: the file held locked, where one is.
type Look<'a> = Box<dyn Fn() -> io::Result<Option<PathBuf>> + 'a>;

/// What a count asks between one read and the next, of a machine that
/// names files to rest for.
pub struct Rests<'a> {
    /// A look at the files named, and the list it reads them from.
    look: Look<'a>,
    listing: &'a Path,
    /// How long between two looks.
    every: Duration,
    /// When it last looked and found none locked.
    looked: Cell<Option<Instant>>,
    /// Whether it has said that the list won't read.
    unread: Cell<bool>,
    /// Where it says that it rests, and that it goes on.
    says: &'a dyn Fn(&str),
}

impl<'a> Rests<'a> {
    /// A count's rests for a lock on one of `locks`, by the kernel's
    /// list of them at `listing`, said through `says`.
    #[must_use]
    pub fn through(locks: &'a [PathBuf], listing: &'a Path, says: &'a dyn Fn(&str)) -> Self {
        Self::looking(Box::new(move || held(locks, listing)), listing, EVERY, says)
    }

    fn looking(look: Look<'a>, listing: &'a Path, every: Duration, says: &'a dyn Fn(&str)) -> Self {
        Rests {
            look,
            listing,
            every,
            looked: Cell::new(None),
            unread: Cell::new(false),
            says,
        }
    }

    /// Whether the count is to stop, as `stop` says, asked by the
    /// count's own thread between one read and the next. While a file
    /// the machine names is held locked the thread waits here, reading
    /// nothing, and looks again each second until the lock is let go
    /// or `stop` says to stop; it says once that it rests, by the file,
    /// and once that it goes on. A count that reads looks once a
    /// second at most, however often it asks. A list that won't read
    /// rests no count, which is said once as a warning with why.
    #[must_use]
    pub fn stops(&self, stop: &dyn Fn() -> bool) -> bool {
        if stop() {
            return true;
        }
        let lately = |at: Instant| at.elapsed() < self.every;
        if self.looked.get().is_some_and(lately) {
            return false;
        }
        let mut rested = false;
        loop {
            match (self.look)() {
                Ok(Some(file)) if !rested => {
                    rested = true;
                    (self.says)(&format!(
                        "disk-guard: a count rests where it is while {} is held locked, \
                         reading nothing, and goes on from there once it is let go",
                        file.display()
                    ));
                }
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(error) => {
                    if !self.unread.replace(true) {
                        (self.says)(&format!(
                            "{}disk-guard: the kernel's list of locks, {}, won't read \
                             ({error}), so a count rests for no lock until it does",
                            crate::WARNING_LEVEL,
                            self.listing.display()
                        ));
                    }
                    break;
                }
            }
            std::thread::sleep(self.every);
            if stop() {
                return true;
            }
        }
        if rested {
            (self.says)("disk-guard: a count goes on from where it rested, the lock let go");
        }
        self.looked.set(Some(Instant::now()));
        false
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::{Rests, held};
    use std::cell::{Cell, RefCell};
    use std::fs;
    use std::os::unix::fs::MetadataExt;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    /// The line the kernel's list has for a lock of `kind` held on
    /// `file`, or waited for where `waits`.
    fn line(file: &Path, kind: &str, waits: bool) -> String {
        let found = fs::metadata(file).unwrap();
        let (major, minor) = (
            rustix::fs::major(found.dev()),
            rustix::fs::minor(found.dev()),
        );
        let arrow = if waits { "-> " } else { "" };
        let inode = found.ino();
        format!("1: {arrow}{kind}  ADVISORY  WRITE 4242 {major:02x}:{minor:02x}:{inode} 0 EOF\n")
    }

    // Read as written: a device's two numbers in hex, the file's own
    // in tens, which a case on whatever disk the suite runs on can't
    // hold, its numbers being what they happen to be.
    #[test]
    fn the_list_names_a_device_in_hex_and_a_file_in_tens() {
        use crate::linux::locked;
        let listed = "7: FLOCK  ADVISORY  WRITE 911 fd:1a:4660 0 EOF\n\
                      8: POSIX  ADVISORY  READ 912 10:11:12 0 EOF\n";
        let files = [(253, 26, 4661), (253, 1, 4660), (253, 26, 4660)];
        assert_eq!(locked(listed, &files), Some(2), "by all three numbers");
        assert_eq!(locked(listed, &[(10, 11, 12)]), None, "10 and 11 in tens");
        assert_eq!(locked(listed, &[(16, 17, 12)]), Some(0), "10 and 11 in hex");
        assert_eq!(locked(listed, &[(16, 17, 18)]), None, "a file's in hex");
        assert_eq!(locked("", &files), None, "an empty list");
        assert_eq!(locked(listed, &[]), None, "no file asked after");
    }

    #[test]
    fn a_file_another_holds_locked_holds_and_one_waited_for_leased_or_unnamed_doesnt() {
        let dir = tempfile::tempdir().unwrap();
        let runs = dir.path().join("runs");
        fs::create_dir(&runs).unwrap();
        let (run, other) = (runs.join("1.2.3.run"), runs.join("4.5.6.run"));
        let (alone, beside) = (dir.path().join("switch.lock"), dir.path().join("beside"));
        for file in [&run, &other, &alone, &beside] {
            fs::write(file, "").unwrap();
        }
        // A folder inside the folder named, and a link to a file that
        // is locked: neither is a file straight in it.
        fs::create_dir(runs.join("deeper")).unwrap();
        std::os::unix::fs::symlink(&beside, runs.join("linked")).unwrap();
        let listing = dir.path().join("locks");
        // A link named in a file's place stands for nothing either.
        let aimed = dir.path().join("aimed");
        std::os::unix::fs::symlink(&beside, &aimed).unwrap();
        let declared = [
            runs.clone(),
            alone.clone(),
            aimed,
            dir.path().join("never made"),
        ];
        let asked = |listed: &str| {
            fs::write(&listing, listed).unwrap();
            held(&declared, &listing).unwrap()
        };
        let unheld = [
            String::new(),
            line(&beside, "FLOCK", false),
            line(&run, "FLOCK", true),
            line(&run, "LEASE", false),
            line(&runs, "FLOCK", false),
        ];
        assert_eq!(
            asked(&unheld.concat()),
            None,
            "a lock on a file not named, a wait for one named, a lease of it or a lock \
             on the folder itself was taken for a lock held on a file named"
        );
        for (file, kind) in [(&other, "FLOCK"), (&alone, "POSIX"), (&run, "OFDLCK")] {
            let listed = format!("{}{}", unheld.concat(), line(file, kind, false));
            assert_eq!(
                asked(&listed).as_deref(),
                Some(file.as_path()),
                "a {kind} lock held on a file named, or on one straight in a folder named"
            );
        }
        fs::remove_file(&listing).unwrap();
        assert!(
            held(&declared, &listing).is_err(),
            "a list that won't read was taken for one that names no lock"
        );
        let none = [dir.path().join("never made")];
        assert_eq!(
            held(&none, &listing).ok(),
            Some(None),
            "with no file to ask after the list isn't read at all"
        );
    }

    /// Looks that find what `found` says in turn, a file held locked
    /// where true, and then none held, counted as they are made.
    fn looks<'a>(found: &'a [bool], made: &'a Cell<usize>) -> super::Look<'a> {
        Box::new(move || {
            made.set(made.get() + 1);
            let held = found.get(made.get() - 1).copied().unwrap_or(false);
            Ok(held.then(|| PathBuf::from("/runs/in hand")))
        })
    }

    // A rest ends as a look finds the lock let go, or as the count is
    // told to stop, and no clock says which: each look is the case's
    // own, in the order it gives them, and the stop is told by the
    // hearing of the line that says the count rests.
    #[test]
    fn a_count_rests_until_a_look_finds_no_file_locked_and_says_each_rest_once() {
        let lines = RefCell::new(Vec::new());
        let says = |line: &str| lines.borrow_mut().push(line.to_owned());
        let made = Cell::new(0);
        let found = [false, true, true, true, false, true, false];
        let none = Path::new("/none");
        let rests = Rests::looking(looks(&found, &made), none, Duration::ZERO, &says);
        assert!(
            !rests.stops(&|| false),
            "a count with no file locked stopped"
        );
        assert_eq!((made.get(), lines.borrow().len()), (1, 0), "or said a rest");
        assert!(!rests.stops(&|| false), "a count stopped for a lock let go");
        assert_eq!(made.get(), 5, "it looked until none was held, and no more");
        assert!(!rests.stops(&|| false), "nor for the lock after");
        let heard = lines.borrow().clone();
        assert_eq!(heard.len(), 4, "each rest and its end once: {heard:?}");
        let rest = "rests where it is while /runs/in hand is held locked";
        assert!(
            heard[0].contains(rest) && heard[2].contains(rest),
            "{heard:?}"
        );
        let on = "goes on from where it rested";
        assert!(heard[1].contains(on) && heard[3].contains(on), "{heard:?}");
    }

    #[test]
    fn a_count_told_to_stop_looks_at_no_lock_and_one_at_rest_stops_there() {
        let lines = RefCell::new(Vec::new());
        let stopped = Cell::new(false);
        let says = |line: &str| {
            lines.borrow_mut().push(line.to_owned());
            stopped.set(true);
        };
        let made = Cell::new(0);
        let found = [true; 8];
        let none = Path::new("/none");
        let rests = Rests::looking(looks(&found, &made), none, Duration::ZERO, &says);
        assert!(
            rests.stops(&|| stopped.get()),
            "told to stop at rest, it read on"
        );
        assert_eq!(
            (made.get(), lines.borrow().len()),
            (1, 1),
            "a rest, no going on"
        );
        assert!(
            rests.stops(&|| stopped.get()),
            "a stopped count wasn't stopped"
        );
        assert_eq!(
            (made.get(), lines.borrow().len()),
            (1, 1),
            "and it looked again"
        );
    }

    // An hour between two looks, so a second ask finds the first look
    // made lately however slowly the case runs short of that hour.
    #[test]
    fn a_count_that_reads_looks_once_however_often_it_asks() {
        let says = |_: &str| {};
        let made = Cell::new(0);
        let none = Path::new("/none");
        let hour = Duration::from_secs(3600);
        let rests = Rests::looking(looks(&[], &made), none, hour, &says);
        assert!(!rests.stops(&|| false) && !rests.stops(&|| false) && !rests.stops(&|| false));
        assert_eq!(made.get(), 1, "it looked at each ask");
    }

    #[test]
    fn a_list_that_wont_read_rests_no_count_and_is_said_once() {
        let dir = tempfile::tempdir().unwrap();
        let (file, listing) = (dir.path().join("run"), dir.path().join("locks"));
        fs::write(&file, "").unwrap();
        let declared = [file];
        let lines = RefCell::new(Vec::new());
        let says = |line: &str| lines.borrow_mut().push(line.to_owned());
        let look: super::Look<'_> = Box::new(|| held(&declared, &listing));
        let rests = Rests::looking(look, &listing, Duration::ZERO, &says);
        assert!(
            !rests.stops(&|| false) && !rests.stops(&|| false),
            "it stopped"
        );
        let heard = lines.borrow().clone();
        assert_eq!(heard.len(), 1, "the list unread, said once: {heard:?}");
        let named = format!("{}, won't read", listing.display());
        assert!(heard[0].contains(&named), "by the list's name: {heard:?}");
    }
}
