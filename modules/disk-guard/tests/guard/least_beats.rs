//! Each guard keeps each day's least use of the disks it watches at its
//! heartbeat, the machine's for every account and an account's for its
//! own. Linux only, where a guard's status names its disks by pool.

use disk_guard::least::{FILE, Least, load};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const GIB: u64 = 1 << 30;

/// Waits for the guard whose state folder is `state` to have kept a
/// least, and gives what it kept.
#[track_caller]
fn kept_by(state: &Path) -> Least {
    // The thread's first beat is its own, made when it gets a turn.
    crate::waiting::until("the guard's own thread to keep a least", || {
        state.join(FILE).exists()
    });
    load(state)
}

/// The day it is in UTC, as the guard's clock reads it.
pub(crate) fn today() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    disk_guard::swap::day(now.as_secs_f64())
}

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
        // The machine's is every account's to read, an account's its own.
        let mode = fs::metadata(state.join(FILE)).unwrap().permissions();
        let shared = scope == disk_guard::config::Scope::System;
        let meant = if shared { 0o644 } else { 0o600 };
        assert_eq!(mode.mode() & 0o777, meant, "{scope:?}: whose it is");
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
        // Read as the day it was before the beat or after it, and of
        // the disk as the beat's own measure found it, a moment after
        // the status's, as other cases write to it.
        let day = [before, today()].into_iter().find_map(|day| read.get(&day));
        assert!(
            day.is_some_and(|least| least.abs_diff(used) < GIB),
            "{scope:?}: about what its status says, today: {kept:?} against {used}"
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

// A guard's heartbeat measures through what its guard was handed, in
// the status it writes and the least it keeps: a case that stands in
// for a disk's room would otherwise read the machine's own at each
// beat. Both are of one measure: asked a second time for its day, a
// disk that stopped answering held the heartbeat's thread on a
// measure no beat counts as out, and no beat was left to stamp the
// status. One that fails is the answer all the same: asked again
// for it, the disk that stops answering, which ends on a failure
// more often than on a read, was the one asked twice.
#[test]
fn a_guard_s_heartbeat_measures_as_its_guard_was_handed() {
    use crate::daemon::{CALM, Home, tick};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    let home = Home::new();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let mut guard = home.guard(home.config("0%", "0%"));
    let free = Arc::new(AtomicU64::new(61));
    let read = Arc::clone(&free);
    let asked = Arc::new(AtomicU64::new(0));
    let asks = Arc::clone(&asked);
    guard.measure_with(Arc::new(move |_| {
        asks.fetch_add(1, Ordering::Relaxed);
        match read.load(Ordering::Relaxed) {
            0 => Err(std::io::Error::other("no room read")),
            free => Ok(disk_guard::band::Space {
                total: 100 * GIB,
                free: free * GIB,
                btrfs: None,
            }),
        }
    }));
    guard.step(&tick(), &CALM).unwrap();
    free.store(57, Ordering::Relaxed);
    let stepped = asked.load(Ordering::Relaxed);
    guard.beats()();
    let beaten = asked.load(Ordering::Relaxed) - stepped;
    let watched = &home.status()["filesystems"][0];
    let place = watched["path"].as_str().unwrap();
    let kept = load(&home.root.join("state"));
    let least: Vec<_> = (kept.places.get(place))
        .map(|place| place.days.values().copied().collect())
        .unwrap_or_default();
    assert_eq!(
        (watched["free"].as_u64(), least, beaten),
        (Some(57 * GIB), vec![43 * GIB], 1),
        "a beat read the machine's own disk under a guard handed a measure, or asked \
         the disk more than the once: {kept:?}"
    );
    free.store(0, Ordering::Relaxed);
    guard.beats()();
    let failed = asked.load(Ordering::Relaxed) - stepped - beaten;
    let status = home.status();
    let why = status["filesystems"][0]["unmeasured"]["why"].as_str();
    assert_eq!(
        (failed, why),
        (1, Some("no room read")),
        "a heartbeat whose measure failed asked the disk again, or left it said \
         measured: {status}"
    );
}

// A beat of the heartbeat's thread that unwinds ends that beat
// alone, and its thread makes the next with the same beat. What the
// unwound one had read of a disk before it unwound stayed for the
// next, which found it ahead of its own reading of that place and
// kept it as its day: the first disk a beat asks answers 61 free of
// 100 and the second unwinds, and at the beat after each answers 57.
#[test]
fn a_beat_that_unwound_leaves_no_reading_for_the_next_to_keep() {
    use crate::daemon::{CALM, Home, tick};
    use crate::giving_way_steps::{resting, room};
    use disk_guard::config::Source;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    const MIB: u64 = 1 << 20;
    let (first, second) = crate::surveying::two_disks();
    let (home, beside) = (Home::within(first), second.path().join("scratch"));
    // A source's folder that is there on each, so both are watched.
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    fs::create_dir_all(&beside).unwrap();
    // Which beat it is, none yet at 0, and how many disks it asked.
    let (nth, asked) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let (beat_of, asks) = (Arc::clone(&nth), Arc::clone(&asked));
    let mut config = resting(&home);
    let scratch = Source::Scratch {
        path: beside,
        healthy: None,
    };
    config.sources.insert("beside".to_owned(), scratch);
    let mut guard = disk_guard::daemon::Guard::new(config, &home.places()).unwrap();
    guard.measure_with(Arc::new(move |_| {
        let asked = asks.fetch_add(1, Ordering::Relaxed);
        match (beat_of.load(Ordering::Relaxed), asked) {
            (0, _) => Ok(room(50)),
            (1, 0) => Ok(room(61)),
            (1, _) => panic!("the measure unwinds, as the case means"),
            _ => Ok(room(57)),
        }
    }));
    guard.step(&tick(), &CALM).unwrap();
    let mut beat = guard.beats();
    asked.store(0, Ordering::Relaxed);
    nth.store(1, Ordering::Relaxed);
    let unwound = catch_unwind(AssertUnwindSafe(&mut beat)).is_err();
    nth.store(2, Ordering::Relaxed);
    beat();
    let kept = load(&home.root.join("state"));
    let days: Vec<Vec<u64>> = (kept.places.values())
        .map(|place| place.days.values().copied().collect())
        .collect();
    assert_eq!(
        (unwound, days),
        (true, vec![vec![43 * MIB]; 2]),
        "the beat whose second measure unwound didn't unwind; or the beat after kept, \
         as a disk's day, other than the 43 of 100 in use it read itself, as the 39 \
         the unwound beat read of the first disk: {kept:?}"
    );
}
