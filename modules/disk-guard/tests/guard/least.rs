//! Each day's least use of each disk: which readings a day keeps, how
//! many days and places are kept, whose days a place's are, since when
//! a disk has been past a line by them, and that each guard keeps them
//! at its heartbeat.

use disk_guard::least::{
    Days, FILE, KEPT, Keeper, Least, PLACES, Place, STEP, Since, UNREAD, load, note, of, since,
};
use std::fs;
use std::path::{Path, PathBuf};

const GIB: u64 = 1 << 30;
const DAY: f64 = 86_400.0;

/// Midnight in UTC as 9 December 2026 began.
const DECEMBER_9: f64 = 1_796_774_400.0;

/// Two disks as the guard numbers them: a pool, whose number has its
/// top bit set, and a device.
const ONE: u64 = 1 << 63 | 0x5eed;
const OTHER: u64 = 259 << 8 | 5;

/// The places they're watched at.
const HOME: &str = "/home";
const DATA: &str = "/data";

fn days(kept: &[(&str, u64)]) -> Days {
    kept.iter()
        .map(|(day, least)| ((*day).to_owned(), *least))
        .collect()
}

/// A place as a case gives it: its path, its disk and its days.
type Given<'a> = (&'a str, u64, &'a [(&'a str, u64)]);

/// What is kept of the places given.
fn least(places: &[Given]) -> Least {
    let places = places.iter().map(|(path, disk, kept)| {
        let place = Place {
            disk: *disk,
            days: days(kept),
        };
        ((*path).to_owned(), place)
    });
    Least {
        places: places.collect(),
    }
}

/// Which disk each place is on now: each on the disk its days were
/// kept of, as `kept` has them.
fn as_kept(kept: &Least) -> impl Fn(&Path) -> Option<u64> + '_ {
    |place| Some(kept.places.get(place.to_str()?)?.disk)
}

#[test]
fn a_day_keeps_a_places_first_reading_and_then_only_one_a_step_under_its_least() {
    let mut kept = Least::default();
    let noon = DECEMBER_9 + DAY / 2.0;
    assert!(note(&mut kept, noon, HOME, ONE, 700 * GIB), "a day's first");
    assert!(
        !note(&mut kept, noon + 30.0, HOME, ONE, 700 * GIB - STEP + 1),
        "a fall under a step isn't written"
    );
    assert!(
        !note(&mut kept, noon + 60.0, HOME, ONE, 900 * GIB),
        "more than the day's least changes nothing"
    );
    assert!(
        note(&mut kept, noon + 90.0, HOME, ONE, 700 * GIB - STEP),
        "a whole step under the least is the new least"
    );
    assert!(
        note(&mut kept, noon + 120.0, DATA, OTHER, 900 * GIB),
        "another place has a day's first of its own"
    );
    let all = least(&[
        (HOME, ONE, &[("2026-12-09", 700 * GIB - STEP)]),
        (DATA, OTHER, &[("2026-12-09", 900 * GIB)]),
    ]);
    assert_eq!(kept, all, "one day, each place at its own least");
}

#[test]
fn each_day_in_utc_has_its_own_least_and_the_thirty_newest_are_kept() {
    let mut kept = Least::default();
    assert!(
        note(&mut kept, DECEMBER_9, DATA, OTHER, GIB),
        "not seen again"
    );
    for day in 0..31_u32 {
        let at = DECEMBER_9 + f64::from(day) * DAY;
        assert!(
            note(&mut kept, at, HOME, ONE, u64::from(100 - day) * GIB),
            "day {day}: a new day keeps its first, though more than no day before"
        );
    }
    let home = &kept.places[HOME].days;
    assert_eq!(home.len(), KEPT, "thirty days, the newest among them");
    assert_eq!(
        home.keys().next().map(String::as_str),
        Some("2026-12-10"),
        "the oldest went"
    );
    assert_eq!(home["2027-01-08"], 70 * GIB, "the newest is kept");
    assert_eq!(
        kept.places[DATA].days,
        days(&[("2026-12-09", GIB)]),
        "a place not read since keeps its days: they go by their count, not the calendar"
    );
    let mut later = kept.clone();
    assert!(
        !note(
            &mut later,
            DECEMBER_9 + 30.0 * DAY + 60.0,
            HOME,
            ONE,
            70 * GIB
        ),
        "with no new day and no new least, nothing is written"
    );
    assert_eq!(later, kept, "and nothing changed");
}

