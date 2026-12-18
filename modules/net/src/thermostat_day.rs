//! A thermostat's last day, from the readings the day file keeps of it
//! each minute (src/history.rs) and the one now: how warm and how humid
//! the house got and when, how long it heated and cooled, and how long
//! each setting held. Only a minute it answered is kept, so a thermostat
//! that went silent keeps its day up to its last answer, and the reading
//! the record carries over while it's silent is never counted twice.

use serde::{Deserialize, Serialize};

use crate::history::Moment;
use crate::model::{Day, Held, Span, Thermostat};

/// How long one reading stands for at most: net reads each minute, so
/// two, with room for a minute that came late. A longer gap is time net
/// didn't see, as across a suspend, and isn't counted as heating or as a
/// setting held.
const HOLDS: u64 = 2 * 60;

/// What a thermostat said in one minute it answered, as the day file
/// keeps it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    pub device: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature_c: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub humidity: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_c: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heat_below_c: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cool_above_c: Option<f64>,
}

impl Reading {
    /// What the thermostat on `device` says this minute, or none while
    /// it's silent, since what it carries then was read before.
    pub fn of(device: &str, thermostat: &Thermostat) -> Option<Self> {
        thermostat.answering.then(|| Self {
            device: device.to_owned(),
            temperature_c: thermostat.temperature_c,
            humidity: thermostat.humidity,
            running: thermostat.running.clone(),
            mode: thermostat.mode.clone(),
            target_c: thermostat.target_c,
            heat_below_c: thermostat.heat_below_c,
            cool_above_c: thermostat.cool_above_c,
        })
    }

    /// The setting it held: its mode and only the set points that mode
    /// holds to, so heating to 21°C is one setting however the auto range
    /// it isn't using moved; held for no time yet.
    fn setting(&self) -> Held {
        let (target_c, heat_below_c, cool_above_c) = match self.mode.as_deref() {
            Some("heat" | "cool") => (self.target_c, None, None),
            Some("auto") => (None, self.heat_below_c, self.cool_above_c),
            _ => (None, None, None),
        };
        Held {
            mode: self.mode.clone(),
            target_c,
            heat_below_c,
            cool_above_c,
            held_s: 0,
        }
    }
}

/// Whether two settings are the same, whatever each was held for.
fn same(one: &Held, other: &Held) -> bool {
    one.mode == other.mode
        && one.target_c == other.target_c
        && one.heat_below_c == other.heat_below_c
        && one.cool_above_c == other.cool_above_c
}

/// The lowest and highest of `figures`, each `(figure, at)` in the order
/// read, each at the first time it read so; none where none was read.
fn span(figures: impl Iterator<Item = (f64, u64)>) -> Option<Span> {
    figures.fold(None, |span, (figure, at)| {
        let Some(mut span) = span else {
            return Some(Span {
                low: figure,
                low_at: at,
                high: figure,
                high_at: at,
            });
        };
        if figure < span.low {
            span.low = figure;
            span.low_at = at;
        }
        if figure > span.high {
            span.high = figure;
            span.high_at = at;
        }
        Some(span)
    })
}

/// The last day of the thermostat on `device`, from the day's moments
/// before `now` and `thermostat` as it reads now; none until the day holds
/// a reading of it, since one reading says only what the record does.
pub fn day(device: &str, thermostat: &Thermostat, day: &[Moment], now: u64) -> Option<Day> {
    let mut readings: Vec<(u64, &Reading)> = day
        .iter()
        .filter(|moment| moment.at < now)
        .filter_map(|moment| {
            let reading = moment.thermostats.iter().find(|its| its.device == device)?;
            Some((moment.at, reading))
        })
        .collect();
    // The file is kept in the order written, which a clock stepped back
    // can leave out of time's.
    readings.sort_by_key(|(at, _)| *at);
    let first = readings.first()?.0;
    let now_reading = Reading::of(device, thermostat);
    readings.extend(now_reading.as_ref().map(|reading| (now, reading)));
    let figure = |of: fn(&Reading) -> Option<f64>| {
        span(readings.iter().filter_map(|(at, r)| Some((of(r)?, *at))))
    };
    let mut heating_s = 0;
    let mut cooling_s = 0;
    let mut settings: Vec<Held> = Vec::new();
    for pair in readings.windows(2) {
        let [(at, reading), (next, _)] = pair else {
            continue;
        };
        let held = next.saturating_sub(*at).min(HOLDS);
        match reading.running.as_deref() {
            Some("heating") => heating_s += held,
            Some("cooling") => cooling_s += held,
            _ => {}
        }
        let setting = reading.setting();
        match settings.iter_mut().find(|each| same(each, &setting)) {
            Some(each) => each.held_s += held,
            None => settings.push(Held {
                held_s: held,
                ..setting
            }),
        }
    }
    // Longest first; a tie keeps the order first held.
    settings.sort_by_key(|each| std::cmp::Reverse(each.held_s));
    Some(Day {
        over_s: now.saturating_sub(first),
        temperature_c: figure(|reading| reading.temperature_c),
        humidity: figure(|reading| reading.humidity),
        heating_s,
        cooling_s,
        settings,
    })
}

#[cfg(test)]
#[path = "thermostat_day_tests.rs"]
mod tests;
