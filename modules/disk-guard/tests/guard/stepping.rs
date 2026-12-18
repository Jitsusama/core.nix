//! How long a guard waits between its steps: an account's eases on
//! disks far from their first band, and is back at once where one
//! isn't or falls, a hold stands or a step took long.

use crate::daemon::blank;
use crate::serve::{Fake, short_of_room};
use disk_guard::band::{Band, Space};
use disk_guard::config::Config;
use disk_guard::daemon::{FilesystemStatus, Guard, Moment, Places, Status, Unmeasured};
use disk_guard::serve::steps;
use disk_guard::stepping::{Eases, Waits};
use std::cell::Cell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

/// The config of the guard of `scope`, its first band and its target
/// at the share `filling` of a disk free and the rest as `more` says.
fn config(scope: &str, filling: &str, more: &str) -> Config {
    Config::parse(&format!(
        r#"{{ "version": 1, "scope": "{scope}", {more}
             "bands": {{ "filling": "{filling}", "nearly_full": "10%",
                        "critically_full": "4%", "target": "{filling}" }} }}"#
    ))
    .unwrap()
}

/// A clock a case moves, and what waits as the guard `config` is for
/// does, told the time by it.
fn timed(config: &Config) -> (Eases, Rc<Cell<Duration>>) {
    let now = Rc::new(Cell::new(Duration::ZERO));
    let read = Rc::clone(&now);
    (Eases::of(config).timed_by(move || read.get()), now)
}