#[test]
fn a_clock_set_wrong_for_a_beat_costs_a_day_at_most_and_the_day_it_leaves_isnt_read() {
    let mut kept = Least::default();
    for day in 0..30_u32 {
        let at = DECEMBER_9 + f64::from(day) * DAY;
        assert!(note(&mut kept, at, HOME, ONE, 700 * GIB), "day {day}");
    }
    let thirty = kept.places[HOME].days.clone();
    // One beat a year ahead, then the clock is right again.
    assert!(
        note(&mut kept, DECEMBER_9 + 400.0 * DAY, HOME, ONE, GIB),
        "a day of its own"
    );
    let after = &kept.places[HOME].days;
    assert_eq!(after.len(), KEPT, "{after:?}");
    let lost: Vec<&String> = thirty
        .keys()
        .filter(|day| !after.contains_key(*day))
        .collect();
    assert_eq!(lost, ["2026-12-09"], "the oldest alone went, not thirty");
    let today = "2027-01-07";
    let read = of(ONE, &[], today, as_kept(&kept));
    assert_eq!(read, Days::new(), "no folder, no day");
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(FILE), serde_json::to_string(&kept).unwrap()).unwrap();
    let read = of(ONE, &[dir.path()], today, as_kept(&kept));
    assert_eq!(
        read.len(),
        KEPT - 1,
        "the day a year ahead isn't read: {read:?}"
    );
    assert!(read.values().all(|least| *least == 700 * GIB), "{read:?}");
    // One beat with the clock years behind lets go of no day after it.
    let mut behind = Least::default();
    for day in 0..30_u32 {
        let at = DECEMBER_9 + f64::from(day) * DAY;
        assert!(note(&mut behind, at, HOME, ONE, 700 * GIB), "day {day}");
    }
    assert!(note(&mut behind, DAY, HOME, ONE, GIB), "a day in 1970");
    let after = &behind.places[HOME].days;
    assert_eq!(
        after.get("1970-01-02"),
        Some(&GIB),
        "kept as the day it was read as"
    );
    assert!(
        thirty.keys().all(|day| after.contains_key(day)),
        "{after:?}"
    );
    // The next real day lets the stray one go as the oldest.
    assert!(
        note(&mut behind, DECEMBER_9 + 30.0 * DAY, HOME, ONE, 700 * GIB),
        "a new day"
    );
    let after = &behind.places[HOME].days;
    assert!(!after.contains_key("1970-01-02"), "{after:?}");
    assert_eq!(after.len(), KEPT, "{after:?}");
}

#[test]
fn a_place_on_another_disk_than_its_days_were_kept_of_starts_again_and_says_none_of_it() {
    let mut kept = Least::default();
    assert!(note(&mut kept, DECEMBER_9, DATA, OTHER, 5 * GIB), "a day");
    assert!(
        note(&mut kept, DECEMBER_9 + DAY, DATA, OTHER, 6 * GIB),
        "another"
    );
    let dir = tempfile::tempdir().unwrap();
    let write = |kept: &Least| {
        fs::write(dir.path().join(FILE), serde_json::to_string(kept).unwrap()).unwrap();
    };
    write(&kept);
    let states = [dir.path()];
    let both = days(&[("2026-12-09", 5 * GIB), ("2026-12-10", 6 * GIB)]);
    let today = "2026-12-10";
    assert_eq!(of(OTHER, &states, today, as_kept(&kept)), both, "its own");
    // A boot gave the number to the disk at another place.
    let moved = |place: &Path| (place == Path::new(HOME)).then_some(OTHER);
    assert_eq!(
        of(OTHER, &states, today, moved),
        Days::new(),
        "a place no longer on the disk its days were kept of says none of them"
    );
    let unmounted = |_: &Path| None;
    assert_eq!(
        of(OTHER, &states, today, unmounted),
        Days::new(),
        "nor one on none"
    );
    assert_eq!(
        of(ONE, &states, today, |_: &Path| Some(ONE)),
        Days::new(),
        "nor are they said of the disk the place is on now"
    );
    // The keeper, reading the place on another disk, starts its days again.
    assert!(
        !note(&mut kept, DECEMBER_9 + DAY + 60.0, DATA, OTHER, 6 * GIB),
        "the same disk, the same least: nothing changes"
    );
    assert!(
        note(&mut kept, DECEMBER_9 + DAY + 120.0, DATA, ONE, 6 * GIB),
        "another disk at the place is a change, though the day has that least"
    );
    let again = least(&[(DATA, ONE, &[("2026-12-10", 6 * GIB)])]);
    assert_eq!(kept, again, "the other disk's days went");
}

