//! What a guard's steps do on a battery: routine upkeep waits for the
//! charger, which the status says, and only a disk its bands let past
//! 70% used, what an owner that ended left, and upkeep three days
//! without a spare moment on the charger are still seen to off it.

use crate::daemon::{CALM, Home, ended_tree, on_battery, owned_trees, tick, tick_at};
use crate::giving_way_steps::room;
use crate::surveying::two_disks;
use disk_guard::config::Source;
use disk_guard::daemon::Senses;
use disk_guard::pool::pool;
use std::sync::Arc;

/// Whether a guard whose healthy band ends at `filling` free, on a
/// disk of a hundred mebibytes with `free` of them free, takes what its
/// routine upkeep owes, trash kept past its days, at a step that
/// senses `senses`.
fn upkept(filling: &str, free: u64, senses: &Senses) -> bool {
    let home = Home::new();
    let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
    let mut guard = home.guard(home.config(filling, "40%"));
    guard.measure_with(Arc::new(move |_| Ok(room(free))));
    guard.step(&tick(), senses).unwrap();
    !expired.exists()
}

// A battery is the person's, whatever its charge: a healthy disk's
// upkeep loses nothing by waiting for the charger, and goes at the
// first step on it. On 15 December a laptop's guard took its upkeep's
// walks off a battery over half, while its person worked on it.
#[test]
fn a_healthy_disks_upkeep_rests_on_any_battery_and_goes_at_the_first_step_on_the_charger() {
    let home = Home::new();
    let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
    let mut guard = home.guard(home.config("30%", "40%"));
    guard.measure_with(Arc::new(|_| Ok(room(31))));
    let rested = [100, 51].map(|charge| {
        guard.step(&tick(), &on_battery(charge)).unwrap();
        expired.exists()
    });
    guard.step(&tick(), &CALM).unwrap();
    assert_eq!(
        (rested, expired.exists()),
        ([true; 2], false),
        "trash kept past its days went on a full battery or one at 51%, with the disk \
         healthy at 31% free under a band that ends at 30%; or stayed at the first \
         step on the charger"
    );
}

// Only where the healthy band lets a disk past 70% used, where no band
// answers it yet, is its upkeep still made off the charger: from 68%
// used, on a battery over half. A band that ends at 70% used answers
// the disk there on any battery, so its upkeep waits as any does: the
// 30% rows stand for a laptop whose person set that band, where the
// battery's rest is whole. Healthy to 75% used is what a guard has
// unless told.
#[test]
fn a_disk_its_bands_let_past_seventy_percent_used_is_upkept_on_a_battery_over_half() {
    let rows = [
        (("15%", 32, 51), true),
        (("15%", 32, 50), false),
        (("15%", 33, 51), false),
        (("25%", 32, 51), true),
        (("25%", 33, 51), false),
        (("29%", 32, 51), true),
        (("30%", 32, 51), false),
    ];
    let found = rows.map(|((filling, free, charge), _)| upkept(filling, free, &on_battery(charge)));
    assert_eq!(
        found,
        rows.map(|(_, upkept)| upkept),
        "by the share free the healthy band ends at, the share free and the battery's \
         charge: a disk at 68% used whose band ends at 85%, 75% or 71% used wasn't \
         upkept on a battery at 51%; or was at 50%, or at 67% used, or under a band \
         that ends at 70% used"
    );
    let saving = Senses {
        saver: true,
        ..on_battery(90)
    };
    let mut stalled = on_battery(90);
    stalled.pressure.io.some = 80.0;
    assert_eq!(
        [&saving, &stalled].map(|senses| upkept("15%", 32, senses)),
        [false; 2],
        "a machine saving power, or one whose tasks stall on the disk 80% of the \
         time, upkept a disk at 68% used off the charger"
    );
}

