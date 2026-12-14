//! Which disks the guard watches, and for how long: a disk whose
//! folder can't be looked up stays watched, and one whose folder is
//! gone doesn't.

use crate::daemon::{CALM, Home, wall};
use crate::giving_way_steps::room;
use crate::surveying::after;
use crate::unmeasured::watching;
use std::fs;
use std::path::Path;
use std::sync::Arc;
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
// was held of it. The measure here reads only a path it can look up,
// as the true one does.
#[test]
fn a_disk_whose_folder_cant_be_looked_up_is_measured_as_before() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    guard.measure_with(Arc::new(|at: &Path| fs::metadata(at).map(|_| room(12))));
    guard.step(&after(start, 0.0), &CALM).unwrap();
    unfound(&home.root.join("scratch"));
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
// disk with no folder left on it is watched no longer, held before
// or not: held like one that can't be looked up, a disk taken away
// would stay for good.
#[test]
fn a_disk_whose_folder_is_gone_is_watched_no_longer() {
    // How many disks the status holds at the start and after each
    // of `ways` the folder is left.
    let gone = |ways: &[fn(&Path)]| {
        let (home, start) = (Home::new(), wall());
        let (mut guard, _) = watching(&home);
        guard.step(&after(start, 0.0), &CALM).unwrap();
        let mut watched = vec![told(&home.status()).0];
        for (step, leave) in (1_u32..).zip(ways) {
            leave(&home.root.join("scratch"));
            let tick = after(start, f64::from(step) * 5.0);
            guard.step(&tick, &CALM).unwrap();
            watched.push(told(&home.status()).0);
        }
        watched
    };
    let removed = gone(&[|folder| fs::remove_dir(folder).unwrap()]);
    let a_file = gone(&[|folder| {
        fs::remove_dir(folder).unwrap();
        fs::write(folder, "").unwrap();
    }]);
    let held_first = gone(&[unfound, |folder| fs::remove_file(folder).unwrap()]);
    assert_eq!(
        (removed, a_file, held_first),
        (
            vec![Some(1), Some(0)],
            vec![Some(1), Some(0)],
            vec![Some(1), Some(1), Some(0)]
        ),
        "a disk wasn't watched, or is watched still though its one folder was removed, \
         became a file, or couldn't be looked up and then was removed"
    );
}

// What lies on a disk is remembered folder by folder: with one gone
// and the other not to be looked up, the disk is held by the second.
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

/// How a folder lies as a step comes.
#[derive(Clone, Copy)]
enum Lies {
    Found,
    Unfound,
    Gone,
}

/// What a guard's process says of its folders' lookups in the case
/// `named`, as it steps at each of `steps`, the seconds it comes at
/// and how `folder` lies then: each line by its kind, with the steps
/// it counts and no date. None in the process that does the stepping.
fn said_over(named: &str, folder: &str, steps: &[(f64, Lies)]) -> Option<Vec<String>> {
    if std::env::var(SAYING).is_ok_and(|asked| asked == named) {
        let (home, start) = (Home::new(), wall());
        let at = home.root.join(folder);
        fs::create_dir_all(&at).unwrap();
        let (mut guard, _) = watching(&home);
        let mut lay = Lies::Found;
        for &(seconds, lies) in steps {
            match lay {
                Lies::Found => fs::remove_dir(&at).unwrap(),
                Lies::Unfound => fs::remove_file(&at).unwrap(),
                Lies::Gone => {}
            }
            match lies {
                Lies::Found => fs::create_dir(&at).unwrap(),
                Lies::Unfound => std::os::unix::fs::symlink(&at, &at).unwrap(),
                Lies::Gone => {}
            }
            lay = lies;
            guard.step(&after(start, seconds), &CALM).unwrap();
        }
        return None;
    }
    let said = crate::quests_unread::said_in(&format!("watching::{named}"), SAYING, named);
    let warns = format!("{}disk-guard: looking up ", disk_guard::WARNING_LEVEL);
    let counted = |told: &str| told.split(", ").next().unwrap_or(told).to_owned();
    let kind = |line: &str| {
        if let Some((_, lasts)) = line.split_once(" stays watched as the disk it lay on") {
            let warned = line.starts_with(&warns) && line.contains(&format!("/{folder}: "));
            let lasts = lasts.split(" since ").next().unwrap_or(lasts);
            Some(format!("held{lasts}, warned {warned}"))
        } else if let Some((_, over)) = line.split_once(" are looked up again: ") {
            Some(format!("again: {}", counted(over)))
        } else {
            let (_, over) = line.split_once(" is watched no longer: ")?;
            let (_, over) = over.split_once("; ")?;
            Some(format!("gone: {}", counted(over)))
        }
    };
    Some(said.lines().filter_map(kind).collect())
}

