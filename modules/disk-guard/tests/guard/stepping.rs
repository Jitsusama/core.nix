//! How long a guard waits between its steps: an account's eases on
//! disks far from their first band, and is back at once where one
//! isn't or falls.

use crate::daemon::blank;
use crate::serve::{Fake, short_of_room};
use disk_guard::band::Band;
use disk_guard::config::Bands;
use disk_guard::daemon::{FilesystemStatus, Moment, Passing, Status, Unmeasured};
use disk_guard::serve::steps;
use disk_guard::stepping::{EASED_EVERY, Eases, Paces, STEP_EVERY};
use disk_guard::units::Size;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;

/// Bands whose first starts at a quarter of the disk free.
fn bands() -> Bands {
    Bands {
        filling: Size::Percent(25.0),
        nearly_full: Size::Percent(10.0),
        critically_full: Size::Percent(4.0),
        target: Size::Percent(35.0),
    }
}

/// A healthy disk of a thousand bytes at `path` with `free` of them
/// free, as a status says one a step measured.
fn disk(path: &str, free: u64) -> FilesystemStatus {
    FilesystemStatus {
        waiting: false,
        held: false,
        unmeasured: None,
        read: Moment::default(),
        path: PathBuf::from(path),
        band: Band::Healthy,
        free,
        total: 1000,
        size: 1000,
        used: 1000 - free,
        forecast: None,
        fill_per_hour: None,
        full_at: None,
        nix_floor: None,
        floor_at: None,
        says: String::new(),
        exhausted: false,
    }
}

/// The status a step left that read `disks`.
fn read(disks: Vec<FilesystemStatus>) -> Status {
    Status {
        filesystems: disks,
        ..blank(1.0)
    }
}

/// How long `pace` waits after each of the steps that read the one
/// disk with each of `free` free, in seconds.
fn waits(pace: &mut impl Paces, free: &[u64]) -> Vec<u64> {
    let after = |free: &u64| pace.after(Some(&read(vec![disk("/", *free)])));
    free.iter().map(after).map(|wait| wait.as_secs()).collect()
}

#[test]
fn a_guard_eases_only_on_a_disk_a_tenth_clear_of_its_first_band_that_isnt_falling() {
    // The first band starts at 250 free, so a tenth clear of it is 350,
    // and a hundredth of the disk is 10.
    let mut pace = Eases::when(true, &bands());
    assert_eq!(
        waits(
            &mut pace,
            &[500, 500, 491, 481, 481, 349, 349, 350, 350, 360]
        ),
        [5, 15, 15, 5, 15, 5, 5, 15, 15, 15],
        "a guard eased after the first read of a disk, or didn't after one a tenth \
         clear and steady, or eased after one a hundredth of the disk down on the \
         read before, or after one nearer its first band than a tenth of the disk"
    );
    assert_eq!(
        (STEP_EVERY, EASED_EVERY),
        (Duration::from_secs(5), Duration::from_secs(15)),
        "the step a guard keeps and the longest it eases to"
    );
}

#[test]
fn a_guard_doesnt_ease_through_a_pass_an_unmeasured_disk_a_band_or_a_failed_step() {
    let far = || read(vec![disk("/", 900)]);
    let mut pace = Eases::when(true, &bands());
    let mut after = |status: Option<&Status>| pace.after(status).as_secs();
    let passing = Status {
        passing: Some(Passing {
            since: 1.0,
            path: PathBuf::from("/"),
            band: Band::Healthy,
            why: "upkeep".to_owned(),
        }),
        ..far()
    };
    let unmeasured = read(vec![FilesystemStatus {
        unmeasured: Some(Unmeasured {
            since: 1.0,
            why: "it wouldn't read".to_owned(),
            aside: None,
            began: Moment::default(),
            last: Moment::default(),
        }),
        ..disk("/", 900)
    }]);
    // As a disk short of room for its metadata is, whatever is free.
    let banded = read(vec![FilesystemStatus {
        band: Band::CriticallyFull,
        ..disk("/", 900)
    }]);
    let said = [
        after(Some(&far())),
        after(Some(&far())),
        after(Some(&passing)),
        after(Some(&far())),
        after(Some(&unmeasured)),
        after(Some(&far())),
        after(Some(&banded)),
        after(Some(&far())),
        after(Some(&blank(1.0))),
        after(Some(&far())),
        after(None),
        // A step that failed read nothing to fall from.
        after(Some(&far())),
        after(Some(&far())),
    ];
    assert_eq!(
        said,
        [5, 15, 5, 15, 5, 15, 5, 15, 5, 5, 5, 5, 15],
        "a guard eased while a pass ran, a disk couldn't be measured or was in a \
         band, it watched no disk or its step failed; or it didn't ease again after"
    );
}

