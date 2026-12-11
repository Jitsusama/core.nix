//! The measure of what holds the disks keeping to its hours: a guard
//! begins one by itself within them alone, once in each, and at once at
//! any hour where a clear was asked for by hand. Which reason begins
//! one, and how old a walk may rest on, are `src/daemon/measuring/why.rs`'s
//! own cases, on hours given as values; here a guard is held to them: one
//! a hold or its own end cut short goes on in its hours and no sooner,
//! one a clear asked for goes on at once, a night's measure rests no
//! place on a walk from before its hours, and the guard says each in its
//! log as it happens. Linux only, where a test's guard has a home to
//! measure.

use crate::counting_by_night::{NIGHT, heard_only, until};
use crate::daemon::{CALM, Home, tick_at, walks};
use disk_guard::clock::{Tick, stamp};
use disk_guard::daemon::Guard;
use disk_guard::holders::{COSTLY, LastWalk, Sized, Unkept, places};
use disk_guard::hours::Hours;
use disk_guard::units::Size;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Half a day, in seconds.
const HALF: f64 = 12.0 * 3600.0;

/// The two halves of the day as a measure's hours, the one `NIGHT`
/// falls in first, whatever the test's own time: twelve hours on falls
/// in the other.
fn halves() -> [Hours; 2] {
    let [morning, evening] = ["00:00-12:00", "12:00-00:00"].map(|half| Hours::parse(half).unwrap());
    if morning.hold_at(NIGHT) {
        [morning, evening]
    } else {
        [evening, morning]
    }
}

/// A guard of `home`, a scratch in it to size, that measures what holds
/// its disks within `hours` alone.
fn keeping(home: &Home, hours: Hours) -> Guard {
    home.cold_scratch("build");
    let mut config = crate::unpaced(home.config("100%", "100%"));
    config.holders.hours = Some(hours);
    Guard::new(config, &home.places()).unwrap()
}

/// Each line `guard` says of a measure from now on, as it says them.
fn hearing(guard: &mut Guard) -> Arc<Mutex<Vec<String>>> {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&lines);
    guard.measure_heard_by(Arc::new(move |line: &str| {
        into.lock().unwrap().push(line.to_owned());
    }));
    lines
}

/// A guard as `keeping`'s, which heeds the writers' hold `mark`, with
/// what it says of a measure.
fn heeding(home: &Home, hours: Hours, mark: &Path) -> (Guard, Arc<Mutex<Vec<String>>>) {
    let mut config = crate::unpaced(home.config("100%", "100%"));
    config.holders.hours = Some(hours);
    config.writer_holds = vec![mark.to_owned()];
    let mut guard = Guard::new(config, &home.places()).unwrap();
    let heard = hearing(&mut guard);
    (guard, heard)
}

/// Holds that the first lines `heard` are those `said`, each holding
/// the words given for it: a measure begun may end, and say so, at
/// any step after.
fn heard_first(heard: &Mutex<Vec<String>>, said: &[&str]) {
    let heard = heard.lock().unwrap();
    assert!(heard.len() >= said.len(), "fewer lines: {heard:?}");
    for (line, words) in heard.iter().zip(said) {
        assert!(line.contains(words), "{words:?} isn't in {line:?}");
    }
}

/// Has the measure `guard` begins at `wall`, or a step on where a
/// clear's pass comes first, cut short by a writers' hold, `mark`,
/// which ends once the journal holds the measure's walk.
/// A measure reads the sizes the last kept before it sizes a place, so
/// a pipe in their place holds its thread until the hold has begun.
fn cut_short(home: &Home, guard: &mut Guard, mark: &Path, wall: f64) {
    let kept = home.root.join("state/sized.json");
    crate::collecting::silent_pipe(&kept);
    stepped(guard, wall);
    assert!(
        began(home).is_some_and(|began| began <= wall + 5.0),
        "no measure began at once"
    );
    fs::write(mark, "").unwrap();
    stepped(guard, wall + 30.0);
    let writing = || {
        fs::File::options()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&kept)
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    while writing().is_err() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    until(guard, wall + 60.0, &|| !walks(home, "holders").is_empty());
    let walked = walks(home, "holders");
    assert_eq!(
        (walked.len(), &walked[0]["cut_short"]),
        (1, &serde_json::json!(true)),
        "the hold didn't cut the measure short: {walked:?}"
    );
    fs::remove_file(mark).unwrap();
    // The pipe, where the measure cut short kept nothing in its place:
    // the next measure's thread would wait on it for good.
    if fs::metadata(&kept).is_ok_and(|kept| !kept.is_file()) {
        fs::remove_file(&kept).unwrap();
    }
}

