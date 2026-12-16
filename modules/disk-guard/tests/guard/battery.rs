//! What a guard's steps do on a battery: routine upkeep waits for the
//! charger, and only a disk its bands let past 70% used, and what an
//! owner that ended left, are still seen to off it.

use crate::daemon::{CALM, Home, ended_tree, on_battery, owned_trees, tick};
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