// Held with a measure that reads, the disk looks as any other, so
// the journal is the one place that says its folder went unread:
// once as it begins, with a failure after a first read part of the
// same telling, and once when it has been found for a minute.
#[test]
fn a_folder_that_cant_be_looked_up_is_said_as_it_begins_and_once_found_a_minute() {
    use Lies::{Found, Unfound};
    let steps = [
        (0.0, Found),
        (5.0, Unfound),
        (10.0, Unfound),
        (15.0, Found),
        (20.0, Unfound),
        (25.0, Found),
        (30.0, Found),
        (90.0, Found),
        (95.0, Found),
    ];
    let Some(said) = said_over(
        "a_folder_that_cant_be_looked_up_is_said_as_it_begins_and_once_found_a_minute",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["held, warned true", "again: 3 steps went unread"],
        "the failing lookup isn't said once as a warning naming the folder, or its end \
         once, after a minute found, with every step it failed"
    );
}

// A lookup may fail for as long as its device does, and a line a day
// keeps that in a journal read by the day.
#[test]
fn a_folder_that_still_cant_be_looked_up_is_said_again_a_day_on() {
    use Lies::{Found, Unfound};
    let steps = [
        (0.0, Found),
        (5.0, Unfound),
        (10.0, Unfound),
        (86_410.0, Unfound),
        (86_415.0, Unfound),
    ];
    let Some(said) = said_over(
        "a_folder_that_still_cant_be_looked_up_is_said_again_a_day_on",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["held, warned true", "held, 3 steps, warned true"],
        "a lookup failing for a day wasn't said as it began and once more a day on, \
         with the steps it had failed"
    );
}

// The last said of a held disk is that it stays watched, so its going
// is said too, or the journal ends on a disk the status no longer has.
#[test]
fn a_held_disk_watched_no_longer_is_said_to_go() {
    use Lies::{Found, Gone, Unfound};
    let steps = [(0.0, Found), (5.0, Unfound), (10.0, Unfound), (15.0, Gone)];
    let Some(said) = said_over(
        "a_held_disk_watched_no_longer_is_said_to_go",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["held, warned true", "gone: 2 steps went unread"],
        "a disk held for a folder that then went wasn't said to be watched no longer, \
         with the steps its lookup had failed"
    );
}

// A disk mostly has several folders, and the one that fails comes
// after one that is found: the disk is watched either way, and what
// fails is still held to lie on it, and said.
#[test]
fn a_folder_that_cant_be_looked_up_on_a_disk_another_is_found_on_is_said() {
    use Lies::{Found, Unfound};
    let steps = [(0.0, Found), (5.0, Unfound), (10.0, Unfound)];
    let Some(said) = said_over(
        "a_folder_that_cant_be_looked_up_on_a_disk_another_is_found_on_is_said",
        "Trash",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["held, warned true"],
        "a folder that couldn't be looked up, on a disk watched for another, wasn't \
         said once as a warning naming it"
    );
}

// So with a disk whose measure failed still as its folder went: the
// last said of it was that it is held as last measured.
#[test]
fn a_disk_unmeasured_still_is_said_to_go() {
    const CASE: &str = "a_disk_unmeasured_still_is_said_to_go";
    if std::env::var(SAYING).is_ok_and(|asked| asked == CASE) {
        let (home, start) = (Home::new(), wall());
        let (mut guard, free) = watching(&home);
        guard.step(&after(start, 0.0), &CALM).unwrap();
        free.store(0, Ordering::Relaxed);
        guard.step(&after(start, 5.0), &CALM).unwrap();
        guard.step(&after(start, 10.0), &CALM).unwrap();
        fs::remove_dir(home.root.join("scratch")).unwrap();
        guard.step(&after(start, 15.0), &CALM).unwrap();
        return;
    }
    let said = crate::quests_unread::said_in(&format!("watching::{CASE}"), SAYING, CASE);
    let gone: Vec<_> = said
        .lines()
        .filter_map(|line| line.split_once(" is watched no longer, unmeasured still: "))
        .map(|(_, over)| over.split(", ").next().unwrap_or(over))
        .collect();
    assert_eq!(
        gone,
        ["2 steps went unread"],
        "a disk whose measure failed still as its folder went wasn't said once to be \
         watched no longer, with the steps it went unmeasured: {said}"
    );
}