// When upkeep last ran is kept once for the guard, and its survey
// walks every source: a disk upkept alone off the charger would put
// the others' upkeep off six hours past the charger's coming. So one
// disk that can't wait brings upkeep to every disk watched.
#[test]
fn one_disk_that_cant_wait_brings_upkeep_to_every_disk_on_a_battery_over_half() {
    let found = [32, 33].map(|free| {
        let (first, second) = two_disks();
        let (home, beside) = (Home::within(first), Home::within(second));
        let expired = [&home, &beside].map(|disk| disk.trashed("old.txt", "2020-01-01T00:00:00"));
        let mut config = home.config("15%", "40%");
        let trash = Source::Trash {
            path: beside.root.join("Trash"),
        };
        config.sources.insert("beside".to_owned(), trash);
        let mut guard = home.guard(config);
        let there = pool(&beside.root).unwrap();
        guard.measure_with(Arc::new(move |path| {
            Ok(room(if pool(path)? == there { free } else { 50 }))
        }));
        guard.step(&tick(), &on_battery(51)).unwrap();
        expired.map(|file| file.exists())
    });
    assert_eq!(
        found,
        [[false; 2], [true; 2]],
        "whether each disk's trash kept past its days stays on a battery at 51%, the \
         first disk half free: with the second at 68% used, then at 67%"
    );
}

// An owner that ended leaves builds nothing will use: the pass for its
// tree walks that tree alone and gives room back, so it still runs on
// a battery over half, where upkeep rests. Under half it waits.
#[test]
fn an_ended_owners_build_goes_on_a_battery_over_half_where_upkeep_rests() {
    let found = [51, 50].map(|charge| {
        let home = Home::new();
        let (built, expired) = (
            ended_tree(&home),
            home.trashed("old.txt", "2020-01-01T00:00:00"),
        );
        let mut guard = home.guard(owned_trees(&home));
        guard.measure_with(Arc::new(|_| Ok(room(50))));
        guard.step(&tick(), &on_battery(charge)).unwrap();
        (built.exists(), expired.exists())
    });
    assert_eq!(
        found,
        [(false, true), (true, true)],
        "whether an ended owner's build and trash kept past its days stay, on a healthy \
         disk off the charger: with the battery at 51%, then at 50%"
    );
}

const DAY: f64 = 86_400.0;

/// A tick `days` after the wall time `at`, an hour and as long into a
/// boot that hasn't been suspended.
fn days_on(at: f64, days: f64) -> disk_guard::clock::Tick {
    disk_guard::clock::Tick {
        wall: at + days * DAY,
        ..tick_at(3600.0 + days * DAY)
    }
}

// A guard that rests says nothing else of why a healthy disk's trash
// stands: from the first step off the charger its status says routine
// work waits for it, on a charger saving power that it waits for
// that to end, and on the charger nothing. Three days on a charger
// saving power pass with no word of a battery, which it isn't on,
// and three off one saving power with none either: saving holds
// upkeep on a battery too, so the status names both waits and
// promises nothing.
#[test]
fn the_status_says_what_routine_work_waits_for_from_the_first_step_off_the_charger() {
    let saving = Senses {
        saver: true,
        ..CALM
    };
    let saving_off = Senses {
        saver: true,
        ..on_battery(100)
    };
    let both = "the charger and for power saving to end";
    let said = [on_battery(100), saving, saving_off, CALM].map(|senses| {
        let home = Home::new();
        let mut guard = home.guard(home.config("30%", "40%"));
        guard.measure_with(Arc::new(|_| Ok(room(50))));
        guard.step(&tick(), &senses).unwrap();
        home.status()["routine"].clone()
    });
    assert_eq!(
        said,
        [
            serde_json::json!({ "waits_for": "the charger" }),
            serde_json::json!({ "waits_for": "power saving to end" }),
            serde_json::json!({ "waits_for": both }),
            serde_json::Value::Null,
        ],
        "what the status says of routine work after one step on a full battery, on a \
         charger saving power, on a full battery saving power, and on the charger"
    );
    let at = crate::daemon::wall().floor();
    let after_three = [saving, saving_off].map(|senses| {
        let home = Home::new();
        let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
        let mut guard = home.guard(home.config("30%", "40%"));
        guard.measure_with(Arc::new(|_| Ok(room(50))));
        guard.step(&days_on(at, 0.0), &senses).unwrap();
        guard.step(&days_on(at, 3.0), &senses).unwrap();
        (home.status()["routine"].clone(), expired.exists())
    });
    assert_eq!(
        after_three,
        [
            (
                serde_json::json!({ "waits_for": "power saving to end" }),
                true
            ),
            (serde_json::json!({ "waits_for": both }), true),
        ],
        "what the status says of routine work, and whether trash kept past its days \
         stands, three days into a charger saving power and into a full battery \
         saving power"
    );
}

