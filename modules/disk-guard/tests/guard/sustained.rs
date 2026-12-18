//! The rate that has held, and the band a disk's young generations are
//! judged in by it: apart from `decide.rs`, whose cases it would carry
//! past 800 lines. Each case is a disk shaped as the laptop's of 18
//! December 2026 was: 1000 GiB, 62% used, filling from 70% used, read
//! every five seconds as a guard steps.

use disk_guard::band::{Band, Thresholds};
use disk_guard::decide::{Decision, Fill, Situation, decide, judged};
use disk_guard::units::{float, whole};

const GIB: u64 = 1 << 30;
const TOTAL: u64 = 1000 * GIB;
const FREE: u64 = 380 * GIB;
const MINUTE: u32 = 60;

fn thresholds() -> Thresholds {
    Thresholds {
        filling: TOTAL / 100 * 30,
        nearly_full: TOTAL / 100 * 16,
        critically_full: TOTAL / 100 * 4,
        target: TOTAL / 100 * 40,
        margin: TOTAL / 100,
    }
}

/// A disk read every five seconds, each second of it written at the
/// rate its script says.
struct Disk {
    fill: Fill,
    /// Seconds since its first reading.
    now: u32,
    free: f64,
}

/// What a reading said: when, the band the disk was in by its level,
/// whether the two-minute rate sent a pass for the next band, and the
/// band its young generations were judged in.
#[derive(Clone, Copy, Debug)]
struct Read {
    at: f64,
    level: Band,
    forecast: bool,
    judged: Band,
}

impl Disk {
    fn new() -> Disk {
        let mut fill = Fill::default();
        fill.observe(0.0, FREE);
        Disk {
            fill,
            now: 0,
            free: float(FREE),
        }
    }

    /// Writes `rate` bytes a second for `seconds`, and says what each
    /// reading made of it for a guard whose passes take `pass_seconds`.
    fn writes(&mut self, rate: f64, seconds: u32, pass_seconds: f64) -> Vec<Read> {
        let mut read = Vec::new();
        for _ in 0..seconds {
            self.now += 1;
            self.free -= rate;
            if self.now.is_multiple_of(5) {
                read.push(self.reads(pass_seconds));
            }
        }
        read
    }

    /// Writes `rate` bytes a second for `seconds` with no reading taken,
    /// as a pass that runs so long leaves the disk.
    fn unread(&mut self, rate: f64, seconds: u32) {
        self.now += seconds;
        self.free -= rate * f64::from(seconds);
    }

    /// Reads the disk, as a step does.
    fn reads(&mut self, pass_seconds: f64) -> Read {
        let (now, free) = (f64::from(self.now), whole(self.free));
        self.fill.observe(now, free);
        let level = if free < thresholds().filling {
            Band::Filling
        } else {
            Band::Healthy
        };
        let situation = Situation {
            band: level,
            free,
            thresholds: thresholds(),
            fill: &self.fill,
            pass_seconds,
            upkept: Some(1_000_000.0),
            now: 1_000_000.0 + 3600.0,
            spare: false,
        };
        let decision = decide(&situation);
        let judged = judged(&situation);
        assert!(
            judged == level || decision == Decision::Reach(judged),
            "at {now} s young generations were judged in {judged:?} on a disk in {level:?} whose \
             pass was {decision:?}: a rate that has held forecasts no band the rate itself \
             doesn't"
        );
        Read {
            at: now,
            level,
            forecast: decision == Decision::Reach(Band::Filling) && level == Band::Healthy,
            judged,
        }
    }
}

/// The first of `read` that `says`, as its time.
fn first(read: &[Read], says: impl Fn(&Read) -> bool) -> Option<f64> {
    read.iter().find(|read| says(read)).map(|read| read.at)
}