#[test]
fn places_past_those_kept_go_the_one_read_longest_ago_first_and_never_the_one_read() {
    let mut kept = Least::default();
    for place in 0..PLACES {
        let at = DECEMBER_9 + DAY * f64::from(u8::try_from(place).unwrap());
        let path = format!("/mnt/{place:02}");
        assert!(note(&mut kept, at, &path, OTHER, GIB), "{path}");
    }
    assert_eq!(kept.places.len(), PLACES, "all of them, at the most kept");
    // A place read for the first time on a day before every other's.
    assert!(
        note(&mut kept, DECEMBER_9 - DAY, HOME, ONE, GIB),
        "one more"
    );
    assert_eq!(kept.places.len(), PLACES, "{:?}", kept.places.keys());
    assert!(kept.places.contains_key(HOME), "the one read is kept");
    assert!(
        !kept.places.contains_key("/mnt/00"),
        "the one whose newest day is oldest went"
    );
    assert!(kept.places.contains_key("/mnt/01"), "and no other");
}

#[test]
fn a_disk_past_a_line_was_last_within_it_on_the_newest_day_whose_least_was() {
    // Days with a gap: no guard ran on the 3rd, which has no reading.
    let kept = days(&[
        ("2026-12-01", 600 * GIB),
        ("2026-12-02", 667 * GIB),
        ("2026-12-04", 667 * GIB + 1),
        ("2026-12-05", 704 * GIB),
    ]);
    let day = |day: &str| day.to_owned();
    assert_eq!(
        since(&kept, 667 * GIB),
        Some(Since::Within(day("2026-12-02"))),
        "a least at the line is within it, and a byte past it isn't"
    );
    assert_eq!(
        since(&kept, 704 * GIB),
        Some(Since::Within(day("2026-12-05"))),
        "within it today, though past it now"
    );
    let each = Since::Each {
        days: 4,
        oldest: day("2026-12-01"),
    };
    assert_eq!(
        since(&kept, 233 * GIB),
        Some(each),
        "no day kept had it within: the four read, not the five the calendar spans"
    );
    assert_eq!(
        since(&Days::new(), 233 * GIB),
        None,
        "no day kept says none"
    );
}

#[test]
fn a_keeper_writes_a_days_least_for_any_account_and_the_next_guard_goes_on_from_it() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    fs::create_dir_all(&state).unwrap();
    let (home, data) = (PathBuf::from(HOME), PathBuf::from(DATA));
    let mut keeper = Keeper::new(state.clone());
    keeper.beat(DECEMBER_9, []);
    assert!(!state.join(FILE).exists(), "with no disk, nothing is kept");
    let both = [(home.clone(), ONE, 700 * GIB), (data, OTHER, 5 * GIB)];
    keeper.beat(DECEMBER_9 + 30.0, both);
    let kept = load(&state);
    let all = least(&[
        (HOME, ONE, &[("2026-12-09", 700 * GIB)]),
        (DATA, OTHER, &[("2026-12-09", 5 * GIB)]),
    ]);
    assert_eq!(kept, all, "each place, its disk and its day");
    let mode = fs::metadata(state.join(FILE)).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o644, "an account that isn't root reads it");
    // A guard started again reads more in use, then less the next day.
    let mut keeper = Keeper::new(state.clone());
    keeper.beat(DECEMBER_9 + 60.0, [(home.clone(), ONE, 720 * GIB)]);
    assert_eq!(load(&state), kept, "the day's least stands");
    keeper.beat(DECEMBER_9 + DAY, [(home, ONE, 650 * GIB)]);
    let kept = load(&state);
    let two = days(&[("2026-12-09", 700 * GIB), ("2026-12-10", 650 * GIB)]);
    assert_eq!(kept.places[HOME].days, two, "a day of its own");
}

