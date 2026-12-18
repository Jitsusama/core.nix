//! The machine's guard counting its disks by night: when a count
//! begins, what it keeps and journals, and what it stands down for.
//! Linux only, where a disk keeps trees to count.

use crate::daemon::{CALM, Home, on_battery, tick_at, walks};
use crate::waiting::Waited;
use disk_guard::accounting::{Counted, kept};
use disk_guard::clock::Tick;
use disk_guard::config::{Class, Config, Scope};
use disk_guard::counting::said::NOTHING_COUNTED;
use disk_guard::daemon::{Counter, Guard, Hears, Moving, Senses};
use disk_guard::hours::Hours;
use disk_guard::units::Size;
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// A machine's config that declares its home's folder a class, to
/// be counted at any hour.
pub(crate) fn declaring(home: &Home) -> Config {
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
pub(crate) fn found(root: &std::path::Path) -> std::io::Result<Option<Counted>> {
    Ok(Some(Counted {
        disk: disk_guard::pool::pool(root)?,
        at: 1.0,
        classes: Vec::new(),
        between: 0,
        unread: None,
        runs: 7,
        subvolumes: 3,
        read: 2,
        seconds: 0.0,
        disk_read: None,
        kept_bytes: 0,
        notes: Vec::new(),
        walked_of: None,
        whole: true,
        ended: false,
    }))
}

/// Has `guard` count with a counter that notes each asking in
/// `asked`. Its first count reads until it is told to stop where
/// `held`, and says nothing then; every other counts at once.
pub(crate) fn counting(guard: &mut Guard, asked: &Arc<AtomicUsize>, held: bool) {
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

/// Has `guard` hand each line it says of a count to the list given
/// back, in the order said, but that a pass begins and that it ended:
/// those are said or not by the kind of disk the case runs on, and
/// `counting_says` holds them with that kind given.
pub(crate) fn hearing(guard: &mut Guard) -> Arc<Mutex<Vec<String>>> {
    let of_a_pass = [" begins at ", " goes on at ", " reading since "];
    hearing_but(guard, move |line| {
        of_a_pass.iter().any(|words| line.contains(words))
    })
}

/// As `hearing`, every line.
pub(crate) fn hearing_all(guard: &mut Guard) -> Arc<Mutex<Vec<String>>> {
    hearing_but(guard, |_| false)
}

/// Has `guard` hand each line it says of a count that isn't `left_out`
/// to the list given back, in the order said.
fn hearing_but(
    guard: &mut Guard,
    left_out: impl Fn(&str) -> bool + Send + Sync + 'static,
) -> Arc<Mutex<Vec<String>>> {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&lines);
    let listener: Hears = Arc::new(move |line| {
        if !left_out(line) {
            into.lock().unwrap().push(line.to_owned());
        }
    });
    guard.count_heard_by(listener);
    lines
}

/// Holds that `heard` is as many lines as `said`, each holding the
/// words given for it.
pub(crate) fn heard_only(heard: &Mutex<Vec<String>>, said: &[&str]) {
    let heard = heard.lock().unwrap();
    assert_eq!(heard.len(), said.len(), "{heard:?}");
    for (line, words) in heard.iter().zip(said) {
        assert!(line.contains(words), "{words:?} isn't in {line:?}");
    }
}

/// Has `guard` find its disks still, whatever the disk the case runs on
/// is doing.
pub(crate) fn still(guard: &mut Guard) {
    let nothing: Moving = Arc::new(|_| None);
    guard.moving_with(nothing);
}

/// The `step`th tick of a guard, five seconds after the one before,
/// at the wall time `wall`, so a case turns on the time it gives and
/// never on the machine's.
pub(crate) fn tick(wall: f64, step: u32) -> Tick {
    Tick {
        wall,
        ..tick_at(f64::from(step) * 5.0)
    }
}

/// Steps `guard` at `wall` until `done`, however long the count's
/// thread waits for its turn, failing only where the wait is hung.
#[track_caller]
pub(crate) fn until(guard: &mut Guard, wall: f64, done: &dyn Fn() -> bool) {
    // The line a hung wait fails at is the case's own, which says what
    // it waited for.
    let unmet = || "what the case waits for at this line".to_owned();
    until_sensing(guard, wall, 0, &CALM, done, &unmet);
}

/// As `until`, a wait taken as hung saying what `unmet` says was
/// still missing.
#[track_caller]
pub(crate) fn until_or(
    guard: &mut Guard,
    wall: f64,
    done: &dyn Fn() -> bool,
    unmet: &dyn Fn() -> String,
) {
    until_sensing(guard, wall, 0, &CALM, done, unmet);
}

/// As `until_or`, the guard's own time `past` steps on as it begins:
/// five seconds a step, so hours where a case needs them.
#[track_caller]
pub(crate) fn until_past(
    guard: &mut Guard,
    wall: f64,
    past: u32,
    done: &dyn Fn() -> bool,
    unmet: &dyn Fn() -> String,
) {
    until_sensing(guard, wall, past, &CALM, done, unmet);
}

/// As `until_or`, with the machine as `senses` say it is, the guard's
/// own time `past` steps on as it begins.
#[track_caller]
pub(crate) fn until_sensing(
    guard: &mut Guard,
    wall: f64,
    past: u32,
    senses: &Senses,
    done: &dyn Fn() -> bool,
    unmet: &dyn Fn() -> String,
) {
    let mut waited = Waited::begun();
    let mut step = past;
    while !done() {
        step += 1;
        guard.step(&tick(wall, step), senses).unwrap();
        waited.pauses(unmet);
    }
}

/// Holds that the count `guard` began at `wall` reads on while the
/// machine is as `senses` say: a few steps on it is still under way
/// and `heard` holds no line of it. A count stood down says so on the
/// guard's own step, so this needs no turn of the count's thread.
fn reads_on(guard: &mut Guard, heard: &Mutex<Vec<String>>, wall: f64, senses: &Senses) {
    for step in 500..508 {
        guard.step(&tick(wall, step), senses).unwrap();
    }
    assert!(guard.counting(), "it reads on while it may");
    heard_only(heard, &[]);
}

/// Steps `guard` once at `wall` and says whether a count is under way
/// after it, which needs no turn of the count's own thread.
pub(crate) fn begins(guard: &mut Guard, wall: f64) -> bool {
    guard.step(&tick(wall, 1000), &CALM).unwrap();
    guard.counting()
}

pub(crate) const NIGHT: f64 = 1_796_850_000.0;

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
    assert!(!begins(&mut guard, nineteen), "not twice a night");
    let next = NIGHT + 20.0 * 3600.0;
    assert!(begins(&mut guard, next), "but the night after");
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
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    assert_eq!(walks(&home, "account"), [0u8; 0], "it reads on");
    heard_only(&heard, &[]);
    crate::writers_marks::laid_at(&mark, NIGHT);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["cut_short"], true, "journalled as cut short: {walk}");
    heard_only(&heard, &["stands down for a writers' hold, keeping what"]);
    assert_eq!(kept(&home.root.join("state")), [], "and nothing is kept");
    assert!(!begins(&mut guard, NIGHT), "nor is one begun in the hold");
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
    let heard = hearing(&mut guard);
    assert!(!begins(&mut guard, NIGHT), "none beside a balance");
    heard_only(&heard, &["waits for the balance of the disk"]);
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
    let heard = hearing(&mut guard);
    assert!(begins(&mut guard, NIGHT), "it begins on a still disk");
    // Taken up a while after it began: the wait runs from then.
    let ended = NIGHT + 100.0;
    until(&mut guard, ended, &|| !walks(&home, "account").is_empty());
    let cut = walks(&home, "account")[0]["cut_short"].clone();
    assert_eq!(cut, true, "what it read by then is journalled as cut short");
    let stood_down = "stands down, to begin again once the disk is still: the disk's balance";
    heard_only(&heard, &[stood_down]);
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
    also(&mut config, "a link", &link);
    also(&mut config, "more of it", &more);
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
    let mut guard = home.guard(config);
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    // Lying where a count reads, whatever the disk the case runs on.
    guard.count_lost_with(Arc::new(|_| true));
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() > 1);
    assert_eq!(asked.load(Ordering::Relaxed), 0, "a link names no disk");
    // The link is said once, and the night, which tried no disk, isn't
    // lost without a word.
    heard_only(&heard, &["is reached through a link", NOTHING_COUNTED]);
    assert!(!begins(&mut guard, NIGHT), "not again this night");
    heard_only(&heard, &["is reached through a link", NOTHING_COUNTED]);
}

