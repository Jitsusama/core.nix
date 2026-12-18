//! The cases of a writers' hold, by a mark and by a call
//! (`src/daemon/holds.rs`).

use super::{Aged, By, Looked, Looks, WritersMarks, says};
use crate::calls::{Call, LONGEST, heard};
use crate::clock::{Awake, Tick};
use crate::giving_way::Way;
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The clock reading `wall`, to a guard with no record of when the
/// machine was awake: all the time since a file's own counts.
fn by(wall: SystemTime) -> By<'static> {
    static UNRECORDED: LazyLock<Awake> = LazyLock::new(Awake::default);
    slept(&UNRECORDED, wall)
}

/// The clock reading `wall`, to a guard whose record is `awake`.
fn slept(awake: &Awake, wall: SystemTime) -> By<'_> {
    let wall = wall.duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    By { awake, wall }
}

/// A pass's looks from the guard's own time `began`, its steps having
/// `seen` this, with no record of when the machine was awake.
fn looking(marks: &[PathBuf], runtimes: Option<&Path>, seen: &Looked, began: f64) -> Looks {
    Looks::new(marks, runtimes, (seen, &Awake::default()), began)
}

/// Some moment, and the moment `seconds` after it, or before it where
/// they are fewer than none: whole seconds from a whole one, so an age
/// between two is said exactly.
fn at(seconds: f64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs_f64(1_700_000_000.0 + seconds)
}

/// What a guard's steps had seen, where a case says: of the marks
/// and of a call.
fn having(marks: WritersMarks, call: Call) -> Looked {
    Looked {
        marks,
        call,
        locks_unread: None,
    }
}

/// Sets the time of `mark`'s file, as touching it does.
fn touch(mark: &Path, time: SystemTime) {
    let file = fs::File::options().write(true).open(mark).unwrap();
    file.set_modified(time).unwrap();
}

/// Sets the time of the link at `mark` itself, which a touch of
/// what it names leaves as it was.
fn laid(mark: &Path, time: SystemTime) {
    let since = time.duration_since(UNIX_EPOCH).unwrap();
    let at = Timespec {
        tv_sec: i64::try_from(since.as_secs()).unwrap(),
        tv_nsec: 0,
    };
    let times = Timestamps {
        last_access: at,
        last_modification: at,
    };
    utimensat(CWD, mark, &times, AtFlags::SYMLINK_NOFOLLOW).unwrap();
}