#[test]
fn a_file_a_later_guard_wrote_more_into_still_reads_and_one_that_wont_is_set_aside() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let later = format!(
        r#"{{"shape": 2, "places": {{"/home": {{"disk": {ONE}, "kind": "btrfs",
            "days": {{"2026-12-09": 7}}}}}}}}"#
    );
    fs::write(state.join(FILE), later).unwrap();
    let kept = least(&[(HOME, ONE, &[("2026-12-09", 7)])]);
    assert_eq!(load(&state), kept, "what this guard knows of it");
    let torn = "{ not what a guard kept";
    fs::write(state.join(FILE), torn).unwrap();
    assert_eq!(load(&state), Least::default(), "a reader takes it as none");
    assert!(state.join(FILE).exists(), "and leaves it where it is");
    let mut keeper = Keeper::new(state.clone());
    assert_eq!(
        fs::read_to_string(state.join(UNREAD)).unwrap(),
        torn,
        "a keeper sets it aside as it was"
    );
    assert!(!state.join(FILE).exists(), "and starts again");
    keeper.beat(DECEMBER_9, [(PathBuf::from(HOME), ONE, 9)]);
    let again = least(&[(HOME, ONE, &[("2026-12-09", 9)])]);
    assert_eq!(load(&state), again, "from the next beat");
}

#[test]
fn a_write_that_fails_is_tried_again_at_the_next_beat_though_nothing_changed_since() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let mut keeper = Keeper::new(state.clone());
    // A folder where the file goes: nothing renames a file over one.
    fs::create_dir(state.join(FILE)).unwrap();
    let reading = [(PathBuf::from(HOME), ONE, 700 * GIB)];
    keeper.beat(DECEMBER_9, reading.clone());
    assert!(state.join(FILE).is_dir(), "the write failed");
    fs::remove_dir(state.join(FILE)).unwrap();
    keeper.beat(DECEMBER_9 + 60.0, reading);
    let kept = least(&[(HOME, ONE, &[("2026-12-09", 700 * GIB)])]);
    assert_eq!(load(&state), kept, "the same reading, written this time");
    let written = fs::metadata(state.join(FILE)).unwrap().modified().unwrap();
    keeper.beat(DECEMBER_9 + 120.0, [(PathBuf::from(HOME), ONE, 700 * GIB)]);
    let after = fs::metadata(state.join(FILE)).unwrap().modified().unwrap();
    assert_eq!(
        after, written,
        "and once written, not again until it changes"
    );
}

#[test]
fn a_disks_days_are_read_from_each_guard_that_kept_them_the_lesser_where_both_did() {
    let dir = tempfile::tempdir().unwrap();
    let (machines, accounts) = (dir.path().join("machine"), dir.path().join("account"));
    for state in [&machines, &accounts] {
        fs::create_dir_all(state).unwrap();
    }
    let (home, data) = (PathBuf::from(HOME), PathBuf::from(DATA));
    let mut keeper = Keeper::new(machines.clone());
    keeper.beat(
        DECEMBER_9,
        [(home.clone(), ONE, 700 * GIB), (data, OTHER, GIB)],
    );
    keeper.beat(DECEMBER_9 + DAY, [(home.clone(), ONE, 650 * GIB)]);
    let mut keeper = Keeper::new(accounts.clone());
    keeper.beat(DECEMBER_9 + 60.0, [(home.clone(), ONE, 690 * GIB)]);
    keeper.beat(DECEMBER_9 + DAY + 60.0, [(home.clone(), ONE, 660 * GIB)]);
    keeper.beat(DECEMBER_9 + 2.0 * DAY, [(home, ONE, 710 * GIB)]);
    let all = days(&[
        ("2026-12-09", 690 * GIB),
        ("2026-12-10", 650 * GIB),
        ("2026-12-11", 710 * GIB),
    ]);
    let on = |place: &Path| Some(if place == Path::new(HOME) { ONE } else { OTHER });
    let today = "2026-12-11";
    // The lesser is the account's on the 9th and the machine's on the
    // 10th, so neither the folder read first nor the one read last has it.
    for states in [[&*machines, &*accounts], [&*accounts, &*machines]] {
        assert_eq!(of(ONE, &states, today, on), all, "each day's lesser");
    }
    let missing = dir.path().join("no guard runs");
    assert_eq!(
        of(OTHER, &[&missing, &accounts, &machines], today, on),
        days(&[("2026-12-09", GIB)]),
        "a disk one guard alone watches, and a guard that keeps nothing"
    );
    assert_eq!(
        of(9, &[&machines], today, on),
        Days::new(),
        "a disk none watches"
    );
    assert_eq!(
        of(ONE, &[&machines, &accounts], "2026-12-10", on).len(),
        2,
        "a day after today isn't read"
    );
}