/// Whether a guard of `config` sensing `senses`, started at `wall`,
/// begins a count at its first step.
fn begun_at(home: &Home, config: Config, senses: &Senses, wall: f64) -> bool {
    let mut guard = home.guard(config);
    counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
    still(&mut guard);
    guard.step(&tick(wall, 1), senses).unwrap();
    guard.counting()
}

fn begun(home: &Home, config: Config, senses: &Senses) -> bool {
    begun_at(home, config, senses, NIGHT)
}

#[test]
fn no_count_begins_for_an_accounts_guard_a_hold_no_spare_power_or_a_nearly_full_disk() {
    let home = Home::new();
    assert!(begun(&home, declaring(&home), &CALM), "it may");
    let again = Home::new();
    let mut config = declaring(&again);
    config.scope = Scope::User;
    let users = begun(&again, config, &CALM);
    assert!(!users, "only the machine's guard may read a disk's trees");
    let mut config = declaring(&again);
    config.account.classes.clear();
    assert!(!begun(&again, config, &CALM), "no class is declared");
    let mark = again.root.join("hold");
    crate::writers_marks::laid_at(&mark, NIGHT);
    let mut config = declaring(&again);
    config.writer_holds = vec![mark.clone()];
    assert!(!begun(&again, config, &CALM), "a writers' hold stands");
    fs::remove_file(&mark).unwrap();
    let saving = Senses {
        saver: true,
        ..CALM
    };
    let saved = begun(&again, declaring(&again), &saving);
    assert!(!saved, "the machine is saving power");
    let unplugged = begun(&again, declaring(&again), &on_battery(100));
    assert!(
        !unplugged,
        "the machine is off its charger, its battery full"
    );
    // Something of the guard's on the disk, so it reads its band.
    again.cold_scratch("old");
    let mut config = declaring(&again);
    config.bands.nearly_full = Size::Percent(100.0);
    let full = begun(&again, config, &CALM);
    assert!(!full, "a nearly full disk has no room for a count's runs");
    assert!(begun(&again, declaring(&again), &CALM), "then it may");
}