// On 18 December 2026 a memory trial wrote 18 GiB in 41 seconds to a
// laptop's disk 62% used, and deleted it three minutes on. The
// two-minute rate forecast filling, the machine's guard was asked to
// collect as filling does, and every system generation under a week
// old but the newest five went: about a hundred, on a disk that never
// passed 63.4% used.
#[test]
fn a_burst_of_18_gib_in_41_seconds_forecasts_filling_and_holds_no_rate() {
    let burst = float(18 * GIB) / 41.0;
    // The longest is a reach's own, which a learned pass length nears.
    // Beside a guard whose passes take a minute the burst sends no pass,
    // so that guard would show nothing.
    for pass_seconds in [600.0, 7200.0] {
        let mut disk = Disk::new();
        let mut read = disk.writes(0.0, 20 * MINUTE, pass_seconds);
        read.extend(disk.writes(burst, 41, pass_seconds));
        read.extend(disk.writes(0.0, 3 * MINUTE, pass_seconds));
        read.extend(disk.writes(-burst, 41, pass_seconds));
        read.extend(disk.writes(0.0, 20 * MINUTE, pass_seconds));
        assert_eq!(
            first(&read, |read| read.judged > Band::Healthy),
            None,
            "a burst of 18 GiB in 41 s at 62% used, deleted three minutes on, had young \
             generations judged past healthy by a guard whose passes take {pass_seconds} s"
        );
        assert_eq!(
            first(&read, |read| read.level > Band::Healthy),
            None,
            "the burst never brought the disk to its filling line"
        );
        let forecast = first(&read, |read| read.forecast);
        assert!(
            forecast.is_some_and(|at| at <= f64::from(20 * MINUTE + 41 + 5)),
            "the burst this case is made of sends no pass for filling as it is written, \
             so the case shows nothing: {forecast:?}"
        );
    }
}

// A burst nine tenths of the way to the line holds no rate either, and
// neither does one beside a guard two hours a pass: by an average over
// fifteen minutes it would, the longer the pass the smaller the burst.
#[test]
fn a_burst_most_of_the_way_to_the_line_holds_no_rate() {
    let burst = float(72 * GIB) / 120.0;
    let mut disk = Disk::new();
    let mut read = disk.writes(0.0, 20 * MINUTE, 7200.0);
    read.extend(disk.writes(burst, 120, 7200.0));
    read.extend(disk.writes(0.0, 40 * MINUTE, 7200.0));
    assert!(
        first(&read, |read| read.forecast).is_some(),
        "the burst this case is made of sends no pass for filling"
    );
    assert_eq!(first(&read, |read| read.judged > Band::Healthy), None);
}

// The rate that held before a burst is no smaller for it, and the burst
// leaves less for that rate to cross: a download's 2 MB/s, carried the
// two hours and five minutes such a guard's forecast looks ahead, would
// cross what 72 GiB left of the way to the line. A held rate is carried
// no further ahead than it has held.
#[test]
fn a_burst_over_a_trickle_is_judged_by_the_trickle_no_further_than_it_has_held() {
    let burst = float(72 * GIB) / 120.0;
    let mut disk = Disk::new();
    let mut read = disk.writes(2e6, 20 * MINUTE, 7200.0);
    assert_eq!(first(&read, |read| read.forecast), None, "by the trickle");
    read.extend(disk.writes(burst, 120, 7200.0));
    read.extend(disk.writes(2e6, 3 * MINUTE, 7200.0));
    read.extend(disk.writes(-burst, 120, 7200.0));
    read.extend(disk.writes(2e6, 20 * MINUTE, 7200.0));
    assert!(
        first(&read, |read| read.forecast).is_some(),
        "the burst this case is made of sends no pass for filling"
    );
    assert_eq!(
        first(&read, |read| read.judged > Band::Healthy),
        None,
        "a burst written over 2 MB/s, 6 GiB short of the line and deleted three minutes on"
    );
}

