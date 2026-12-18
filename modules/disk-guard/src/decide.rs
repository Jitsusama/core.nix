//! When a filesystem needs a pass, and of what kind: a band is answered
//! at once, a band about to arrive is answered ahead of it, and routine
//! upkeep comes round only when the machine can spare it.

use crate::band::{Band, Thresholds};
use crate::clock::Awake;
use crate::moments::{MemoryLevel, Power, Pressure};
use crate::units::float;
use std::collections::VecDeque;

/// What a filesystem's trend says comes next, in seconds: it's full, or it
/// reaches the floor Nix keeps, never both.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ahead {
    pub full_in: Option<f64>,
    pub floor_in: Option<f64>,
}

/// How far under Nix's floor free space may dip while Nix collects: Nix
/// starts collecting only once free space is under its floor and frees as
/// it goes, so a dip that shallow is neither the disk filling nor at its
/// floor, and telling when it fills there would warn every time Nix
/// collects. It's at most this, and at most half the floor, since a floor
/// of 10 GiB, as NixOS's, would otherwise leave nothing under it that is
/// told when it fills.
pub const COLLECTING_UNDER: u64 = 10 << 30;

/// How far under `floor` free space may dip while Nix collects: the
/// smaller of `COLLECTING_UNDER` and half the floor.
pub fn collecting_under(floor: u64) -> u64 {
    COLLECTING_UNDER.min(floor / 2)
}

/// What one filesystem's trend says comes next, as its status carries it:
/// when it's full, and Nix's floor with when it reaches it, the floor only
/// on the filesystem Nix's store is on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Forecast {
    /// When it's full, in wall seconds.
    pub full_at: Option<f64>,
    pub nix_floor: Option<u64>,
    /// When it reaches `nix_floor`, in wall seconds.
    pub floor_at: Option<f64>,
}

/// How a filesystem's free space is being used up, in bytes a second:
/// averaged over about two minutes, so one burst doesn't set it but a
/// pass can answer a band before it arrives; and over about two hours, the
/// trend a person is told, since a disk whose builds write and free
/// gigabytes every few minutes swings by tens of gigabytes an hour over
/// two. Between them is the rate that has held (`sustained`), which says
/// whether a profile's young generations go.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fill {
    rate: Option<f64>,
    last: Option<(f64, u64)>,
    trend: Trend,
    /// When each reading of the last fifteen minutes was taken and the
    /// rate it left, oldest first, with the one reading before them.
    /// It begins again at a reading over five minutes after the last.
    rates: VecDeque<(f64, f64)>,
}

/// The two-hour average, its weights summed so that before two hours have
/// passed it is the average of what was seen, not pulled towards zero.
#[derive(Clone, Debug, Default, PartialEq)]
struct Trend {
    weighted: f64,
    weight: f64,
    watched: f64,
}

impl Fill {
    /// The time over which the rate follows a change, in seconds.
    const SMOOTHING: f64 = 120.0;

    /// The least time a rate is measured over. A busy disk's free space
    /// jumps by what a writer flushes, so two readings moments apart, as
    /// steps come right after a pass, measure the flush, not the fill.
    const SHORTEST: f64 = 1.0;

    /// The time over which the trend follows a change, in seconds.
    pub(crate) const TREND: f64 = 7200.0;

    /// How long the trend is watched before it's told: less is the last
    /// few minutes' swing.
    const TREND_FIRST: f64 = 600.0;

    /// How long a rate is read to hold before it has, in seconds.
    const SUSTAINED: f64 = 900.0;

    /// The longest two readings may lie apart for a rate to have held
    /// from one to the next. A pass steps nothing while it runs, so the
    /// reading after a long one measures all it ran for as one rate,
    /// and what was written in it may have come in its first minute.
    const APART: f64 = 300.0;

