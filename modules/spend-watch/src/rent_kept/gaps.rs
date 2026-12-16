//! The minutes of a day and of a month that the hours kept hold no
//! second of, each clock hour asked alone: an hour counts no more
//! seconds than it has, so one that holds too many pays for no other
//! hour's gap.

use std::collections::BTreeMap;

use super::Uncounted;
use crate::history::{History, sql};
use crate::report::Period;
use crate::time::{Zone, hour_of, hour_start, minute_of};

/// The most seconds a clock hour is kept with before it is said to
/// hold more than it has: an hour's, and half a second for the sum of
/// the fractions its spans were cut into.
const WHOLE: f64 = 3600.5;

/// What the hours kept leave out, as measured up to one instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Gaps {
    /// The minutes of today and of this month no hour holds.
    pub minutes: Uncounted,
    /// How many of the month's hours hold more seconds than an hour
    /// has: a file read again from its start, or a clock put back,
    /// counted their spans more than once, and their rent with them.
    pub over: usize,
}

/// The minutes of today and of this month, up to `upto`, that the
/// hours kept hold no second of. Each span is measured from the start
/// of the clock hour its day begins in, where its figure's sum begins:
/// measured from a midnight inside that hour, the seconds counted
/// before midnight paid for a gap after it (round 000529, F2, F15).
/// Each hour is asked alone and counts no more than lies of it before
/// `upto`: taken once from the whole span, the seconds of an hour
/// counted twice read a gap elsewhere as counted, and a short figure
/// as whole (round 000529, F20, F27). Within one hour the same can
/// still hide: no hour knows which of its seconds it was given twice.
///
/// # Errors
///
/// When the hours' seconds can't be asked.
pub(super) fn gaps(history: &History, zone: &Zone, upto: f64, now: f64) -> Result<Gaps, String> {
    let today = hour_of(zone.day_start(zone.day(now)));
    let month = hour_of(zone.day_start(Period::ThisMonth.days(zone, now).0));
    let last = hour_of(upto);
    let mut asked = history
        .db
        .prepare("SELECT hour, seconds FROM rent_seen WHERE hour >= ?1 AND hour <= ?2")
        .map_err(sql)?;
    let rows = asked
        .query_map([month.min(today), last], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, f64>(1)?))
        })
        .map_err(sql)?;
    let kept: BTreeMap<i64, f64> = rows.collect::<Result<_, _>>().map_err(sql)?;
    let since = |first: i64| {
        let missing = (first..=last).map(|hour| {
            let has = (hour_start(hour + 1).min(upto) - hour_start(hour)).max(0.0);
            has - kept.get(&hour).copied().unwrap_or(0.0).clamp(0.0, has)
        });
        whole_minutes(missing.sum())
    };
    let over = kept.range(month..);
    Ok(Gaps {
        minutes: Uncounted {
            today: since(today),
            month: since(month),
        },
        over: over.filter(|(_, seconds)| **seconds > WHOLE).count(),
    })
}

/// Seconds as whole minutes, the nearest, a half going up, and none
/// where they're under nought: the minute that half a minute later
/// falls in, which [`minute_of`] floors to.
fn whole_minutes(seconds: f64) -> i64 {
    minute_of(seconds + 30.0).max(0)
}