// A laptop opened only off the charger would have no upkeep for as
// long as it was. Three days from the last spare moment on one, or
// from a guard's first look where it remembers none, upkeep goes on a
// battery over half, and the status says since when. A guard started
// meanwhile counts the same three days.
#[test]
fn upkeep_goes_on_a_battery_over_half_three_days_after_the_last_spare_moment() {
    let at = crate::daemon::wall().floor();
    let rows = [
        ((3.0, 51, false), (true, true)),
        ((3.0, 51, true), (true, true)),
        ((3.0, 50, false), (false, true)),
        ((2.99, 51, false), (false, false)),
    ];
    let found = rows.map(|((days, charge, restarted), _)| {
        let home = Home::new();
        let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
        let begun = || {
            let mut guard = home.guard(home.config("30%", "40%"));
            guard.measure_with(Arc::new(|_| Ok(room(50))));
            guard
        };
        let mut guard = begun();
        guard.step(&days_on(at, 0.0), &on_battery(100)).unwrap();
        if restarted {
            guard = begun();
        }
        guard.step(&days_on(at, days), &on_battery(charge)).unwrap();
        let since = home.status()["routine"]["bound_since"].as_f64();
        (!expired.exists(), since == Some(at + 3.0 * DAY))
    });
    assert_eq!(
        found,
        rows.map(|(_, upkept)| upkept),
        "by the days since a guard's first look, off the charger, the battery's charge \
         and whether a guard was started between: whether trash kept past its days \
         went, and whether the status says the three days passed at their end"
    );
}

// A clock set back leaves the last spare moment and the last upkeep
// dated ahead of it, and three days counted from either would begin
// only once the clock caught up: they are counted from the look that
// finds the moment so, and an upkeep dated ahead is as none. A clock
// that only read early and is put right finds the moment kept, so no
// three days are skipped.
#[test]
fn a_spare_moment_dated_ahead_of_the_clock_is_counted_from_the_look_that_finds_it() {
    let at = crate::daemon::wall().floor();
    let home = Home::new();
    let begun = || {
        let mut guard = home.guard(home.config("30%", "40%"));
        guard.measure_with(Arc::new(|_| Ok(room(50))));
        guard
    };
    let upkept = home.trashed("first.txt", "2020-01-01T00:00:00");
    begun().step(&days_on(at, 10.0), &CALM).unwrap();
    assert!(!upkept.exists(), "upkeep is made on the charger");
    let mut guard = begun();
    guard.step(&days_on(at, 0.0), &on_battery(100)).unwrap();
    let found = [3.0, 10.1, 13.0].map(|days| {
        let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
        guard.step(&days_on(at, days), &on_battery(51)).unwrap();
        let since = home.status()["routine"]["bound_since"].as_f64();
        (!expired.exists(), since.map(|since| (since - at) / DAY))
    });
    assert_eq!(
        found,
        [(true, Some(3.0)), (false, None), (true, Some(13.0))],
        "whether trash kept past its days went on a battery at 51%, and the days into \
         the case the status says the bound passed at: three days after a guard found \
         its last spare moment and upkeep, made on the charger, dated ten days ahead; \
         a tenth of a day after that moment, the clock put right; and three days \
         after it"
    );
}

