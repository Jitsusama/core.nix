//! Which of a profile's young generations the system daemon lets go,
//! and by what: its own reading of the store's disk, never the band a
//! pass is aimed in or an account asks for. Apart from `collecting.rs`,
//! whose store and generations these cases are made of.

use crate::collecting::{Store, generations};
use crate::daemon::{CALM, tick};
use crate::surveying::after;
use disk_guard::band::{Band, Space};
use disk_guard::plan::Class;
use disk_guard::units::Size;
use serde_json::json;
use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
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

const GIB: u64 = 1 << 30;

/// The system's guard over a store whose disk reads as a case says: of
/// 1000 GiB, filling under 300 GiB free, with what the case's last
/// step said free. No write to a real disk shows a rate held a quarter
/// of an hour, or a line crossed within a pass's rest and no faster.
struct Disk {
    guard: disk_guard::daemon::Guard,
    free: Arc<AtomicU64>,
    start: f64,
}

impl Disk {
    /// One short of its target whatever it frees, so each pass takes
    /// what it may, and nearly full under `nearly_full` free.
    fn of(store: &Store, nearly_full: &str) -> Disk {
        let mut config = store.config("30%", nearly_full);
        config.bands.target = Size::Percent(100.0);
        let mut guard = store.guard(config);
        let free = Arc::new(AtomicU64::new(380 * GIB));
        let read = Arc::clone(&free);
        guard.measure_with(Arc::new(move |_| {
            Ok(Space {
                total: 1000 * GIB,
                free: read.load(Ordering::Relaxed),
                btrfs: None,
            })
        }));
        Disk {
            guard,
            free,
            start: crate::daemon::wall(),
        }
    }

    /// A step `second` seconds in, the disk reading `free` bytes free.
    fn step(&mut self, second: u32, free: u64) {
        self.free.store(free, Ordering::Relaxed);
        let at = after(self.start, f64::from(second));
        self.guard.step(&at, &CALM).unwrap();
    }
}

#[test]
fn a_burst_that_forecasts_filling_takes_no_young_generation_and_a_disk_at_its_line_does() {
    let store = Store::new();
    let system = generations(&store);
    let mut disk = Disk::of(&store, "1%");
    let mut free = 380 * GIB;
    for second in (0..=60).step_by(5) {
        disk.step(second, free);
    }
    // 79 GiB in forty seconds, to a gibibyte short of the line: the
    // two-minute rate forecasts the line part way through.
    for second in (65..=100).step_by(5) {
        free -= 79 * GIB / 8;
        disk.step(second, free);
    }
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
    // Past the line ten seconds on, five seconds into the minute the
    // forecast's last pass rests the disk for having fallen short,
    // which a disk no longer healthy keeps, and at no rate that
    // forecasts nearly full, whose pass waits for nothing: the first
    // pass offered what that one wasn't waits out no rest. A truly
    // filling disk would else pass its line with every one kept.
    let reaches = || aims(&store).iter().filter(|aim| aim[0] == "reach").count();
    free -= GIB * 6 / 10;
    disk.step(105, free);
    let forecast = reaches();
    free -= GIB * 6 / 10;
    disk.step(110, free);
    assert_eq!(
        aims(&store).last(),
        Some(&[json!("reach"), json!("filling"), json!("filling")]),
        "a disk past its filling line sent no pass inside the rest of the one before"
    );
    assert_eq!(
        store.expired(),
        [expire(&system, "1"), expire(&system, "4")],
        "a disk past its filling line lets its young go, all but the day's last: {:?}",
        aims(&store)
    );
    assert_eq!(
        reaches(),
        forecast + 1,
        "one pass for the line: {:?}",
        aims(&store)
    );
    // Offered once by the band they are judged in, the next pass rests
    // as any does.
    disk.step(115, free - GIB / 10);
    assert_eq!(
        reaches(),
        forecast + 1,
        "a reach five seconds on, inside its rest"
    );
}

// What a step judges reaches the pass: a disk written steadily, an
// hour from its line by its level, has its young generations go once
// the rate has held a quarter of an hour and brings it there within
// a pass and five minutes, well short of the line.
#[test]
fn a_rate_that_has_held_takes_young_generations_ahead_of_the_line() {
    let store = Store::new();
    let system = generations(&store);
    let mut disk = Disk::of(&store, "16%");
    // 62% used, 80 GiB from its line and written at the rate that
    // reaches it in 1500 seconds.
    let rate = 80 * GIB / 1500;
    let young = || store.expired().contains(&expire(&system, "4"));
    let mut second = 0_u32;
    while second <= 1400 && !young() {
        disk.step(second, 380 * GIB - rate * u64::from(second));
        second += 5;
    }
    assert!(
        young(),
        "a disk filling for {second} s, 100 s from its line, kept its young generations: {:?}",
        aims(&store)
    );
    assert_eq!(
        aims(&store).last(),
        Some(&[json!("reach"), json!("filling"), json!("healthy")]),
        "they went by something other than a rate that held on a disk still healthy"
    );
    assert!(
        second > 900,
        "they went after {second} s of readings, before any rate had held fifteen minutes"
    );
}

// A plan's guard steps no disk, so it judges a profile's young
// generations in the band it pretends: asked what a filling disk
// would take, it showed none of them going.
#[test]
fn a_plan_shows_young_generations_going_in_the_band_it_pretends() {
    let store = Store::new();
    generations(&store);
    let mut config = store.config("0%", "0%");
    config.bands.target = Size::Percent(100.0);
    let young = |band| {
        let mut guard = store.guard(config.clone());
        let (_, previews) = guard.preview(&tick(), band, None, true).unwrap();
        previews
            .iter()
            .flat_map(|preview| &preview.taken)
            .any(|taken| taken.class == Class::Generations { kept: true })
    };
    assert!(young(Some(Band::Filling)), "a plan for a filling disk");
    assert!(!young(None), "a plan for the healthy disk it is");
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
