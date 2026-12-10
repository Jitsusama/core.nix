//! When a count may go, and when what one kept of a disk is let go: its
//! hours, the writers' hold, most of a day since the last, a declaration
//! told from the one before, and thirty days with no count.

use disk_guard::counting::{KEPT_FOR, due, fingerprint, let_go, let_go_where, may_go};
use disk_guard::hours::Hours;
use std::fs;
use std::time::Duration;

/// How long a case asks again for what another case's process may
/// hold for an instant: far longer than any holds it.
const PATIENCE: Duration = Duration::from_secs(10);

#[test]
fn the_runs_of_a_disk_not_counted_for_thirty_days_are_let_go_unless_one_counts_it() {
    let dir = tempfile::tempdir().unwrap();
    let now = std::time::SystemTime::now();
    let folder = |name: &str| dir.path().join(name);
    for (name, noted) in [
        ("ours", Some(KEPT_FOR)),
        ("gone", Some(KEPT_FOR)),
        ("counting", Some(KEPT_FOR)),
        ("counted", Some(KEPT_FOR / 2)),
        ("first", None),
    ] {
        fs::create_dir(folder(name)).unwrap();
        fs::write(folder(name).join("lock"), "").unwrap();
        fs::write(folder(name).join("5.0.runs"), "").unwrap();
        if let Some(ago) = noted {
            // Kept as a count keeps it, which leaves the folder a save
            // writes through beside it, here with what a guard stopped
            // as it saved left there.
            let note = folder(name).join("read.json");
            disk_guard::state::save_unflushed(&note, &0).unwrap();
            fs::write(folder(name).join(".writing/read.json.1.new"), "").unwrap();
            let note = fs::File::options().write(true).open(note).unwrap();
            note.set_modified(now - ago).unwrap();
        }
    }
    let held = fs::File::open(folder("counting").join("lock")).unwrap();
    rustix::fs::flock(&held, rustix::fs::FlockOperation::LockExclusive).unwrap();
    let_go(dir.path(), &folder("ours"), now);
    let stand = ["ours", "gone", "counting", "counted", "first"]
        .map(|name| folder(name).join("5.0.runs").exists());
    assert_eq!(
        stand,
        [true, false, true, true, true],
        "only the one counted thirty days ago that nothing counts now"
    );
    let left: Vec<_> = fs::read_dir(folder("gone"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(
        left,
        ["lock"],
        "but for its lock, which a count of it beginning now would ask for"
    );
}

#[test]
fn what_wont_go_of_a_disk_let_go_keeps_its_note_and_is_tried_again() {
    use std::os::unix::fs::PermissionsExt;
    // SAFETY: geteuid only reads the process's own credentials.
    let as_root = unsafe { libc::geteuid() } == 0;
    let dir = tempfile::tempdir().unwrap();
    let now = std::time::SystemTime::now();
    let gone = dir.path().join("gone");
    fs::create_dir(&gone).unwrap();
    fs::write(gone.join("lock"), "").unwrap();
    fs::write(gone.join("5.0.runs"), "").unwrap();
    // A folder nothing can be removed from, with something in it.
    let stuck = gone.join("stuck");
    fs::create_dir(&stuck).unwrap();
    fs::write(stuck.join("left"), "").unwrap();
    let mode = |mode| fs::set_permissions(&stuck, fs::Permissions::from_mode(mode)).unwrap();
    mode(0o500);
    let note = gone.join("read.json");
    fs::write(&note, "{}").unwrap();
    let old = fs::File::options().write(true).open(&note).unwrap();
    old.set_modified(now - KEPT_FOR).unwrap();
    let_go(dir.path(), &dir.path().join("ours"), now);
    assert!(!gone.join("5.0.runs").exists(), "what could go went");
    // Root removes whatever a mode says, so for root all of it went,
    // the folder with it.
    assert_eq!(
        note.exists(),
        !as_root,
        "the note stays while something else does"
    );
    if as_root {
        return;
    }
    mode(0o700);
    let left = || -> Vec<_> {
        let all = fs::read_dir(&gone).unwrap();
        all.map(|entry| entry.unwrap().file_name()).collect()
    };
    // Asked until it goes: a lock let go is still held for a moment by
    // any process another case began in that instant, until it runs
    // its command, and a look that finds it held leaves the folder.
    let began = test_pace::Timed::start();
    while left() != ["lock"] {
        assert!(began.within(PATIENCE), "{}", began.said(PATIENCE));
        let_go(dir.path(), &dir.path().join("ours"), now);
    }
}

#[test]
fn a_disk_counted_between_the_look_and_the_lock_is_no_longer_one_to_let_go() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone");
    fs::create_dir(&gone).unwrap();
    for name in ["lock", "5.0.runs", "read.json"] {
        fs::write(gone.join(name), "").unwrap();
    }
    // Old as it is met, and counted afresh by the time its lock is
    // held: the second asking says so.
    let asked = std::cell::Cell::new(0);
    let old_at_first = |folder: &std::path::Path| {
        assert_eq!(folder, gone, "asked of the disk's own folder");
        asked.set(asked.get() + 1);
        asked.get() == 1
    };
    let_go_where(dir.path(), &dir.path().join("ours"), &old_at_first);
    assert_eq!(asked.get(), 2, "asked again once the lock is held");
    assert!(gone.join("5.0.runs").exists(), "its fresh runs stay");
    assert!(gone.join("read.json").exists(), "and its fresh note");
    // Asked until it goes, as the case before this one is and for its
    // reason: a lock just let go may be held for a moment yet.
    let began = test_pace::Timed::start();
    while gone.join("5.0.runs").exists() {
        assert!(began.within(PATIENCE), "{}", began.said(PATIENCE));
        let_go_where(dir.path(), &dir.path().join("ours"), &|_| true);
    }
}

#[test]
fn a_count_goes_only_in_its_hours_with_no_hold_and_most_of_a_day_after_the_last() {
    // Local time is the test's own, so the hours are given as all or none.
    let always = Hours::parse("00:00-23:59").unwrap();
    let noon = 1_796_817_600.0;
    assert!(may_go(None, noon, false), "with no hours, at any");
    assert!(may_go(Some(&always), noon, false), "and within them");
    assert!(!may_go(None, noon, true), "never while writers are held");
    // Whatever the test's own time, noon there falls in one half of the day.
    let (morning, evening) = ("00:00-12:00", "12:00-00:00");
    let halves = [morning, evening].map(|half| Hours::parse(half).unwrap());
    let goes = halves.map(|half| may_go(Some(&half), noon, false));
    assert_ne!(goes[0], goes[1], "outside its hours it waits");
    assert!(due(None, noon), "a disk never counted is due");
    let ahead = due(Some(noon + 3600.0), noon);
    assert!(ahead, "as is one a clock that ran ahead says was counted");
    assert!(!due(Some(noon - 19.0 * 3600.0), noon), "not twice a night");
    assert!(due(Some(noon - 20.0 * 3600.0), noon), "but each night");
    assert_ne!(
        fingerprint("[\"\", \"home\"]"),
        fingerprint("[\"\", \"home\", \"trees\"]"),
        "a declaration changed is told from the one before"
    );
    assert_eq!(fingerprint(""), 0xcbf2_9ce4_8422_2325, "FNV-1a's start");
}