/// How long a guard's own thread has to make its first beat.
#[cfg(target_os = "linux")]
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(10);

/// Waits for the guard whose state folder is `state` to have kept a
/// least, and gives what it kept.
#[cfg(target_os = "linux")]
fn kept_by(state: &Path) -> Least {
    let began = test_pace::Timed::start();
    while !state.join(FILE).exists() {
        assert!(began.within(PATIENCE), "{}", began.said(PATIENCE));
        // Asked again shortly: the thread's first beat is its own.
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    load(state)
}

/// The day it is in UTC, as the guard's clock reads it.
#[cfg(target_os = "linux")]
fn today() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    disk_guard::swap::day(now.as_secs_f64())
}

#[cfg(target_os = "linux")]
#[test]
fn each_guard_keeps_the_least_of_the_disks_it_watches_at_its_heartbeat() {
    use crate::daemon::{CALM, Home, tick};
    for scope in [
        disk_guard::config::Scope::System,
        disk_guard::config::Scope::User,
    ] {
        let home = Home::new();
        // A source that is there, so the disk it's on is watched.
        fs::create_dir_all(home.root.join("scratch")).unwrap();
        let mut config = home.config("0%", "0%");
        config.scope = scope;
        let mut guard = home.guard(config);
        let state = home.root.join("state");
        // The beat its thread makes, made here so it has ended.
        guard.beats()();
        assert!(
            !state.join(FILE).exists(),
            "{scope:?}: with no status of its own yet, it names no disk to keep a day of"
        );
        // Its status, which a step writes, names the disks it watches.
        guard.step(&tick(), &CALM).unwrap();
        let before = today();
        guard.beats()();
        let kept = load(&state);
        let watched = &home.status()["filesystems"][0];
        let place = watched["path"].as_str().unwrap();
        let disk = disk_guard::pool::pool(Path::new(place)).unwrap();
        let used = watched["used"].as_u64().unwrap();
        let read = kept.places.get(place);
        assert_eq!(
            read.map(|place| place.disk),
            Some(disk),
            "{scope:?}: {kept:?}"
        );
        let read = &read.unwrap().days;
        // Read as the day it was before the beat or after it.
        let day = [before, today()].into_iter().find_map(|day| read.get(&day));
        assert_eq!(
            day,
            Some(&used),
            "{scope:?}: what its status says, today: {kept:?}"
        );
        assert_eq!(read.len(), 1, "{scope:?}: and no other day: {kept:?}");
        // Its own thread makes the same beat, reading the disk afresh
        // as other cases write to it.
        fs::remove_file(state.join(FILE)).unwrap();
        guard.beat_always().unwrap();
        let again = kept_by(&state);
        let shape = |kept: &Least| -> Vec<(String, u64, usize)> {
            let places = kept.places.iter();
            places
                .map(|(path, place)| (path.clone(), place.disk, place.days.len()))
                .collect()
        };
        assert_eq!(
            shape(&again),
            shape(&kept),
            "{scope:?}: as its thread keeps it"
        );
        let least = again.places[place].days.values().next().unwrap();
        assert!(
            least.abs_diff(used) < GIB,
            "{scope:?}: {again:?} against {used}"
        );
    }
}
