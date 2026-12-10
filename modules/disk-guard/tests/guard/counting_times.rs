//! When a count may go, and when what one kept of a disk is let go: its
//! hours, the writers' hold, most of a day since the last, a declaration
//! told from the one before, and thirty days with no count.

use disk_guard::counting::{KEPT_FOR, due, fingerprint, let_go, may_go};
use disk_guard::hours::Hours;
use std::fs;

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
            let note = fs::File::create(folder(name).join("read.json")).unwrap();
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