// A battery is the person's whatever its charge, so a count under way
// stands down as the charger goes, with the battery full, as it does
// when the machine comes to save power on the charger.
#[test]
fn a_count_under_way_stands_down_as_the_machine_saves_power_or_leaves_its_charger() {
    let saving = Senses {
        saver: true,
        ..CALM
    };
    // A night that walks says what a walk cut short keeps, which is
    // nothing.
    let kept = "keeping what it read";
    let afresh = "keeping what it read of a disk's trees, where a walk cut short starts again";
    for (unpowered, asks, keeps) in [(saving, false, kept), (on_battery(100), true, afresh)] {
        let home = Home::new();
        let mut config = declaring(&home);
        config.account.walks = asks;
        let mut guard = home.guard(config);
        let asked = Arc::new(AtomicUsize::new(0));
        counting(&mut guard, &asked, true);
        let heard = hearing(&mut guard);
        until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
        reads_on(&mut guard, &heard, NIGHT, &CALM);
        let ended = || !walks(&home, "account").is_empty();
        let unmet = || "the count's walk journaled as it stands down".to_owned();
        until_sensing(&mut guard, NIGHT, 0, &unpowered, &ended, &unmet);
        let stands_down = format!("stands down for no power to spare, {keeps}");
        heard_only(&heard, &[&stands_down]);
        let walk = &walks(&home, "account")[0];
        assert_eq!(
            walk["cut_short"], true,
            "stood down, not run through: {walk}"
        );
        assert!(begins(&mut guard, NIGHT), "and goes on once power is back");
    }
}

