//! Each day's least use of each disk: which readings a day keeps, how
//! many days and places are kept, whose days a place's are, since when
//! a disk has been past a line by them, and how a keeper reads and
//! writes its file. That each guard keeps them at its heartbeat is in
//! `least_beats`.

use disk_guard::least::{
    BEFORE, Days, Earlier, FILE, KEPT, Keeper, Least, PLACES, Place, STEP, Since, UNREAD, load,
    note, of, room, since,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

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
            ..Place::default()
        };
        ((*path).to_owned(), place)
    });
    Least {
        places: places.collect(),
        ..Least::default()
    }
}

/// A keeper of the state folder `state`, for any account to read where
/// `shared`, and each line it says from here on.
fn keeping(state: &Path, shared: bool) -> (Keeper, Arc<Mutex<Vec<String>>>) {
    let mut keeper = Keeper::new(state.to_owned(), shared);
    let said = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&said);
    keeper.heard_by(Box::new(move |line| {
        into.lock().unwrap().push(line.to_owned());
    }));
    (keeper, said)
}

/// The file a keeper wrote in `state`, by its inode: a write makes the
/// file anew, so one not written again is the same file.
fn written(state: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(state.join(FILE)).unwrap().ino()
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
fn a_stray_day_is_read_as_a_day_until_thirty_newer_are_kept_or_the_clock_reaches_it() {
    // Neither is told from a real day, which the module says: these
    // pin what each costs.
    let mut kept = Least::default();
    for day in 0..5_u32 {
        let at = DECEMBER_9 + f64::from(day) * DAY;
        assert!(note(&mut kept, at, HOME, ONE, 700 * GIB), "day {day}");
    }
    // One beat with the clock behind, as a boot before its time is set.
    assert!(note(&mut kept, DAY, HOME, ONE, 700 * GIB), "a day in 1970");
    let dir = tempfile::tempdir().unwrap();
    let write = |kept: &Least| {
        fs::write(dir.path().join(FILE), serde_json::to_string(kept).unwrap()).unwrap();
    };
    write(&kept);
    let read = of(ONE, &[dir.path()], "2026-12-13", as_kept(&kept));
    let each = Since::Each {
        days: 6,
        oldest: "1970-01-02".to_owned(),
    };
    assert_eq!(
        since(&read, GIB),
        Some(each),
        "with fewer than thirty kept, the stray day is the oldest said"
    );
    // One beat with the clock a day ahead, then right again: the day
    // it left is that day's own once the clock reaches it, and stands
    // unless the disk falls a step under it.
    let mut ahead = Least::default();
    assert!(
        note(&mut ahead, DECEMBER_9 + DAY, HOME, ONE, GIB),
        "tomorrow"
    );
    assert!(note(&mut ahead, DECEMBER_9, HOME, ONE, 700 * GIB), "today");
    assert!(
        !note(&mut ahead, DECEMBER_9 + DAY + 60.0, HOME, ONE, 700 * GIB),
        "the day's first real reading changes nothing"
    );
    assert_eq!(ahead.places[HOME].days["2026-12-10"], GIB, "{ahead:?}");
    // A key that isn't written as a day is neither said nor kept on.
    let mut odd = least(&[(HOME, ONE, &[("0", 1), ("2026-12-08", 2), ("soon", 3)])]);
    write(&odd);
    let read = of(ONE, &[dir.path()], "2026-12-09", as_kept(&odd));
    assert_eq!(read, days(&[("2026-12-08", 2)]), "only what is a day");
    assert!(note(&mut odd, DECEMBER_9, HOME, ONE, 4), "a new day");
    let only = days(&[("2026-12-08", 2), ("2026-12-09", 4)]);
    assert_eq!(odd.places[HOME].days, only, "the rest went");
    // Days after today are kept to as many as those up to it.
    let ahead: Vec<String> = (2027..2067).map(|year| format!("{year}-01-01")).collect();
    let ahead: Vec<(&str, u64)> = ahead.iter().map(|day| (&**day, GIB)).collect();
    let mut far = least(&[(HOME, ONE, &ahead)]);
    assert!(note(&mut far, DECEMBER_9, HOME, ONE, GIB), "today");
    let after = &far.places[HOME].days;
    assert_eq!(after.len(), KEPT + 1, "today and thirty after: {after:?}");
    assert!(after.contains_key("2027-01-01"), "the nearest stay");
    assert!(!after.contains_key("2057-01-01"), "the farthest went");
}

#[test]
fn a_place_on_another_disk_has_its_days_set_by_and_none_of_them_said_of_that_disk() {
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
    // The place is mounted, on a disk that isn't the one its days were
    // kept of: a boot gave it another number, or another disk is there.
    let moved = |_: &Path| Some(ONE);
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
        of(ONE, &states, today, moved),
        Days::new(),
        "nor are they said of the disk the place is on now"
    );
    // A beat that meets the place on another disk, as between its
    // disk's unmounting and the guard's next look, sets its days by.
    assert!(
        !note(&mut kept, DECEMBER_9 + DAY + 60.0, DATA, OTHER, 6 * GIB),
        "the same disk, the same least: nothing changes"
    );
    assert!(
        note(&mut kept, DECEMBER_9 + DAY + 120.0, DATA, ONE, 6 * GIB),
        "another disk at the place is a change, though the day has that least"
    );
    let set_by = Earlier {
        disk: OTHER,
        days: both.clone(),
        ..Earlier::default()
    };
    let place = &kept.places[DATA];
    assert_eq!(place.disk, ONE, "{place:?}");
    assert_eq!(place.days, days(&[("2026-12-10", 6 * GIB)]), "{place:?}");
    assert_eq!(place.before, [set_by], "the other disk's days are kept");
    write(&kept);
    assert_eq!(
        of(OTHER, &states, today, |_: &Path| Some(OTHER)),
        both,
        "and said again once the place is on their disk"
    );
    assert_eq!(
        of(ONE, &states, today, moved),
        days(&[("2026-12-10", 6 * GIB)]),
        "the reading of the disk beneath is that disk's"
    );
    // Back on its disk, the place goes on from the days set by: a
    // change to write though today has that least already.
    assert!(
        note(&mut kept, DECEMBER_9 + DAY + 180.0, DATA, OTHER, 6 * GIB),
        "taken up again"
    );
    let place = &kept.places[DATA];
    assert_eq!((place.disk, &place.days), (OTHER, &both), "{place:?}");
    assert_eq!(place.before.len(), 1, "the disk beneath's day set by");
    assert_eq!(place.before[0].disk, ONE, "{place:?}");
    // Only the disks it was on last are kept, the one left longest ago
    // going first.
    for disk in 1..=5_u64 {
        assert!(
            note(&mut kept, DECEMBER_9 + DAY + 240.0, DATA, disk, GIB),
            "{disk}"
        );
    }
    let before: Vec<u64> = kept.places[DATA]
        .before
        .iter()
        .map(|earlier| earlier.disk)
        .collect();
    assert_eq!(before, [2, 3, 4], "{BEFORE} of them, the newest last");
}