// A holder that died before it took its mark down left the mark for
// good, and a filling disk waited on it until nearly full. A mark
// holds as long as a call does, by its file's own time as the
// guard finds it and the guard's own time from there, and the
// guard says once that it holds nothing more.
#[test]
fn a_mark_holds_four_hours_from_its_file_s_time_and_is_said_too_old_once() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("mark")];
    let mark = marks[0].as_path();
    fs::write(mark, "").unwrap();
    touch(mark, at(0.0));
    let mut seen = WritersMarks::default();
    // Found a minute after its touch, at the guard's own time 500.
    assert_eq!(
        seen.look(&marks, by(at(60.0)), 500.0),
        (Some(mark), Vec::new()),
        "a mark touched a minute ago held nothing"
    );
    assert_eq!(
        seen.look(&marks, by(at(60.0)), 0.0),
        (Some(mark), Vec::new()),
        "a mark that holds held nothing at a guard's time that read earlier than it had"
    );
    let last = 500.0 + LONGEST - 60.0;
    assert_eq!(
        seen.look(&marks, by(at(9.0 * LONGEST)), last),
        (Some(mark), Vec::new()),
        "a mark four hours old, the longest it holds, held nothing: a clock stepped \
         forward since it was found aged it, or a look at an earlier time had the next \
         count the time before it twice"
    );
    let aged = |age| Aged {
        mark,
        age,
        by_its_file: true,
    };
    assert_eq!(
        seen.look(&marks, by(at(0.0)), last + 1.0),
        (None, vec![aged(LONGEST + 1.0)]),
        "a mark a second older than one holds still held, or wasn't said: a clock set \
         back under it kept it"
    );
    assert_eq!(
        seen.look(&marks, by(at(0.0)), last + 2.0),
        (None, Vec::new()),
        "a mark already said too old was said again, or held"
    );
    assert_eq!(
        seen.look(&marks, by(at(0.0)), 0.0),
        (None, Vec::new()),
        "a guard's time that read earlier than it had took a mark's age off it"
    );
    // Its holder, longer at work than a mark holds, touches it.
    touch(mark, at(LONGEST + 60.0));
    assert_eq!(
        seen.look(&marks, by(at(LONGEST + 70.0)), last + 10.0),
        (Some(mark), Vec::new()),
        "a mark touched again held nothing"
    );
    assert_eq!(
        seen.look(&marks, by(at(0.0)), last + LONGEST + 1.0),
        (None, vec![aged(LONGEST + 1.0)]),
        "a mark touched again and grown too old wasn't said so again"
    );
    // Its time set to another too old to hold renews nothing.
    touch(mark, at(30.0));
    let then = last + 2.0 * LONGEST;
    assert_eq!(
        seen.look(&marks, by(at(LONGEST + 31.0)), then),
        (None, Vec::new()),
        "a mark said too old, its time set to another too old, was said again or held"
    );
    // Taken down and left again as old as it was: another holder's,
    // for all the guard knows, so it is said again. The same file
    // moved aside and back, since only a mark forgotten while it was
    // gone is found afresh: a file made anew may be another to the
    // filesystem and found so whatever was kept of the last.
    let aside = dir.path().join("aside");
    fs::rename(mark, &aside).unwrap();
    assert_eq!(
        seen.look(&marks, by(at(0.0)), then + 1.0),
        (None, Vec::new()),
        "a mark taken down held, or was said"
    );
    fs::rename(&aside, mark).unwrap();
    assert_eq!(
        seen.look(&marks, by(at(LONGEST + 33.0)), then + 2.0),
        (None, vec![aged(LONGEST + 3.0)]),
        "a mark gone and back, too old, wasn't said so again"
    );
}

// A file's time is whatever its writer set, and one ahead of the
// clock would hold for as long as the clock took to reach it and
// four hours more: such a mark holds from when the guard first saw
// it, and its line says that this is what its age is counted from.
#[test]
fn a_mark_whose_time_is_ahead_of_the_clock_holds_from_when_it_was_first_seen() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("mark")];
    let mark = marks[0].as_path();
    fs::write(mark, "").unwrap();
    touch(mark, at(10.0 * LONGEST));
    let mut seen = WritersMarks::default();
    for now in [100.0, 100.0 + LONGEST] {
        assert!(
            seen.look(&marks, by(at(now)), now).0.is_some(),
            "a mark dated ahead of the clock, first seen at 100 seconds, held nothing at {now}"
        );
    }
    let aged = Aged {
        mark,
        age: LONGEST + 1.0,
        by_its_file: false,
    };
    assert_eq!(
        seen.look(&marks, by(at(101.0 + LONGEST)), 101.0 + LONGEST),
        (None, vec![aged]),
        "a mark dated ahead of the clock still held four hours after it was first seen"
    );
    assert_eq!(
        seen.look(&marks, by(at(11.0 * LONGEST)), 102.0 + LONGEST),
        (None, Vec::new()),
        "a mark dated ahead of the clock held again once the clock had passed its time"
    );
}

// The first that holds is the hold, whatever stands before it too
// old to; and a mark that is a link is as old as the link, whatever
// it names and whether it names anything.
#[test]
fn the_first_mark_that_holds_is_the_hold_and_a_link_is_as_old_as_itself() {
    let dir = tempfile::tempdir().unwrap();
    let named = dir.path().join("named");
    let marks = ["old", "link", "none", "fresh"].map(|mark| dir.path().join(mark));
    let held = |seen: &mut WritersMarks, wall| {
        let (holds, aged) = seen.look(&marks, by(wall), 0.0);
        (holds.map(Path::to_owned), aged.len())
    };
    fs::write(&marks[0], "").unwrap();
    touch(&marks[0], at(0.0));
    fs::write(&named, "").unwrap();
    touch(&named, at(0.0));
    std::os::unix::fs::symlink(&named, &marks[1]).unwrap();
    std::os::unix::fs::symlink(dir.path().join("nothing"), &marks[2]).unwrap();
    fs::write(&marks[3], "").unwrap();
    let now = SystemTime::now();
    assert_eq!(
        held(&mut WritersMarks::default(), now),
        (Some(marks[1].clone()), 1),
        "a link just laid to a file touched long ago is the hold, and the mark before it, \
         too old, is the one said"
    );
    // The link laid long ago, and what it names touched just now.
    laid(&marks[1], at(0.0));
    touch(&named, now);
    assert_eq!(
        held(&mut WritersMarks::default(), now),
        (Some(marks[2].clone()), 2),
        "a link laid long ago held by a touch of what it names, or one just laid that \
         names nothing didn't"
    );
    laid(&marks[2], at(0.0));
    assert_eq!(
        held(&mut WritersMarks::default(), now),
        (Some(marks[3].clone()), 3),
        "a link that names nothing, laid long ago, still held"
    );
}