/// Steps `guard` five times from the wall time `wall`, five seconds
/// apart: more than a measure due needs to begin, which begins at the
/// first.
fn stepped(guard: &mut Guard, wall: f64) {
    for nth in 0..5 {
        let after = f64::from(nth) * 5.0;
        let tick = Tick {
            wall: wall + after,
            ..tick_at(after)
        };
        guard.step(&tick, &CALM).unwrap();
    }
}

/// When the measure the guard of `home` keeps began, if it keeps one: a
/// measure is kept as it begins, so this needs no turn of its thread.
fn began(home: &Home) -> Option<f64> {
    home.memory()["holders_measured"]["at"].as_f64()
}

// On 10 December the account's guard measured at 15:19 and 20:20, 7 GB
// read each time beside the person at the machine.
#[test]
fn a_guard_begins_a_measure_by_itself_only_within_its_hours() {
    let begun = halves().map(|hours| {
        let home = Home::new();
        let mut guard = keeping(&home, hours);
        stepped(&mut guard, NIGHT);
        began(&home).is_some()
    });
    assert_eq!(
        begun,
        [true, false],
        "a guard measures within its hours, and outside them doesn't"
    );
}

#[test]
fn a_guard_measures_once_in_its_hours_waits_out_the_day_and_measures_the_night_after() {
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = keeping(&home, night);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "holders").is_empty());
    let first = began(&home);
    assert_eq!(first, Some(NIGHT), "the first measure wasn't kept");
    // What the log says of it, from the guard's own calls.
    let at = stamp(NIGHT);
    let begins = format!("begins at {at}, the first in its hours, {night}: it sizes ");
    heard_only(&heard, &[&begins, &format!("begun at {at} read ")]);
    // Its scratch is there to walk, and the trash it also names isn't.
    let ended = "of 2 places it walked 1, 0 resting on their last walk and 0 spared by their \
                 stamps, 1 not there to walk";
    assert!(
        heard.lock().unwrap()[1].ends_with(ended),
        "what a measure did isn't said as it ends: {heard:?}"
    );
    // Ten minutes on in the same hours, then by day.
    for wall in [NIGHT + 600.0, NIGHT + HALF] {
        stepped(&mut guard, wall);
        assert_eq!(
            began(&home),
            first,
            "a second measure began {} s after the first, before the next night",
            wall - NIGHT
        );
    }
    stepped(&mut guard, NIGHT + 2.0 * HALF);
    assert!(
        began(&home) > first,
        "no measure began in the next night's hours: the one kept began at {:?}",
        began(&home)
    );
}

#[test]
fn a_clear_asked_for_by_hand_is_measured_at_once_outside_its_hours_too() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    stepped(&mut guard, NIGHT);
    assert_eq!(began(&home), None, "a measure began outside its hours");
    // A clear of a folder with nothing in it to clear still asks one.
    let empty = home.root.join("scratch/nothing-here");
    fs::create_dir_all(&empty).unwrap();
    disk_guard::clears::ask(&home.root.join("state"), &empty, NIGHT + 60.0).unwrap();
    stepped(&mut guard, NIGHT + 60.0);
    // The clear's pass ends at the first step, and asks for it.
    assert_eq!(
        began(&home),
        Some(NIGHT + 65.0),
        "a clear asked for by hand waited for the measure's hours, or a step more"
    );
}

// A night's measure stood down for a call at 06:58 began again as the
// call ended, at 09:30 beside the person: the read by day the hours
// are there to stop.
#[test]
fn a_nights_measure_a_hold_cut_short_goes_on_in_its_hours_and_no_sooner() {
    let home = Home::new();
    home.cold_scratch("build");
    let [night, _] = halves();
    let mark = home.root.join("hold");
    let (mut guard, heard) = heeding(&home, night, &mark);
    cut_short(&home, &mut guard, &mark, NIGHT);
    // The hold over, by day.
    stepped(&mut guard, NIGHT + HALF);
    let goes_on = format!("goes on in its hours, {night}");
    heard_only(
        &heard,
        &[
            &format!("begins at {}, the first in its hours", stamp(NIGHT)),
            &format!("stands down for the writers' hold, keeping what it sized, and {goes_on}"),
            &format!("begun at {} was cut short, having read ", stamp(NIGHT)),
            "hasn't been measured whole yet and is next in its hours",
        ],
    );
    assert_eq!(began(&home), Some(NIGHT), "it began again by day");
    assert!(
        heard.lock().unwrap()[2].ends_with(&format!("and it {goes_on}")),
        "a measure cut short doesn't say when it goes on: {heard:?}"
    );
    // A guard started again by day finds it unfinished, and waits too.
    drop(guard);
    let (mut again, heard) = heeding(&home, night, &mark);
    stepped(&mut again, NIGHT + HALF + 60.0);
    heard_only(&heard, &["hasn't been measured whole yet"]);
    stepped(&mut again, NIGHT + 2.0 * HALF);
    assert_eq!(
        began(&home),
        Some(NIGHT + 2.0 * HALF),
        "no measure began in the next night's hours"
    );
    heard_first(
        &heard,
        &[
            "hasn't been measured whole yet",
            "the last having been cut short",
        ],
    );
}