#[test]
fn a_count_under_way_stands_down_as_a_disk_comes_to_be_nearly_full() {
    let home = Home::new();
    // Nearly full at any use, once the guard has something of its own
    // on the disk to read its band by.
    let mut config = declaring(&home);
    config.bands.nearly_full = Size::Percent(100.0);
    let mut guard = home.guard(config);
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, true);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    reads_on(&mut guard, &heard, NIGHT, &CALM);
    home.cold_scratch("old");
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    heard_only(
        &heard,
        &["stands down for a nearly full disk, keeping what"],
    );
    let walk = &walks(&home, "account")[0];
    assert_eq!(
        walk["cut_short"], true,
        "stood down, not run through: {walk}"
    );
    assert!(!begins(&mut guard, NIGHT), "nor begun again while it is");
}

/// Declares in `config` a class named `name` of the one root `root`.
pub(crate) fn also(config: &mut Config, name: &str, root: &std::path::Path) {
    let class = Class {
        roots: vec![root.to_owned()],
        ..Class::default()
    };
    config.account.classes.insert(name.to_owned(), class);
}

/// A folder every Linux has on a disk of its own, which no case's is.
pub(crate) const ELSEWHERE: &str = "/proc";

#[test]
fn each_disk_is_counted_once_and_one_that_fails_keeps_no_other_from_its_count() {
    let home = Home::new();
    let mut config = declaring(&home);
    let more = home.root.join("more");
    fs::create_dir(&more).unwrap();
    also(&mut config, "more of it", &more);
    also(&mut config, "what runs", std::path::Path::new(ELSEWHERE));
    let mut guard = home.guard(config.clone());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (noted, ours) = (Arc::clone(&asked), home.root.clone());
    let counter: Counter = Arc::new(move |root, _, _, _, _| {
        noted.lock().unwrap().push(root.to_owned());
        if root.starts_with(&ours) {
            return Err(std::io::Error::other("the tree wouldn't read"));
        }
        found(root)
    });
    guard.count_with(counter);
    still(&mut guard);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    // The failure alone: a night that counted a disk isn't said to
    // have counted none.
    let by_hand = format!(
        "tried again tomorrow, or now by `sudo disk-guard account --count {}`",
        home.root.display()
    );
    heard_only(&heard, &[&by_hand]);
    let asked = asked.lock().unwrap();
    let each = [home.root.clone(), ELSEWHERE.into()];
    assert_eq!(*asked, each, "two roots on one disk ask of it once");
    let cut: Vec<bool> = walks(&home, "account")
        .iter()
        .map(|walk| walk.get("cut_short").is_some())
        .collect();
    assert_eq!(cut, [true, false], "the first failed, the next ran through");
    assert_eq!(kept(&home.root.join("state")).len(), 1, "and is kept");
    // One disk counted makes the night's count whole, for this guard
    // and for one started after, which reads the note of it.
    drop(asked);
    assert!(!begins(&mut guard, NIGHT), "not again this night");
    let started_again = begun_at(&home, config, &CALM, NIGHT + 3600.0);
    assert!(!started_again, "nor by a guard started an hour on");
}

