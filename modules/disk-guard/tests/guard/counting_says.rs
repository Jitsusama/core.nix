//! What the machine's guard says of a pass of its night's count, as
//! it begins and as it ends, and the lock a pass reads under where the
//! machine names one. Linux only, where a disk keeps trees to count.

use crate::counting_by_night::{NIGHT, counting, declaring, heard_only, hearing_all, until};
use crate::daemon::{CALM, Home, tick_at, walks};
use disk_guard::daemon::{Guard, Lost};
use rustix::fs::{FlockOperation, flock};
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Has `guard` take each root as lying where a count reads, or as not,
/// whatever kind of disk the case runs on.
fn lying(guard: &mut Guard, where_one_reads: bool) {
    let lost: Lost = Arc::new(move |_| where_one_reads);
    guard.count_lost_with(lost);
}

/// What a pass begun at `NIGHT` says as it begins, up to what it reads.
fn begins() -> String {
    let at = disk_guard::clock::stamp(NIGHT);
    format!("the count of the disks for their account begins at {at}: it reads the tree")
}

// On 12 December a count read 10 GB in 72 s beside a night's job, and
// the log held no word of it from before it began until after it ended.
#[test]
fn a_pass_says_that_it_begins_before_it_reads_and_what_it_read_as_it_ends() {
    let home = Home::new();
    let mark = home.root.join("hold");
    let mut config = declaring(&home);
    config.writer_holds = vec![mark.clone()];
    let mut guard = home.guard(config);
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, true);
    lying(&mut guard, true);
    let heard = hearing_all(&mut guard);
    // Its first count reads until it is told to stop.
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    heard_only(&heard, &[&begins()]);
    fs::write(&mark, "").unwrap();
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let since = format!(
        "reading since {} ended, having read ",
        disk_guard::clock::stamp(NIGHT)
    );
    heard_only(
        &heard,
        &[&begins(), "stands down for a writers' hold", &since],
    );
    let last = heard.lock().unwrap()[2].clone();
    let stood_down = " of 1 disk: it stood down, keeping what it read, and goes on when it may";
    assert!(last.ends_with(stood_down), "how it ended isn't in: {last}");
    // The night goes on with a pass of its own, which runs whole.
    fs::remove_file(&mark).unwrap();
    let later = NIGHT + 600.0;
    until(&mut guard, later, &|| walks(&home, "account").len() == 2);
    let heard = heard.lock().unwrap();
    assert_eq!(
        heard.len(),
        5,
        "a line as it goes on and one as it ends: {heard:?}"
    );
    let goes_on = format!(
        "begun at {}, goes on at {}: it reads the tree",
        disk_guard::clock::stamp(NIGHT),
        disk_guard::clock::stamp(later)
    );
    assert!(
        heard[3].contains(&goes_on),
        "{goes_on:?} isn't in {:?}",
        heard[3]
    );
    let whole = " of 1 disk: every disk was tried, and the next count waits most of a day";
    assert!(
        heard[4].ends_with(whole),
        "how it ended isn't in: {:?}",
        heard[4]
    );
}

// A machine with no disk of the kind a count reads makes a pass each
// night that reads nothing: two lines a night there would say nothing.
#[test]
fn a_pass_no_root_of_which_lies_where_a_count_reads_says_nothing_of_itself() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    lying(&mut guard, false);
    let heard = hearing_all(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    heard_only(&heard, &[]);
}

/// A machine's guard that reads under the lock on a file in `home`,
/// which isn't there yet, with the file's path.
fn locking(home: &Home, asked: &Arc<AtomicUsize>, held: bool) -> (Guard, std::path::PathBuf) {
    let lock = home.root.join("walk.lock");
    let mut config = declaring(home);
    config.account.reads_lock = Some(lock.clone());
    let mut guard = home.guard(config);
    counting(&mut guard, asked, held);
    lying(&mut guard, true);
    (guard, lock)
}

// A night's job that packs a repository reads the disk as hard as a
// count does, and the two at once cost the machine its memory: each
// locks one file, so the one that comes second waits for the first.
#[test]
fn a_count_waits_while_another_holds_its_lock_and_begins_once_it_is_let_go() {
    let home = Home::new();
    let asked = Arc::new(AtomicUsize::new(0));
    let (mut guard, lock) = locking(&home, &asked, false);
    let heard = hearing_all(&mut guard);
    fs::write(&lock, "").unwrap();
    let other = fs::File::open(&lock).unwrap();
    flock(&other, FlockOperation::LockExclusive).unwrap();
    for step in 1..6 {
        guard.step(&tick_at(f64::from(step) * 5.0), &CALM).unwrap();
        assert!(!guard.counting(), "a count began beside the lock's holder");
    }
    let waits = format!(
        "waits for whatever holds the lock on {} to let it go",
        lock.display()
    );
    heard_only(&heard, &[&waits]);
    assert_eq!(asked.load(Ordering::Relaxed), 0, "nothing was counted");
    // Said again an hour into the wait, so a wait of a night shows.
    let an_hour_on = disk_guard::clock::Tick {
        wall: tick_at(0.0).wall + 3600.0,
        ..tick_at(3600.0)
    };
    guard.step(&an_hour_on, &CALM).unwrap();
    heard_only(&heard, &[&waits, &waits]);
    flock(&other, FlockOperation::Unlock).unwrap();
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let heard = heard.lock().unwrap();
    let holding = format!(", holding a lock on {} while it reads", lock.display());
    assert!(
        heard[2].ends_with(&holding),
        "{holding:?} isn't in {:?}",
        heard[2]
    );
}