    /// Takes a reading of free space at a monotonic time. One too soon
    /// after the last counted is passed over, and the next is measured
    /// from the last.
    pub fn observe(&mut self, now: f64, free: u64) {
        if let Some((then, _)) = self.last
            && now - then < Self::SHORTEST
        {
            return;
        }
        if let Some((then, was)) = self.last {
            let seconds = now - then;
            let sample = (float(was) - float(free)) / seconds;
            let weight = 1.0 - (-seconds / Self::SMOOTHING).exp();
            self.rate = Some(match self.rate {
                Some(rate) => rate + weight * (sample - rate),
                None => sample,
            });
            let kept = (-seconds / Self::TREND).exp();
            let trend = &mut self.trend;
            trend.weighted = trend.weighted * kept + sample * (1.0 - kept);
            trend.weight = trend.weight * kept + (1.0 - kept);
            trend.watched += seconds;
            if seconds > Self::APART {
                self.rates.clear();
            }
            self.rates.extend(self.rate.map(|rate| (now, rate)));
            let before = |&(at, _): &(f64, f64)| now - at >= Self::SUSTAINED;
            while self.rates.get(1).is_some_and(before) {
                self.rates.pop_front();
            }
        }
        self.last = Some((now, free));
    }

    /// Bytes a second being used up; negative while space is coming back.
    pub fn rate(&self) -> Option<f64> {
        self.rate
    }

    /// Bytes a second the disk has been used up at for fifteen minutes:
    /// the least the rate has been at any reading of the last fifteen
    /// minutes, or none where they weren't all read, no two of them
    /// over five minutes apart. It is what tells a disk that fills
    /// from one a burst was written to. On 18 December 2026 a laptop's
    /// disk took 18 GiB in 41 seconds, a quarter of the way to its
    /// filling line, and gave them back three minutes on: the rate
    /// forecast the line, and a hundred system generations went for it.
    /// A burst leaves this where the rate stood before it, and fifteen
    /// minutes after a burst of a minute began the rate has fallen to
    /// a thousandth of where the burst left it. An average over as
    /// long wouldn't tell the two apart: it reads a burst as its bytes
    /// over the span, which forecasts a band as far off as a pass is
    /// long, and a reach may take two hours.
    pub fn sustained(&self) -> Option<f64> {
        let (&(first, _), &(last, _)) = (self.rates.front()?, self.rates.back()?);
        let rates = self.rates.iter().map(|&(_, rate)| rate);
        (last - first >= Self::SUSTAINED).then(|| rates.fold(f64::INFINITY, f64::min))
    }

    /// Seconds until free space falls below `below` at the rate that
    /// has held, or none where none has or it isn't falling.
    pub fn sustained_until(&self, free: u64, below: u64) -> Option<f64> {
        at_rate(self.sustained(), free, below)
    }

    /// Bytes a second being used up over the last two hours or so,
    /// negative while space is coming back; none until it's been watched
    /// ten minutes.
    pub fn trend(&self) -> Option<f64> {
        let trend = &self.trend;
        (trend.watched >= Self::TREND_FIRST && trend.weight > 0.0)
            .then(|| trend.weighted / trend.weight)
    }

    /// Seconds until free space falls below `below` at the trend, or none
    /// while it isn't falling, either over the trend or now: a disk getting
    /// room back isn't told it fills, however the last two hours went.
    pub fn steady_until(&self, free: u64, below: u64) -> Option<f64> {
        if !self.rate.is_some_and(|rate| rate > 0.0) {
            return None;
        }
        if free < below {
            return Some(0.0);
        }
        match self.trend() {
            Some(trend) if trend > 0.0 => Some(float(free - below) / trend),
            _ => None,
        }
    }

