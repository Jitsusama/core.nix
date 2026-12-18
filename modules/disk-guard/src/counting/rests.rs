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

/// How many looks a count at rest makes between saying that it rests
/// still: an hour of them, so a rest of a night shows in the journal
/// as one that goes on and not as a count that stopped.
const REMINDS: u32 = 3600;

/// How many lines of the list a look reads between asking whether
/// the count is to stop, so no list's length is how long a stop waits.
#[cfg(target_os = "linux")]
const HEARS: usize = 4096;

/// The kernel's list of locks as a look reads it, a line at a time.
#[cfg(target_os = "linux")]
type Lines = Box<dyn Iterator<Item = io::Result<String>>>;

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

/// The first of the files `declared` stand for that another process
/// holds locked now, by the kernel's list of locks at `listing`, where
/// one is: a lock this process took itself is none. The list is read
/// only where a file stands to be asked after, and a line at a time,
/// so a look holds one line of it however long it is: a list refused
/// for its length would end every rest at the word of any process
/// that took locks enough, on files of its own. Such a list costs a
/// look its time instead, two readings of it, so the look asks `stop`
/// every [`HEARS`] lines and finds none held where told to.
///
/// # Errors
///
/// Where a file stands to be asked after and the list won't read.
#[cfg(target_os = "linux")]
pub fn held(
    declared: &[PathBuf],
    listing: &Path,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<PathBuf>> {
    let reads = || -> io::Result<Lines> {
        use std::io::BufRead;
        let file = std::fs::File::open(listing)?;
        Ok(Box::new(io::BufReader::new(file).lines()))
    };
    asked(&files(declared), &reads, std::process::id(), stop)
}

/// The first of `files` that a process other than `me` holds locked,
/// by what `reads` reads of the kernel's list. The list is read once
/// more where it names none of them: the kernel lists its locks a page
/// at a time, and one taken or let go elsewhere meanwhile can leave a
/// held lock out of a reading. Told to `stop`, it reads no further.
#[cfg(target_os = "linux")]
fn asked(
    files: &[(PathBuf, (u32, u32, u64))],
    reads: &dyn Fn() -> io::Result<Lines>,
    me: u32,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<PathBuf>> {
    if files.is_empty() {
        return Ok(None);
    }
    let named: Vec<_> = files.iter().map(|(_, named)| *named).collect();
    for _ in 0..2 {
        for (read, line) in reads()?.enumerate() {
            if (read + 1).is_multiple_of(HEARS) && stop() {
                return Ok(None);
            }
            if let Some(found) = crate::linux::locked(&line?, &named, me) {
                return Ok(files.get(found).map(|(path, _)| path.clone()));
            }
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
pub fn held(
    declared: &[PathBuf],
    _listing: &Path,
    _stop: &dyn Fn() -> bool,
) -> io::Result<Option<PathBuf>> {
    if declared.is_empty() {
        return Ok(None);
    }
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "a Mac's kernel lists no locks",
    ))
}

/// What a look at the locks finds, given what says whether the count
/// is to stop: the file held locked, where one is.
type Look<'a> = Box<dyn Fn(&dyn Fn() -> bool) -> io::Result<Option<PathBuf>> + 'a>;

/// What a count asks between one read and the next, of a machine that
/// names files to rest for.
pub struct Rests<'a> {
    /// A look at the files named, and the list it reads them from.
    look: Look<'a>,
    listing: &'a Path,
    /// How long between two looks, and how many of them a count at
    /// rest makes between saying that it rests still.
    every: Duration,
    reminds: u32,
    /// When it last looked and found none locked.
    looked: Cell<Option<Instant>>,
    /// Whether it has said that the list won't read, since it last
    /// read.
    unread: Cell<bool>,
    /// Where it says that it rests, and that it goes on.
    says: &'a dyn Fn(&str),
}

impl<'a> Rests<'a> {
    /// A count's rests for a lock on one of `locks`, by the kernel's
    /// list of them at `listing`, said through `says`.
    #[must_use]
    pub fn through(locks: &'a [PathBuf], listing: &'a Path, says: &'a dyn Fn(&str)) -> Self {
        let asks: Look<'a> = Box::new(move |stop: &dyn Fn() -> bool| held(locks, listing, stop));
        Self::looking(asks, listing, (EVERY, REMINDS), says)
    }

    fn looking(
        look: Look<'a>,
        listing: &'a Path,
        (every, reminds): (Duration, u32),
        says: &'a dyn Fn(&str),
    ) -> Self {
        Rests {
            look,
            listing,
            every,
            reminds,
            looked: Cell::new(None),
            unread: Cell::new(false),
            says,
        }
    }

    /// Whether the count is to stop, as `stop` says, asked by the
    /// count's own thread between one read and the next. While a file
    /// the machine names is held locked the thread waits here, reading
    /// nothing, and looks again each second until the lock is let go
    /// or `stop` says to stop; it says that it rests, by the file, as
    /// the rest begins and each hour of looks after, and once that it
    /// goes on, with why. A count that reads looks once a second at
    /// most, however often it asks. A list that won't read rests no
    /// count and ends a rest under way, which is said as a warning
    /// with why, once for as long as it won't.
    #[must_use]
    pub fn stops(&self, stop: &dyn Fn() -> bool) -> bool {
        if stop() {
            return true;
        }
        let lately = |at: Instant| at.elapsed() < self.every;
        if self.looked.get().is_some_and(lately) {
            return false;
        }
        // The looks that found a file locked, and why the rest ended.
        let mut looks = 0_u32;
        let mut why = "the lock let go";
        loop {
            match (self.look)(stop) {
                Ok(Some(file)) => {
                    if looks.is_multiple_of(self.reminds) {
                        let still = if looks == 0 { "" } else { " still" };
                        (self.says)(&format!(
                            "disk-guard: a count rests{still} where it is while {} is held \
                             locked, reading nothing, and goes on from there once it is let go",
                            crate::said(&file)
                        ));
                    }
                    looks = looks.wrapping_add(1);
                    self.unread.set(false);
                }
                Ok(None) => {
                    // A look cut short by a stop saw no lock let go.
                    if stop() {
                        return true;
                    }
                    self.unread.set(false);
                    break;
                }
                Err(error) => {
                    if !self.unread.replace(true) {
                        (self.says)(&format!(
                            "{}disk-guard: the kernel's list of locks, {}, won't read \
                             ({error}), so a count rests for no lock until it does",
                            crate::WARNING_LEVEL,
                            crate::said(self.listing)
                        ));
                    }
                    why = "the list of locks no longer reading";
                    break;
                }
            }
            std::thread::sleep(self.every);
            if stop() {
                return true;
            }
        }
        if looks > 0 {
            (self.says)(&format!(
                "disk-guard: a count goes on from where it rested, {why}"
            ));
        }
        self.looked.set(Some(Instant::now()));
        false
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::{Rests, asked, held};
    use std::cell::{Cell, RefCell};
    use std::fs;
    use std::io::{self, BufRead, BufReader, Write};
    use std::os::unix::fs::MetadataExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::rc::Rc;
    use std::time::Duration;

    /// No time between two looks, and a count at rest that says so
    /// again only after more looks than a case makes.
    const AT_ONCE: (Duration, u32) = (Duration::ZERO, u32::MAX);

    /// The line the kernel's list has for a lock of `kind` held on
    /// `file`, or waited for where `waits`, by process 1, which no
    /// case is.
    fn line(file: &Path, kind: &str, waits: bool) -> String {
        line_of(file, kind, waits, 1)
    }

    /// That line for a lock the process `taker` took.
    fn line_of(file: &Path, kind: &str, waits: bool, taker: u32) -> String {
        let found = fs::metadata(file).unwrap();
        let (major, minor) = (
            rustix::fs::major(found.dev()),
            rustix::fs::minor(found.dev()),
        );
        let arrow = if waits { "-> " } else { "" };
        let inode = found.ino();
        format!("1: {arrow}{kind}  ADVISORY  WRITE {taker} {major:02x}:{minor:02x}:{inode} 0 EOF\n")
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
        assert_eq!(locked(listed, &files, 1), Some(2), "by all three numbers");
        assert_eq!(
            locked(listed, &[(10, 11, 12)], 1),
            None,
            "10 and 11 in tens"
        );
        assert_eq!(
            locked(listed, &[(16, 17, 12)], 1),
            Some(0),
            "10 and 11 in hex"
        );
        assert_eq!(locked(listed, &[(16, 17, 18)], 1), None, "a file's in hex");
        assert_eq!(locked("", &files, 1), None, "an empty list");
        assert_eq!(locked(listed, &[], 1), None, "no file asked after");
        // The asker's own lock is none to rest for, and another's on
        // the file beside it still is.
        assert_eq!(locked(listed, &files, 911), None, "its own lock");
        assert_eq!(locked(listed, &[(16, 17, 12)], 911), Some(0), "another's");
    }

    // The kernel lists its locks a page at a time, so a lock held all
    // along can be left out of one reading: the list is read once
    // more, and no more than that.
    #[test]
    fn a_lock_one_reading_left_out_is_found_by_the_second_and_no_third_is_made() {
        let files = [(PathBuf::from("/runs/in hand"), (253, 26, 4660))];
        let line = "7: FLOCK  ADVISORY  WRITE 911 fd:1a:4660 0 EOF\n";
        let made = Cell::new(0);
        let reading = |named: &[&str]| {
            made.set(0);
            let reads = || -> io::Result<super::Lines> {
                made.set(made.get() + 1);
                let listed = (*named.get(made.get() - 1).unwrap_or(&"")).to_owned();
                Ok(Box::new(io::Cursor::new(listed).lines()))
            };
            (asked(&files, &reads, 1, &|| false).unwrap(), made.get())
        };
        let found = Some(PathBuf::from("/runs/in hand"));
        assert_eq!(reading(&[line]), (found.clone(), 1), "found at the first");
        assert_eq!(reading(&["", line]), (found, 2), "found at the second");
        assert_eq!(reading(&["", "", line]), (None, 2), "a third reading");
    }

    // A list is read to its end however long, so a count told to stop
    // is heard within a look, and the look finds none held.
    #[test]
    fn a_look_at_a_long_list_hears_a_stop_within_it() {
        let files = [(PathBuf::from("/runs/in hand"), (253, 26, 4660))];
        let read = Rc::new(Cell::new(0_usize));
        let reads = || -> io::Result<super::Lines> {
            let read = Rc::clone(&read);
            let another = move || -> io::Result<String> {
                read.set(read.get() + 1);
                Ok(String::from("9: POSIX  ADVISORY  WRITE 1 00:01:1 0 EOF"))
            };
            Ok(Box::new(std::iter::repeat_with(another).take(100_000)))
        };
        let found = asked(&files, &reads, 1, &|| read.get() >= 10_000);
        assert_eq!(found.ok(), Some(None), "a look told to stop found one");
        let most = 10_000 + super::HEARS;
        assert!(read.get() <= most, "read {} lines past a stop", read.get());
    }

    // A folder named by mistake, as a store is, keeps no look listing
    // it. A list is read to its end however long, a line at a time:
    // refused for its length, it ended every rest for as long as any
    // process held locks enough on files of its own.
    #[test]
    fn a_look_takes_only_so_many_of_a_folder_s_files_and_a_list_of_any_length() {
        let dir = tempfile::tempdir().unwrap();
        let wide = dir.path().join("wide");
        fs::create_dir(&wide).unwrap();
        for file in 0..=super::WIDEST {
            fs::write(wide.join(file.to_string()), "").unwrap();
        }
        assert_eq!(
            super::files(std::slice::from_ref(&wide)).len(),
            super::WIDEST,
            "the files of a folder one wider than a look takes"
        );
        let (run, listing) = (dir.path().join("run"), dir.path().join("locks"));
        fs::write(&run, "").unwrap();
        // Ten MiB of another file's locks before the one asked after,
        // as 250,000 locks on bytes of a scratch file read.
        let others = "9: POSIX  ADVISORY  WRITE 1 00:01:1 0 EOF\n".repeat(250_000);
        fs::write(&listing, others.clone() + &line(&run, "FLOCK", false)).unwrap();
        assert_eq!(
            held(std::slice::from_ref(&run), &listing, &|| false).ok(),
            Some(Some(run.clone())),
            "a lock held at the end of a long list"
        );
        fs::write(&listing, others).unwrap();
        assert_eq!(
            held(std::slice::from_ref(&run), &listing, &|| false).ok(),
            Some(None),
            "a long list that names no lock on the file"
        );
    }

    /// Set to the file the case below holds locked where it runs again
    /// as a process of its own.
    const HOLDS: &str = "DISK_GUARD_TEST_HOLDS_A_FILE_LOCKED";

    // Every other case writes the list's line itself, from the same
    // stat a look reads. Here the kernel writes it: the case runs
    // again as a process of its own, which takes a lock on the file,
    // says so and holds it until its input ends, so nothing waits on a
    // clock. A file on Btrfs is listed by another number than stat
    // gives, so a suite run on such a disk holds that the look finds
    // no lock there, as the README says of one.
    #[test]
    fn a_file_another_process_holds_locked_is_found_in_the_kernel_s_own_list() {
        if let Some(file) = std::env::var_os(HOLDS) {
            let file = fs::File::open(file).unwrap();
            rustix::fs::flock(&file, rustix::fs::FlockOperation::LockExclusive).unwrap();
            let _ = writeln!(io::stdout(), "{HOLDS}");
            let mut rest = String::new();
            let _ = io::stdin().read_line(&mut rest);
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("1.2.3.run");
        fs::write(&file, "").unwrap();
        let declared = [dir.path().to_owned()];
        let kernels = Path::new("/proc/locks");
        let found = || held(&declared, kernels, &|| false).unwrap();
        assert_eq!(found(), None, "a file nobody holds locked");
        // A lock this process takes itself is none to rest for.
        let ours = fs::File::open(&file).unwrap();
        rustix::fs::flock(&ours, rustix::fs::FlockOperation::LockShared).unwrap();
        assert_eq!(found(), None, "a file only the asker holds locked");
        drop(ours);
        let case = "counting::rests::tests::\
                    a_file_another_process_holds_locked_is_found_in_the_kernel_s_own_list";
        let mut other = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--nocapture", "--test-threads=1", case])
            .env(HOLDS, &file)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        // Kept open until the other process ends, which says how its
        // case went as it does.
        let mut said = BufReader::new(other.stdout.take().unwrap()).lines();
        let took = (said.by_ref().map_while(Result::ok)).any(|line| line.contains(HOLDS));
        assert!(took, "the other process never said it took the lock");
        let on_btrfs = crate::linux::is_btrfs(&rustix::fs::statfs(dir.path()).unwrap());
        let expected = (!on_btrfs).then(|| file.clone());
        assert_eq!(
            found(),
            expected,
            "a file another process holds locked, on Btrfs ({on_btrfs}) or not"
        );
        // Its input ended, the other process ends, and the kernel lets
        // its lock go before it says the process is over.
        drop(other.stdin.take());
        assert!(other.wait().unwrap().success(), "the other process failed");
        drop(said);
        assert_eq!(found(), None, "a lock let go with its holder");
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
            held(&declared, &listing, &|| false).unwrap()
        };
        // The list's line for a lock this process took itself.
        let ours = line_of(&other, "FLOCK", false, std::process::id());
        let unheld = [
            String::new(),
            line(&beside, "FLOCK", false),
            line(&run, "FLOCK", true),
            line(&run, "LEASE", false),
            line(&runs, "FLOCK", false),
            ours,
        ];
        assert_eq!(
            asked(&unheld.concat()),
            None,
            "a lock on a file not named, a wait for one named, a lease of it, a lock on \
             the folder itself or the asker's own lock was taken for a lock another \
             holds on a file named"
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
            held(&declared, &listing, &|| false).is_err(),
            "a list that won't read was taken for one that names no lock"
        );
        // A folder opens as a file does and gives no line.
        fs::create_dir(&listing).unwrap();
        assert!(
            held(&declared, &listing, &|| false).is_err(),
            "a list that opened and wouldn't read on was taken for its end"
        );
        let none = [dir.path().join("never made")];
        assert_eq!(
            held(&none, &listing, &|| false).ok(),
            Some(None),
            "with no file to ask after the list isn't read at all"
        );
    }

    /// Looks that find what `found` says in turn, a file held locked
    /// where true, and then none held, counted as they are made.
    fn looks<'a>(found: &'a [bool], made: &'a Cell<usize>) -> super::Look<'a> {
        Box::new(move |_: &dyn Fn() -> bool| {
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
        let rests = Rests::looking(looks(&found, &made), none, AT_ONCE, &says);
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
        let on = "goes on from where it rested, the lock let go";
        assert!(heard[1].contains(on) && heard[3].contains(on), "{heard:?}");
    }

    // A rest of hours says itself again as it goes, by its looks and
    // no clock: here at every second look that finds the file locked.
    #[test]
    fn a_count_long_at_rest_says_that_it_rests_still() {
        let lines = RefCell::new(Vec::new());
        let says = |line: &str| lines.borrow_mut().push(line.to_owned());
        let made = Cell::new(0);
        let found = [true, true, true, true, true, false];
        let twice = (Duration::ZERO, 2);
        let rests = Rests::looking(looks(&found, &made), Path::new("/none"), twice, &says);
        assert!(!rests.stops(&|| false), "a count stopped for a lock let go");
        let heard = lines.borrow().clone();
        let said: Vec<_> = (heard.iter())
            .map(|line| {
                (
                    line.contains("rests where"),
                    line.contains("rests still where"),
                )
            })
            .collect();
        assert_eq!(
            said,
            [(true, false), (false, true), (false, true), (false, false)],
            "the rest, twice that it rests still, and that it goes on: {heard:?}"
        );
    }

    // A file's name is another process's to choose: one with a line
    // break in it is said quoted, on the one line.
    #[test]
    fn a_rest_says_a_file_whose_name_breaks_a_line_quoted_on_one_line() {
        let lines = RefCell::new(Vec::new());
        let says = |line: &str| lines.borrow_mut().push(line.to_owned());
        let made = Cell::new(0);
        let look: super::Look<'_> = Box::new(|_: &dyn Fn() -> bool| {
            made.set(made.get() + 1);
            Ok((made.get() == 1).then(|| PathBuf::from("/runs/1.run\ndisk-guard: all is well")))
        });
        let rests = Rests::looking(look, Path::new("/none"), AT_ONCE, &says);
        assert!(!rests.stops(&|| false), "a count stopped for a lock let go");
        let heard = lines.borrow().clone();
        assert!(
            heard[0].contains(r#"while "/runs/1.run\ndisk-guard: all is well" is held"#)
                && !heard[0].contains('\n'),
            "{heard:?}"
        );
    }

    // A list that stops reading under a count at rest ends the rest,
    // and the count says so and not that the lock let go. One that
    // won't read is said once for as long as it won't, and again once
    // it has read between.
    #[test]
    fn a_list_that_stops_reading_ends_a_rest_and_is_said_as_why_the_count_goes_on() {
        let lines = RefCell::new(Vec::new());
        let says = |line: &str| lines.borrow_mut().push(line.to_owned());
        let made = Cell::new(0);
        // Held, unread, unread, read with none held, unread.
        let look: super::Look<'_> = Box::new(|_: &dyn Fn() -> bool| {
            made.set(made.get() + 1);
            match made.get() {
                1 => Ok(Some(PathBuf::from("/runs/in hand"))),
                4 => Ok(None),
                _ => Err(io::Error::other("no list")),
            }
        });
        let rests = Rests::looking(look, Path::new("/none"), AT_ONCE, &says);
        for _ in 0..4 {
            assert!(!rests.stops(&|| false), "a count stopped for a list unread");
        }
        let heard = lines.borrow().clone();
        let said: Vec<_> = (heard.iter())
            .map(|line| {
                let words = ["rests where", "won't read (no list)", "no longer reading"];
                words.map(|word| line.contains(word))
            })
            .collect();
        assert_eq!(
            (made.get(), said),
            (
                5,
                vec![
                    [true, false, false],
                    [false, true, false],
                    [false, false, true],
                    [false, true, false],
                ]
            ),
            "the rest, the list unread, the count going on for that and not for a lock \
             let go, and the list unread again once it had read between: {heard:?}"
        );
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
        let rests = Rests::looking(looks(&found, &made), none, AT_ONCE, &says);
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

    // The second look is told to stop within it and so finds none: the
    // count stops there, and says of no lock that it was let go.
    #[test]
    fn a_look_cut_short_by_a_stop_stops_the_count_and_says_no_lock_let_go() {
        let lines = RefCell::new(Vec::new());
        let says = |line: &str| lines.borrow_mut().push(line.to_owned());
        let (made, stopped) = (Cell::new(0), Cell::new(false));
        let look: super::Look<'_> = Box::new(|_: &dyn Fn() -> bool| {
            made.set(made.get() + 1);
            stopped.set(made.get() > 1);
            Ok((made.get() == 1).then(|| PathBuf::from("/runs/in hand")))
        });
        let rests = Rests::looking(look, Path::new("/none"), AT_ONCE, &says);
        assert!(
            rests.stops(&|| stopped.get()),
            "stopped within a look, it read on"
        );
        let heard = lines.borrow().clone();
        assert_eq!(heard.len(), 1, "a rest, and no going on: {heard:?}");
    }

    // An hour between two looks, so a second ask finds the first look
    // made lately however slowly the case runs short of that hour.
    #[test]
    fn a_count_that_reads_looks_once_however_often_it_asks() {
        let says = |_: &str| {};
        let made = Cell::new(0);
        let none = Path::new("/none");
        let hour = (Duration::from_secs(3600), u32::MAX);
        let rests = Rests::looking(looks(&[], &made), none, hour, &says);
        for _ in 0..3 {
            assert!(
                !rests.stops(&|| false),
                "a count with no file locked stopped"
            );
        }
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
        let look: super::Look<'_> =
            Box::new(|stop: &dyn Fn() -> bool| held(&declared, &listing, stop));
        let rests = Rests::looking(look, &listing, AT_ONCE, &says);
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

#[cfg(all(test, target_os = "macos"))]
mod on_a_mac {
    use super::held;
    use std::path::{Path, PathBuf};

    #[test]
    fn a_mac_that_names_a_file_is_told_its_kernel_lists_no_locks() {
        let listing = Path::new("/proc/locks");
        assert_eq!(
            held(&[], listing, &|| false).ok(),
            Some(None),
            "one that names none"
        );
        let refused = held(&[PathBuf::from("/tmp/run")], listing, &|| false).unwrap_err();
        assert_eq!(
            refused.kind(),
            std::io::ErrorKind::Unsupported,
            "one that names a file: {refused}"
        );
    }
}