/// An account's guard, its first band at a quarter of a disk free.
fn account() -> (Eases, Rc<Cell<Duration>>) {
    timed(&config("user", "25%", r#""sources": {},"#))
}

/// How long `waits` says to wait after a step that took `took`
/// seconds and left `left`, in seconds; the clock is moved through
/// the step and the wait.
fn after((waits, now): &mut (Eases, Rc<Cell<Duration>>), left: Option<&Status>, took: u64) -> u64 {
    now.set(now.get() + Duration::from_secs(took));
    let wait = waits.after(left);
    now.set(now.get() + wait);
    wait.as_secs()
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

/// How long `waits` says to wait after each of the steps that read
/// the one disk with each of `free` free, each step taking no time.
fn waits(waits: &mut (Eases, Rc<Cell<Duration>>), free: &[u64]) -> Vec<u64> {
    let step = |free: &u64| after(waits, Some(&read(vec![disk("/", *free)])), 0);
    free.iter().map(step).collect()
}

#[test]
fn a_guard_eases_only_on_a_disk_a_tenth_clear_of_its_first_band_that_isnt_falling() {
    // The first band starts at 250 free, so a tenth clear of it is 350;
    // a hundredth of the disk is 10, which over a wait of five seconds
    // in place of fifteen is a fall of three and a third.
    let said = waits(
        &mut account(),
        &[600, 600, 591, 581, 577, 574, 349, 349, 350, 360],
    );
    assert_eq!(
        said,
        [5, 15, 15, 5, 5, 15, 5, 5, 15, 15],
        "a guard eased after the first read of a disk, or didn't after one a tenth \
         clear and steady; or eased after one a hundredth of the disk down on the \
         read fifteen seconds before, or as fast as that down on one five before; \
         or eased on one nearer its first band than a tenth of the disk"
    );
}

#[test]
fn a_guard_doesnt_ease_after_a_step_that_took_as_long_as_a_step_s_wait() {
    let mut account = account();
    let far = read(vec![disk("/", 900)]);
    let took = [0, 0, 5, 4, 30, 0];
    let said = took.map(|took| after(&mut account, Some(&far), took));
    assert_eq!(
        said,
        [5, 15, 5, 15, 5, 15],
        "a guard eased after a step that took five seconds or more, which leaves two \
         looks further apart than a guard's that doesn't ease; or didn't after one \
         that took under five"
    );
}

#[test]
fn a_guard_doesnt_ease_through_a_hold_an_unmeasured_disk_a_band_or_a_failed_step() {
    let far = || read(vec![disk("/", 900)]);
    // As while a call is on: its end settles over looks five seconds
    // apart.
    let held = read(vec![FilesystemStatus {
        held: true,
        ..disk("/", 900)
    }]);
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
    let left = [
        Some(far()),
        Some(far()),
        Some(held),
        Some(far()),
        Some(unmeasured),
        Some(far()),
        Some(banded),
        Some(far()),
        Some(blank(1.0)),
        Some(far()),
        None,
        // A step that failed read nothing to fall from.
        Some(far()),
        Some(far()),
    ];
    let mut account = account();
    let said = left.map(|left| after(&mut account, left.as_ref(), 0));
    assert_eq!(
        said,
        [5, 15, 5, 15, 5, 15, 5, 15, 5, 5, 5, 5, 15],
        "a guard eased under a writers' hold, while a disk couldn't be measured or \
         was in a band, it watched no disk or its step failed; or it didn't ease \
         again after"
    );
}

#[test]
fn a_guard_eases_only_where_every_disk_it_watches_lets_it() {
    let mut account = account();
    let mut after = |one: u64, other: u64| {
        let status = read(vec![disk("/", one), disk("/data", other)]);
        after(&mut account, Some(&status), 0)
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
fn the_machine_s_guard_and_a_plain_wait_keep_their_step() {
    let mut machine = timed(&config(
        "system",
        "25%",
        r#""boot": "/boot", "sources": {},"#,
    ));
    let far = read(vec![disk("/", 900)]);
    let mut plain = Duration::from_secs(7);
    assert_eq!(
        (
            waits(&mut machine, &[900, 900, 900]),
            [plain.after(Some(&far)), plain.after(None)].map(|wait| wait.as_secs())
        ),
        (vec![5, 5, 5], [7, 7]),
        "the machine's guard eased, or a wait given as a length wasn't kept"
    );
}

/// What waits as the account's guard does whose first band starts at
/// half a disk free, as the guards of these cases' do, and the clock
/// it is told the time by.
fn halved() -> (Eases, Rc<Cell<Duration>>) {
    timed(&config("user", "50%", r#""sources": {},"#))
}

// Through the loop itself, over a guard whose disk reads what the case
// says: a hundred megabytes, its first band at half of it. The clock
// moves only as the case waits, so a step takes the time it says.
#[test]
fn the_loop_waits_as_its_guard_eases_after_each_step_s_own_read_and_time() {
    let dir = tempfile::tempdir().unwrap();
    let (mut guard, free) = short_of_room(dir.path());
    free.store(90, Ordering::Relaxed);
    let (eases, now) = halved();
    let (mut waits, mut err) = (Vec::new(), Vec::new());
    steps(
        &mut guard,
        eases,
        |wait: Duration| {
            waits.push(wait.as_secs());
            now.set(now.get() + wait);
            // What the step after this wait reads and takes: two
            // megabytes fewer free after the third, five seconds after
            // the fifth, and under sixty free after the seventh.
            match waits.len() {
                3 => free.store(88, Ordering::Relaxed),
                5 => now.set(now.get() + Duration::from_secs(5)),
                7 => free.store(55, Ordering::Relaxed),
                _ => {}
            }
            waits.len() == 8
        },
        &mut Fake::default(),
        &mut err,
    );
    assert_eq!(
        waits,
        [5, 15, 15, 5, 15, 5, 15, 5],
        "the loop didn't wait as an easing guard does after what each step read and \
         how long it took: {}",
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
    let (eases, now) = halved();
    let (mut waits, mut err) = (Vec::new(), Vec::new());
    steps(
        &mut guard,
        eases,
        |wait: Duration| {
            waits.push(wait.as_secs());
            now.set(now.get() + wait);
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

/// An account's guard over two folders of `root`, the second answered
/// as on a disk of its own that won't measure, the first read as a
/// hundred megabytes with ninety free; its first band at half a disk.
fn with_a_disk_unread(root: &Path) -> Guard {
    let (read, unread) = (root.join("read"), root.join("unread"));
    let sources = format!(
        r#""status_file": true,
           "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
           "sources": {{ "one": {{ "kind": "trash", "path": "{1}" }},
                        "other": {{ "kind": "trash", "path": "{2}" }} }},"#,
        root.display(),
        read.display(),
        unread.display()
    );
    for folder in [&read, &unread, &root.join("proc")] {
        fs::create_dir_all(folder).unwrap();
    }
    let places = Places {
        boot: None,
        state: root.to_owned(),
        status: Some(root.join("status.json")),
        processes: root.join("proc"),
        system: None,
        running: Vec::new(),
    };
    let config = crate::unpaced(config("user", "50%", &sources));
    let mut guard = Guard::new(config, &places).unwrap();
    let apart = unread.clone();
    guard.lookup_with(Arc::new(move |path: &Path| {
        let further = u64::from(path.starts_with(&apart));
        disk_guard::pool::pool(path).map(|disk| disk.wrapping_add(further))
    }));
    guard.measure_with(Arc::new(move |path: &Path| {
        if path.starts_with(&unread) {
            return Err(io::Error::other("it wouldn't read"));
        }
        Ok(Space {
            total: 100 << 20,
            free: 90 << 20,
            btrfs: None,
        })
    }));
    guard
}

// A disk nothing has measured yet is in no status, and the disk
// beside it reads far from its band at every step.
#[test]
fn the_loop_keeps_its_step_while_a_disk_its_guard_watches_was_never_measured() {
    let dir = tempfile::tempdir().unwrap();
    let mut guard = with_a_disk_unread(dir.path());
    let (eases, now) = halved();
    let (mut waits, mut err) = (Vec::new(), Vec::new());
    steps(
        &mut guard,
        eases,
        |wait: Duration| {
            waits.push(wait.as_secs());
            now.set(now.get() + wait);
            waits.len() == 3
        },
        &mut Fake::default(),
        &mut err,
    );
    assert_eq!(
        (
            waits,
            guard.disks_watched(),
            guard.status(1.0).filesystems.len()
        ),
        (vec![5, 5, 5], 2, 1),
        "the loop eased while a disk its guard watches had never been measured, or \
         the guard doesn't watch two disks with one of them in its status: {}",
        String::from_utf8_lossy(&err)
    );
}
