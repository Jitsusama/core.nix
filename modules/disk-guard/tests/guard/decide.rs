use disk_guard::band::{Band, Thresholds};
use disk_guard::clock::{Awake, Tick};
use disk_guard::decide::{
    Ahead, COLLECTING_UNDER, Decision, Fill, Forecast, Situation, calm, charged, decide,
    overloaded, powered, roomy, spare,
};
use disk_guard::moments::{MemoryLevel, MemoryRoom, Power, Powers, Pressure, Stall};
use disk_guard::units::{float, whole};

const GIB: u64 = 1 << 30;
const HOUR: f64 = 3600.0;

fn thresholds() -> Thresholds {
    Thresholds {
        filling: 150 * GIB,
        nearly_full: 80 * GIB,
        critically_full: 30 * GIB,
        target: 200 * GIB,
        margin: 10 * GIB,
    }
}

/// A fill observed every 5 s for `seconds`, consuming `rate` bytes a second.
fn filling(free: u64, rate: f64, seconds: u32) -> (Fill, u64) {
    let mut fill = Fill::default();
    let mut now = 0.0;
    let mut left = float(free);
    fill.observe(now, whole(left));
    for _ in 0..seconds / 5 {
        now += 5.0;
        left -= rate * 5.0;
        fill.observe(now, whole(left));
    }
    (fill, whole(left))
}

fn situation(band: Band, free: u64, fill: &Fill) -> Situation<'_> {
    Situation {
        band,
        free,
        thresholds: thresholds(),
        fill,
        pass_seconds: 60.0,
        upkept: Some(1_000_000.0),
        now: 1_000_000.0 + HOUR,
        spare: true,
    }
}

fn power(on_charger: bool, battery: u8) -> Power {
    Power {
        on_charger,
        battery: Some(battery),
    }
}

/// What `looks`, five seconds apart from `start`, are each taken as.
fn taken<const N: usize>(powers: &mut Powers, start: f64, looks: [Option<Power>; N]) -> [Power; N] {
    let mut now = start - 5.0;
    looks.map(|look| {
        now += 5.0;
        powers.taking(look, now)
    })
}

// A power reading that failed was taken as on the charger: one look
// that couldn't read, on a laptop on its battery, started the routine
// work that waits for the charger.
#[test]
fn a_power_reading_that_fails_is_taken_as_the_last_that_did_not() {
    let (battery, charger) = (power(false, 40), power(true, 90));
    let on_mains = Power {
        on_charger: true,
        battery: None,
    };
    let looks = [
        None,
        Some(battery),
        None,
        Some(charger),
        Some(charger),
        None,
    ];
    assert_eq!(
        taken(&mut Powers::default(), 0.0, looks),
        [on_mains, battery, battery, battery, charger, charger],
        "the power gone by at each look: unread at first, on a battery, unread, on the \
         charger twice, unread"
    );
}

// A dock settling its contract anew reads the charger gone for a look:
// taken at once, that look stopped a count or a deduplication under
// way, and the deduplication began again from its start. And a battery
// away for a look reads as a machine on mains: taken at once, that
// look began the night's count on the battery.
#[test]
fn one_look_that_reads_the_charger_come_or_gone_is_not_yet_taken() {
    let (on, off) = (power(true, 90), power(false, 89));
    let looks = [on, off, on, off, off, on, off, on, on].map(Some);
    assert_eq!(
        taken(&mut Powers::default(), 0.0, looks),
        [on, on, on, on, off, off, off, off, on],
        "the power gone by at each of nine looks five seconds apart: the charger gone \
         for one look, gone for good, come for one look, come for good"
    );
    // A look that fails takes the charger's going and never its coming:
    // the last look that read said so, and a battery is the person's.
    let unread = [
        [Some(on), Some(off), None, Some(on)],
        [Some(off), Some(on), None, Some(on)],
    ]
    .map(|looks| taken(&mut Powers::default(), 0.0, looks));
    assert_eq!(
        unread,
        [[on, on, off, off], [off, off, off, on]],
        "the power gone by where the look after one doubted couldn't read: the charger \
         gone, then come"
    );
}