    /// When the disk is full, or when it reaches `floor`, the free space
    /// Nix keeps by collecting its own garbage as it builds, at the trend.
    /// Above the floor only when it reaches it is told, since Nix collects
    /// there before the disk fills; within `collecting_under` it neither,
    /// since Nix is collecting; further under, Nix's collections haven't
    /// kept up, so when it's full is told.
    pub fn ahead(&self, free: u64, floor: Option<u64>) -> Ahead {
        match floor {
            Some(floor) if free > floor => Ahead {
                full_in: None,
                floor_in: self.steady_until(free, floor),
            },
            Some(floor) if free >= floor - collecting_under(floor) => Ahead::default(),
            _ => Ahead {
                full_in: self.steady_until(free, 0),
                floor_in: None,
            },
        }
    }

    /// Seconds until free space reaches a band starting at `start`, at the
    /// trend, or none where Nix's `floor` keeps it from getting there: a
    /// band starting under the floor, while free space is above where Nix
    /// collects, would otherwise be told as coming when Nix stops the
    /// disk at its floor first.
    pub fn band_in(&self, free: u64, start: u64, floor: Option<u64>) -> Option<f64> {
        match floor {
            Some(floor) if start < floor && free >= floor - collecting_under(floor) => None,
            _ => self.steady_until(free, start),
        }
    }

    /// What comes next for a filesystem on `device` with `free` bytes
    /// free, at `now`: Nix's floor counts only on the filesystem Nix's
    /// store is on, `nix_floor`'s device, so a separate home or build disk
    /// is still told when it's full.
    pub fn forecast(
        &self,
        free: u64,
        device: u64,
        nix_floor: Option<(u64, u64)>,
        now: f64,
    ) -> Forecast {
        let floor = nix_floor
            .filter(|&(on, _)| on == device)
            .map(|(_, floor)| floor);
        let ahead = self.ahead(free, floor);
        Forecast {
            full_at: ahead.full_in.map(|seconds| now + seconds),
            nix_floor: floor,
            floor_at: ahead.floor_in.map(|seconds| now + seconds),
        }
    }

    /// Seconds until free space falls below `below` at the present rate,
    /// or none while it isn't falling.
    pub fn until(&self, free: u64, below: u64) -> Option<f64> {
        at_rate(self.rate, free, below)
    }
}

/// Seconds until `free` falls below `below` at `rate` bytes a second,
/// or none while it isn't falling.
fn at_rate(rate: Option<f64>, free: u64, below: u64) -> Option<f64> {
    if free < below {
        return Some(0.0);
    }
    match rate {
        Some(rate) if rate > 0.0 => Some(float(free - below) / rate),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Rest,
    /// A healthy disk's routine work.
    Upkeep,
    /// Nix's garbage alone, once something has let it go.
    Collect,
    /// Free space back to the target, planned by this band's windows.
    Reach(Band),
}

/// What a filesystem's decision is made from.
pub struct Situation<'a> {
    pub band: Band,
    pub free: u64,
    pub thresholds: Thresholds,
    pub fill: &'a Fill,
    /// How long a pass is expected to take, in seconds.
    pub pass_seconds: f64,
    /// When upkeep last ran, in wall seconds.
    pub upkept: Option<f64>,
    /// Wall seconds.
    pub now: f64,
    /// Whether the machine can spare routine work now.
    pub spare: bool,
}

/// How long before a forecast band a pass starts, beyond the time a pass
/// takes, so it's done before the band arrives.
const FORECAST_MARGIN: f64 = 300.0;

/// How often routine upkeep comes round.
pub(crate) const UPKEEP_EVERY: f64 = 6.0 * 3600.0;

/// The band after the one `situation`'s disk is in, where there is one,
/// if free space reaches it within `lead` seconds by `until`, which says
/// how long it takes to fall below a band's start.
fn arriving(
    situation: &Situation,
    lead: f64,
    until: impl Fn(u64, u64) -> Option<f64>,
) -> Option<Band> {
    let (band, start) = match situation.band {
        Band::Healthy => (Band::Filling, situation.thresholds.filling),
        Band::Filling => (Band::NearlyFull, situation.thresholds.nearly_full),
        Band::NearlyFull => (Band::CriticallyFull, situation.thresholds.critically_full),
        Band::CriticallyFull => return None,
    };
    until(situation.free, start)
        .is_some_and(|until| until < lead)
        .then_some(band)
}