#[test]
fn a_new_place_takes_the_room_of_one_no_longer_watched_and_never_of_one_that_is() {
    let mut kept = Least::default();
    for place in 0..PLACES {
        let at = DECEMBER_9 + DAY * f64::from(u8::try_from(place).unwrap());
        let path = format!("/mnt/{place:02}");
        assert!(note(&mut kept, at, &path, OTHER, GIB), "{path}");
    }
    // The first kept, read again after every other: its oldest day is
    // the oldest of all, and its newest the newest.
    assert!(
        note(&mut kept, DECEMBER_9 + 20.0 * DAY, "/mnt/00", OTHER, GIB),
        "a second day"
    );
    assert_eq!(kept.places.len(), PLACES, "all of them, at the most kept");
    let all = kept.clone();
    assert!(
        room(&mut kept, "/mnt/03", &|_| true),
        "one kept has its room"
    );
    assert_eq!(kept, all, "and nothing goes for it");
    assert!(
        !room(&mut kept, HOME, &|_| true),
        "with every place kept still watched, a new one has none"
    );
    assert_eq!(kept, all, "and no place watched goes for it");
    let watched = |path: &str| path == "/mnt/01";
    assert!(room(&mut kept, HOME, &watched), "one unwatched makes room");
    assert_eq!(kept.places.len(), PLACES - 1, "{:?}", kept.places.keys());
    assert!(
        !kept.places.contains_key("/mnt/02"),
        "the unwatched one whose newest day is oldest went"
    );
    assert!(
        kept.places.contains_key("/mnt/00") && kept.places.contains_key("/mnt/01"),
        "not the one read since, nor the one watched"
    );
}