// The three days are the wall clock's, asleep or off included: a
// laptop shut for them and opened off the charger has had no upkeep
// for as long, and gets it once it has been awake ten minutes.
#[test]
fn days_asleep_off_the_charger_count_toward_the_three() {
    let at = crate::daemon::wall().floor();
    let home = Home::new();
    let mut guard = home.guard(home.config("30%", "40%"));
    guard.measure_with(Arc::new(|_| Ok(room(50))));
    guard.step(&days_on(at, 0.0), &on_battery(100)).unwrap();
    let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
    let woken = [5.0, 605.0].map(|awake| {
        let tick = disk_guard::clock::Tick {
            wall: at + 3.0 * DAY + awake,
            suspended: 3.0 * DAY,
            ..tick_at(3600.0 + awake)
        };
        guard.step(&tick, &on_battery(51)).unwrap();
        !expired.exists()
    });
    assert_eq!(
        woken,
        [false, true],
        "whether trash kept past its days went on a battery at 51%, five seconds and \
         ten minutes after a wake from three days asleep off the charger"
    );
}

// What makes upkeep due at once, a new boot here, is no three days'
// wait: a week off the charger would otherwise be walked on its
// battery at every boot.
#[test]
fn a_boot_past_the_bound_brings_no_upkeep_before_its_own_three_days() {
    let at = crate::daemon::wall().floor();
    let home = Home::new();
    let begun = || {
        let mut guard = home.guard(home.config("30%", "40%"));
        guard.measure_with(Arc::new(|_| Ok(room(50))));
        guard
    };
    let mut guard = begun();
    guard.step(&days_on(at, 0.0), &on_battery(100)).unwrap();
    let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
    guard.step(&days_on(at, 3.0), &on_battery(51)).unwrap();
    assert!(!expired.exists(), "the bound let upkeep go at three days");
    let mut booted = begun();
    let found = [3.3, 6.0].map(|days| {
        let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
        let tick = disk_guard::clock::Tick {
            wall: at + days * DAY,
            boot: "the next boot".to_owned(),
            ..tick_at(3600.0 + days * DAY)
        };
        booted.step(&tick, &on_battery(51)).unwrap();
        !expired.exists()
    });
    assert_eq!(
        found,
        [false, true],
        "whether trash kept past its days went on a battery at 51%, at a new boot's \
         guard a third of a day and three days after upkeep the bound let go"
    );
}

// What the bound let go waits three days again, not upkeep's six
// hours, or a week off the charger would be walked four times a day
// on its battery. The charger's coming starts the days over.
#[test]
fn upkeep_the_bound_let_go_waits_three_days_more_and_the_charger_starts_them_over() {
    let at = crate::daemon::wall().floor();
    let home = Home::new();
    let mut guard = home.guard(home.config("30%", "40%"));
    guard.measure_with(Arc::new(|_| Ok(room(50))));
    guard.step(&days_on(at, 0.0), &on_battery(100)).unwrap();
    let steps = [
        (3.0, on_battery(51)),
        (3.3, on_battery(51)),
        (6.0, on_battery(51)),
        (6.3, CALM),
        (9.2, on_battery(51)),
        (9.3, on_battery(51)),
    ];
    let found = steps.map(|(days, senses)| {
        let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
        guard.step(&days_on(at, days), &senses).unwrap();
        let bound = home.status()["routine"]["bound_since"].as_f64();
        (!expired.exists(), bound.map(|since| (since - at) / DAY))
    });
    assert_eq!(
        found,
        [
            (true, Some(3.0)),
            (false, Some(3.0)),
            (true, Some(3.0)),
            (true, None),
            (false, None),
            (true, Some(9.3)),
        ],
        "whether trash kept past its days went, and the days into the case the status \
         says the bound passed at: on a battery at 51% three days after the first \
         look, 3.3 days after it, six days after it; on the charger at 6.3 days; and \
         on the battery again at 9.2 and at 9.3 days"
    );
}
