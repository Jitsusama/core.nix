//! The machine's guard counting its disks by night: when a count
//! begins, what it keeps and journals, and what it stands down for.
//! Linux only, where a disk keeps trees to count.

use crate::daemon::{CALM, Home, tick_at, walks};
use disk_guard::accounting::{Counted, kept};
use disk_guard::clock::Tick;
use disk_guard::config::{Class, Config, Scope};
use disk_guard::daemon::{Counter, Guard, Moving, Senses};
use disk_guard::units::Size;
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long a case waits for the count's thread before it fails: far
/// longer than the thread takes on a loaded machine.
const PATIENCE: Duration = Duration::from_secs(10);

/// A machine's config that declares its home's folder a class, to
/// be counted at any hour.
fn declaring(home: &Home) -> Config {
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    let class = Class {
        roots: vec![home.root.clone()],
        ..Class::default()
    };
    config.account.classes.insert("all of it".to_owned(), class);
    config
}

/// What a count of the disk `root` is on found, made up.
fn found(root: &std::path::Path) -> std::io::Result<Option<Counted>> {
    Ok(Some(Counted {
        disk: disk_guard::pool::pool(root)?,
        at: 1.0,
        classes: Vec::new(),
        between: 0,
        runs: 7,
        subvolumes: 3,
        read: 2,
        seconds: 0.0,
        disk_read: None,
        kept_bytes: 0,
        notes: Vec::new(),
    }))
}

/// Has `guard` count with a counter that notes each asking in
/// `asked`. Its first count reads until it is told to stop where
/// `held`, and says nothing then; every other counts at once.
fn counting(guard: &mut Guard, asked: &Arc<AtomicUsize>, held: bool) {
    let asked = Arc::clone(asked);
    let counter: Counter = Arc::new(move |root, _, _, _, stop| {
        if asked.fetch_add(1, Ordering::Relaxed) > 0 || !held {
            return found(root);
        }
        while !stop() {
            std::thread::yield_now();
        }
        Ok(None)
    });
    guard.count_with(counter);
    still(guard);
}

/// Has `guard` find its disks still, whatever the disk the case runs on
/// is doing.
fn still(guard: &mut Guard) {
    let nothing: Moving = Arc::new(|_| None);
    guard.moving_with(nothing);
}

/// The `step`th tick of a guard, five seconds after the one before,
/// at the wall time `wall`.
fn tick(wall: f64, step: u32) -> Tick {
    Tick {
        wall,
        ..tick_at(f64::from(step) * 5.0)
    }
}

/// Steps `guard` at `wall` until `done`, failing when it never is.
fn until(guard: &mut Guard, wall: f64, done: &dyn Fn() -> bool) {
    let began = test_pace::Timed::start();
    let mut step = 0;
    while !done() {
        assert!(began.within(PATIENCE), "{}", began.said(PATIENCE));
        step += 1;
        guard.step(&tick(wall, step), &CALM).unwrap();
        std::thread::yield_now();
    }
}

const NIGHT: f64 = 1_796_850_000.0;

#[test]
fn the_machines_guard_counts_once_a_night_keeps_it_and_journals_the_read() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["spared"], 1, "of three subvolumes, two read: {walk}");
    assert_eq!(walk.get("cut_short"), None, "and it ran through: {walk}");
    let all = kept(&home.root.join("state"));
    assert_eq!(all.len(), 1, "the count is kept for any account");
    assert_eq!(all[0].runs, 7, "as the counter gave it");
    // Most of a day on it isn't counted again, and a day on it is.
    let nineteen = NIGHT + 19.0 * 3600.0;
    for step in 0..20 {
        guard.step(&tick(nineteen, 1000 + step), &CALM).unwrap();
    }
    assert_eq!(asked.load(Ordering::Relaxed), 1, "not twice a night");
    let next = NIGHT + 20.0 * 3600.0;
    until(&mut guard, next, &|| asked.load(Ordering::Relaxed) == 2);
}

