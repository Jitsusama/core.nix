//! Which of a profile's young generations the system daemon lets go,
//! and by what: its own reading of the store's disk, never the band a
//! pass is aimed in or an account asks for. Apart from `collecting.rs`,
//! whose store and generations these cases are made of.

use crate::collecting::{Store, generations};
use crate::daemon::CALM;
use crate::steps::{fill, margin_and_free, writes_a_share};
use crate::surveying::after;
use disk_guard::band::Band;
use disk_guard::units::Size;
use serde_json::json;
use std::io::Read;
use std::time::Duration;

/// The line the store's stand-in logs for the system's generations
/// `numbers` expired under the scheduling `policy`: 5, idle, as a pass
/// short of nearly full expires them, and 0 from there.
fn expired(system: &std::path::Path, numbers: &str, policy: u8) -> String {
    format!(
        "expire -p {} --delete-generations {numbers} {policy}",
        system.display()
    )
}

fn expire(system: &std::path::Path, numbers: &str) -> String {
    expired(system, numbers, 5)
}

/// What the passes journalled say of why each ran, the band it was
/// aimed in and the band its own measure found.
fn aims(store: &Store) -> Vec<[serde_json::Value; 3]> {
    let said = |pass: serde_json::Value| ["why", "band", "measured"].map(|key| pass[key].clone());
    store.passes().into_iter().map(said).collect()
}

// On 18 December 2026 an account's guard, its two-minute rate forecast
// to fill by 18 GiB written in 41 seconds, asked the machine's to
// collect as a filling disk's does. The machine's guard took the band
// asked for as the disk's, and let go about a hundred system
// generations of a disk 63% used.
#[test]
fn a_collect_asked_as_filling_s_takes_no_young_generation_of_a_healthy_store() {
    let store = Store::new();
    let system = generations(&store);
    let mut config = store.config("0%", "0%");
    // Short of its target, so the pass asked for takes what it may.
    config.bands.target = Size::Percent(100.0);
    let mut guard = store.guard(config);
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    store.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    let mut ours = store.asked(&mut guard, &asking, Band::Filling);
    let mut reply = String::new();
    ours.read_to_string(&mut reply).unwrap();
    assert_eq!(
        aims(&store).last(),
        Some(&[json!("collect"), json!("filling"), json!("healthy")]),
        "the ask this case is made of ran no pass aimed at filling on a healthy disk: {reply}"
    );
    assert_eq!(
        store.expired(),
        [expire(&system, "1")],
        "the old one alone, whoever asks in whatever band: {reply}"
    );
}

#[test]
fn a_burst_that_forecasts_filling_takes_no_young_generation_and_a_disk_at_its_line_does() {
    let _held = writes_a_share();
    let store = Store::on_shm();
    let system = generations(&store);
    let (margin, free) = margin_and_free(&store.root);
    let mut config = store.config("0%", "0%");
    config.bands.filling = Size::Bytes(free - margin * 3);
    config.bands.target = Size::Percent(100.0);
    let mut guard = store.guard(config);
    store.step_until(&mut guard, |store| !store.expired().is_empty());
    let start = crate::daemon::wall();
    // Two hundredths of the disk in two seconds reach the line, one
    // more away, within the second, and for minutes after by the rate
    // they leave: a step a second until the survey's spacing lets the
    // forecast's pass go.
    fill(&store.root.join("burst"), margin * 2);
    let stepped_until =
        |guard: &mut disk_guard::daemon::Guard, from: f64, done: &dyn Fn() -> bool| {
            for second in 0..60 {
                if done() {
                    break;
                }
                let at = after(start, from + f64::from(second));
                guard.step(&at, &CALM).unwrap();
            }
        };
    let reached = || aims(&store).last().is_some_and(|aim| aim[0] == "reach");
    stepped_until(&mut guard, 2.0, &reached);
    assert_eq!(
        aims(&store).last(),
        Some(&[json!("reach"), json!("filling"), json!("healthy")]),
        "the burst this case is made of sent no pass for filling on a healthy disk"
    );
    assert_eq!(
        store.expired(),
        [expire(&system, "1")],
        "a forecast alone took a generation under a week old"
    );
    // Past the line, and past the minute a pass that fell short rests.
    fill(&store.root.join("more"), margin * 2);
    stepped_until(&mut guard, 200.0, &|| store.expired().len() > 1);
    assert_eq!(
        store.expired(),
        [expire(&system, "1"), expire(&system, "4")],
        "a disk past its filling line lets its young go, all but the day's last: {:?}",
        aims(&store)
    );
}

#[test]
fn a_nearly_full_disk_takes_each_day_s_last_young_generation_too() {
    let store = Store::new();
    let system = generations(&store);
    let mut guard = store.guard(store.config("100%", "100%"));
    store.step_until(&mut guard, |store| store.expired().len() == 2);
    let mut taken = store.expired();
    taken.sort();
    assert_eq!(
        taken,
        [expired(&system, "1", 0), expired(&system, "4 5", 0)]
    );
}