// The doubt was counted in looks alone: a laptop shut on the charger
// and opened off it hours later was taken as on the charger at its
// first look, and began the night's count on its battery.
#[test]
fn the_charger_s_going_is_doubted_only_just_after_a_look_on_it() {
    let (on, off) = (power(true, 90), power(false, 60));
    let mut powers = Powers::default();
    let slept = [
        powers.taking(Some(on), 1000.0),
        powers.taking(Some(off), 1031.0),
        powers.taking(Some(on), 5000.0),
        powers.taking(Some(on), 5005.0),
        powers.taking(Some(off), 4000.0),
        powers.taking(Some(on), 4005.0),
        powers.taking(Some(on), 4010.0),
        powers.taking(Some(off), 4040.0),
    ];
    assert_eq!(
        slept,
        [on, off, off, on, off, off, on, on],
        "the power gone by: on the charger, off it 31 s on, on it an hour later and \
         again, off it by a clock set back, on it twice, and off it 30 s on"
    );
}

#[test]
fn a_steady_fill_is_measured_as_its_rate() {
    let (fill, _) = filling(500 * GIB, 100e6, 600);
    let rate = fill.rate().unwrap();
    assert!((rate - 100e6).abs() < 5e6, "{rate}");
}

#[test]
fn readings_moments_apart_are_too_close_to_measure_a_rate_by() {
    let mut fill = Fill::default();
    fill.observe(0.0, 500 * GIB);
    // 64 MiB in 10 ms, as a busy disk can show, is no 6 GiB a second.
    fill.observe(0.01, 500 * GIB - (64 << 20));
    assert_eq!(fill.rate(), None);
    // The reading a step later is measured from the first.
    fill.observe(5.0, 500 * GIB - (500 << 20));
    let rate = fill.rate().unwrap();
    assert!((rate - 100.0 * f64::from(1 << 20)).abs() < 1.0, "{rate}");
}

/// A disk whose builds write 6 GiB over five minutes and free it again in
/// one, over and over, observed every 5 s for `hours`, ending as a write
/// finishes: as a Nix store and its build folders churn while checks run.
fn churning(hours: u32) -> (Fill, u64) {
    let mut fill = Fill::default();
    let mut now = 0.0;
    let mut left = float(120 * GIB);
    fill.observe(now, whole(left));
    for _ in 0..hours * 10 {
        for _ in 0..60 {
            now += 5.0;
            left -= float(6 * GIB) / 60.0;
            fill.observe(now, whole(left));
        }
        for _ in 0..12 {
            now += 5.0;
            left += float(6 * GIB) / 12.0;
            fill.observe(now, whole(left));
        }
    }
    for _ in 0..60 {
        now += 5.0;
        left -= float(6 * GIB) / 60.0;
        fill.observe(now, whole(left));
    }
    (fill, whole(left))
}

#[test]
fn a_churning_disk_trends_flat_however_its_last_minutes_swung() {
    let (fill, free) = churning(4);
    let swing = fill.rate().unwrap() * HOUR;
    assert!(
        swing > 50e9,
        "the last five minutes filled at {swing} an hour"
    );
    let trend = fill.trend().unwrap() * HOUR;
    assert!(trend.abs() < 2.5e9, "{trend} an hour");
    let told = fill.steady_until(free, 0);
    assert!(
        told.is_none_or(|seconds| seconds > 2.0 * 86400.0),
        "{told:?}"
    );
}

#[test]
fn a_steady_fill_trends_as_its_rate() {
    let (fill, free) = filling(500 * GIB, 10e6, 1800);
    let trend = fill.trend().unwrap();
    assert!((trend - 10e6).abs() < 0.5e6, "{trend}");
    let until = fill.steady_until(free, 0).unwrap();
    let expected = float(free) / 10e6;
    assert!(
        (until - expected).abs() < expected * 0.05,
        "{until} against {expected}"
    );
}