// 18 GiB again, written over seventeen minutes: a build's 20 MB/s,
// which holds as a rate and which the two-minute forecast of a guard
// two hours a pass sends a pass for within two minutes. Fifteen of it
// don't say the next two hours: carried that far it judged the disk
// filling at 64% used, and the build then freed what it wrote.
#[test]
fn a_quarter_hours_write_far_from_the_line_is_not_carried_a_long_pass_ahead() {
    let mut disk = Disk::new();
    let mut read = disk.writes(0.0, 20 * MINUTE, 7200.0);
    read.extend(disk.writes(20e6, 17 * MINUTE, 7200.0));
    read.extend(disk.writes(-20e6, 17 * MINUTE, 7200.0));
    assert!(
        first(&read, |read| read.forecast).is_some_and(|at| at < f64::from(22 * MINUTE)),
        "the write this case is made of sends no pass for filling in its first two minutes"
    );
    assert_eq!(
        first(&read, |read| read.judged > Band::Healthy),
        None,
        "20 MB/s for 17 minutes from 62% used, 60 GiB short of the line when it ended"
    );
}

// What forgetting the readings across a gap is for: a pass steps
// nothing while it runs, so the reading after a long one measures all
// it ran for as one rate, though what was written in it came in its
// first minute and a half. Kept beside the reading before the pass,
// that rate would read as one held two hours.
#[test]
fn a_burst_inside_a_long_pass_is_not_read_as_a_rate_held_through_it() {
    let burst = float(74 * GIB) / 120.0;
    let mut disk = Disk::new();
    let mut read = disk.writes(0.0, 20 * MINUTE, 7200.0);
    read.extend(disk.writes(burst, 30, 7200.0));
    assert!(
        first(&read, |read| read.forecast).is_some(),
        "the burst this case is made of sends no pass for filling in its first half minute"
    );
    disk.unread(burst, 90);
    disk.unread(0.0, 7200 - 90);
    read.push(disk.reads(7200.0));
    read.extend(disk.writes(0.0, 20 * MINUTE, 7200.0));
    assert_eq!(
        first(&read, |read| read.judged > Band::Healthy),
        None,
        "74 GiB written as a two-hour pass began, 6 GiB short of the line, read after it as \
         8 MB/s for two hours"
    );
}

#[test]
fn a_disk_past_its_line_is_judged_in_its_band_whatever_its_rate() {
    let unread = Fill::default();
    let mut freed = Fill::default();
    freed.observe(0.0, 200 * GIB);
    freed.observe(600.0, 250 * GIB);
    for fill in [&unread, &freed] {
        for (band, free) in [
            (Band::Filling, 250 * GIB),
            (Band::NearlyFull, 100 * GIB),
            (Band::CriticallyFull, 10 * GIB),
        ] {
            let situation = Situation {
                band,
                free,
                thresholds: thresholds(),
                fill,
                pass_seconds: 60.0,
                upkept: None,
                now: 1_000_000.0,
                spare: false,
            };
            assert_eq!(judged(&situation), band, "at a rate of {:?}", fill.rate());
        }
    }
}

/// When a disk still for twenty minutes and then written at `rate`
/// megabytes a second from 62% used reads as: sending a pass for
/// filling by its two-minute rate, having its young generations judged
/// as filling's, and at its filling line, each in seconds from the
/// first byte, for a guard whose passes take a minute.
fn filled_at(rate: f64) -> [f64; 3] {
    let mut disk = Disk::new();
    let still = disk.writes(0.0, 20 * MINUTE, 60.0);
    assert_eq!(first(&still, |read| read.forecast), None, "while still");
    let seconds = whole(float(FREE - thresholds().filling) / (rate * 1e6)) + 60;
    let read = disk.writes(rate * 1e6, u32::try_from(seconds).unwrap(), 60.0);
    let from_the_first_byte = |at: Option<f64>| at.expect("a reading") - f64::from(20 * MINUTE);
    [
        from_the_first_byte(first(&read, |read| read.forecast)),
        from_the_first_byte(first(&read, |read| read.judged > Band::Healthy)),
        from_the_first_byte(first(&read, |read| read.level > Band::Healthy)),
    ]
}