#[test]
fn a_guard_eases_only_where_every_disk_it_watches_lets_it() {
    let mut pace = Eases::when(true, &bands());
    let mut after = |one: u64, other: u64| {
        let status = read(vec![disk("/", one), disk("/data", other)]);
        pace.after(Some(&status)).as_secs()
    };
    assert_eq!(
        [
            after(900, 900),
            after(900, 900),
            after(900, 880),
            after(880, 880),
            after(900, 300),
            after(900, 300),
        ],
        [5, 15, 5, 5, 5, 5],
        "a guard of two disks eased while one fell or lay near its band, or held \
         one disk's fall against the read of the other"
    );
}

#[test]
fn a_guard_told_never_to_ease_and_a_plain_wait_keep_their_step() {
    let mut never = Eases::when(false, &bands());
    let mut plain = Duration::from_secs(7);
    assert_eq!(
        (
            waits(&mut never, &[900, 900, 900]),
            waits(&mut plain, &[900, 900])
        ),
        (vec![5, 5, 5], vec![7, 7]),
        "the machine's guard eased, or a wait given as a length wasn't kept"
    );
}

// Through the loop itself, over a guard whose disk reads what the case
// says: a hundred megabytes, its bands all at half of it.
#[test]
fn the_loop_waits_as_its_pace_says_after_each_step_s_own_read() {
    let dir = tempfile::tempdir().unwrap();
    let (mut guard, free) = short_of_room(dir.path());
    free.store(90, Ordering::Relaxed);
    let half = Size::Percent(50.0);
    let bands = Bands {
        filling: half,
        nearly_full: half,
        critically_full: half,
        target: half,
    };
    let (mut waits, mut err) = (Vec::new(), Vec::new());
    steps(
        &mut guard,
        Eases::when(true, &bands),
        |wait: Duration| {
            waits.push(wait.as_secs());
            // What the step after this wait reads: two megabytes fewer
            // free after the third, and under sixty after the fifth.
            match waits.len() {
                3 => free.store(88, Ordering::Relaxed),
                5 => free.store(55, Ordering::Relaxed),
                _ => {}
            }
            waits.len() == 7
        },
        &mut Fake::default(),
        &mut err,
    );
    assert_eq!(
        waits,
        [5, 15, 15, 5, 15, 5, 5],
        "the loop didn't wait as an easing guard does after what each step read: {}",
        String::from_utf8_lossy(&err)
    );
}

// A step that fails leaves the status of the one before it, which
// read a disk far from its band: the wait after it is the guard's
// five seconds all the same.
#[test]
fn the_loop_keeps_its_step_after_one_that_failed_whatever_the_one_before_read() {
    let dir = tempfile::tempdir().unwrap();
    let (mut guard, free) = short_of_room(dir.path());
    free.store(90, Ordering::Relaxed);
    let status = dir.path().join("status.json");
    let half = Size::Percent(50.0);
    let bands = Bands {
        filling: half,
        nearly_full: half,
        critically_full: half,
        target: half,
    };
    let (mut waits, mut err) = (Vec::new(), Vec::new());
    steps(
        &mut guard,
        Eases::when(true, &bands),
        |wait: Duration| {
            waits.push(wait.as_secs());
            // The third step measures a band, so it writes its status,
            // whose place is a directory by then.
            if waits.len() == 2 {
                free.store(10, Ordering::Relaxed);
                fs::remove_file(&status).unwrap();
                fs::create_dir_all(status.join("x")).unwrap();
            }
            waits.len() == 3
        },
        &mut Fake::default(),
        &mut err,
    );
    let said = String::from_utf8(err).unwrap();
    assert_eq!(
        (waits, said.lines().count()),
        (vec![5, 15, 5], 2),
        "the loop eased after a step that failed, by the read of the step before, \
         or the third step didn't fail: {said}"
    );
}