/// A Mac's guard said its disk filled in 22 h, a straight line to empty,
/// while Nix collected its own garbage at 50 GiB (2026-11-20).
#[test]
fn a_disk_above_nixs_floor_counts_to_the_floor_not_to_full() {
    let (fill, free) = filling(500 * GIB, 10e6, 1800);
    let ahead = fill.ahead(free, Some(50 * GIB));
    assert_eq!(
        ahead.full_in, None,
        "above the floor it isn't told it fills"
    );
    let expected = float(free - 50 * GIB) / 10e6;
    let until = ahead.floor_in.expect("above the floor, when it reaches it");
    assert!(
        (until - expected).abs() < expected * 0.05,
        "{until} against {expected}"
    );
    assert_eq!(
        fill.ahead(free, Some(free)),
        Ahead::default(),
        "at the floor, Nix collects, so neither"
    );
    assert_eq!(
        fill.ahead(free, Some(free + COLLECTING_UNDER)),
        Ahead::default(),
        "as far under the floor as a collection dips, neither"
    );
    let under = fill.ahead(free, Some(free + COLLECTING_UNDER + GIB));
    assert_eq!(
        under.floor_in, None,
        "further under the floor, it's reached"
    );
    assert_eq!(
        under.full_in,
        fill.steady_until(free, 0),
        "further under the floor, Nix hasn't kept up, so when it fills"
    );
    assert_eq!(
        fill.ahead(free, None).full_in,
        fill.steady_until(free, 0),
        "with no floor, when it fills"
    );
}

/// NixOS keeps 10 GiB free, as much as a collection dips under the Mac's
/// 50 GiB, so under it the dip is half the floor: under 5 GiB free the disk
/// is told when it fills, rather than never.
#[test]
fn a_disk_under_nixoss_small_floor_is_told_when_it_fills() {
    let (fill, _) = filling(30 * GIB, 10e6, 1800);
    let floor = Some(10 * GIB);
    assert_eq!(
        fill.ahead(5 * GIB, floor),
        Ahead::default(),
        "half the floor under it, Nix is collecting, so neither"
    );
    let under = fill.ahead(GIB, floor);
    assert_eq!(under.floor_in, None);
    assert_eq!(
        under.full_in,
        fill.steady_until(GIB, 0),
        "further under, when it fills"
    );
    assert!(under.full_in.is_some(), "a filling disk has a time to full");
}

/// The store's disk above Nix's floor is told no band that starts under
/// the floor, since Nix stops it there first: a 500 GB Mac's nearly full
/// starts at 46.6 GiB, under its 50 GiB floor. A band above the floor, or a
/// disk Nix hasn't kept up on, is told as before.
#[test]
fn a_band_under_nixs_floor_isnt_told_as_coming() {
    let (fill, free) = filling(120 * GIB, 10e6, 1800);
    let floor = Some(50 * GIB);
    assert_eq!(fill.band_in(free, 46 * GIB, floor), None);
    assert_eq!(
        fill.band_in(free, 60 * GIB, floor),
        fill.steady_until(free, 60 * GIB),
        "a band above the floor"
    );
    assert_eq!(
        fill.band_in(free, 46 * GIB, None),
        fill.steady_until(free, 46 * GIB),
        "another disk"
    );
    assert_eq!(
        fill.band_in(30 * GIB, 20 * GIB, floor),
        fill.steady_until(30 * GIB, 20 * GIB),
        "under where Nix collects, it hasn't kept up"
    );
    assert!(
        fill.band_in(free, 60 * GIB, floor).is_some(),
        "a filling disk has a time to a band above the floor"
    );
}

