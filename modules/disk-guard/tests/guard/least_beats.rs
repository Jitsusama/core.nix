//! Each guard keeps each day's least use of the disks it watches at its
//! heartbeat, the machine's for every account and an account's for its
//! own. Linux only, where a guard's status names its disks by pool.

use disk_guard::least::{FILE, Least, load};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const GIB: u64 = 1 << 30;

/// How long a guard's own thread has to make its first beat.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(10);

/// Waits for the guard whose state folder is `state` to have kept a
/// least, and gives what it kept.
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