/// The band a disk's young generations are judged in: the one it's in
/// by its free space, or the next where the rate that has held brings
/// it there within a pass (`Fill::sustained`). A forecast by the
/// two-minute rate alone sends a pass that takes what regenerates; a
/// generation is a way back to a system, which nothing makes again, so
/// it waits for a disk that fills. That costs a disk filling too fast
/// for a rate to have held the forecast's lead, and no more: its young
/// generations are judged as it reaches its band, and one whose rate
/// has held by the forecast's pass loses nothing
/// (`tests/guard/sustained.rs` holds the figures).
///
/// The held rate is carried no further ahead than it has held,
/// however long a pass is: a forecast's lead grows with the passes a
/// guard has learned, to two hours and more, and fifteen minutes of
/// 20 MB/s carried that far judged a disk filling at 64% used, its
/// line at 70%.
pub fn judged(situation: &Situation) -> Band {
    let lead = (situation.pass_seconds + FORECAST_MARGIN).min(Fill::SUSTAINED);
    let held = |free, start| situation.fill.sustained_until(free, start);
    arriving(situation, lead, held).unwrap_or(situation.band)
}

pub fn decide(situation: &Situation) -> Decision {
    let lead = situation.pass_seconds + FORECAST_MARGIN;
    if let Some(band) = arriving(situation, lead, |free, start| {
        situation.fill.until(free, start)
    }) {
        return Decision::Reach(band);
    }
    if situation.band > Band::Healthy {
        return Decision::Reach(situation.band);
    }
    // One dated ahead of the clock, by a clock since set back, is as
    // none: it would otherwise wait until the clock caught up.
    let due = (situation.upkept)
        .is_none_or(|upkept| upkept > situation.now || situation.now - upkept >= UPKEEP_EVERY);
    if due && situation.spare {
        Decision::Upkeep
    } else {
        Decision::Rest
    }
}

/// How long after boot or resume routine work waits, so opening the lid is
/// never met with a walk.
const SETTLING: f64 = 600.0;
/// The battery charge the upkeep of a disk that can't wait for the
/// charger needs, in percent.
const BATTERY_FLOOR: u8 = 50;
/// The share of time tasks may stall on the disk or on memory, in
/// percent over ten seconds, before work that can be skipped holds off.
/// Processors aren't counted: such work runs at idle priority and yields
/// them.
const STALL_CEILING: f64 = 10.0;

/// How much of the time, as a percentage, tasks may stall on the disk, on
/// memory or on the processors before the machine counts as overloaded. On
/// 8 November at 01:31 the disk stalled 98% of the time and the processors
/// 79%, and the guard's listing of the store added to it; a heavy evening
/// that stayed usable read 37% on the processors and 7% on the disk.
const OVERLOAD: f64 = 75.0;

/// Whether the machine can spare routine work: on the charger, not saving
/// power, and awake for ten minutes. How busy it is doesn't count, since a
/// workstation that's always busy would never be tidied; routine passes
/// pace their deletes instead (`pace.rs`). Only an overloaded machine
/// holds them (`overloaded`).
pub fn spare(power: Power, saver: bool, awake: &Awake, now: f64) -> bool {
    powered(power, saver) && settled(awake, now)
}

/// Whether the machine has been awake long enough for routine work.
fn settled(awake: &Awake, now: f64) -> bool {
    let last = awake.spans().last();
    last.is_some_and(|(start, _)| now - start >= SETTLING)
}

/// Whether the power allows work that can wait: on the charger, and not
/// set to save it. A battery is the person's, whatever its charge: a
/// healthy disk loses nothing by waiting for the charger, where its
/// routine work runs at the first step, and a disk past healthy is
/// answered on a battery all the same.
pub fn powered(power: Power, saver: bool) -> bool {
    power.on_charger && !saver
}