#[test]
fn a_guard_watching_more_places_than_are_kept_keeps_the_first_and_writes_once() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, said) = keeping(&state, true);
    let watched = |places: usize| -> Vec<(PathBuf, u64, u64)> {
        let places = (0..places).map(|place| format!("/mnt/{place:02}"));
        places
            .map(|path| (PathBuf::from(path), OTHER, GIB))
            .collect()
    };
    keeper.beat(DECEMBER_9, watched(PLACES + 1));
    let kept = load(&state);
    assert_eq!(kept.places.len(), PLACES, "{:?}", kept.places.keys());
    assert!(!kept.places.contains_key("/mnt/16"), "the one past them");
    let first = written(&state);
    keeper.beat(DECEMBER_9 + 30.0, watched(PLACES + 1));
    assert_eq!(load(&state), kept, "the same places at the next beat");
    assert_eq!(written(&state), first, "and the file isn't written again");
    let crowded = "more than 16 places are watched at once, so no day's least is kept of \
                   /mnt/16";
    {
        let said = said.lock().unwrap();
        assert_eq!(said.len(), 1, "said once: {said:?}");
        assert!(said[0].contains(crowded), "{said:?}");
    }
    // Watching fewer, then as many again, it says so again.
    keeper.beat(DECEMBER_9 + 60.0, watched(PLACES));
    keeper.beat(DECEMBER_9 + 90.0, watched(PLACES + 1));
    assert_eq!(said.lock().unwrap().len(), 2, "said anew");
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
        Some(Since::Within {
            day: day("2026-12-02"),
            after: 2
        }),
        "a least at the line is within it, and a byte past it isn't"
    );
    assert_eq!(
        since(&kept, 704 * GIB),
        Some(Since::Within {
            day: day("2026-12-05"),
            after: 0
        }),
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
    let mut keeper = Keeper::new(state.clone(), true);
    keeper.beat(DECEMBER_9, []);
    assert!(!state.join(FILE).exists(), "with no disk, nothing is kept");
    // A place whose path isn't text has no day kept, and the places
    // beside it in the beat have theirs.
    let unsaid = {
        use std::os::unix::ffi::OsStrExt;
        PathBuf::from(std::ffi::OsStr::from_bytes(b"/mnt/\xff"))
    };
    let all = [
        (unsaid, 9, GIB),
        (home.clone(), ONE, 700 * GIB),
        (data, OTHER, 5 * GIB),
    ];
    keeper.beat(DECEMBER_9 + 30.0, all);
    let kept = load(&state);
    let all = least(&[
        (HOME, ONE, &[("2026-12-09", 700 * GIB)]),
        (DATA, OTHER, &[("2026-12-09", 5 * GIB)]),
    ]);
    assert_eq!(kept, all, "each place, its disk and its day");
    let mode = |state: &Path| fs::metadata(state.join(FILE)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&state), 0o644, "an account that isn't root reads it");
    // A guard started again reads more in use, then less the next day.
    let mut keeper = Keeper::new(state.clone(), true);
    keeper.beat(DECEMBER_9 + 60.0, [(home.clone(), ONE, 720 * GIB)]);
    assert_eq!(load(&state), kept, "the day's least stands");
    keeper.beat(DECEMBER_9 + DAY, [(home.clone(), ONE, 650 * GIB)]);
    let kept = load(&state);
    let two = days(&[("2026-12-09", 700 * GIB), ("2026-12-10", 650 * GIB)]);
    assert_eq!(kept.places[HOME].days, two, "a day of its own");
    // An account's guard keeps its own to its account.
    let own = dir.path().join("own");
    fs::create_dir_all(&own).unwrap();
    let mut keeper = Keeper::new(own.clone(), false);
    keeper.beat(DECEMBER_9, [(home, ONE, GIB)]);
    assert_eq!(mode(&own), 0o600, "its owner's alone");
}

