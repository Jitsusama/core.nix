//! A count that rests while the machine's work waits on its disks
//! (`account.rests_while_stalled`). A walk reads folders as fast as
//! the disk gives them, and on a machine with nothing else to do that
//! reading is itself most of what the kernel counts as work kept
//! waiting on a disk: a walk of a cold disk waited on it for seven
//! tenths of its time. A machine that judges by that figure whether it has
//! room for more work, as one that runs work for others does at its
//! door, would turn work away for a count alone. So a count asks the
//! kernel what share of the last minute all work stood waiting on a
//! disk, its own reading among it, and reads nothing while that share
//! is at or past the one its machine names: a count alone holds the
//! figure about there, and one beside work that keeps the disks busy
//! stays out of its way. Alone it so rests and reads by turns every
//! few seconds, a night through, so it says that it rests as it first
//! does and after that how long it rested, once an hour at most, and
//! never that it goes on. Beside it are both of a count's rests as its
//! thread asks them, for a lock (`super::rests`) and for a stall.

use super::rests::Rests;
use std::cell::Cell;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long a count reads between two looks at the stall, however
/// often it asks, and how long it rests between two: the kernel
/// writes its averages anew every two seconds.
const EVERY: Duration = Duration::from_secs(1);

/// How long a count that said it rests says nothing more of its
/// rests: alone it rests every few seconds, and a line for each
/// would be thousands a night.
const TELLS: Duration = Duration::from_secs(3600);

/// The share of the last minute, in hundredths, that all work stood
/// waiting on a disk, by the kernel's word at `pressure`
/// (`/proc/pressure/io`): the `avg60` of its `full` line.
///
/// # Errors
///
/// Where the file won't read, as on a kernel that keeps no stalls, or
/// holds no such figure.
#[cfg(target_os = "linux")]
pub fn stalled(pressure: &Path) -> io::Result<f64> {
    let text = std::fs::read_to_string(pressure)?;
    text.lines()
        .find_map(|line| line.strip_prefix("full "))
        .and_then(|full| {
            full.split_whitespace()
                .find_map(|word| word.strip_prefix("avg60="))
        })
        .and_then(|share| share.parse::<f64>().ok())
        .filter(|share| share.is_finite())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "it holds no share of the last minute for all work",
            )
        })
}

/// A Mac's kernel keeps no such figure, so a machine that names a
/// share there is told that a count rests for none.
///
/// # Errors
///
/// Always.
#[cfg(target_os = "macos")]
pub fn stalled(_pressure: &Path) -> io::Result<f64> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "a Mac's kernel keeps no share of work kept waiting on its disks",
    ))
}

/// What a machine names for its counts to rest for: the files held
/// locked, and the share of the last minute work waits on its disks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RestsFor {
    pub locks: Vec<PathBuf>,
    pub stalled: Option<f64>,
}

impl RestsFor {
    /// What `account` names.
    #[must_use]
    pub fn of(account: &crate::config::Counting) -> Self {
        RestsFor {
            locks: account.rests_while_locked.clone(),
            stalled: account.rests_while_stalled,
        }
    }
}

/// A look at the share of the last minute work stood waiting.
type Look<'a> = Box<dyn Fn() -> io::Result<f64> + 'a>;

/// What a count asks between one read and the next, of a machine that
/// names a share of stall to rest at.
pub struct Stalls<'a> {
    /// The share it rests at, where the machine names one, a look at
    /// the share now, and the file that look reads.
    at: Option<f64>,
    look: Look<'a>,
    pressure: PathBuf,
    /// How long between two looks, and between two sayings of its
    /// rests.
    every: Duration,
    tells: Duration,
    /// When it last looked and found the share under its own.
    looked: Cell<Option<Instant>>,
    /// When it last said that it rests, and how long it rested since.
    told: Cell<Option<Instant>>,
    rested: Cell<Duration>,
    /// Whether it has said that the share won't read, since it last
    /// read.
    unread: Cell<bool>,
    /// Where it says that it rests.
    says: &'a dyn Fn(&str),
}

impl<'a> Stalls<'a> {
    /// A count's rests at the share `at` of stall, by the kernel's
    /// word kept beside its list of locks at `listing`, said through
    /// `says`.
    #[must_use]
    pub fn through(at: Option<f64>, listing: &Path, says: &'a dyn Fn(&str)) -> Self {
        let pressure = listing.with_file_name("pressure").join("io");
        let read = pressure.clone();
        Self::looking(
            at,
            Box::new(move || stalled(&read)),
            pressure,
            (EVERY, TELLS),
            says,
        )
    }