/// A status carries no time to full for the store's disk above Nix's
/// floor, which is what keeps the desktop's full-in warning quiet, while
/// another disk keeps its own; at a trend of nothing, nothing is told.
#[test]
fn only_the_stores_disk_forecasts_to_nixs_floor() {
    let (fill, free) = filling(500 * GIB, 10e6, 1800);
    let store = 7;
    let floor = Some((store, 50 * GIB));
    let on_store = fill.forecast(free, store, floor, 1000.0);
    assert_eq!(
        on_store.full_at, None,
        "the store's disk above the floor isn't told it fills"
    );
    assert_eq!(on_store.nix_floor, Some(50 * GIB));
    assert_eq!(
        on_store.floor_at,
        fill.steady_until(free, 50 * GIB)
            .map(|seconds| 1000.0 + seconds)
    );
    let elsewhere = fill.forecast(free, 8, floor, 1000.0);
    assert_eq!(
        elsewhere,
        Forecast {
            full_at: fill.steady_until(free, 0).map(|seconds| 1000.0 + seconds),
            nix_floor: None,
            floor_at: None,
        },
        "another disk is told when it fills"
    );
    assert!(
        elsewhere.full_at.is_some(),
        "a filling disk has a time to full"
    );
    assert_eq!(
        Fill::default().forecast(free, store, floor, 1000.0),
        Forecast {
            nix_floor: Some(50 * GIB),
            ..Forecast::default()
        },
        "with no trend, no time"
    );
}

#[test]
fn a_trend_waits_for_ten_minutes_of_watching() {
    let (fill, free) = filling(500 * GIB, 10e6, 540);
    assert_eq!(fill.trend(), None);
    assert_eq!(fill.steady_until(free, 0), None);
    assert!(fill.rate().is_some(), "no rate while the trend waited");
}

#[test]
fn a_disk_getting_room_back_is_not_told_it_fills_however_it_trends() {
    let (mut fill, mut free) = filling(500 * GIB, 10e6, 3600);
    let mut now = 3600.0;
    for _ in 0..120 {
        now += 5.0;
        free += 10 << 20;
        fill.observe(now, free);
    }
    let trend = fill.trend().unwrap();
    assert!(trend > 0.0, "the trend came to {trend}, not above 0");
    assert_eq!(fill.steady_until(free, 0), None);
}

#[test]
fn freeing_space_forecasts_nothing() {
    let (fill, free) = filling(200 * GIB, -100e6, 600);
    assert_eq!(fill.until(free, 150 * GIB), None);
}

#[test]
fn a_fill_is_forecast_to_reach_a_threshold() {
    let (fill, free) = filling(200 * GIB, 1e9, 30);
    let until = fill.until(free, 150 * GIB).unwrap();
    let expected = float(free - 150 * GIB) / 1e9;
    assert!(
        (until - expected).abs() < expected * 0.05,
        "{until} against {expected}"
    );
    assert_eq!(fill.until(140 * GIB, 150 * GIB), Some(0.0));
}

#[test]
fn a_band_is_answered_at_once_whatever_the_moment() {
    let fill = Fill::default();
    let mut now = situation(Band::NearlyFull, 70 * GIB, &fill);
    now.spare = false;
    assert_eq!(decide(&now), Decision::Reach(Band::NearlyFull));
}

#[test]
fn a_band_forecast_sooner_than_a_pass_takes_is_answered_ahead_of_it() {
    // About 112 s from filling at 1 GB a second, against a 60 s pass and
    // its margin.
    let (fill, free) = filling(310 * GIB, 1e9, 60);
    assert_eq!(
        decide(&situation(Band::Healthy, free, &fill)),
        Decision::Reach(Band::Filling)
    );
    // Hours away, nothing is due.
    let (slow, free) = filling(310 * GIB, 1e6, 600);
    assert_eq!(
        decide(&situation(Band::Healthy, free, &slow)),
        Decision::Rest
    );
    // Already filling and heading for nearly full.
    let (fill, free) = filling(170 * GIB, 1e9, 60);
    let mut now = situation(Band::Filling, free, &fill);
    now.free = 90 * GIB;
    assert_eq!(decide(&now), Decision::Reach(Band::NearlyFull));
}

#[test]
fn upkeep_comes_round_every_six_hours_when_the_machine_can_spare_it() {
    let fill = Fill::default();
    let mut now = situation(Band::Healthy, 500 * GIB, &fill);
    assert_eq!(decide(&now), Decision::Rest);
    now.now = now.upkept.unwrap() + 6.0 * HOUR;
    assert_eq!(decide(&now), Decision::Upkeep);
    now.spare = false;
    assert_eq!(decide(&now), Decision::Rest);
    now.spare = true;
    now.upkept = None;
    assert_eq!(decide(&now), Decision::Upkeep);
    now.upkept = Some(now.now + HOUR);
    assert_eq!(decide(&now), Decision::Upkeep, "one dated an hour ahead");
}

