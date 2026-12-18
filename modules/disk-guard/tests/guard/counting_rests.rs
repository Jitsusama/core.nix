//! A night's count on a machine that names files to rest for
//! (`account.rests_while_locked`): while another holds one locked the
//! count rests where it is and goes on from there, since a walk cut
//! short keeps nothing and begins again, and on a machine that has a
//! run of work in hand most of the time would so never end. What ends
//! a count still ends one at rest. Linux only, as the other cases of a
//! night are, and as the kernel's list of locks is.

use crate::counting_by_night::{
    NIGHT, declaring, found, halves, heard_only, hearing, still, until,
};
use crate::daemon::{Home, walks};
use disk_guard::accounting::kept;
use disk_guard::daemon::{Counter, Guard};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const RESTS: &str = "rests where it is while";
const GOES_ON: &str = "goes on from where it rested";

/// A file `home`'s machine names to rest for, as a run in hand keeps
/// one, and the kernel's list of locks as its guard reads it.
struct Run {
    /// The folder the machine names, and the list of locks.
    runs: PathBuf,
    listing: PathBuf,
    /// The list's line for the run's file held locked.
    held: String,
}

impl Run {
    fn of(home: &Home) -> Self {
        let runs = home.root.join("runs");
        fs::create_dir(&runs).unwrap();
        let run = runs.join("1797500000.4242.7.run");
        fs::write(&run, "").unwrap();
        let found = fs::metadata(&run).unwrap();
        let (major, minor) = (
            rustix::fs::major(found.dev()),
            rustix::fs::minor(found.dev()),
        );
        let inode = found.ino();
        Self {
            runs,
            listing: home.root.join("proc/locks"),
            held: format!("1: FLOCK  ADVISORY  WRITE 1 {major:02x}:{minor:02x}:{inode} 0 EOF\n"),
        }
    }

    /// Has the run's file held locked, or let go: the file stays
    /// behind either way, as a run's does until its door next looks.
    fn locked(&self, locked: bool) {
        fs::write(&self.listing, if locked { &self.held } else { "" }).unwrap();
    }
}

/// What a case's count says of its reading.
#[derive(Default)]
pub(crate) struct Reading {
    /// How often a count of a disk was asked for.
    pub(crate) asked: AtomicUsize,
    /// Set once the count was answered whether to stop.
    pub(crate) answered: AtomicBool,
}

/// Has `guard` count by a read that asks once whether to stop, as a
/// walk asks at each folder, and ends as it is answered: with nothing
/// where told to stop, and else with what it found.
pub(crate) fn reading(guard: &mut Guard) -> Arc<Reading> {
    let reading = Arc::new(Reading::default());
    let read = Arc::clone(&reading);
    let counter: Counter = Arc::new(move |root, _, _, _, stop| {
        read.asked.fetch_add(1, Ordering::Relaxed);
        let stopped = stop();
        read.answered.store(true, Ordering::Relaxed);
        if stopped { Ok(None) } else { found(root) }
    });
    guard.count_with(counter);
    still(guard);
    reading
}

#[test]
fn a_night_s_count_rests_while_a_file_the_machine_names_is_locked_and_goes_on_where_it_was() {
    let home = Home::new();
    let run = Run::of(&home);
    run.locked(true);
    let mut config = declaring(&home);
    config.account.rests_while_locked = vec![run.runs.clone()];
    let mut guard = home.guard(config);
    let heard = hearing(&mut guard);
    let reading = reading(&mut guard);
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() == 1);
    heard_only(&heard, &[RESTS]);
    // The lock is held still, so the count that said it rests is
    // answered nothing until the case lets the lock go.
    assert!(
        !reading.answered.load(Ordering::Relaxed),
        "a count was answered to read on, or to stop, under a lock still held"
    );
    assert_eq!(walks(&home, "account"), [0u8; 0], "nothing is cut short");
    run.locked(false);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    heard_only(&heard, &[RESTS, GOES_ON]);
    assert_eq!(
        reading.asked.load(Ordering::Relaxed),
        1,
        "it went on from where it was, and wasn't begun again"
    );
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk.get("cut_short"), None, "and it ran through: {walk}");
    assert_eq!(kept(&home.root.join("state")).len(), 1, "its count kept");
}

#[test]
fn a_count_at_rest_stands_down_as_its_hours_end() {
    let home = Home::new();
    let run = Run::of(&home);
    run.locked(true);
    let mut config = declaring(&home);
    config.account.rests_while_locked = vec![run.runs.clone()];
    let [morning, evening] = halves();
    let in_morning = disk_guard::counting::may_go(Some(&morning), NIGHT, false);
    config.account.hours = Some(if in_morning { morning } else { evening });
    let mut guard = home.guard(config);
    let heard = hearing(&mut guard);
    let reading = reading(&mut guard);
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() == 1);
    // The lock is held still as the hours end.
    let after = NIGHT + 12.0 * 3600.0;
    until(&mut guard, after, &|| !walks(&home, "account").is_empty());
    heard_only(
        &heard,
        &[RESTS, "stands down for the end of its hours, keeping what"],
    );
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["cut_short"], true, "journalled as cut short: {walk}");
    assert_eq!(kept(&home.root.join("state")), [], "and nothing is kept");
    assert_eq!(reading.asked.load(Ordering::Relaxed), 1, "asked once");
}

// A machine that names no file is asked nothing of any lock: its
// count reads through and never reads the kernel's list, which here
// isn't there to read, so a count that asked after it would say, as a
// warning, that it won't.
#[test]
fn a_machine_that_names_no_file_reads_no_list_of_locks() {
    let home = Home::new();
    let run = Run::of(&home);
    assert!(!run.listing.exists(), "the case's list of locks is there");
    let mut guard = home.guard(declaring(&home));
    let heard = hearing(&mut guard);
    let reading = reading(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    heard_only(&heard, &[]);
    assert_eq!(reading.asked.load(Ordering::Relaxed), 1, "counted once");
}
