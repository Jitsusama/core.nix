//! A count under way on a machine that walks its disks: through a
//! writers' hold it rests where it is and goes on from there, since a
//! walk cut short keeps nothing and begins again, and on a machine
//! whose work lays a hold every few minutes would so never end. What
//! else ends a count still ends one at rest. A file the machine names
//! that another holds locked is such a hold. Linux only, as the other
//! cases of a night are.

use crate::counting_by_night::{
    NIGHT, begins, counting, declaring, found, halves, heard_only, hearing, still, until,
};
use crate::daemon::{Home, walks};
use disk_guard::accounting::kept;
use disk_guard::daemon::{Counter, Guard};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const RESTS: &str = "rests where it is for a writers' hold";
const GOES_ON: &str = "goes on from where it rested";

/// What a case's count is read by, and what it says of the reading.
#[derive(Default)]
struct Reading {
    /// How often a count of a disk was asked for.
    asked: AtomicUsize,
    /// Set by the case to keep the count at the top of a turn of its
    /// read, asking nothing, and by the count once it is kept there.
    kept_back: AtomicBool,
    is_back: AtomicBool,
    /// Set by the count as it asks whether to stop with a rest said
    /// and its end not.
    asks_in_a_rest: AtomicBool,
    /// Set by the case for the count to end its read, with what it
    /// found.
    done: AtomicBool,
    /// Set by the count where it was answered to read on between a
    /// rest's line and its end's.
    read_in_a_rest: AtomicBool,
}

/// Has `guard` count by a read that goes on, a turn at a time, until
/// the case says it is done, asking whether to stop at each turn as a
/// walk does at each folder, and noting what `Reading` says. It reads
/// what the guard said of the count in `heard`: a rest is told to the
/// count before it is said, and its end said before it is told, so a
/// count that finds a rest said as it asks, and is answered to read
/// on with the rest's end still unsaid, read in the rest.
fn reading(guard: &mut Guard, heard: &Arc<Mutex<Vec<String>>>) -> Arc<Reading> {
    let reading = Arc::new(Reading::default());
    let (read, heard) = (Arc::clone(&reading), Arc::clone(heard));
    let said = move |words: &str| {
        let heard = heard.lock().unwrap();
        heard.iter().filter(|line| line.contains(words)).count()
    };
    let counter: Counter = Arc::new(move |root, _, _, _, stop| {
        read.asked.fetch_add(1, Ordering::Relaxed);
        loop {
            while read.kept_back.load(Ordering::Relaxed) {
                read.is_back.store(true, Ordering::Relaxed);
                std::thread::yield_now();
            }
            let (rests, ends) = (said(RESTS), said(GOES_ON));
            if rests > ends {
                read.asks_in_a_rest.store(true, Ordering::Relaxed);
            }
            if stop() {
                return Ok(None);
            }
            if rests > ends && said(GOES_ON) == ends {
                read.read_in_a_rest.store(true, Ordering::Relaxed);
            }
            if read.done.load(Ordering::Relaxed) {
                return found(root);
            }
            std::thread::yield_now();
        }
    });
    guard.count_with(counter);
    still(guard);
    reading
}

/// A file `home`'s machine names for its lock, as a run in hand keeps
/// one, and the kernel's list of locks as its guard reads it. A lock
/// is the hold these cases lay: it stands for as many steps as a case
/// takes, where a mark holds four hours of the guard's own time and a
/// case's every step moves that on.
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
            held: format!("1: FLOCK  ADVISORY  WRITE 4242 {major:02x}:{minor:02x}:{inode} 0 EOF\n"),
        }
    }

    /// Has the run's file held locked, or let go: the file stays
    /// behind either way, as a run's does until its door next looks.
    fn locked(&self, locked: bool) {
        fs::write(&self.listing, if locked { &self.held } else { "" }).unwrap();
    }
}