#[test]
fn a_count_that_couldnt_be_kept_is_as_none_made_so_a_guard_started_after_counts_at_once() {
    let home = Home::new();
    // A folder where the account is kept, so nothing can be kept there.
    let account = home.root.join("state").join(disk_guard::accounting::KEPT);
    fs::create_dir_all(&account).unwrap();
    let mut guard = home.guard(declaring(&home));
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, false);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let walk = &walks(&home, "account")[0];
    assert_eq!(
        walk["cut_short"], true,
        "nothing came of what it read: {walk}"
    );
    let unkept = "keeping the disks' account, so this count of the disk that";
    heard_only(&heard, &[unkept, NOTHING_COUNTED]);
    assert!(!begins(&mut guard, NIGHT), "not again this night");
    fs::remove_dir(&account).unwrap();
    let started_again = begun(&home, declaring(&home), &CALM);
    assert!(
        started_again,
        "a guard started after, the cause mended, counts"
    );
}

#[test]
fn a_count_whose_thread_ends_without_a_word_costs_this_guard_the_night_and_no_other() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let asked = Arc::new(AtomicUsize::new(0));
    let noted = Arc::clone(&asked);
    let counter: Counter = Arc::new(move |_, _, _, _, _| {
        noted.fetch_add(1, Ordering::Relaxed);
        panic!("the count's thread ends here, as the case means it to");
    });
    guard.count_with(counter);
    still(&mut guard);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    let mut waited = Waited::begun();
    while begins(&mut guard, NIGHT) {
        waited.pauses(|| "the count's thread to have ended".to_owned());
    }
    assert_eq!(
        asked.load(Ordering::Relaxed),
        1,
        "not tried again this night"
    );
    heard_only(&heard, &["ended without saying what it did"]);
    let started_again = begun(&home, declaring(&home), &CALM);
    assert!(started_again, "a guard started after tries at once");
}

/// The two halves of the day, as a count's hours. Whatever the test's
/// own time, `NIGHT` there falls in one and twelve hours on in the other.
pub(crate) fn halves() -> [Hours; 2] {
    ["00:00-12:00", "12:00-00:00"].map(|half| Hours::parse(half).unwrap())
}

#[test]
fn a_count_begins_only_within_the_hours_the_machine_gives_it() {
    let home = Home::new();
    let begins_in = halves().map(|half| {
        let mut config = declaring(&home);
        config.account.hours = Some(half);
        begun(&home, config, &CALM)
    });
    assert_ne!(begins_in[0], begins_in[1], "in one half of the day alone");
}

#[test]
fn a_count_under_way_stands_down_as_its_hours_end() {
    let home = Home::new();
    let mut config = declaring(&home);
    let [morning, evening] = halves();
    let in_morning = disk_guard::counting::may_go(Some(&morning), NIGHT, false);
    config.account.hours = Some(if in_morning { morning } else { evening });
    let mut guard = home.guard(config);
    let asked = Arc::new(AtomicUsize::new(0));
    counting(&mut guard, &asked, true);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    reads_on(&mut guard, &heard, NIGHT, &CALM);
    let after = NIGHT + 12.0 * 3600.0;
    until(&mut guard, after, &|| !walks(&home, "account").is_empty());
    heard_only(
        &heard,
        &["stands down for the end of its hours, keeping what"],
    );
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["cut_short"], true, "stood down as they ended: {walk}");
    assert!(!begins(&mut guard, after), "and none begins outside them");
}