#[test]
fn what_a_later_guard_kept_beside_is_read_past_and_written_back() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let later = format!(
        r#"{{"shape": 2, "places": {{"/home": {{"disk": {ONE}, "kind": "btrfs",
            "before": [{{"disk": 7, "days": {{"2026-12-01": 1}}, "why": "moved"}}],
            "days": {{"2026-12-09": 7}}}}}}}}"#
    );
    fs::write(state.join(FILE), later).unwrap();
    let read = load(&state);
    assert_eq!(read.places[HOME].disk, ONE, "what this guard knows of it");
    assert_eq!(
        read.places[HOME].days,
        days(&[("2026-12-09", 7)]),
        "{read:?}"
    );
    // The first write, at a new day, keeps what it didn't know.
    let mut keeper = Keeper::new(state.clone(), true);
    keeper.beat(DECEMBER_9 + DAY, [(PathBuf::from(HOME), ONE, 9)]);
    let raw = fs::read_to_string(state.join(FILE)).unwrap();
    let written: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let place = &written["places"][HOME];
    assert_eq!(written["shape"], 2, "beside the places: {raw}");
    assert_eq!(place["kind"], "btrfs", "beside a place: {raw}");
    assert_eq!(
        place["before"][0]["why"], "moved",
        "beside a disk before: {raw}"
    );
    assert_eq!(place["days"]["2026-12-10"], 9, "and the new day: {raw}");
}

#[test]
fn a_file_that_isnt_what_a_guard_keeps_is_set_aside_at_the_first_beat_with_a_disk() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let torn = "{ not what a guard kept";
    fs::write(state.join(FILE), torn).unwrap();
    fs::write(state.join(UNREAD), "set aside before").unwrap();
    assert_eq!(load(&state), Least::default(), "a reader takes it as none");
    let (mut keeper, said) = keeping(&state, true);
    keeper.beat(DECEMBER_9, []);
    assert_eq!(
        fs::read_to_string(state.join(FILE)).unwrap(),
        torn,
        "a guard that watches no disk leaves it where it is"
    );
    keeper.beat(DECEMBER_9, [(PathBuf::from(HOME), ONE, 9)]);
    assert_eq!(
        fs::read_to_string(state.join(UNREAD)).unwrap(),
        torn,
        "set aside as it was, over what was set aside before"
    );
    let again = least(&[(HOME, ONE, &[("2026-12-09", 9)])]);
    assert_eq!(load(&state), again, "and the days start again");
    {
        let said = said.lock().unwrap();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("won't read"), "{said:?}");
        assert!(said[0].contains("set aside as"), "{said:?}");
    }
    // One that can't be set aside is written over, and that is said.
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    fs::write(state.join(FILE), torn).unwrap();
    fs::create_dir(state.join(UNREAD)).unwrap();
    fs::write(state.join(UNREAD).join("in the way"), "").unwrap();
    let (mut keeper, said) = keeping(&state, true);
    keeper.beat(DECEMBER_9, [(PathBuf::from(HOME), ONE, 9)]);
    assert_eq!(load(&state), again, "the keeper starts all the same");
    let said = said.lock().unwrap();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].contains("written over, since it can't be set aside"),
        "{said:?}"
    );
}