    fn looking(
        at: Option<f64>,
        look: Look<'a>,
        pressure: PathBuf,
        (every, tells): (Duration, Duration),
        says: &'a dyn Fn(&str),
    ) -> Self {
        Stalls {
            at,
            look,
            pressure,
            every,
            tells,
            looked: Cell::new(None),
            told: Cell::new(None),
            rested: Cell::new(Duration::ZERO),
            unread: Cell::new(false),
            says,
        }
    }

    /// Says that the count rests, at a look that found work waiting
    /// for `stalled` where it rests at `at`, in a rest that `began`
    /// then: the first time it rests, and after that once the time
    /// between two sayings has passed, with how long it rested since
    /// it last said so. Whether it said so, and so counts this rest
    /// from now.
    fn says_so(&self, (stalled, at): (f64, f64), began: Instant) -> bool {
        let found = format!(
            "while the machine's work waits on its disks, for {stalled:.2} hundredths of \
             the last minute where it rests at {at:.2}"
        );
        match self.told.get() {
            None => (self.says)(&format!(
                "disk-guard: a count rests where it is {found}, reading nothing, and goes \
                 on once that falls: it rests so as often as it finds that, and says how \
                 long it rested once an hour at most"
            )),
            Some(told) if told.elapsed() >= self.tells => {
                let rested = self.rested.get() + began.elapsed();
                (self.says)(&format!(
                    "disk-guard: a count rests still {found}: it rested {} s of the {} s \
                     since it last said so",
                    rested.as_secs(),
                    told.elapsed().as_secs()
                ));
            }
            Some(_) => return false,
        }
        self.told.set(Some(Instant::now()));
        self.rested.set(Duration::ZERO);
        true
    }

    /// Whether the count is to stop, as `stop` says, asked by the
    /// count's own thread between one read and the next. While work
    /// stood waiting on a disk for the machine's share of the last
    /// minute or more the thread waits here, reading nothing, and
    /// looks again each second until the share falls under it or
    /// `stop` says to stop; it says that it rests, with both shares,
    /// the first time it does, and after that how long it rested, at
    /// a rest an hour or more after it last said so. A count that
    /// reads looks once a second at most, however often it asks, and
    /// one whose machine names no share never looks. A share that
    /// won't read rests no count and ends a rest under way, which is
    /// said as a warning with why, once for as long as it won't.
    #[must_use]
    pub fn stops(&self, stop: &dyn Fn() -> bool) -> bool {
        if stop() {
            return true;
        }
        let Some(at) = self.at else {
            return false;
        };
        let lately = |looked: Instant| looked.elapsed() < self.every;
        if self.looked.get().is_some_and(lately) {
            return false;
        }
        // When this rest began, or since when it is counted.
        let mut began: Option<Instant> = None;
        let rested = |began: Option<Instant>| {
            if let Some(began) = began {
                self.rested.set(self.rested.get() + began.elapsed());
            }
        };
        loop {
            match (self.look)() {
                Ok(stalled) if stalled >= at => {
                    let since = *began.get_or_insert_with(Instant::now);
                    if self.says_so((stalled, at), since) {
                        began = Some(Instant::now());
                    }
                    self.unread.set(false);
                }
                Ok(_) => {
                    self.unread.set(false);
                    break;
                }
                Err(error) => {
                    if !self.unread.replace(true) {
                        (self.says)(&format!(
                            "{}disk-guard: the kernel's word of work kept waiting on its \
                             disks, {}, won't read ({error}), so a count rests for none \
                             until it does",
                            crate::WARNING_LEVEL,
                            crate::said(&self.pressure)
                        ));
                    }
                    break;
                }
            }
            std::thread::sleep(self.every);
            if stop() {
                rested(began);
                return true;
            }
        }
        rested(began);
        self.looked.set(Some(Instant::now()));
        false
    }
}

/// Both of a count's rests, as its thread asks them between one read
/// and the next: for a stall, and then for a lock.
pub struct BothRests<'a> {
    locks: Rests<'a>,
    stalls: Stalls<'a>,
}

impl<'a> BothRests<'a> {
    /// A count's rests for what `named` names, by the kernel's list
    /// of locks at `listing` and its word of stalls beside it, said
    /// through `says`.
    #[must_use]
    pub fn through(named: &'a RestsFor, listing: &'a Path, says: &'a dyn Fn(&str)) -> Self {
        BothRests {
            locks: Rests::through(&named.locks, listing, says),
            stalls: Stalls::through(named.stalled, listing, says),
        }
    }

