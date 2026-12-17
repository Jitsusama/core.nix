//! Times as a drawer sends them, and today's date. Nothing that reads the
//! clock is worded here, or every drawer would change each minute: a time
//! goes out as milliseconds since 1970 and the shell words it (Y2YBTS's
//! ready rows, "Times"). Only dates are said here, today's and a landing's,
//! since the harness starts a session's figures over each day and dates
//! them by it, and Landed counts what landed each day.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde_json::Value;

/// How long a date read is held before the machine's zone is read
/// again. The C library reads the zone by a look at its file each time
/// it is asked (terminal-kit's `local::at`), and a making asks the date
/// each session began, some of them several times: a twentieth of what
/// the loop took at rest on the laptop went to it (a profile,
/// 2026-12-17). Held a second, the daemon follows the machine to
/// another zone a second late at the most.
const ZONE_HELD: Duration = Duration::from_secs(1);

/// The span in seconds no date changes within: since 1972 every zone's
/// offset from UTC is a whole number of quarter hours, so a quarter
/// hour counted from 1970 holds no zone's midnight but at its ends.
const QUARTER: i64 = 900;

/// The first second a date read is held from, the start of 2000: of a
/// moment before it the zone is asked each time, as it was.
const HELD_FROM: i64 = 946_684_800;

thread_local! {
    /// The dates read since the zone was last read, by the quarter hour
    /// each moment falls in.
    static DATES: RefCell<(Option<Instant>, HashMap<i64, String>)> =
        RefCell::new((None, HashMap::new()));
}

/// Milliseconds since 1970 of a time the harness writes: a count of
/// milliseconds, as a session's `startedAt`, or RFC 3339 text in UTC or
/// with an offset, as a landing's `at`. None for anything else.
pub fn ms_of(value: &Value) -> Option<i64> {
    value.as_i64().or_else(|| value.as_str().and_then(parsed))
}

/// RFC 3339 text, `2026-11-10T22:41:32.003Z`, as milliseconds since 1970.
fn parsed(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    let number = |from: usize, to: usize| -> Option<i64> {
        let digits = text.get(from..to)?;
        digits
            .bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| digits.parse().ok())?
    };
    let apart = bytes.get(4) == Some(&b'-')
        && bytes.get(7) == Some(&b'-')
        && matches!(bytes.get(10), Some(b'T' | b't' | b' '))
        && bytes.get(13) == Some(&b':')
        && bytes.get(16) == Some(&b':');
    if !apart {
        return None;
    }
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let sane = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second <= 60;
    if !sane {
        return None;
    }
    let mut rest = text.get(19..)?;
    let mut millis = 0;
    if let Some(fraction) = rest.strip_prefix('.') {
        let digits = fraction.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            return None;
        }
        let first: String = fraction[..digits]
            .chars()
            .chain("00".chars())
            .take(3)
            .collect();
        millis = first.parse::<i64>().ok()?;
        rest = &fraction[digits..];
    }
    let offset = match rest {
        "Z" | "z" => 0,
        _ => {
            let sign = match rest.as_bytes().first() {
                Some(b'+') => 1,
                Some(b'-') => -1,
                _ => return None,
            };
            let hours = rest.get(1..3)?.parse::<i64>().ok()?;
            let minutes = rest.get(4..6)?.parse::<i64>().ok()?;
            if rest.len() != 6 || rest.as_bytes()[3] != b':' {
                return None;
            }
            sign * (hours * 60 + minutes)
        }
    };
    let seconds = days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second
        - offset * 60;
    Some(seconds * 1000 + millis)
}

/// Days since 1970-01-01 of a date in the proleptic Gregorian calendar,
/// after Howard Hinnant's `days_from_civil`, as modules/eero counts them.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_cycle = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_cycle - 719_468
}

/// `ms` since 1970 as RFC 3339 text in UTC, `2026-11-10T22:41:32.003Z`,
/// as the harness writes a talk's times, after Howard Hinnant's
/// `civil_from_days`.
pub fn text_of(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let of_day = ms.rem_euclid(86_400_000);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        of_day / 3_600_000,
        of_day / 60_000 % 60,
        of_day / 1000 % 60,
        of_day % 1000
    )
}