// A wait is over once the lock is had. The pass that goes on after
// a stand-down and finds the lock held again begins a wait of its
// own: held to the hour of the wait before, it began unsaid.
#[test]
fn a_wait_that_ended_is_said_anew_where_the_night_goes_on_into_another() {
    let home = Home::new();
    let mark = home.root.join("hold");
    let asked = Arc::new(AtomicUsize::new(0));
    let lock = home.root.join("walk.lock");
    let mut config = declaring(&home);
    config.account.reads_lock = Some(lock.clone());
    config.writer_holds = vec![mark.clone()];
    let mut guard = home.guard(config);
    counting(&mut guard, &asked, true);
    lying(&mut guard, true);
    let heard = hearing_all(&mut guard);
    fs::write(&lock, "").unwrap();
    let other = fs::File::open(&lock).unwrap();
    flock(&other, FlockOperation::LockExclusive).unwrap();
    let at = |wall: f64, step: u32| disk_guard::clock::Tick {
        wall,
        ..tick_at(f64::from(step) * 5.0)
    };
    guard.step(&at(NIGHT, 1), &CALM).unwrap();
    let waits = format!(
        "waits for whatever holds the lock on {} to let it go",
        lock.display()
    );
    heard_only(&heard, &[&waits]);
    flock(&other, FlockOperation::Unlock).unwrap();
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    fs::write(&mark, "").unwrap();
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let stood_down = [&waits, &begins(), "stands down for", "reading since"];
    heard_only(&heard, &stood_down);
    // Ten minutes on the hold is over and another reads under the lock.
    fs::remove_file(&mark).unwrap();
    flock(&other, FlockOperation::NonBlockingLockExclusive).unwrap();
    for step in 1..4 {
        guard.step(&at(NIGHT + 600.0, step), &CALM).unwrap();
        assert!(
            !guard.counting(),
            "a count went on beside the lock's holder"
        );
    }
    let again = [
        &waits,
        &begins(),
        "stands down for",
        "reading since",
        &waits,
    ];
    heard_only(&heard, &again);
}

#[test]
fn a_count_holds_its_lock_while_it_reads_and_lets_it_go_as_its_pass_ends() {
    let home = Home::new();
    let mark = home.root.join("hold");
    let asked = Arc::new(AtomicUsize::new(0));
    let lock = home.root.join("walk.lock");
    let mut config = declaring(&home);
    config.account.reads_lock = Some(lock.clone());
    config.writer_holds = vec![mark.clone()];
    let mut guard = home.guard(config);
    counting(&mut guard, &asked, true);
    fs::write(&lock, "").unwrap();
    let other = fs::File::open(&lock).unwrap();
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    let asked_beside = flock(&other, FlockOperation::NonBlockingLockExclusive);
    assert_eq!(
        asked_beside,
        Err(rustix::io::Errno::WOULDBLOCK),
        "the count reads, and another took its lock"
    );
    fs::write(&mark, "").unwrap();
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let asked_after = flock(&other, FlockOperation::NonBlockingLockExclusive);
    assert_eq!(asked_after, Ok(()), "its pass over, the lock is still held");
}

// The lock's folder is its account's runtime one, which is gone while
// the account is signed out, and is the account's to write: neither
// may cost the machine a night's count.
#[test]
fn a_count_reads_with_no_lock_where_no_file_is_there_or_what_is_cant_be_held() {
    for folder in [false, true] {
        let home = Home::new();
        let asked = Arc::new(AtomicUsize::new(0));
        let (mut guard, lock) = locking(&home, &asked, false);
        let heard = hearing_all(&mut guard);
        if folder {
            fs::create_dir(&lock).unwrap();
        }
        until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
        let heard = heard.lock().unwrap();
        let why = if folder {
            format!(", holding no lock on {}: it is no file", lock.display())
        } else {
            format!(", holding no lock: {} isn't there", lock.display())
        };
        assert!(heard[0].ends_with(&why), "{why:?} isn't in {:?}", heard[0]);
        assert_eq!(
            fs::metadata(&lock).is_ok(),
            folder,
            "the guard made the file"
        );
    }
}
