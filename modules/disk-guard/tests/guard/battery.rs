//! What a guard's steps do on a battery: routine upkeep waits for the
//! charger, and only a disk its bands let past 70% used is still
//! upkept off it.

use crate::daemon::{CALM, Home, tick};
use crate::giving_way_steps::room;
use disk_guard::daemon::Senses;
use disk_guard::moments::Power;
use std::sync::Arc;

/// What a machine senses off the charger with its battery at `charge`
/// percent, calm otherwise.
fn on_battery(charge: u8) -> Senses {
    Senses {
        power: Power {
            on_charger: false,
            battery: Some(charge),
        },
        ..CALM
    }
}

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
// the disk there on any battery, so its upkeep waits as any does.
#[test]
fn a_disk_its_bands_let_past_seventy_percent_used_is_upkept_on_a_battery_over_half() {
    let rows = [
        (("15%", 32, 51), true),
        (("15%", 32, 50), false),
        (("15%", 33, 51), false),
        (("29%", 32, 51), true),
        (("30%", 32, 51), false),
    ];
    let found = rows.map(|((filling, free, charge), _)| upkept(filling, free, &on_battery(charge)));
    assert_eq!(
        found,
        rows.map(|(_, upkept)| upkept),
        "by the share free the healthy band ends at, the share free and the battery's \
         charge: a disk at 68% used whose band ends at 85% or at 71% used wasn't \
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