    /// Whether the count is to stop, as `stop` says: it rests for a
    /// stall, then for a lock, and through a lock's rest asks after
    /// the stall again each second. A count at rest for a stall reads
    /// nothing, so a lock taken meanwhile is looked for as the stall
    /// ends, before anything is read, and what the lock's rest says,
    /// that it rests and that it goes on, is said of a count that
    /// would read but for the lock.
    #[must_use]
    pub fn stops(&self, stop: &dyn Fn() -> bool) -> bool {
        self.locks.stops(&|| self.stalls.stops(stop))
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::{BothRests, Look, RestsFor, Stalls, stalled};
    use std::cell::{Cell, RefCell};
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::time::Duration;

    /// No time between two looks, and a count that says only once
    /// that it rests.
    const AT_ONCE: (Duration, Duration) = (Duration::ZERO, Duration::MAX);

    const RESTS: &str = "a count rests where it is while the machine's work waits on its disks";
    const STILL: &str = "a count rests still while the machine's work waits on its disks";

    /// A look that finds each of `found` in turn and then the last of
    /// them for ever, counting the looks `made`.
    fn looks<'a>(found: &'a [io::Result<f64>], made: &'a Cell<usize>) -> Look<'a> {
        Box::new(move || {
            let look = made.get();
            made.set(look + 1);
            let at = look.min(found.len() - 1);
            match &found[at] {
                Ok(share) => Ok(*share),
                Err(error) => Err(io::Error::new(error.kind(), error.to_string())),
            }
        })
    }

    /// What a case's count said, a line each.
    fn saying(said: &RefCell<Vec<String>>) -> impl Fn(&str) + '_ {
        move |line: &str| said.borrow_mut().push(line.to_owned())
    }