#[test]
fn a_file_that_cant_be_read_is_left_as_it_is_and_nothing_kept_until_it_can() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    // A folder where the file is: reading it fails, and not for what
    // it holds, as a disk's error does.
    fs::create_dir(state.join(FILE)).unwrap();
    let (mut keeper, said) = keeping(&state, true);
    let reading = [(PathBuf::from(HOME), ONE, 700 * GIB)];
    keeper.beat(DECEMBER_9, reading.clone());
    keeper.beat(DECEMBER_9 + 30.0, reading.clone());
    assert!(state.join(FILE).is_dir(), "left where it is");
    assert!(!state.join(UNREAD).exists(), "and not set aside");
    {
        let said = said.lock().unwrap();
        assert_eq!(said.len(), 1, "said once over two beats: {said:?}");
        assert!(said[0].contains("so no day is kept yet"), "{said:?}");
    }
    // Once it reads, the keeper goes on from what it holds.
    fs::remove_dir(state.join(FILE)).unwrap();
    let before = least(&[(HOME, ONE, &[("2026-12-08", 600 * GIB)])]);
    fs::write(state.join(FILE), serde_json::to_string(&before).unwrap()).unwrap();
    keeper.beat(DECEMBER_9 + 60.0, reading);
    let both = days(&[("2026-12-08", 600 * GIB), ("2026-12-09", 700 * GIB)]);
    assert_eq!(load(&state).places[HOME].days, both, "its days kept");
}

#[test]
fn a_write_that_fails_is_said_once_and_tried_again_though_nothing_changed_since() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, said) = keeping(&state, true);
    let reading = [(PathBuf::from(HOME), ONE, 700 * GIB)];
    keeper.beat(DECEMBER_9, reading.clone());
    let first = written(&state);
    // A folder where the file goes, with something in it: nothing
    // renames a file over one.
    let blocked = |state: &Path| {
        fs::remove_file(state.join(FILE)).unwrap();
        fs::create_dir(state.join(FILE)).unwrap();
        fs::write(state.join(FILE).join("in the way"), "").unwrap();
    };
    blocked(&state);
    keeper.beat(DECEMBER_9 + DAY, reading.clone());
    keeper.beat(DECEMBER_9 + DAY + 30.0, reading.clone());
    assert!(state.join(FILE).is_dir(), "the write failed, twice");
    {
        let said = said.lock().unwrap();
        assert_eq!(said.len(), 1, "said once for as long as it's why: {said:?}");
        assert!(
            said[0].contains("keeping each disk's least use"),
            "{said:?}"
        );
    }
    fs::remove_dir_all(state.join(FILE)).unwrap();
    keeper.beat(DECEMBER_9 + DAY + 60.0, reading.clone());
    let two = days(&[("2026-12-09", 700 * GIB), ("2026-12-10", 700 * GIB)]);
    assert_eq!(
        load(&state).places[HOME].days,
        two,
        "the same reading, written this time"
    );
    let second = written(&state);
    assert_ne!(second, first, "a file made anew");
    keeper.beat(DECEMBER_9 + DAY + 90.0, reading.clone());
    assert_eq!(
        written(&state),
        second,
        "and once written, not again until it changes"
    );
    // A write that fails after one that landed is said anew.
    blocked(&state);
    keeper.beat(DECEMBER_9 + 2.0 * DAY, reading);
    assert_eq!(said.lock().unwrap().len(), 2, "said again");
}

#[test]
fn a_disks_days_are_read_from_each_guard_that_kept_them_the_lesser_where_both_did() {
    let dir = tempfile::tempdir().unwrap();
    let (machines, accounts) = (dir.path().join("machine"), dir.path().join("account"));
    for state in [&machines, &accounts] {
        fs::create_dir_all(state).unwrap();
    }
    let (home, data) = (PathBuf::from(HOME), PathBuf::from(DATA));
    let mut keeper = Keeper::new(machines.clone(), true);
    keeper.beat(
        DECEMBER_9,
        [(home.clone(), ONE, 700 * GIB), (data, OTHER, GIB)],
    );
    keeper.beat(DECEMBER_9 + DAY, [(home.clone(), ONE, 650 * GIB)]);
    let mut keeper = Keeper::new(accounts.clone(), false);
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
