//! Which disks the guard watches, and for how long: a disk whose
//! folder can't be looked up stays watched, and one whose folder is
//! gone doesn't.

use crate::daemon::{CALM, Home, wall};
use crate::giving_way_steps::room;
use crate::surveying::after;
use crate::unmeasured::watching;
use std::fs;
use std::path::Path;
use std::sync::atomic::Ordering;

const SAYING: &str = "DISK_GUARD_TEST_WATCHING_SAYS";

/// Puts at `folder` a link to itself, which is there and leads
/// nowhere: looking it up fails, and not as a folder that is gone.
fn unfound(folder: &Path) {
    fs::remove_dir(folder).unwrap();
    std::os::unix::fs::symlink(folder, folder).unwrap();
}

/// What a status says of its disks: how many, and of the first its
/// free bytes and since when it is unmeasured.
fn told(status: &serde_json::Value) -> (Option<usize>, Option<u64>, Option<f64>) {
    let disk = &status["filesystems"][0];
    (
        status["filesystems"].as_array().map(Vec::len),
        disk["free"].as_u64(),
        disk["unmeasured"]["since"].as_f64(),
    )
}

// A failing device fails the lookup of a folder as readily as its
// measure, and the guard watched only the disks whose folders it
// could look up at the step: such a disk left the status with what
// was held of it, a step before its measure could fail and be said.
#[test]
fn a_disk_whose_folder_cant_be_looked_up_stays_in_the_status_as_last_measured() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    unfound(&home.root.join("scratch"));
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        told(&home.status()),
        (Some(1), Some(room(10).free), Some(start + 5.0)),
        "a disk whose folder couldn't be looked up, and whose measure failed, isn't \
         held as last measured: {}",
        home.status()
    );
}

// Its measure mostly reads still, as it asks the mount and not the
// folder: the disk is then measured as at any step, and keeps what
// was held of it.
#[test]
fn a_disk_whose_folder_cant_be_looked_up_is_measured_as_before() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    unfound(&home.root.join("scratch"));
    free.store(12, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        told(&home.status()),
        (Some(1), Some(room(12).free), None),
        "a disk whose folder couldn't be looked up isn't watched and measured as it \
         was: {}",
        home.status()
    );
}

// A folder that isn't there, or is no folder, lies on no disk, and a
// disk with no folder left on it is watched no longer: held like one
// that can't be looked up, a disk taken away would stay for good.
#[test]
fn a_disk_whose_folder_is_gone_is_watched_no_longer() {
    let gone = |leave: fn(&Path)| {
        let (home, start) = (Home::new(), wall());
        let (mut guard, _) = watching(&home);
        guard.step(&after(start, 0.0), &CALM).unwrap();
        let before = told(&home.status()).0;
        leave(&home.root.join("scratch"));
        guard.step(&after(start, 5.0), &CALM).unwrap();
        (before, told(&home.status()).0)
    };
    let removed = gone(|folder| fs::remove_dir(folder).unwrap());
    let a_file = gone(|folder| {
        fs::remove_dir(folder).unwrap();
        fs::write(folder, "").unwrap();
    });
    assert_eq!(
        (removed, a_file),
        ((Some(1), Some(0)), (Some(1), Some(0))),
        "a disk wasn't watched, or is watched still though its one folder was removed, \
         or became a file"
    );
}

// What lies on a disk is remembered folder by folder: with one gone
// and the other not to be looked up, the disk is held by the second,
// whichever the guard came to first.
#[test]
fn a_disk_is_held_by_any_folder_on_it_that_cant_be_looked_up() {
    let (home, start) = (Home::new(), wall());
    fs::create_dir_all(home.root.join("Trash")).unwrap();
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    fs::remove_dir(home.root.join("scratch")).unwrap();
    unfound(&home.root.join("Trash"));
    free.store(12, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        told(&home.status()),
        (Some(1), Some(room(12).free), None),
        "a disk with one folder gone and another that can't be looked up isn't held \
         by the second: {}",
        home.status()
    );
}

// Held with a measure that reads, the disk looks as any other, so
// the journal is the one place that says its folder went unread:
// once as it begins, and once when it has been found for a minute.
#[test]
fn a_folder_that_cant_be_looked_up_is_said_as_it_begins_and_once_found_again() {
    const CASE: &str = "a_folder_that_cant_be_looked_up_is_said_as_it_begins_and_once_found_again";
    if std::env::var(SAYING).is_ok_and(|asked| asked == CASE) {
        let (home, start) = (Home::new(), wall());
        let (mut guard, _) = watching(&home);
        let scratch = home.root.join("scratch");
        guard.step(&after(start, 0.0), &CALM).unwrap();
        unfound(&scratch);
        guard.step(&after(start, 5.0), &CALM).unwrap();
        guard.step(&after(start, 10.0), &CALM).unwrap();
        fs::remove_file(&scratch).unwrap();
        fs::create_dir(&scratch).unwrap();
        for seconds in [15.0, 20.0, 80.0, 85.0] {
            guard.step(&after(start, seconds), &CALM).unwrap();
        }
        return;
    }
    let said = crate::quests_unread::said_in(&format!("watching::{CASE}"), SAYING, CASE);
    let warns = format!("{}disk-guard: looking up ", disk_guard::WARNING_LEVEL);
    let lines: Vec<_> = said
        .lines()
        .filter(|line| line.contains("looking up ") || line.contains(" looked up again: "))
        .map(|line| {
            (
                line.starts_with(&warns) && line.contains("/scratch: "),
                line.contains(" stays watched as the disk it lay on"),
                line.contains(" are looked up again: 2 steps went unread, the first at "),
            )
        })
        .collect();
    assert_eq!(
        lines,
        [(true, true, false), (false, false, true)],
        "the failing lookup isn't said once as a warning naming the folder, or its \
         end once with the steps it lasted: {said}"
    );
}