/// The instant the id `id` was made, in milliseconds since 1970, where
/// it is a UUID of version 7, as pi's id for a session is: its first
/// twelve hex digits. None of an id of any other shape.
pub fn stamped(id: &str) -> Option<i64> {
    let hex: String = id.chars().filter(|part| *part != '-').collect();
    let shaped = hex.len() == 32 && hex.bytes().all(|digit| digit.is_ascii_hexdigit());
    if !shaped || hex.as_bytes()[12] != b'7' {
        return None;
    }
    i64::from_str_radix(&hex[..12], 16).ok()
}

/// Today's date where Joel is, `2026-11-10`, through the C library as
/// modules/disk-guard reads the local time; none where it can't say.
pub fn today() -> String {
    date_of(i64::try_from(now_ms()).unwrap_or(0))
}

/// Now, in milliseconds since 1970, or 0 where the clock is before it.
pub fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis())
}

/// The date where Joel is of `ms` since 1970, `2026-11-10`; none where it
/// can't say.
pub fn date_of(ms: i64) -> String {
    let seconds = ms.div_euclid(1000);
    let read = || terminal_kit::local::at(seconds).map_or_else(String::new, |local| local.date());
    if seconds < HELD_FROM {
        return read();
    }
    DATES.with_borrow_mut(|(since, dates)| {
        let now = Instant::now();
        if since.is_none_or(|since| now.saturating_duration_since(since) >= ZONE_HELD) {
            *since = Some(now);
            dates.clear();
        }
        let held = dates.entry(seconds.div_euclid(QUARTER));
        held.or_insert_with(read).clone()
    })
}

/// How long from `ms` since 1970 until the day where Joel is ends, as a
/// session's figures start over; none where the C library can't say.
pub fn day_ends_in(ms: i64) -> Option<Duration> {
    let today = terminal_kit::local::at(ms.div_euclid(1000))?;
    let whole = |value: u32| i32::try_from(value).ok();
    // Day 32 of a month is the next one's first, as mktime reads it.
    let next = terminal_kit::local::moment(
        today.year,
        whole(today.month)?,
        whole(today.day)?.checked_add(1)?,
        0,
        0,
        0,
    )?;
    let ends = next.checked_mul(1000)?;
    Some(Duration::from_millis(
        u64::try_from(ends.saturating_sub(ms)).unwrap_or(0),
    ))
}