#[test]
fn a_mark_too_old_is_said_by_its_file_its_age_and_what_its_age_counts_from() {
    let mark = Path::new("/run/holds/build");
    let aged = |age, by_its_file| Aged {
        mark,
        age,
        by_its_file,
    };
    assert_eq!(
        says(&aged(5.0 * 3600.0, true)),
        "disk-guard: /run/holds/build was last touched 5.0 hours ago, counting no time \
         the guard knows the machine slept, and a mark holds for 4 hours, so it holds \
         nothing until it is touched again"
    );
    assert_eq!(
        says(&aged(4.5 * 3600.0, false)),
        "disk-guard: /run/holds/build has stood 4.5 hours since the guard first saw it, \
         its file's time being ahead of the clock's as the guard found it, counting no \
         time the guard knows the machine slept, and a mark holds for 4 hours, so it \
         holds nothing until it is touched again"
    );
}

// A pass looks with what its step had seen of the marks: a mark
// the guard found four hours of its own time ago holds no pass,
// where one that looked afresh would count it from its own first
// look and give way to it. What the pass finds too old stays the
// step's to say.
#[test]
fn a_pass_finds_no_hold_in_a_mark_its_step_had_seen_grow_too_old() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("mark")];
    fs::write(&marks[0], "").unwrap();
    let now = SystemTime::now();
    let mut seen = WritersMarks::default();
    seen.look(&marks, by(now), 0.0);
    let began = LONGEST + 60.0;
    let afresh = looking(&marks, None, &Looked::default(), began);
    assert_eq!(
        afresh.held(),
        Some(Way::Mark(marks[0].clone())),
        "a pass that had seen nothing of a mark just laid found no hold"
    );
    let mut looked = having(seen, Call::default());
    let looks = looking(&marks, None, &looked, began);
    assert_eq!(
        looks.held(),
        None,
        "a pass gave way to a mark its step had seen stand past four hours"
    );
    let (_, aged) = looked.marks.look(&marks, by(now), began);
    assert_eq!(
        aged.len(),
        1,
        "a pass's look took the line its step says of a mark too old"
    );
    // One touched five hours ago holds none either way.
    touch(&marks[0], now - Duration::from_hours(5));
    let afresh = looking(&marks, None, &Looked::default(), 0.0);
    assert_eq!(afresh.held(), None, "a pass found a hold in a mark too old");
}

// A step heeds holds as it begins, so a pass under way was the one
// thing a hold begun since still found at work.
#[test]
fn a_pass_finds_a_mark_made_since_it_began_by_the_mark_s_file() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("first"), dir.path().join("second")];
    let looks = looking(&marks, None, &Looked::default(), 0.0);
    assert_eq!(
        looks.held(),
        None,
        "a pass found a hold where no mark stood"
    );
    fs::write(&marks[1], "").unwrap();
    assert_eq!(
        looks.held(),
        Some(Way::Mark(marks[1].clone())),
        "a pass didn't find the mark made since it began"
    );
    // Of two that hold, the hold is the first the guard was told of.
    fs::write(&marks[0], "").unwrap();
    assert_eq!(
        looks.held(),
        Some(Way::Mark(marks[0].clone())),
        "a pass under two marks named the second"
    );
    fs::remove_file(&marks[0]).unwrap();
    fs::remove_file(&marks[1]).unwrap();
    assert_eq!(looks.held(), None, "a pass found a mark since taken down");
}

