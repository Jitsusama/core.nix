//! What the machine's guard says of a pass of its night's count, as
//! it begins and as it ends, and the lock a pass reads under where the
//! machine names one. Linux only, where a disk keeps trees to count.

use crate::counting_by_night::{
    ELSEWHERE, NIGHT, also, counting, declaring, found, halves, heard_only, hearing_all, still,
    tick, until, until_or, until_past,
};
use crate::daemon::{CALM, Home, walks};
use disk_guard::clock::Tick;
use disk_guard::daemon::{Counter, Guard, Lost, Moving};
use rustix::fs::{FlockOperation, flock};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Has `guard` take each root as lying where a count reads, or as not,
/// whatever kind of disk the case runs on.
fn lying(guard: &mut Guard, where_one_reads: bool) {
    let lost: Lost = Arc::new(move |_| where_one_reads);
    guard.count_lost_with(lost);
}

/// The path of a lock in `home`, spelled through no link, as the
/// guard opens one: a run's temporary folder may be a link.
fn lock_in(home: &Home) -> PathBuf {
    home.root.canonicalize().unwrap().join("walk.lock")
}

/// A guard of `home` whose count reads under its lock until it is
/// told to stop, the mark its writers' hold goes by, laid, how many
/// times its count was asked for, and another opening of its lock.
fn counting_beside_a_mark(home: &Home) -> (Guard, PathBuf, Arc<AtomicUsize>, fs::File) {
    let (guard, mark, asked) = counting_where_a_mark_may_lie(home, true);
    crate::writers_marks::laid_at(&mark, NIGHT);
    (guard, mark, asked, fs::File::open(lock_in(home)).unwrap())
}

/// A guard of `home` that reads under its lock, which is there, the
/// mark its writers' hold goes by, not laid yet, and how many times
/// its count was asked for. Its first count reads until it is told to
/// stop where `held`.
fn counting_where_a_mark_may_lie(home: &Home, held: bool) -> (Guard, PathBuf, Arc<AtomicUsize>) {
    let mark = home.root.join("hold");
    let asked = Arc::new(AtomicUsize::new(0));
    let lock = lock_in(home);
    let mut config = declaring(home);
    config.account.reads_lock = Some(lock.clone());
    config.writer_holds = vec![mark.clone()];
    let mut guard = home.guard(config);
    counting(&mut guard, &asked, held);
    lying(&mut guard, true);
    fs::write(&lock, "").unwrap();
    (guard, mark, asked)
}

/// Holds that the count `guard` began beside `mark` reads with its
/// lock in hand, `other` being another opening of the lock, and then
/// that a touch of the mark stands it down, from `past` steps on.
fn reads_under_its_lock_until_its_mark_is_touched(
    home: &Home,
    guard: &mut Guard,
    (mark, other): (&Path, &fs::File),
    past: u32,
) {
    let asked_beside = flock(other, FlockOperation::NonBlockingLockExclusive);
    assert_eq!(
        asked_beside,
        Err(rustix::io::Errno::WOULDBLOCK),
        "a count begun beside a mark too old to hold reads, and another took its lock"
    );
    crate::writers_marks::dated(mark, NIGHT);
    let unmet = || "a count to stand down for a mark touched since it began".to_owned();
    let ended = || !walks(home, "account").is_empty();
    until_past(guard, NIGHT, past, &ended, &unmet);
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
    crate::writers_marks::laid_at(&mark, NIGHT);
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
fn locking(home: &Home, asked: &Arc<AtomicUsize>, held: bool) -> (Guard, PathBuf) {
    let lock = lock_in(home);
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
        guard.step(&tick(NIGHT, step), &CALM).unwrap();
        assert!(!guard.counting(), "a count began beside the lock's holder");
    }
    let waits = format!(
        "waits for whatever holds the lock on {} to let it go, which `lslocks` names",
        lock.display()
    );
    heard_only(&heard, &[&waits]);
    assert_eq!(asked.load(Ordering::Relaxed), 0, "nothing was counted");
    // Said again an hour into the wait and no sooner, so a wait of a
    // night shows in ten lines: by the wall's seconds, the guard's
    // own clock standing where it stood.
    guard.step(&tick(NIGHT + 3599.0, 6), &CALM).unwrap();
    heard_only(&heard, &[&waits]);
    guard.step(&tick(NIGHT + 3600.0, 6), &CALM).unwrap();
    heard_only(&heard, &[&waits, &waits]);
    flock(&other, FlockOperation::Unlock).unwrap();
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let holding = format!(", holding a lock on {} while it reads", lock.display());
    let begun = heard.lock().unwrap()[2].clone();
    assert!(begun.ends_with(&holding), "{holding:?} isn't in {begun:?}");
    // The pass ran whole, and its lock went with it.
    let asked_after = flock(&other, FlockOperation::NonBlockingLockExclusive);
    assert_eq!(
        asked_after,
        Ok(()),
        "a whole pass over, the lock is still held"
    );
}