fn awake_for(seconds: f64) -> Awake {
    let mut awake = Awake::default();
    awake.observe(&Tick {
        wall: 1_000_000.0,
        monotonic: seconds,
        suspended: 0.0,
        boot: "b".into(),
    });
    awake
}

const ON_CHARGER: Power = Power {
    on_charger: true,
    battery: Some(20),
};

#[test]
fn routine_work_waits_for_power() {
    let awake = awake_for(HOUR);
    assert!(
        spare(ON_CHARGER, false, &awake, 1_000_000.0),
        "on the charger wasn't spare"
    );
    let battery = |charge| Power {
        on_charger: false,
        battery: Some(charge),
    };
    assert_eq!(
        [100, 51, 50].map(|charge| spare(battery(charge), false, &awake, 1_000_000.0)),
        [false; 3],
        "a battery was spare, full, at 51% or at 50%"
    );
    assert_eq!(
        [
            powered(ON_CHARGER, false),
            powered(battery(100), false),
            powered(ON_CHARGER, true)
        ],
        [true, false, false],
        "work that can wait wasn't allowed on the charger, or was on a full battery \
         or while power is saved"
    );
    // What a disk that can't wait for the charger is upkept by.
    let over_half =
        |charge, saver, awake: &Awake| charged(battery(charge), saver, awake, 1_000_000.0);
    assert_eq!(
        [
            over_half(51, false, &awake),
            over_half(50, false, &awake),
            over_half(51, true, &awake),
            over_half(51, false, &awake_for(599.0)),
            charged(ON_CHARGER, false, &awake, 1_000_000.0),
        ],
        [true, false, false, false, false],
        "a battery at 51% couldn't spare a pressed disk's upkeep; or one at 50% \
         could, or one saving power, or one awake under ten minutes, or a charger \
         whose battery is at 20%, which `spare` answers for"
    );
    assert!(!spare(ON_CHARGER, true, &awake, 1_000_000.0), "power saver");
    let desktop = Power {
        on_charger: true,
        battery: None,
    };
    assert!(
        spare(desktop, false, &awake, 1_000_000.0),
        "a desktop with no battery wasn't spare"
    );
}

#[test]
fn routine_work_waits_ten_minutes_after_boot_or_resume() {
    assert!(
        !spare(ON_CHARGER, false, &awake_for(599.0), 1_000_000.0),
        "spare 599 seconds after boot"
    );
    assert!(
        spare(ON_CHARGER, false, &awake_for(600.0), 1_000_000.0),
        "not spare 600 seconds after boot"
    );
    let mut resumed = awake_for(HOUR);
    resumed.observe(&Tick {
        wall: 1_000_000.0 + 8.0 * HOUR,
        monotonic: HOUR + 60.0,
        suspended: 8.0 * HOUR - 60.0,
        boot: "b".into(),
    });
    assert!(
        !spare(ON_CHARGER, false, &resumed, 1_000_000.0 + 8.0 * HOUR),
        "spare a minute after resuming"
    );
}

#[test]
fn room_is_a_minute_of_memory_stalling_all_tasks_at_most_5_and_the_disk_10() {
    let full_for_a_minute = |memory, io| Pressure {
        memory: Stall {
            full_minute: memory,
            ..Stall::default()
        },
        io: Stall {
            full_minute: io,
            ..Stall::default()
        },
        ..Pressure::default()
    };
    assert!(roomy(full_for_a_minute(5.0, 10.0)), "at both bars");
    assert!(!roomy(full_for_a_minute(5.1, 0.0)), "memory past its bar");
    assert!(
        !roomy(full_for_a_minute(0.0, 10.1)),
        "the disk past its bar"
    );
    let spiking = Pressure {
        memory: Stall {
            some: 90.0,
            full: 60.0,
            full_minute: 1.0,
        },
        ..Pressure::default()
    };
    assert!(roomy(spiking), "ten seconds' spike within a quiet minute");
}