// What the rule costs a disk that truly fills: how much later than
// the forecast's pass is sent its young generations are judged as a
// filling disk's, by how fast it fills. One whose rate has held by
// then loses nothing, as over an hour to the line here; at half an
// hour they are judged ten seconds after, which is a pass later; and
// a faster one loses the forecast's lead, a pass and five minutes,
// and never more: they are judged as filling's at the line. They go
// in the pass that judgement sends, which waits for no rest and no
// survey's spacing (`collecting_young.rs`).
#[test]
fn a_fill_that_holds_frees_young_generations_ahead_of_the_line_and_a_faster_one_at_it() {
    // Megabytes a second, then seconds from the first byte.
    let rows = [
        (10.0, [8230.0, 8230.0, 8590.0]),
        (20.0, [3935.0, 3935.0, 4295.0]),
        (50.0, [1360.0, 1370.0, 1720.0]),
        (80.0, [715.0, 955.0, 1075.0]),
        (100.0, [505.0, 860.0, 860.0]),
        (440.0, [60.0, 200.0, 200.0]),
    ];
    assert_eq!(
        rows.map(|(rate, _)| (rate, filled_at(rate))),
        rows,
        "a disk filling from 62% used, by its megabytes a second: when its pass was sent, \
         when its young generations were judged as filling's, and when it was at its line"
    );
    for (rate, [forecast, judged, line]) in rows {
        assert!(
            judged <= line && judged - forecast <= 360.0,
            "at {rate} MB/s young generations waited {} s past the forecast, {} s past the \
             line: more than a pass and five minutes, or past the line",
            judged - forecast,
            judged - line
        );
    }
}

#[test]
fn a_rate_has_held_only_once_fifteen_minutes_of_readings_say_so() {
    let mut fill = Fill::default();
    let mut free = 500 * GIB;
    for second in (0..=900).step_by(5) {
        fill.observe(f64::from(second), free);
        free -= 500 << 20;
    }
    assert_eq!(fill.sustained(), None, "a rate read for 895 s");
    fill.observe(905.0, free);
    let held = fill.sustained().expect("a rate read for 900 s");
    assert!(
        (held - 100.0 * f64::from(1 << 20)).abs() < 1.0,
        "a steady 100 MiB/s held as {held}"
    );
    assert_eq!(
        fill.sustained_until(free, free - (100 << 30)),
        Some(1024.0),
        "100 GiB at the 100 MiB/s that held"
    );
    assert_eq!(fill.sustained_until(free, free + 1), Some(0.0), "under it");
}

// What that forgetting costs: a rate holds again only once fifteen
// minutes of readings say so, on a disk that fills throughout too.
#[test]
fn a_reading_over_five_minutes_after_the_last_begins_the_fifteen_minutes_again() {
    let mut fill = Fill::default();
    let mut free = 500 * GIB;
    let mut now = 0.0;
    fill.observe(now, free);
    let mut reads = |fill: &mut Fill, seconds: u32, apart: u32| {
        for _ in 0..seconds / apart {
            now += f64::from(apart);
            free -= u64::from(apart) * (100 << 20);
            fill.observe(now, free);
        }
    };
    reads(&mut fill, 1200, 300);
    assert!(fill.sustained().is_some(), "readings five minutes apart");
    reads(&mut fill, 305, 305);
    assert_eq!(fill.sustained(), None, "a reading 305 s after the last");
    reads(&mut fill, 895, 5);
    assert_eq!(fill.sustained(), None, "a rate read for 895 s since");
    reads(&mut fill, 5, 5);
    assert!(fill.sustained().is_some(), "a rate read for 900 s since");
}

// A disk whose builds write and free gigabytes every few minutes is
// forecast to fill by each write, and holds no rate: it frees between.
#[test]
fn a_churning_disk_holds_no_rate() {
    let mut disk = Disk::new();
    let mut read = Vec::new();
    for _ in 0..10 {
        read.extend(disk.writes(float(30 * GIB) / 300.0, 300, 600.0));
        read.extend(disk.writes(-float(30 * GIB) / 60.0, 60, 600.0));
    }
    assert!(
        first(&read, |read| read.forecast).is_some(),
        "the churn this case is made of sends no pass for filling"
    );
    assert_eq!(first(&read, |read| read.judged > Band::Healthy), None);
}
