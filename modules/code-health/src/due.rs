//! Whether a read is due. A machine starts code-health several times a
//! day (home.nix) and asks this before each, so a day is read once: at
//! its first start, and again only where the hour's file isn't today's or
//! says its read left a repository out, which the next start then reads
//! rather than leaving it unread until tomorrow.
//!
//!     code-health due [FOLDER]
//!
//! exits 0, saying why, where a read is due, and 1 where today's is made,
//! by `hour.json` in FOLDER, else in code-health's own folder. A read
//! writes that file last, so one that stopped before it is due again.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};
use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure};

/// What the hour's file names the repositories its read left out under.
const LEFT_OUT: &str = "left_out";

/// `hour` naming the repositories its read left out, for `why` to find.
pub fn noting(mut hour: Value, left_out: &BTreeMap<String, String>) -> Value {
    hour[LEFT_OUT] = json!(left_out.keys().collect::<Vec<_>>());
    hour
}

/// Why a read is due on `today` in `zone`, by the hour's file as `hour`
/// holds it, none where no file is; none where today's read is made and
/// left no repository out.
fn why(hour: Option<&str>, today: Date, zone: &TimeZone) -> Option<String> {
    let Some(hour) = hour else {
        return Some("no hour is written yet".to_owned());
    };
    let read: Value = serde_json::from_str(hour).unwrap_or_default();
    let at = read["at"]
        .as_str()
        .and_then(|at| at.parse::<Timestamp>().ok());
    let Some(at) = at else {
        return Some("the hour written doesn't say when it was read".to_owned());
    };
    let made = at.to_zoned(zone.clone()).date();
    if made != today {
        return Some(format!("the last read was on {made}"));
    }
    let left_out: Vec<&str> = read[LEFT_OUT]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    (!left_out.is_empty()).then(|| format!("today's read left out {}", left_out.join(", ")))
}

/// `code-health due [FOLDER]`: says why a read is due by the hour's file
/// in `folder`, or fails, as a question's no, where today's is made.
pub fn said(context: &Context, folder: &Path) -> Result<(), Failure> {
    // An hour's file not there, or one that can't be read, is no read
    // made: `why` says a read is due and that none is written yet.
    let hour = fs::read_to_string(folder.join("hour.json")).ok();
    let now = Zoned::now();
    let Some(why) = why(hour.as_deref(), now.date(), now.time_zone()) else {
        return Err(Failure::new(Exit::Failed, "no read is due")
            .because("today's is made and left no repository out"));
    };
    // A yes that couldn't be said is still a yes: failing here would
    // read as today's made.
    let _ = context.say(&format!("A read is due: {why}.\n"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hour a read at `at` writes, having left `left_out` out.
    fn hour(at: &str, left_out: &[&str]) -> String {
        let left_out = left_out
            .iter()
            .map(|repo| ((*repo).to_owned(), "its checkout is gone".to_owned()))
            .collect();
        noting(json!({"at": at, "measures": [], "worst": null}), &left_out).to_string()
    }

    fn day(month: i8, day: i8) -> Date {
        jiff::civil::date(2026, month, day)
    }

    #[test]
    fn a_whole_read_today_leaves_none_due() {
        let made = hour("2026-12-08T10:40:03Z", &[]);
        assert_eq!(
            why(Some(&made), day(12, 8), &TimeZone::UTC),
            None,
            "a day read whole was due again"
        );
    }

    #[test]
    fn a_day_with_no_read_yet_is_due() {
        let made = hour("2026-12-07T17:40:03Z", &[]);
        let why = why(Some(&made), day(12, 8), &TimeZone::UTC);
        assert_eq!(
            why.as_deref(),
            Some("the last read was on 2026-12-07"),
            "yesterday's read stood for today's"
        );
    }

    /// A read at 03:40 UTC on the 8th was made on the 7th five hours
    /// west, where the day's later starts must not find it still due,
    /// nor the 8th's take it for theirs.
    #[test]
    fn the_day_a_read_was_made_is_the_machines_own() {
        let west = TimeZone::fixed(jiff::tz::offset(-5));
        let made = hour("2026-12-08T03:40:03Z", &[]);
        assert_eq!(
            why(Some(&made), day(12, 7), &west),
            None,
            "a read made late in the machine's day was due again that day"
        );
        assert!(
            why(Some(&made), day(12, 8), &west).is_some(),
            "a read made the evening before stood for the day after's"
        );
    }

    #[test]
    fn a_read_that_left_a_repository_out_is_due_again() {
        let made = hour("2026-12-08T10:40:03Z", &["zone", "core"]);
        let why = why(Some(&made), day(12, 8), &TimeZone::UTC);
        assert_eq!(
            why.as_deref(),
            Some("today's read left out core, zone"),
            "a read that left repositories out wasn't made again"
        );
    }

    #[test]
    fn no_hour_or_one_that_cant_be_read_is_due() {
        let today = day(12, 8);
        assert_eq!(
            why(None, today, &TimeZone::UTC).as_deref(),
            Some("no hour is written yet"),
            "a machine that never read wasn't due"
        );
        for unread in ["", "{", r#"{"measures":[]}"#, r#"{"at":"soon"}"#] {
            assert_eq!(
                why(Some(unread), today, &TimeZone::UTC).as_deref(),
                Some("the hour written doesn't say when it was read"),
                "an hour that can't be dated stood for today's: {unread}"
            );
        }
    }

    /// A measure a read couldn't judge is said in the hour and asked of
    /// no start: only a repository left out is, or a day with a tool
    /// missing would be read at every start.
    #[test]
    fn a_measure_left_unjudged_makes_no_read_due() {
        let made = json!({
            "at": "2026-12-08T10:40:03Z",
            "measures": [{"repo": "core", "measure": "terraform-findings", "unread": "no tofu"}],
            "left_out": [],
        });
        assert_eq!(
            why(Some(&made.to_string()), day(12, 8), &TimeZone::UTC),
            None,
            "a measure left unjudged made a whole read due again"
        );
    }

    /// An hour written before a read named what it left out says nothing
    /// of it, and is taken as whole.
    #[test]
    fn an_hour_that_names_none_left_out_is_whole() {
        let made = r#"{"at":"2026-12-08T10:40:03Z","measures":[]}"#;
        assert_eq!(
            why(Some(made), day(12, 8), &TimeZone::UTC),
            None,
            "an hour naming none left out was due again"
        );
    }
}