// What never lets the lock go, as a process a night's job left running
// with the job's lock, costs every night's count, and the wait's lines
// alone never say that a night went by with none made.
#[test]
fn hours_that_end_on_a_wait_for_the_lock_say_that_the_nights_count_wasnt_made() {
    let home = Home::new();
    let lock = lock_in(&home);
    let mut config = declaring(&home);
    config.account.reads_lock = Some(lock.clone());
    config.account.hours = halves().into_iter().find(|half| half.hold_at(NIGHT));
    let mut guard = home.guard(config);
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    lying(&mut guard, true);
    let heard = hearing_all(&mut guard);
    fs::write(&lock, "").unwrap();
    let other = fs::File::open(&lock).unwrap();
    flock(&other, FlockOperation::LockExclusive).unwrap();
    guard.step(&tick(NIGHT, 1), &CALM).unwrap();
    // Twelve hours on the hours are over, at each of two looks.
    let day = NIGHT + 12.0 * 3600.0;
    guard.step(&tick(day, 2), &CALM).unwrap();
    guard.step(&tick(day, 3), &CALM).unwrap();
    let lost = format!(
        "{}disk-guard: the count of the disks for their account wasn't made this night: \
         its hours ended with the lock on {} held by another still, which `lslocks` names",
        disk_guard::WARNING_LEVEL,
        lock.display()
    );
    heard_only(&heard, &["waits for whatever holds the lock", &lost]);
    assert!(
        heard.lock().unwrap()[1].starts_with(&lost),
        "it asks for no hand: {heard:?}"
    );
    assert_eq!(asked.load(Ordering::Relaxed), 0, "nothing was counted");
    // A night whose wait ended in a count says no such thing.
    flock(&other, FlockOperation::Unlock).unwrap();
    let next = NIGHT + 24.0 * 3600.0;
    until(&mut guard, next, &|| !walks(&home, "account").is_empty());
    guard.step(&tick(next + 12.0 * 3600.0, 1), &CALM).unwrap();
    let said = heard.lock().unwrap();
    let lost_again = said
        .iter()
        .filter(|line| line.contains("wasn't made"))
        .count();
    assert_eq!(lost_again, 1, "said of a night that counted: {said:?}");
}

// A count's thread that dies takes its lock with it, as the kernel's
// lock goes with the file: kept anywhere that outlives the thread, it
// would hold the other reader off until the guard was started again.
#[test]
fn a_count_whose_thread_dies_lets_its_lock_go() {
    let home = Home::new();
    let asked = Arc::new(AtomicUsize::new(0));
    let (mut guard, lock) = locking(&home, &asked, false);
    let dies: Counter = Arc::new(|_, _, _, _, _| {
        panic!("the count's thread ends here, as the case means it to");
    });
    guard.count_with(dies);
    let heard = hearing_all(&mut guard);
    fs::write(&lock, "").unwrap();
    let other = fs::File::open(&lock).unwrap();
    let ended = || {
        let heard = heard.lock().unwrap();
        heard
            .iter()
            .any(|line| line.contains("ended without saying what it did"))
    };
    until(&mut guard, NIGHT, &ended);
    let asked_after = flock(&other, FlockOperation::NonBlockingLockExclusive);
    assert_eq!(
        asked_after,
        Ok(()),
        "its thread dead, the lock is still held"
    );
}