/// How long routine work waits for the charger before a battery over
/// half does it.
pub(crate) const CHARGER_BOUND: f64 = 3.0 * 86_400.0;

/// What routine work waits for where the power can't spare it: the
/// charger, on one, power saving's end, and off one saving power,
/// both, since neither alone lets it go.
#[must_use]
pub fn waits_for(power: Power, saver: bool) -> Option<&'static str> {
    match (power.on_charger, saver) {
        (false, false) => Some("the charger"),
        (false, true) => Some("the charger and for power saving to end"),
        (true, true) => Some("power saving to end"),
        (true, false) => None,
    }
}

/// Whether routine work last done at `last`, or never, has waited out
/// the bound at `now`. One dated ahead of the clock is as none, as a
/// count begun after now is: a clock set back would otherwise keep
/// it waiting until the clock caught up.
#[must_use]
pub fn waited_out(last: Option<f64>, now: f64) -> bool {
    last.is_none_or(|last| last > now || now - last >= CHARGER_BOUND)
}

/// Whether a battery can spare the upkeep of a disk that can't wait for
/// the charger (`Thresholds::upkeep_cant_wait`): over half charged, not
/// saving power, and awake for ten minutes.
pub fn charged(power: Power, saver: bool, awake: &Awake, now: f64) -> bool {
    let over = power.battery.is_some_and(|charge| charge > BATTERY_FLOOR);
    over && !saver && settled(awake, now)
}

/// Whether tasks stall on anything most of the time, so routine work, a
/// listing of the store or upkeep, waits for the machine to recover unless
/// a disk is past healthy and needs it. On a Mac, that's its kernel telling
/// apps memory is critical.
pub fn overloaded(pressure: Pressure) -> bool {
    let critical = pressure
        .memory_room
        .is_some_and(|room| room.level == MemoryLevel::Critical);
    critical
        || [pressure.io.some, pressure.memory.some, pressure.cpu.some]
            .iter()
            .any(|&stall| stall >= OVERLOAD)
}

/// The share of the last minute, in percent, all tasks may stall at once
/// on memory, and on the disk, before a listing of a store short of nearly
/// full waits. On 23 November listings of 10 to 15 minutes ran at io full
/// 17 to 36 over the minute, beside sessions that already stalled; these
/// are the bars the machine's other heavy work starts under.
const ROOMY_MEMORY: f64 = 5.0;
const ROOMY_IO: f64 = 10.0;

/// The share of memory a Mac's kernel must count free for a listing that
/// can wait, the bar the Mac's other heavy work starts under.
const ROOMY_MAC_FREE: u8 = 35;

/// Whether the machine has room for a listing of the store that can wait:
/// all tasks stalled at once over the last minute no more than
/// `ROOMY_MEMORY` on memory and `ROOMY_IO` on the disk. A Mac keeps no
/// stall averages, so there it's memory its kernel calls normal with
/// `ROOMY_MAC_FREE` free, and the disk goes unjudged.
pub fn roomy(pressure: Pressure) -> bool {
    match pressure.memory_room {
        Some(room) => room.level == MemoryLevel::Normal && room.free_percent >= ROOMY_MAC_FREE,
        None => pressure.memory.full_minute <= ROOMY_MEMORY && pressure.io.full_minute <= ROOMY_IO,
    }
}

/// Whether tasks stall on the disk and on memory little enough for work
/// that can be skipped altogether, such as deduplicating the store, and on
/// a Mac memory its kernel calls normal.
pub fn calm(pressure: Pressure) -> bool {
    let normal = pressure
        .memory_room
        .is_none_or(|room| room.level == MemoryLevel::Normal);
    normal && pressure.io.some < STALL_CEILING && pressure.memory.some < STALL_CEILING
}