#[test]
fn only_stalls_on_the_disk_or_memory_keep_a_moment_from_being_calm() {
    assert!(
        calm(Pressure::default()),
        "a moment without stalls wasn't calm"
    );
    let disk = Pressure {
        io: Stall {
            some: 15.0,
            full: 2.0,
            full_minute: 0.0,
        },
        ..Pressure::default()
    };
    assert!(!calm(disk), "a disk stalling 15% was calm");
    let memory = Pressure {
        memory: Stall {
            some: 15.0,
            full: 0.0,
            full_minute: 0.0,
        },
        ..Pressure::default()
    };
    assert!(!calm(memory), "memory stalling 15% was calm");
    // Busy processors aren't a reason: such work runs at idle priority.
    let cpu = Pressure {
        cpu: Stall {
            some: 90.0,
            full: 0.0,
            full_minute: 0.0,
        },
        ..Pressure::default()
    };
    assert!(calm(cpu), "processors stalling 90% kept it from calm");
}

/// A moment whose tasks stall `some` percent of the time on each of the
/// disk, memory and the processors.
fn stalling(io: f64, memory: f64, cpu: f64) -> Pressure {
    let stall = |some| Stall {
        some,
        ..Stall::default()
    };
    Pressure {
        io: stall(io),
        memory: stall(memory),
        cpu: stall(cpu),
        memory_room: None,
    }
}

/// A Mac's moment: no stall averages, only its kernel's word on memory.
fn mac(free_percent: u8, level: MemoryLevel) -> Pressure {
    Pressure {
        memory_room: Some(MemoryRoom {
            free_percent,
            level,
        }),
        ..Pressure::default()
    }
}

#[test]
fn a_mac_has_room_with_35_percent_free_and_memory_its_kernel_calls_normal() {
    // As the laptop read on 25 November at 18:3x, with its heavy work's
    // own bar at 35% free.
    assert!(roomy(mac(35, MemoryLevel::Normal)), "at its bar");
    assert!(!roomy(mac(34, MemoryLevel::Normal)), "short of its bar");
    assert!(
        !roomy(mac(60, MemoryLevel::Warning)),
        "a warning however much is free"
    );
    assert!(
        !roomy(mac(60, MemoryLevel::Critical)),
        "critical however much is free"
    );
}

#[test]
fn a_mac_is_calm_only_while_its_kernel_calls_memory_normal() {
    assert!(
        calm(mac(20, MemoryLevel::Normal)),
        "a normal Mac wasn't calm"
    );
    assert!(
        !calm(mac(60, MemoryLevel::Warning)),
        "a warned Mac was calm"
    );
    assert!(
        !calm(mac(60, MemoryLevel::Critical)),
        "a critical Mac was calm"
    );
}

#[test]
fn a_mac_whose_kernel_calls_memory_critical_is_overloaded() {
    assert!(
        overloaded(mac(5, MemoryLevel::Critical)),
        "a critical Mac wasn't overloaded"
    );
    assert!(
        !overloaded(mac(5, MemoryLevel::Warning)),
        "a warned Mac was overloaded"
    );
    assert!(
        !overloaded(mac(5, MemoryLevel::Normal)),
        "a normal Mac was overloaded"
    );
}

#[test]
fn a_machine_stalled_most_of_the_time_on_anything_is_overloaded() {
    // As on 8 November at 01:31, at load 450.
    assert!(
        overloaded(stalling(98.0, 7.0, 60.0)),
        "the disk at 98% wasn't overloaded"
    );
    assert!(
        overloaded(stalling(0.0, 80.0, 0.0)),
        "memory at 80% wasn't overloaded"
    );
    assert!(
        overloaded(stalling(0.0, 0.0, 79.0)),
        "processors at 79% weren't overloaded"
    );
}

#[test]
fn a_machine_busy_building_is_not_overloaded() {
    // As the same evening, building all the while and still answering.
    assert!(
        !overloaded(stalling(7.0, 7.0, 37.0)),
        "overloaded at 37% on the processors"
    );
    assert!(
        !overloaded(stalling(50.0, 30.0, 70.0)),
        "overloaded with every stall under 75%"
    );
}