// The count waits for the charger as upkeep does, and no longer than
// three days: from then it begins on a battery over half, where no
// count has run to its end for three days, so a laptop opened only
// off the charger still has an account. One the bound let run waits
// its own three days again, not a night.
#[test]
fn a_count_begins_on_a_battery_over_half_three_days_after_the_last_spare_moment() {
    const DAY: f64 = 86_400.0;
    let rows = [((3.0, 51), true), ((3.0, 50), false), ((2.0, 51), false)];
    let begun = |home: &Home, days: f64, charge: u8| {
        let mut guard = home.guard(declaring(home));
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        still(&mut guard);
        // Its first look, off the charger, which the days are counted
        // from: seventeen minutes into a boot, so awake long enough.
        guard.step(&tick(NIGHT, 200), &on_battery(100)).unwrap();
        let rested = !guard.counting();
        let then = tick(NIGHT + days * DAY, 201);
        guard.step(&then, &on_battery(charge)).unwrap();
        (rested && guard.counting(), guard)
    };
    let found = rows.map(|((days, charge), _)| begun(&Home::new(), days, charge).0);
    assert_eq!(
        found,
        rows.map(|(_, begins)| begins),
        "by the days since a guard's first look, off the charger, and the battery's \
         charge: whether a count begins, none having at that first look"
    );
    let home = Home::new();
    let (_, mut guard) = begun(&home, 3.0, 51);
    let ended = || !walks(&home, "account").is_empty();
    let unmet = || "the count the bound let begin journaled as it ends".to_owned();
    until_sensing(
        &mut guard,
        NIGHT + 3.0 * DAY,
        300,
        &on_battery(51),
        &ended,
        &unmet,
    );
    // A guard started again knows of no count at its first look, and
    // looks the last one up before the bound lets one begin.
    drop(guard);
    let mut guard = home.guard(declaring(&home));
    counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
    still(&mut guard);
    let later = [4.0, 4.0, 5.9, 6.0].map(|days| {
        let then = tick(NIGHT + days * DAY, 1000);
        guard.step(&then, &on_battery(51)).unwrap();
        guard.counting()
    });
    assert_eq!(
        later,
        [false, false, false, true],
        "whether a count begins on a battery at 51%, for a guard started again, at \
         its first look and its second a day after one the bound let run began, 2.9 \
         days after it and three days after it"
    );
}

/// Has a guard of `home` count its disk whole at `wall`, and ends it.
#[track_caller]
fn counted_whole(home: &Home, wall: f64) {
    let mut guard = home.guard(declaring(home));
    counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
    let before = walks(home, "account").len();
    until(&mut guard, wall, &|| walks(home, "account").len() > before);
}

#[test]
fn a_guard_started_again_counts_only_once_its_last_whole_count_is_most_of_a_day_old() {
    let home = Home::new();
    counted_whole(&home, NIGHT);
    let hour = begun_at(&home, declaring(&home), &CALM, NIGHT + 3600.0);
    assert!(!hour, "counted whole an hour before it started");
    let day = begun_at(&home, declaring(&home), &CALM, NIGHT + 21.0 * 3600.0);
    assert!(day, "and most of a day before");
}

#[test]
fn a_count_by_hand_or_one_kept_by_a_clock_that_ran_ahead_costs_the_guard_no_night() {
    let home = Home::new();
    let state = home.root.join("state");
    fs::create_dir_all(&state).unwrap();
    let mut by_hand = found(&home.root).unwrap().unwrap();
    by_hand.at = NIGHT - 3600.0;
    disk_guard::accounting::keep(&state, by_hand).unwrap();
    let after = begun(&home, declaring(&home), &CALM);
    assert!(after, "a count asked for by hand isn't the night's");
    let ahead = Home::new();
    let later = NIGHT + 30.0 * 86400.0;
    let mut guard = ahead.guard(declaring(&ahead));
    counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
    until(&mut guard, later, &|| !walks(&ahead, "account").is_empty());
    assert!(!begins(&mut guard, later), "counted, by its clock");
    let set_back = begins(&mut guard, NIGHT);
    assert!(
        set_back,
        "the guard that kept it counts once its clock is right"
    );
    let back = begun(&ahead, declaring(&ahead), &CALM);
    assert!(back, "as does one started after, a month before that count");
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
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["cut_short"], true, "{walk}");
    let failed = format!(
        "which is tried again tomorrow, or now by `sudo disk-guard account --count {}`: the \
         tree wouldn't read",
        home.root.display()
    );
    heard_only(&heard, &[&failed, NOTHING_COUNTED]);
    assert!(!begins(&mut guard, NIGHT), "not again this night");
    let started_again = begun(&home, declaring(&home), &CALM);
    assert!(
        started_again,
        "a guard started after tries at once: no disk was counted"
    );
}