// The line is said at the first root that lies where a count reads,
// which need not be the first a pass comes to: a machine whose first
// class by name is on a disk of another kind reads its later ones as
// loudly, and must say so before it does.
#[test]
fn a_pass_says_that_it_begins_at_the_first_root_that_lies_where_a_count_reads() {
    let home = Home::new();
    let mut config = declaring(&home);
    also(&mut config, "what runs", std::path::Path::new(ELSEWHERE));
    let mut guard = home.guard(config);
    still(&mut guard);
    let reads_there: Lost = Arc::new(|root| root == std::path::Path::new(ELSEWHERE));
    guard.count_lost_with(reads_there);
    let heard = hearing_all(&mut guard);
    // Each root asked through, with how many lines were said by then.
    let asked = Arc::new(std::sync::Mutex::new(Vec::new()));
    let (noted, said) = (Arc::clone(&asked), Arc::clone(&heard));
    let counter: Counter = Arc::new(move |root, _, _, _, _| {
        let said = said.lock().unwrap().len();
        noted.lock().unwrap().push((root.to_owned(), said));
        found(root)
    });
    guard.count_with(counter);
    until(&mut guard, NIGHT, &|| walks(&home, "account").len() == 2);
    let each = [(home.root.clone(), 0), (ELSEWHERE.into(), 1)];
    assert_eq!(
        *asked.lock().unwrap(),
        each,
        "the roots asked through, the begin line said before the second alone"
    );
    heard_only(&heard, &[&begins(), " of 2 disks: every disk was tried"]);
}

