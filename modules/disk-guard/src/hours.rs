//! The hours of the day a heavy read of the disk may run in, such as
//! linking the Nix store's identical files, which reads every file not yet
//! linked. Its idle weights hold it back for the processor, but on a disk
//! with no I/O scheduler and no io.cost the weight of its reads counts for
//! nothing: on 11 November one started at 20:06, the moment a disk turned
//! healthy, and read the store at full speed beside the person at it.

use serde::{Deserialize, Deserializer, de};

/// A span of the local day, from a minute to a minute, past midnight when
/// it ends before it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hours {
    from: u32,
    to: u32,
}

impl Hours {
    /// The hours `HH:MM-HH:MM` names, such as `01:30-07:00` or, past
    /// midnight, `23:00-06:00`.
    pub fn parse(text: &str) -> Result<Hours, String> {
        let (from, to) = text
            .split_once('-')
            .ok_or_else(|| format!("{text:?} isn't HH:MM-HH:MM"))?;
        let (from, to) = (minute(from)?, minute(to)?);
        if from == to {
            return Err(format!("{text:?} starts as it ends"));
        }
        Ok(Hours { from, to })
    }

    /// Whether `minute`, counted from local midnight, falls within them.
    pub fn hold(&self, minute: u32) -> bool {
        if self.from < self.to {
            (self.from..self.to).contains(&minute)
        } else {
            minute >= self.from || minute < self.to
        }
    }

    /// Whether the local time at `wall` falls within them. A time the C
    /// library can't place falls outside, so a heavy read waits.
    pub fn hold_at(&self, wall: f64) -> bool {
        crate::clock::minute_of_day(wall).is_some_and(|minute| self.hold(minute))
    }

    /// How many minutes ago they began, at a `minute` of the local day
    /// within them; none outside them.
    pub fn held_for(&self, minute: u32) -> Option<u32> {
        self.hold(minute).then(|| (minute + DAY - self.from) % DAY)
    }

    /// How many seconds ago they began, at the wall time `wall` within
    /// them; none outside them, or at a time the C library can't place.
    /// The seconds past the minute are the wall time's own, every zone
    /// in use lying whole minutes from it.
    pub fn held_for_at(&self, wall: f64) -> Option<f64> {
        self.held_for_by(wall, &crate::clock::minute_of_day)
    }

    /// As `held_for_at`, the local minute of the day at a wall time
    /// read by `minute_of`. By the minute of the day alone, hours the
    /// clocks were set back an hour in began an hour later than they
    /// did, or began a second time: what runs once in them ran twice
    /// that night. So where the moment an hour before they seem to
    /// have begun falls within them too, they began as long before
    /// that as it says. Hours that leave under two of the day free
    /// are taken by the minute alone, the hour before their beginning
    /// being the end of the day before's.
    pub fn held_for_by(&self, wall: f64, minute_of: &dyn Fn(f64) -> Option<u32>) -> Option<f64> {
        let by_minute = |wall: f64| {
            let minutes = self.held_for(minute_of(wall)?)?;
            Some(f64::from(minutes) * 60.0 + wall.rem_euclid(60.0))
        };
        let since = by_minute(wall)?;
        let free = DAY - (self.to + DAY - self.from) % DAY;
        let earlier = (free >= 2 * 60)
            .then(|| by_minute(wall - since - SET_BACK))
            .flatten();
        Some(earlier.map_or(since, |earlier| since + SET_BACK + earlier))
    }
}

/// How far the clocks are set back as daylight saving ends, in seconds.
const SET_BACK: f64 = 3600.0;

/// The minutes of a day.
const DAY: u32 = 24 * 60;

/// As `HH:MM-HH:MM`, which `parse` reads, for a line of the guard's log.
impl std::fmt::Display for Hours {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (from, to) = (self.from, self.to);
        write!(
            formatter,
            "{:02}:{:02}-{:02}:{:02}",
            from / 60,
            from % 60,
            to / 60,
            to % 60
        )
    }
}

/// A minute of the day from `HH:MM`.
fn minute(text: &str) -> Result<u32, String> {
    let bad = || format!("{text:?} isn't HH:MM");
    let (hour, minute) = text.split_once(':').ok_or_else(bad)?;
    let (hour, minute): (u32, u32) = (
        hour.parse().map_err(|_| bad())?,
        minute.parse().map_err(|_| bad())?,
    );
    if hour >= 24 || minute >= 60 || text.len() != 5 {
        return Err(bad());
    }
    Ok(hour * 60 + minute)
}

impl<'de> Deserialize<'de> for Hours {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Hours::parse(&text).map_err(de::Error::custom)
    }
}