#[test]
fn a_measure_a_clear_asked_for_goes_on_at_once_cut_short_by_a_hold_or_the_guards_end() {
    for started_again in [false, true] {
        let home = Home::new();
        home.cold_scratch("build");
        let [_, day] = halves();
        let mark = home.root.join("hold");
        let (mut guard, _) = heeding(&home, day, &mark);
        let empty = home.root.join("scratch/nothing-here");
        fs::create_dir_all(&empty).unwrap();
        disk_guard::clears::ask(&home.root.join("state"), &empty, NIGHT).unwrap();
        cut_short(&home, &mut guard, &mark, NIGHT);
        let (mut guard, heard) = if started_again {
            drop(guard);
            heeding(&home, day, &mark)
        } else {
            let heard = hearing(&mut guard);
            (guard, heard)
        };
        stepped(&mut guard, NIGHT + 120.0);
        assert_eq!(
            began(&home),
            Some(NIGHT + 120.0),
            "one a clear asked for waited for its hours: the guard started again, \
             {started_again}"
        );
        let begins = format!(
            "begins at {}, a clear having been asked for",
            stamp(NIGHT + 120.0)
        );
        heard_first(&heard, &[&begins]);
    }
}

/// How many places the first measure of a guard rested, each having
/// been walked at cost a minute before `hours` began: a guard of
/// those hours, or of any where none, its disk nearly full or only
/// filling.
fn rested(hours: Option<Hours>, since: f64, nearly_full: bool) -> Option<u64> {
    let home = Home::new();
    // Nothing a pass takes: a clear ends the rest of the place it
    // took from.
    fs::create_dir_all(home.root.join("scratch/in-use")).unwrap();
    let mut config = crate::unpaced(home.config("100%", "100%"));
    config.holders.hours = hours;
    if nearly_full {
        config.bands.nearly_full = Size::Percent(100.0);
    }
    let walked = |path: &Path| {
        let folder = fs::metadata(path).ok()?;
        Some(LastWalk {
            at: NIGHT - since - 60.0,
            bytes: 4096,
            seconds: 1.0,
            read: Some(COSTLY),
            unkept: Some(Unkept::Unstamped),
            folder: Some((folder.dev(), folder.ino())),
        })
    };
    let kept = Sized {
        boot: None,
        places: BTreeMap::new(),
        walks: places(&config)
            .into_iter()
            .filter_map(|place| Some((walked(&place.path)?, place.path)))
            .map(|(walk, path)| (path, walk))
            .collect(),
    };
    assert!(!kept.walks.is_empty(), "no place of the guard's is there");
    let state = home.root.join("state");
    fs::create_dir_all(&state).unwrap();
    fs::write(state.join("sized.json"), serde_json::to_vec(&kept).unwrap()).unwrap();
    let mut guard = Guard::new(config, &home.places()).unwrap();
    until(&mut guard, NIGHT, &|| !walks(&home, "holders").is_empty());
    walks(&home, "holders")[0]["rested"].as_u64()
}

// A day's rest handed every other night the sizes of the night before,
// and on a nearly full disk hid which place grew.
#[test]
fn a_nights_measure_rests_no_place_on_a_walk_from_before_its_hours() {
    let [night, _] = halves();
    let since = night
        .held_for_at(NIGHT)
        .expect("the half of the day named for `NIGHT` holds it");
    assert!(
        rested(None, since, false) > Some(0),
        "at any hour a place walked at cost within the day rests"
    );
    assert_eq!(
        rested(Some(night), since, false),
        Some(0),
        "a night's measure rested places on walks made before its hours"
    );
    assert_eq!(
        rested(None, since, true),
        Some(0),
        "a measure on a nearly full disk rested places"
    );
}