// A file the machine names for its lock holds a pass as a mark does,
// for as long as another holds it locked: a run of work begun under a
// pass is as much to give way to as a mark laid under it.
#[cfg(target_os = "linux")]
#[test]
fn a_pass_finds_a_file_locked_since_it_began_by_the_file_and_a_mark_before_it() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let (mark, file) = (dir.path().join("mark"), dir.path().join("run"));
    let listing = dir.path().join("locks");
    fs::write(&file, "").unwrap();
    fs::write(&listing, "").unwrap();
    let looks = looking(std::slice::from_ref(&mark), None, &Looked::default(), 0.0)
        .heeding(std::slice::from_ref(&file), listing.clone());
    assert_eq!(looks.held(), None, "a file nobody holds locked held a pass");
    let found = fs::metadata(&file).unwrap();
    let (major, minor) = (
        rustix::fs::major(found.dev()),
        rustix::fs::minor(found.dev()),
    );
    let held = format!(
        "1: FLOCK  ADVISORY  WRITE 4242 {major:02x}:{minor:02x}:{} 0 EOF\n",
        found.ino()
    );
    fs::write(&listing, held).unwrap();
    assert_eq!(
        looks.held(),
        Some(Way::Mark(file.clone())),
        "a pass didn't find the file locked since it began"
    );
    fs::write(&mark, "").unwrap();
    assert_eq!(
        looks.held(),
        Some(Way::Mark(mark.clone())),
        "a pass under a mark and a lock named the lock"
    );
    fs::remove_file(&mark).unwrap();
    fs::remove_file(&listing).unwrap();
    assert_eq!(
        looks.held(),
        None,
        "a list of locks that won't read held a pass"
    );
}

#[test]
fn a_pass_finds_a_call_begun_since_it_began_by_the_account_s_file() {
    let dir = tempfile::tempdir().unwrap();
    let account = dir.path().join("1000");
    fs::create_dir(&account).unwrap();
    let file = account.join("calls-heard");
    let looks = looking(&[], Some(dir.path()), &Looked::default(), 0.0);
    assert_eq!(looks.held(), None, "a pass found a call no account said");
    fs::write(&file, "off\n").unwrap();
    assert_eq!(
        looks.held(),
        None,
        "a pass found a call its account says is off"
    );
    fs::write(&file, "on\n").unwrap();
    assert_eq!(
        looks.held(),
        Some(Way::Call(file.clone())),
        "a pass didn't find the call begun since it began, as a call"
    );
}

// A mark is somebody's word that writers work, and a call is only
// what an account's file says: where both stand, the pass names
// the mark, and its reader says a writers' hold and not a call.
#[test]
fn a_pass_under_a_mark_and_a_call_names_the_mark() {
    let dir = tempfile::tempdir().unwrap();
    let account = dir.path().join("1000");
    fs::create_dir(&account).unwrap();
    let marks = [dir.path().join("mark")];
    let looks = looking(&marks, Some(dir.path()), &Looked::default(), 0.0);
    fs::write(account.join("calls-heard"), "on\n").unwrap();
    assert_eq!(
        looks.held(),
        Some(Way::Call(account.join("calls-heard"))),
        "a pass under a call alone didn't name it"
    );
    fs::write(&marks[0], "").unwrap();
    assert_eq!(
        looks.held(),
        Some(Way::Mark(marks[0].clone())),
        "a pass under a mark and a call named the call"
    );
}

// A call gone on past the longest one holds anything keeps no pass
// from starting, so a pass under way gives it no way either, though
// its account's file still says it is on.
#[test]
fn a_pass_finds_no_hold_in_a_call_gone_on_past_what_a_call_holds() {
    let dir = tempfile::tempdir().unwrap();
    let account = dir.path().join("1000");
    fs::create_dir(&account).unwrap();
    let file = account.join("calls-heard");
    fs::write(&file, "on\n").unwrap();
    let mut call = Call::default();
    call.look(&heard(dir.path(), SystemTime::now()), 0.0);
    let known = having(WritersMarks::default(), call);
    let looks = looking(&[], Some(dir.path()), &known, LONGEST - 60.0);
    assert_eq!(
        looks.held(),
        Some(Way::Call(file.clone())),
        "a pass didn't find a call that still holds"
    );
    let looks = looking(&[], Some(dir.path()), &known, LONGEST + 60.0);
    assert_eq!(
        looks.held(),
        None,
        "a pass found a hold in a call gone on past what a call holds"
    );
}