#[test]
fn a_count_under_way_stands_down_for_a_writers_hold_and_begins_again_after() {
    let home = Home::new();
    let mark = home.root.join("hold");
    let mut config = declaring(&home);
    config.writer_holds = vec![mark.clone()];
    let mut guard = home.guard(config);
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, true);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    assert_eq!(walks(&home, "account"), [0u8; 0], "it reads on");
    fs::write(&mark, "").unwrap();
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["cut_short"], true, "journalled as cut short: {walk}");
    assert_eq!(kept(&home.root.join("state")), [], "and nothing is kept");
    assert_eq!(asked.load(Ordering::Relaxed), 1, "nor begun in the hold");
    fs::remove_file(&mark).unwrap();
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 2);
}

/// Has `guard` find its disks moved by a balance while `moved` says so.
fn moving(guard: &mut Guard, moved: &Arc<AtomicBool>) {
    let moved = Arc::clone(moved);
    let moving: Moving = Arc::new(move |_| {
        let balancing = moved.load(Ordering::Relaxed);
        balancing.then(|| "balance".to_owned())
    });
    guard.moving_with(moving);
}

/// Steps `guard` once at `wall` and says whether a count is under way
/// after it, which needs no turn of the count's own thread.
fn begins(guard: &mut Guard, wall: f64) -> bool {
    guard.step(&tick(wall, 1000), &CALM).unwrap();
    guard.counting()
}

/// Five minutes on from `NIGHT`: how long a disk has to have been still.
const STILL: f64 = NIGHT + 300.0;

#[test]
fn no_count_begins_while_a_disk_is_moved_nor_until_it_has_been_still_five_minutes() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    let moved = Arc::new(AtomicBool::new(true));
    moving(&mut guard, &moved);
    assert!(!begins(&mut guard, NIGHT), "none beside a balance");
    let on = begins(&mut guard, STILL + 100.0);
    assert!(!on, "nor beside one that goes on past five minutes");
    moved.store(false, Ordering::Relaxed);
    let in_a_gap = begins(&mut guard, STILL + 399.0);
    assert!(!in_a_gap, "nor until five minutes after it was last seen");
    let after = STILL + 400.0;
    assert!(begins(&mut guard, after), "one does once it has been still");
    until(&mut guard, after, &|| asked.load(Ordering::Relaxed) == 1);
}

#[test]
fn a_clock_set_back_ends_the_wait_for_a_disk_to_be_still() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    let moved = Arc::new(AtomicBool::new(true));
    moving(&mut guard, &moved);
    assert!(!begins(&mut guard, NIGHT), "none beside a balance");
    moved.store(false, Ordering::Relaxed);
    let back = begins(&mut guard, NIGHT - 10.0);
    assert!(back, "a wait is never as long as a clock was set back");
}

#[test]
fn a_count_its_disk_is_moved_under_keeps_nothing_and_begins_again_once_it_is_still() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let asked = AtomicUsize::new(0);
    let counter: Counter = Arc::new(move |root, _, _, _, _| {
        if asked.fetch_add(1, Ordering::Relaxed) == 0 {
            return Err(disk_guard::moving::moved("balance"));
        }
        found(root)
    });
    guard.count_with(counter);
    still(&mut guard);
    assert!(begins(&mut guard, NIGHT), "it begins on a still disk");
    // Taken up a while after it began: the wait runs from then.
    let ended = NIGHT + 100.0;
    until(&mut guard, ended, &|| !walks(&home, "account").is_empty());
    let cut = walks(&home, "account")[0]["cut_short"].clone();
    assert_eq!(cut, true, "what it read by then is journalled as cut short");
    assert_eq!(kept(&home.root.join("state")), [], "and nothing is kept");
    let too_soon = begins(&mut guard, ended + 299.0);
    assert!(!too_soon, "none begins until the disk has been still");
    let after = ended + 300.0;
    assert!(begins(&mut guard, after), "one does once it has been");
    until(&mut guard, after, &|| walks(&home, "account").len() == 2);
    assert_eq!(kept(&home.root.join("state")).len(), 1, "then it is kept");
}