#[test]
fn a_walking_machine_s_count_rests_through_a_writers_hold_and_goes_on_where_it_was() {
    let home = Home::new();
    let run = Run::of(&home);
    run.locked(false);
    let mut config = declaring(&home);
    config.account.walks = true;
    config.writer_locks = vec![run.runs.clone()];
    let mut guard = home.guard(config);
    let heard = hearing(&mut guard);
    let reading = reading(&mut guard, &heard);
    // Kept at the top of a turn while the hold is laid and said, so it
    // is known to ask whether to stop only after the rest was said.
    reading.kept_back.store(true, Ordering::Relaxed);
    until(&mut guard, NIGHT, &|| {
        reading.is_back.load(Ordering::Relaxed)
    });
    run.locked(true);
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() == 1);
    heard_only(&heard, &[RESTS]);
    reading.kept_back.store(false, Ordering::Relaxed);
    until(&mut guard, NIGHT, &|| {
        reading.asks_in_a_rest.load(Ordering::Relaxed)
    });
    // It ends its read the moment it is answered to read on: answered
    // in the hold, it would read there and be flagged.
    reading.done.store(true, Ordering::Relaxed);
    assert_eq!(walks(&home, "account"), [0u8; 0], "nothing is cut short");
    assert_eq!(kept(&home.root.join("state")), [], "and nothing kept yet");
    run.locked(false);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    heard_only(&heard, &[RESTS, GOES_ON]);
    assert!(
        !reading.read_in_a_rest.load(Ordering::Relaxed),
        "the count was answered to read on between the rest's line and its end's"
    );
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
fn a_count_at_rest_stands_down_as_its_hours_end_and_says_the_hours_and_not_the_hold() {
    let home = Home::new();
    let run = Run::of(&home);
    run.locked(false);
    let mut config = declaring(&home);
    config.account.walks = true;
    config.writer_locks = vec![run.runs.clone()];
    let [morning, evening] = halves();
    let in_morning = disk_guard::counting::may_go(Some(&morning), NIGHT, false);
    config.account.hours = Some(if in_morning { morning } else { evening });
    let mut guard = home.guard(config);
    let heard = hearing(&mut guard);
    let reading = reading(&mut guard, &heard);
    until(&mut guard, NIGHT, &|| {
        reading.asked.load(Ordering::Relaxed) == 1
    });
    run.locked(true);
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() == 1);
    // The hold stands still as the hours end.
    let after = NIGHT + 12.0 * 3600.0;
    until(&mut guard, after, &|| !walks(&home, "account").is_empty());
    heard_only(
        &heard,
        &[RESTS, "stands down for the end of its hours, keeping what"],
    );
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["cut_short"], true, "journalled as cut short: {walk}");
    assert_eq!(kept(&home.root.join("state")), [], "and nothing is kept");
    assert!(
        !reading.read_in_a_rest.load(Ordering::Relaxed),
        "the count was answered to read on in the rest"
    );
}

// What ends a count on a machine that doesn't walk is as it was: such
// a count goes on from the subvolumes it finished, so it stands down
// for a hold and never rests (`counting_by_night`). Here, that a lock
// is a hold to such a machine too: no count begins while a file
// straight in a folder it names is held locked, by the kernel's list
// of locks as the guard's own folder of processes gives it.
#[test]
fn no_count_begins_while_a_file_the_machine_names_is_held_locked() {
    let home = Home::new();
    let run = Run::of(&home);
    run.locked(true);
    let mut config = declaring(&home);
    config.writer_locks = vec![run.runs.clone()];
    let mut guard = home.guard(config);
    counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
    assert!(
        !begins(&mut guard, NIGHT),
        "a count began with a run's file held locked"
    );
    // The run over, its file stays behind unlocked until its door
    // next looks: the lock is what held, never the file.
    run.locked(false);
    assert!(
        begins(&mut guard, NIGHT),
        "no count began once the lock was let go, the file still there"
    );
}