    fn resting<'a>(
        at: Option<f64>,
        look: Look<'a>,
        pace: (Duration, Duration),
        says: &'a dyn Fn(&str),
    ) -> Stalls<'a> {
        Stalls::looking(at, look, PathBuf::from("/proc/pressure/io"), pace, says)
    }

    #[test]
    fn the_share_is_the_full_line_s_average_of_the_last_minute() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("io");
        fs::write(
            &file,
            "some avg10=9.00 avg60=8.00 avg300=7.00 total=10\n\
             full avg10=3.00 avg60=12.34 avg300=6.00 total=9\n",
        )
        .unwrap();
        let read = stalled(&file).expect("a share to read");
        assert!(
            (read - 12.34).abs() < 1e-9,
            "the full line's avg60, not {read}"
        );
        for unsaid in [
            "some avg10=9.00 avg60=8.00 avg300=7.00 total=10\n",
            "full avg10=3.00 avg300=6.00 total=9\n",
            "full avg10=3.00 avg60=much avg300=6.00 total=9\n",
            "full avg10=3.00 avg60=inf avg300=6.00 total=9\n",
            "",
        ] {
            fs::write(&file, unsaid).unwrap();
            let refused = stalled(&file).expect_err("no share to read");
            assert_eq!(
                refused.kind(),
                io::ErrorKind::InvalidData,
                "of {unsaid:?}: {refused}"
            );
        }
        fs::remove_file(&file).unwrap();
        let gone = stalled(&file).expect_err("no file to read");
        assert_eq!(gone.kind(), io::ErrorKind::NotFound, "{gone}");
    }

    #[test]
    fn a_count_rests_while_the_share_is_at_or_past_its_own_and_says_so_once() {
        let found = [Ok(5.0), Ok(70.25), Ok(4.99), Ok(5.0), Ok(0.0)];
        let made = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = saying(&said);
        let stalls = resting(Some(5.0), looks(&found, &made), AT_ONCE, &says);
        assert!(!stalls.stops(&|| false), "a rest ends in reading on");
        assert_eq!(
            made.get(),
            3,
            "it looked until the share fell under its own"
        );
        assert!(!stalls.stops(&|| false), "and so does the rest after it");
        assert_eq!(made.get(), 5, "which looked until the share fell again");
        let said = said.borrow();
        assert_eq!(said.len(), 1, "that it rests, the first time: {said:?}");
        assert!(said[0].contains(RESTS), "{said:?}");
        assert!(
            said[0].contains("for 5.00 hundredths of the last minute where it rests at 5.00"),
            "with the share it found and its own: {said:?}"
        );
    }

    #[test]
    fn a_share_under_the_machine_s_rests_no_count_and_says_nothing() {
        let found = [Ok(4.99)];
        let made = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = saying(&said);
        let stalls = resting(Some(5.0), looks(&found, &made), AT_ONCE, &says);
        assert!(!stalls.stops(&|| false), "it reads on");
        assert_eq!(made.get(), 1, "after one look");
        assert_eq!(*said.borrow(), Vec::<String>::new(), "saying nothing");
    }

    #[test]
    fn a_machine_that_names_no_share_never_looks() {
        let found = [Ok(100.0)];
        let made = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = saying(&said);
        let stalls = resting(None, looks(&found, &made), AT_ONCE, &says);
        assert!(!stalls.stops(&|| false), "it reads on");
        assert!(stalls.stops(&|| true), "and stops where told to");
        assert_eq!(made.get(), 0, "with no look at any share");
        assert_eq!(*said.borrow(), Vec::<String>::new(), "saying nothing");
    }

    // With no time between two sayings every look that finds work
    // waiting says so; with an hour between them none after the first
    // does, as the case above holds.
    #[test]
    fn a_count_says_how_long_it_rested_once_the_time_between_two_sayings_has_passed() {
        let found = [Ok(9.0), Ok(9.0), Ok(0.0), Ok(9.0), Ok(0.0)];
        let made = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = saying(&said);
        let each = (Duration::ZERO, Duration::ZERO);
        let stalls = resting(Some(5.0), looks(&found, &made), each, &says);
        assert!(!stalls.stops(&|| false), "a rest ends in reading on");
        assert!(!stalls.stops(&|| false), "and so does the rest after it");
        let said = said.borrow();
        assert_eq!(
            said.len(),
            3,
            "at each look that found work waiting: {said:?}"
        );
        assert!(said[0].contains(RESTS), "first that it rests: {said:?}");
        for later in &said[1..] {
            assert!(later.contains(STILL), "then that it rests still: {said:?}");
            assert!(
                later.contains(" s since it last said so"),
                "with how long it rested: {said:?}"
            );
        }
    }

    #[test]
    fn a_count_told_to_stop_looks_at_no_share_and_one_at_rest_stops_there() {
        let found = [Ok(50.0)];
        let made = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = saying(&said);
        let stalls = resting(Some(5.0), looks(&found, &made), AT_ONCE, &says);
        assert!(stalls.stops(&|| true), "told to stop before any look");
        assert_eq!(made.get(), 0, "it looked at nothing");
        // Told to stop once it has said that it rests.
        let stop = || !said.borrow().is_empty();
        assert!(stalls.stops(&stop), "a count at rest stops where told to");
        assert_eq!(made.get(), 1, "after the look that found work waiting");
        let said = said.borrow();
        assert_eq!(said.len(), 1, "it said that it rests, once: {said:?}");
        assert!(said[0].contains(RESTS), "{said:?}");
    }

    #[test]
    fn a_share_that_wont_read_rests_no_count_and_is_said_once() {
        let found = [Err(io::Error::new(io::ErrorKind::NotFound, "no such file"))];
        let made = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = saying(&said);
        let stalls = resting(Some(5.0), looks(&found, &made), AT_ONCE, &says);
        assert!(!stalls.stops(&|| false), "it reads on");
        assert!(!stalls.stops(&|| false), "and on");
        assert_eq!(made.get(), 2, "looking each time it may");
        let said = said.borrow();
        assert_eq!(said.len(), 1, "said once for as long as it won't: {said:?}");
        assert!(
            said[0].starts_with(crate::WARNING_LEVEL),
            "as a warning: {said:?}"
        );
        assert!(
            said[0].contains("/proc/pressure/io, won't read (no such file)"),
            "by the file and why: {said:?}"
        );
    }

    #[test]
    fn a_share_that_stops_reading_ends_a_rest_and_is_said_anew_once_it_read_between() {
        let found = [
            Ok(50.0),
            Err(io::Error::new(io::ErrorKind::NotFound, "gone")),
            Ok(0.0),
            Err(io::Error::new(io::ErrorKind::NotFound, "gone again")),
        ];
        let made = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = saying(&said);
        let stalls = resting(Some(5.0), looks(&found, &made), AT_ONCE, &says);
        assert!(!stalls.stops(&|| false), "the rest ends in reading on");
        assert_eq!(made.get(), 2, "at the look that wouldn't read");
        assert!(
            !stalls.stops(&|| false),
            "a share that reads again reads on"
        );
        assert!(!stalls.stops(&|| false), "and one that stops again");
        let said = said.borrow();
        assert_eq!(said.len(), 3, "{said:?}");
        assert!(said[0].contains(RESTS), "{said:?}");
        assert!(said[1].contains("won't read (gone)"), "{said:?}");
        assert!(
            said[2].contains("won't read (gone again)"),
            "said anew once it had read between: {said:?}"
        );
    }

    #[test]
    fn a_count_that_reads_looks_once_a_second_however_often_it_asks() {
        let found = [Ok(0.0)];
        let made = Cell::new(0);
        let says = |_: &str| {};
        let hour = (Duration::from_secs(3600), Duration::MAX);
        let stalls = resting(Some(5.0), looks(&found, &made), hour, &says);
        for _ in 0..1000 {
            assert!(!stalls.stops(&|| false), "it reads on");
        }
        assert_eq!(made.get(), 1, "one look within the time between two");
    }

    // Both rests through the files a machine's kernel keeps, each
    // shown by what its rest says, and ended by a stop that comes once
    // the lines a case waits for are said. Each rest waits its one
    // second between two looks.
    #[test]
    fn both_rests_read_the_kernel_s_files_beside_each_other_the_stall_first() {
        use std::os::unix::fs::MetadataExt;
        let folder = tempfile::tempdir().unwrap();
        let run = folder.path().join("run");
        fs::write(&run, "").unwrap();
        let found = fs::metadata(&run).unwrap();
        let (major, minor) = (
            rustix::fs::major(found.dev()),
            rustix::fs::minor(found.dev()),
        );
        let held = format!(
            "1: FLOCK  ADVISORY  WRITE 1 {major:02x}:{minor:02x}:{} 0 EOF\n",
            found.ino()
        );
        let listing = folder.path().join("locks");
        fs::create_dir(folder.path().join("pressure")).unwrap();
        let pressure = folder.path().join("pressure/io");
        let waits = |share: &str| {
            fs::write(
                &pressure,
                format!("full avg10=0.00 avg60={share} total=1\n"),
            )
            .unwrap();
        };
        let named = RestsFor {
            locks: vec![run],
            stalled: Some(5.0),
        };
        // What a count says until it has said `lines`, where the
        // kernel's list of locks reads `locks` and work waits for
        // `share` of the last minute; `then` is done once, as the
        // first line is said.
        let ended = |locks: &str, share: &str, lines: usize, then: &dyn Fn()| {
            fs::write(&listing, locks).unwrap();
            waits(share);
            let said = RefCell::new(Vec::new());
            {
                let says = saying(&said);
                let done = Cell::new(false);
                let stop = || {
                    if !said.borrow().is_empty() && !done.replace(true) {
                        then();
                    }
                    said.borrow().len() >= lines
                };
                let both = BothRests::through(&named, &listing, &says);
                assert!(both.stops(&stop), "a count at rest stops where told to");
            }
            said.into_inner()
        };
        let stalled_first = ended(&held, "50.00", 1, &|| {});
        assert_eq!(stalled_first.len(), 1, "one rest said: {stalled_first:?}");
        assert!(
            stalled_first[0].contains(RESTS),
            "for the stall, before any lock is asked after: {stalled_first:?}"
        );
        let locked = ended(&held, "4.99", 1, &|| {});
        assert_eq!(locked.len(), 1, "one rest said: {locked:?}");
        assert!(
            locked[0].contains("is held locked"),
            "for the lock, where less work waits: {locked:?}"
        );
        // A lock taken while the count rests for a stall is rested
        // for as the stall ends, before the count reads on.
        let taken = || {
            fs::write(&listing, &held).unwrap();
            waits("4.99");
        };
        let between = ended("", "50.00", 2, &taken);
        assert_eq!(between.len(), 2, "two rests said: {between:?}");
        assert!(between[0].contains(RESTS), "the stall's: {between:?}");
        assert!(
            between[1].contains("is held locked"),
            "then the lock's, with nothing read between: {between:?}"
        );
        fs::write(&listing, "").unwrap();
        waits("4.99");
        let said = RefCell::new(Vec::new());
        {
            let says = saying(&said);
            let both = BothRests::through(&named, &listing, &says);
            assert!(!both.stops(&|| false), "with neither it reads on");
        }
        assert_eq!(said.into_inner(), Vec::<String>::new(), "saying nothing");
    }
}

#[cfg(all(test, target_os = "macos"))]
mod on_a_mac {
    use super::stalled;
    use std::io;
    use std::path::Path;

    #[test]
    fn a_mac_that_names_a_share_is_told_its_kernel_keeps_none() {
        let refused = stalled(Path::new("/proc/pressure/io")).expect_err("a share on a Mac");
        assert_eq!(refused.kind(), io::ErrorKind::Unsupported, "{refused}");
    }
}