#[test]
fn a_disk_is_asked_about_through_its_first_real_root_and_never_through_a_link() {
    let home = Home::new();
    let mut config = declaring(&home);
    let (link, more) = (home.root.join("link"), home.root.join("more"));
    std::os::unix::fs::symlink(&home.root, &link).unwrap();
    fs::create_dir(&more).unwrap();
    for (name, root) in [("a link", &link), ("more of it", &more)] {
        let class = Class {
            roots: vec![root.clone()],
            ..Class::default()
        };
        config.account.classes.insert(name.to_owned(), class);
    }
    let mut guard = home.guard(config);
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    let of = Arc::new(Mutex::new(Vec::new()));
    let noted = Arc::clone(&of);
    let moving: Moving = Arc::new(move |root| {
        noted.lock().unwrap().push(root.to_owned());
        None
    });
    guard.moving_with(moving);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    let of = of.lock().unwrap();
    let first = std::slice::from_ref(&home.root);
    assert_eq!(of.as_slice(), first, "one root, and not the link");
}

#[test]
fn a_disk_named_only_through_a_link_isnt_counted_by_night() {
    let home = Home::new();
    let mut config = declaring(&home);
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&home.root, &link).unwrap();
    for class in config.account.classes.values_mut() {
        class.roots = vec![link.join("state")];
    }
    fs::create_dir_all(home.root.join("state")).unwrap();
    assert_eq!(begun(&home, config, &CALM), 0, "a link names no disk");
}

/// Steps a guard of `config` sensing `senses` for a while, and gives
/// how many counts it began.
fn begun(home: &Home, config: Config, senses: &Senses) -> usize {
    let mut guard = home.guard(config);
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    for step in 0..40 {
        guard.step(&tick(NIGHT, step), senses).unwrap();
        std::thread::yield_now();
    }
    asked.load(Ordering::Relaxed)
}

#[test]
fn no_count_begins_for_an_accounts_guard_a_hold_low_power_or_a_nearly_full_disk() {
    let home = Home::new();
    assert_eq!(begun(&home, declaring(&home), &CALM), 1, "it may");
    let again = Home::new();
    let mut config = declaring(&again);
    config.scope = Scope::User;
    assert_eq!(
        begun(&again, config, &CALM),
        0,
        "only the machine's guard may read a disk's trees"
    );
    let mut config = declaring(&again);
    config.account.classes.clear();
    assert_eq!(begun(&again, config, &CALM), 0, "no class is declared");
    let mark = again.root.join("hold");
    fs::write(&mark, "").unwrap();
    let mut config = declaring(&again);
    config.writer_holds = vec![mark.clone()];
    assert_eq!(begun(&again, config, &CALM), 0, "a writers' hold stands");
    fs::remove_file(&mark).unwrap();
    let saving = Senses {
        saver: true,
        ..CALM
    };
    assert_eq!(
        begun(&again, declaring(&again), &saving),
        0,
        "the machine is saving power"
    );
    // Something of the guard's on the disk, so it reads its band.
    again.cold_scratch("old");
    let mut config = declaring(&again);
    config.bands.nearly_full = Size::Percent(100.0);
    assert_eq!(
        begun(&again, config, &CALM),
        0,
        "a nearly full disk has no room for the runs a count keeps"
    );
    assert_eq!(begun(&again, declaring(&again), &CALM), 1, "then it may");
}

#[test]
fn a_guard_started_again_counts_only_once_the_count_kept_is_most_of_a_day_old() {
    let home = Home::new();
    let state = home.root.join("state");
    fs::create_dir_all(&state).unwrap();
    let mut last = found(&home.root).unwrap().unwrap();
    last.at = NIGHT - 3600.0;
    disk_guard::accounting::keep(&state, last).unwrap();
    assert_eq!(
        begun(&home, declaring(&home), &CALM),
        0,
        "counted an hour before it started"
    );
}

#[test]
fn a_count_that_fails_is_said_journalled_as_cut_short_and_left_until_tomorrow() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let asked = Arc::new(AtomicUsize::new(0));
    let noted = Arc::clone(&asked);
    let counter: Counter = Arc::new(move |_, _, _, _, _| {
        noted.fetch_add(1, Ordering::Relaxed);
        Err(std::io::Error::other("the tree wouldn't read"))
    });
    guard.count_with(counter);
    still(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["cut_short"], true, "{walk}");
    for step in 0..20 {
        guard.step(&tick(NIGHT, 1000 + step), &CALM).unwrap();
    }
    assert_eq!(asked.load(Ordering::Relaxed), 1, "not again this night");
}