/// How long the loop waits for something to be said: for the windows to
/// be still as `still` asks, or else the soonest of the `timed` waits for
/// a time, each a second at least so one already past can't wake it over
/// and over. Never past a minute, since a sleep stops the wait's clock
/// but not the wall's, and each wake weighs what came due by the wall's.
pub fn wait_for(still: Option<Duration>, timed: &[Option<Duration>]) -> Duration {
    let timed = timed
        .iter()
        .flatten()
        .map(|wait| (*wait).max(Duration::from_secs(1)))
        .min();
    [still, timed]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(Duration::MAX)
        .min(Duration::from_mins(1))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_moment_is_written_as_the_harness_writes_it_and_read_back() {
        for text in [
            "1970-01-01T00:00:00.000Z",
            "2026-11-10T22:41:32.003Z",
            "2028-02-29T23:59:59.999Z",
            "2000-03-01T00:00:00.000Z",
        ] {
            let ms = ms_of(&json!(text)).expect("a time");
            assert_eq!(text_of(ms), text, "{ms} written back");
        }
    }

    // Noon in July, which no zone's daylight saving skips, and a minute
    // before midnight, so each holds in whatever zone the tests run in.
    #[test]
    fn a_day_ends_at_midnight_where_joel_is() {
        let at = |hour, minute, second| {
            terminal_kit::local::moment(2026, 7, 15, hour, minute, second).expect("a moment") * 1000
        };
        assert_eq!(
            day_ends_in(at(12, 0, 0)),
            Some(Duration::from_hours(12)),
            "from noon"
        );
        assert_eq!(
            day_ends_in(at(23, 59, 30) + 250),
            Some(Duration::from_millis(29_750)),
            "from half a minute before"
        );
    }

    // The waits for a time run on a clock a sleep stops, so the loop wakes
    // at least each minute to weigh the wall's, and one already past
    // waits a second rather than waking it over and over.
    #[test]
    fn a_wait_is_a_second_at_least_and_a_minute_at_most() {
        let (second, minute) = (Duration::from_secs(1), Duration::from_mins(1));
        assert_eq!(wait_for(None, &[None, None]), minute, "nothing waited for");
        assert_eq!(
            wait_for(None, &[Some(Duration::ZERO)]),
            second,
            "a time already past"
        );
        assert_eq!(
            wait_for(None, &[Some(Duration::from_hours(2))]),
            minute,
            "a time hours off"
        );
        assert_eq!(
            wait_for(
                None,
                &[Some(Duration::from_secs(10)), Some(Duration::from_secs(5))]
            ),
            Duration::from_secs(5),
            "the soonest"
        );
        assert_eq!(
            wait_for(
                Some(Duration::from_millis(200)),
                &[Some(Duration::from_secs(30))]
            ),
            Duration::from_millis(200),
            "the windows waited on to be still, as they ask"
        );
    }

    #[test]
    fn a_count_of_milliseconds_is_taken_as_it_is() {
        assert_eq!(
            ms_of(&json!(1_794_352_932_300_i64)),
            Some(1_794_352_932_300)
        );
    }

    #[test]
    fn rfc_3339_text_reads_in_utc_or_with_its_offset() {
        assert_eq!(ms_of(&json!("1970-01-01T00:00:00Z")), Some(0));
        assert_eq!(
            ms_of(&json!("2026-11-10T22:41:32.003Z")),
            Some(1_794_350_492_003)
        );
        assert_eq!(
            ms_of(&json!("2026-11-10T17:41:32.003-05:00")),
            ms_of(&json!("2026-11-10T22:41:32.003Z"))
        );
        assert_eq!(
            ms_of(&json!("2026-11-10T22:41:32.5Z")),
            Some(1_794_350_492_500)
        );
    }

    #[test]
    fn anything_else_is_no_time() {
        for said in [
            "",
            "yesterday",
            "2026-11-10",
            "2026-13-10T00:00:00Z",
            "2026-11-10T00:00:00",
        ] {
            assert_eq!(ms_of(&json!(said)), None, "{said} is no time");
        }
        assert_eq!(ms_of(&json!(null)), None, "nothing is no time");
    }

    #[test]
    fn today_is_a_date() {
        let today = today();
        assert_eq!(today.len(), 10, "{today} reads as a date");
        assert_eq!(&today[4..5], "-", "{today} reads as a date");
        // Midday UTC is the same day on every clock within twelve hours of it.
        let noon = ms_of(&json!("2026-11-10T12:00:00Z")).expect("a time");
        assert_eq!(date_of(noon), "2026-11-10", "a moment's own date");
    }

    // A making asks the date each session began, and the C library
    // looked at the zone's file for each (a profile, 2026-12-17).
    #[test]
    fn a_date_held_reads_as_the_zone_says_it_for_every_moment_of_two_days() {
        let asked = |seconds: i64| {
            terminal_kit::local::at(seconds).map_or_else(String::new, |local| local.date())
        };
        let noon = ms_of(&json!("2026-11-10T12:00:00Z")).expect("a time") / 1000;
        // Every minute and the second either side of it, a day each way:
        // whatever zone the machine runs in, its midnights are among them.
        let moments = (-1440..=1440).flat_map(|minute| {
            let at = noon + minute * 60;
            [at - 1, at, at + 1]
        });
        let differing: Vec<i64> = moments
            .filter(|at| date_of(at * 1000 + 999) != asked(*at))
            .collect();
        assert_eq!(
            differing,
            Vec::<i64>::new(),
            "each held date is the one the zone says of that second"
        );
        let long_ago = -1_000_000_000;
        assert_eq!(
            date_of(long_ago * 1000),
            asked(long_ago),
            "and a moment before 2000 is asked of the zone as it was"
        );
    }
}