// A pass that asks nobody of calls, as a guard told of no accounts'
// folders does, finds none whatever a folder says.
#[test]
fn a_pass_told_of_no_accounts_folders_finds_no_call() {
    let dir = tempfile::tempdir().unwrap();
    let account = dir.path().join("1000");
    fs::create_dir(&account).unwrap();
    fs::write(account.join("calls-heard"), "on\n").unwrap();
    let looks = looking(&[], None, &Looked::default(), 0.0);
    assert_eq!(
        looks.held(),
        None,
        "a pass found a call it was told to ask nobody of"
    );
}

/// The record of a machine `up` seconds awake at `slept`, when it went
/// to sleep, and awake again for five seconds at `looked`, on one boot.
fn asleep_between(up: f64, slept: SystemTime, looked: SystemTime) -> Awake {
    let wall = |at: SystemTime| at.duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    let mut awake = Awake::default();
    for (at, monotonic, suspended) in [
        (wall(slept), up, 0.0),
        (wall(looked), up + 5.0, wall(looked) - wall(slept) - 5.0),
    ] {
        awake.observe(&Tick {
            wall: at,
            monotonic,
            suspended,
            boot: "one".to_owned(),
        });
    }
    awake
}

// A mark's age was read off the clock as the guard found it, the
// night's sleep and all: a holder that laid its mark as the lid
// closed, and slept the night as its machine did, lost its hold on
// waking, and so did every holder whose guard was started again
// after a sleep. A mark is as old as the machine was awake for since
// its file's time, by the guard's record, which a guard started
// again reads as the one before it left it.
#[test]
fn a_mark_found_after_a_sleep_is_no_older_for_the_sleep() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("mark")];
    let mark = marks[0].as_path();
    fs::write(mark, "").unwrap();
    // Laid a minute before a night of eight hours asleep.
    touch(mark, at(-60.0));
    let woke = at(8.0 * 3600.0);
    let awake = asleep_between(1000.0, at(0.0), woke);
    let mut seen = WritersMarks::default();
    assert_eq!(
        seen.look(&marks, slept(&awake, woke), 1005.0),
        (Some(mark), Vec::new()),
        "a mark laid a minute before a night asleep held nothing to the first look after it"
    );
    // Its holder's touch is found dated ten seconds before the sleep.
    touch(mark, at(-10.0));
    assert_eq!(
        seen.look(&marks, slept(&awake, woke), 1006.0),
        (Some(mark), Vec::new()),
        "a mark found touched after a night asleep held nothing"
    );
    // Fifteen seconds old as it was found: ten awake before the sleep
    // and five since.
    let last = 1006.0 + LONGEST - 15.0;
    assert_eq!(
        seen.look(&marks, slept(&awake, woke), last),
        (Some(mark), Vec::new()),
        "a mark touched ten seconds before a sleep and found five after it had aged more"
    );
    let aged = |age| Aged {
        mark,
        age,
        by_its_file: true,
    };
    assert_eq!(
        seen.look(&marks, slept(&awake, woke), last + 1.0),
        (None, vec![aged(LONGEST + 1.0)]),
        "a mark four hours and a second of the machine's awake time old still held"
    );
    // A guard with no record of the night counts all of it.
    assert_eq!(
        WritersMarks::default().look(&marks, by(woke), 1005.0),
        (None, vec![aged(8.0 * 3600.0 + 10.0)]),
        "a guard with no record of when its machine slept took a night off a mark's age"
    );
}

