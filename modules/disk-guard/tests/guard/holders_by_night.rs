//! The measure of what holds the disks keeping to its hours: a guard
//! begins one by itself within them alone, once in each, and at once at
//! any hour where a clear was asked for by hand. Which reason begins
//! one, and how old a walk may rest on, are `src/daemon/measuring/why.rs`'s
//! own cases, on hours given as values. Linux only, where a test's guard
//! has a home to measure.

use crate::counting_by_night::{NIGHT, until};
use crate::daemon::{CALM, Home, tick_at, walks};
use disk_guard::clock::Tick;
use disk_guard::daemon::Guard;
use disk_guard::hours::Hours;
use std::fs;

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
    until(&mut guard, NIGHT, &|| !walks(&home, "holders").is_empty());
    let first = began(&home);
    assert!(first.is_some(), "the first measure wasn't kept");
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
    assert!(
        began(&home) >= Some(NIGHT + 60.0),
        "a clear asked for by hand waited for the measure's hours: {:?}",
        began(&home)
    );
}