// A wait is over once the lock is had. The pass that goes on after
// a stand-down and finds the lock held again begins a wait of its
// own: held to the hour of the wait before, it began unsaid.
#[test]
fn a_wait_that_ended_is_said_anew_where_the_night_goes_on_into_another() {
    let home = Home::new();
    let mark = home.root.join("hold");
    let asked = Arc::new(AtomicUsize::new(0));
    let lock = lock_in(&home);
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
    guard.step(&tick(NIGHT, 1), &CALM).unwrap();
    let waits = format!(
        "waits for whatever holds the lock on {} to let it go",
        lock.display()
    );
    heard_only(&heard, &[&waits]);
    flock(&other, FlockOperation::Unlock).unwrap();
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    crate::writers_marks::laid_at(&mark, NIGHT);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let stood_down = [&waits, &begins(), "stands down for", "reading since"];
    heard_only(&heard, &stood_down);
    // Ten minutes on the hold is over and another reads under the lock.
    fs::remove_file(&mark).unwrap();
    flock(&other, FlockOperation::NonBlockingLockExclusive).unwrap();
    for step in 1..4 {
        guard.step(&tick(NIGHT + 600.0, step), &CALM).unwrap();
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
    let lock = lock_in(&home);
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
    crate::writers_marks::laid_at(&mark, NIGHT);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let asked_after = flock(&other, FlockOperation::NonBlockingLockExclusive);
    assert_eq!(asked_after, Ok(()), "its pass over, the lock is still held");
}

// A mark too old to hold keeps no count off: not at the step's look,
// and not at the look made with the lock in hand, which took any mark
// that stood.
#[test]
fn a_count_begins_under_its_lock_beside_a_mark_too_old_to_hold() {
    let home = Home::new();
    let (mut guard, mark, asked, other) = counting_beside_a_mark(&home);
    crate::writers_marks::dated(&mark, NIGHT - 5.0 * 3600.0);
    let unmet = || "a count to begin beside a mark last touched five hours ago".to_owned();
    let begun = || asked.load(Ordering::Relaxed) > 0;
    until_or(&mut guard, NIGHT, &begun, &unmet);
    reads_under_its_lock_until_its_mark_is_touched(&home, &mut guard, (&mark, &other), 0);
}

// The look made with the lock in hand goes by what the steps had seen
// of a mark. One dated ahead of the clock holds from the step that
// first saw it: looked at afresh it would be first seen at every look,
// and no count would ever begin beside it.
#[test]
fn a_count_begins_beside_a_mark_its_steps_saw_stand_past_four_hours() {
    let home = Home::new();
    let (mut guard, mark, asked, other) = counting_beside_a_mark(&home);
    crate::writers_marks::dated(&mark, NIGHT + 10.0 * 3600.0);
    for step in 1..4 {
        guard.step(&tick(NIGHT, step), &CALM).unwrap();
        assert!(!guard.counting(), "a count began beside a mark that holds");
    }
    // Four hours of the guard's own time on from those steps.
    let past = 4 * 3600 / 5 + 4;
    let unmet = || "a count to begin beside a mark first seen four hours ago".to_owned();
    let begun = || asked.load(Ordering::Relaxed) > 0;
    until_past(&mut guard, NIGHT, past, &begun, &unmet);
    reads_under_its_lock_until_its_mark_is_touched(&home, &mut guard, (&mark, &other), past);
}

// A night's job lays its mark and then asks the lock, standing down
// where it is held. A step looks for the marks as it opens and the
// count asks its lock last, so a mark laid between the two met a
// lock still free and a count that had seen no mark: both read. With
// the lock in hand the count looks once more, so one of the two
// always sees the other.
#[test]
fn a_mark_laid_after_a_steps_look_stands_the_count_down_with_its_lock_in_hand() {
    let home = Home::new();
    let (mut guard, mark, asked) = counting_where_a_mark_may_lie(&home, false);
    let lock = lock_in(&home);
    // Laid as the count asks whether its disk is still, which it does
    // after the step's look and just before it asks its lock.
    let laid = mark.clone();
    let laying: Moving = Arc::new(move |_| {
        crate::writers_marks::laid_at(&laid, NIGHT);
        None
    });
    guard.moving_with(laying);
    let heard = hearing_all(&mut guard);
    guard.step(&tick(NIGHT, 1), &CALM).unwrap();
    assert!(mark.exists(), "the case laid no mark in the step");
    assert!(!guard.counting(), "a count began beside a mark laid");
    let other = fs::File::open(&lock).unwrap();
    let asked_beside = flock(&other, FlockOperation::NonBlockingLockExclusive);
    assert_eq!(asked_beside, Ok(()), "it stood down and kept its lock");
    flock(&other, FlockOperation::Unlock).unwrap();
    guard.step(&tick(NIGHT, 2), &CALM).unwrap();
    assert!(!guard.counting(), "a count began in the hold");
    heard_only(&heard, &[]);
    assert_eq!(asked.load(Ordering::Relaxed), 0, "something was counted");
    // The mark gone, the night's count is made.
    still(&mut guard);
    fs::remove_file(&mark).unwrap();
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    assert_eq!(
        asked.load(Ordering::Relaxed),
        1,
        "counted once the mark went"
    );
}

// The look made with the lock in hand ages a mark it finds as a step's
// does, by the machine's time awake since its file's time: a mark
// laid as the lid closed, which the morning's count is the first to
// find, holds that count as it would hold a pass.
#[test]
fn a_mark_found_with_the_lock_in_hand_is_no_older_for_a_night_asleep() {
    let home = Home::new();
    let (guard, asked) = found_with_the_lock_in_hand_after_a_night(&home, true);
    assert!(
        !guard.counting(),
        "a count began beside a mark the machine was awake five seconds for"
    );
    assert_eq!(asked.load(Ordering::Relaxed), 0, "something was counted");
}

// And by the clock as the step read it: a mark that look is the first
// to find, the machine awake nine hours since its file's time, holds
// nothing, where read against no clock it is ahead of it and holds.
#[test]
fn a_mark_found_with_the_lock_in_hand_is_as_old_as_the_night_awake() {
    let home = Home::new();
    let (guard, asked) = found_with_the_lock_in_hand_after_a_night(&home, false);
    assert!(
        guard.counting() || asked.load(Ordering::Relaxed) > 0,
        "no count began beside a mark the machine was awake nine hours for"
    );
}

/// A guard of `home` whose evening step began no count, after its
/// morning's step nine hours on, the machine `asleep` between them or
/// awake, and how many times its count was asked for. The morning's
/// look with the lock in hand is the first to find a mark, laid as it
/// asks whether the disk moves and dated a minute after the evening's
/// step.
fn found_with_the_lock_in_hand_after_a_night(
    home: &Home,
    asleep: bool,
) -> (Guard, Arc<AtomicUsize>) {
    let (mut guard, mark, asked) = counting_where_a_mark_may_lie(home, false);
    let night = 9.0 * 3600.0;
    // The evening's step finds its disk moving, so it begins no count.
    // The morning's finds it still.
    let (laid, evening) = (mark.clone(), Arc::new(AtomicBool::new(true)));
    let asked_in = Arc::clone(&evening);
    let laying: Moving = Arc::new(move |_| {
        if asked_in.load(Ordering::Relaxed) {
            return Some("balance".to_owned());
        }
        crate::writers_marks::laid_at(&laid, NIGHT - night + 60.0);
        None
    });
    guard.moving_with(laying);
    guard.step(&tick(NIGHT - night, 1), &CALM).unwrap();
    assert!(
        !guard.counting() && !mark.exists(),
        "the evening's step began a count, or laid the mark"
    );
    evening.store(false, Ordering::Relaxed);
    let woke = tick(NIGHT, 2);
    let morning = if asleep {
        Tick {
            suspended: night - 5.0,
            ..woke
        }
    } else {
        Tick {
            monotonic: woke.monotonic - 5.0 + night,
            ..woke
        }
    };
    guard.step(&morning, &CALM).unwrap();
    assert!(mark.exists(), "the case laid no mark in the morning's step");
    (guard, asked)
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