// A live holder touches its mark while it still holds, which is all
// a mark asks of one at work for longer: the touch renews it. And a
// mark that holds, given a time too old to, is said so as any found
// too old is: only one said already is said no more.
#[test]
fn a_touch_renews_a_mark_that_holds_and_one_to_a_time_too_old_is_said() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("mark")];
    let mark = marks[0].as_path();
    fs::write(mark, "").unwrap();
    touch(mark, at(0.0));
    let mut seen = WritersMarks::default();
    seen.look(&marks, by(at(60.0)), 500.0);
    // Three hours on its holder touches it, ten seconds before a look.
    let touched = 3.0 * 3600.0;
    touch(mark, at(touched));
    assert_eq!(
        seen.look(&marks, by(at(touched + 10.0)), 500.0 + touched),
        (Some(mark), Vec::new()),
        "a mark that holds, touched, held nothing"
    );
    let last = 500.0 + touched + LONGEST - 10.0;
    assert_eq!(
        seen.look(&marks, by(at(0.0)), last),
        (Some(mark), Vec::new()),
        "a touch of a mark that still held renewed nothing: it held four hours from when \
         it was first laid, and no longer"
    );
    // Given a time too old while it holds, by whoever set it.
    touch(mark, at(30.0));
    let aged = Aged {
        mark,
        age: LONGEST + 2.0,
        by_its_file: true,
    };
    assert_eq!(
        seen.look(&marks, by(at(LONGEST + 32.0)), last + 1.0),
        (None, vec![aged]),
        "a mark that held, given a time too old to, still held or was never said too old"
    );
}

// A holder that lays its mark by moving a file it prepared into place
// puts another file where a dead holder's mark stood, and its time may
// be as old: the guard saw only a time change to one too old, took it
// for the dead holder's mark set back by nobody, and said nothing of a
// hold that never took.
#[test]
fn another_file_put_where_a_mark_said_too_old_stood_is_said_again() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("mark")];
    let mark = marks[0].as_path();
    fs::write(mark, "").unwrap();
    touch(mark, at(0.0));
    let aged = |age| Aged {
        mark,
        age,
        by_its_file: true,
    };
    let mut seen = WritersMarks::default();
    let looked = at(LONGEST + 60.0);
    assert_eq!(
        seen.look(&marks, by(looked), 0.0),
        (None, vec![aged(LONGEST + 60.0)]),
        "a mark too old wasn't said so"
    );
    let prepared = dir.path().join("prepared");
    fs::write(&prepared, "").unwrap();
    touch(&prepared, at(30.0));
    fs::rename(&prepared, mark).unwrap();
    assert_eq!(
        seen.look(&marks, by(looked), 1.0),
        (None, vec![aged(LONGEST + 30.0)]),
        "another file moved over a mark said too old, itself too old, wasn't said"
    );
    assert_eq!(
        seen.look(&marks, by(looked), 2.0),
        (None, Vec::new()),
        "the file moved over a mark was said too old twice"
    );
}

// Only a mark that isn't there is forgotten. One whose folder won't
// read for a look was forgotten with it, so a mark said too old was
// said again each time its folder came back, and one dated ahead of
// the clock held four hours anew from each.
#[test]
fn a_mark_that_won_t_read_is_as_old_as_it_was_once_it_reads_again() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("holds");
    fs::create_dir(&folder).unwrap();
    let marks = [folder.join("old"), folder.join("ahead")];
    for mark in &marks {
        fs::write(mark, "").unwrap();
    }
    touch(&marks[0], at(0.0));
    touch(&marks[1], at(10.0 * LONGEST));
    let mut seen = WritersMarks::default();
    let looked = by(at(LONGEST + 60.0));
    let (holds, aged) = seen.look(&marks, looked, 0.0);
    assert_eq!(
        (holds, aged.len()),
        (Some(marks[1].as_path()), 1),
        "of a mark too old and one dated ahead of the clock, the second didn't hold or the \
         first wasn't said"
    );
    // A file stands where their folder did, so neither reads.
    let aside = dir.path().join("aside");
    fs::rename(&folder, &aside).unwrap();
    fs::write(&folder, "").unwrap();
    assert_eq!(
        seen.look(&marks, looked, LONGEST),
        (None, Vec::new()),
        "a mark that wouldn't read held, or was said"
    );
    // Its holder believes it holds: the log is told once that it
    // doesn't, and why.
    let wont = |mark: &Path| {
        format!(
            "{}disk-guard: the writers' mark {} won't read (Not a directory (os error 20)), \
             so it holds nothing until it does",
            crate::WARNING_LEVEL,
            mark.display()
        )
    };
    let both = vec![wont(&marks[1]), wont(&marks[0])];
    let (untold, again) = (seen.unread_untold(), seen.unread_untold());
    assert_eq!(
        (untold, again),
        (both.clone(), Vec::new()),
        "marks that wouldn't read weren't each told of once, with why"
    );
    fs::remove_file(&folder).unwrap();
    fs::rename(&aside, &folder).unwrap();
    let (holds, aged) = seen.look(&marks, looked, LONGEST + 1.0);
    assert_eq!(
        (holds, aged.len()),
        (None, 1),
        "a mark dated ahead of the clock held anew once its folder read again, or wasn't \
         said too old; or the mark said too old before was said again"
    );
    assert_eq!(
        aged[0].mark, marks[1],
        "the mark said wasn't the one dated ahead"
    );
    // One that won't read anew, having read since, is told of anew,
    // and so is one that was gone since: an outage ends with either.
    fs::remove_file(&marks[1]).unwrap();
    for (now, told) in [(2.0, &both), (4.0, &both)] {
        fs::rename(&folder, &aside).unwrap();
        fs::write(&folder, "").unwrap();
        seen.look(&marks, looked, LONGEST + now);
        assert_eq!(
            &seen.unread_untold(),
            told,
            "marks that wouldn't read anew, one having read since and one gone since, \
             weren't each told of anew"
        );
        fs::remove_file(&folder).unwrap();
        fs::rename(&aside, &folder).unwrap();
        seen.look(&marks, looked, LONGEST + now + 1.0);
        assert_eq!(
            seen.unread_untold(),
            Vec::<String>::new(),
            "a mark that reads, or one that isn't there, was told of as not reading"
        );
    }
}

// No holder lives through a boot, and the record of when the machine
// was awake counts one off as it counts one asleep. Aged by the
// record alone, a mark its dead holder left a minute before the
// machine went off for two days was a minute old to the boot that
// found it, and held four hours of it.
#[test]
fn a_mark_from_before_the_machine_s_boot_is_as_old_as_the_clock_says() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("mark")];
    let mark = marks[0].as_path();
    fs::write(mark, "").unwrap();
    touch(mark, at(-60.0));
    let days = 2.0 * 86_400.0;
    let wall = |at: SystemTime| at.duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    let mut awake = Awake::default();
    for (at, monotonic, boot) in [(at(0.0), 1000.0, "one"), (at(days), 65.0, "two")] {
        awake.observe(&Tick {
            wall: wall(at),
            monotonic,
            suspended: 0.0,
            boot: boot.to_owned(),
        });
    }
    let aged = Aged {
        mark,
        age: days + 60.0,
        by_its_file: true,
    };
    assert_eq!(
        WritersMarks::default().look(&marks, slept(&awake, at(days)), 65.0),
        (None, vec![aged]),
        "a mark touched a minute before two days off held the boot after them, or wasn't \
         said as old as the clock says"
    );
    // One touched since the boot is as old as the machine was awake.
    touch(mark, at(days - 5.0));
    assert_eq!(
        WritersMarks::default().look(&marks, slept(&awake, at(days)), 65.0),
        (Some(mark), Vec::new()),
        "a mark touched since the boot held nothing"
    );
}

// A pass looks with the guard's record of when the machine was awake,
// as its step does: a mark laid as the lid closed holds a pass begun
// on waking.
#[test]
fn a_pass_finds_a_hold_in_a_mark_laid_before_a_sleep() {
    let dir = tempfile::tempdir().unwrap();
    let marks = [dir.path().join("mark")];
    fs::write(&marks[0], "").unwrap();
    let now = SystemTime::now();
    let night = Duration::from_hours(5);
    touch(&marks[0], now - night - Duration::from_secs(20));
    let awake = asleep_between(1000.0, now - night - Duration::from_secs(10), now);
    let looks = Looks::new(&marks, None, (&Looked::default(), &awake), 1005.0);
    assert_eq!(
        looks.held(),
        Some(Way::Mark(marks[0].clone())),
        "a pass found no hold in a mark laid ten seconds before five hours asleep"
    );
}
