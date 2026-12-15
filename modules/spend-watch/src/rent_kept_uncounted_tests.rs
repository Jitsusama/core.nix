//! What rent says of the minutes it couldn't count: the key that holds
//! them, and the day's and the month's figure said as a floor over
//! them.

use super::tests::{NOW, add, line, renting_at};
use super::*;
use crate::rent::tests::{machine, sample};
use serde_json::{Value, json};

/// 2026-10-01T00:00:00Z, where a day and a month begin together.
const FIRST: f64 = 1_790_812_800.0;

/// One line of the samples: the list read `minutes` after [`FIRST`],
/// or before it where they're under nought, of what
/// [`super::tests::line`] lists, three and a half dollars an hour.
fn listed(minutes: f64) -> String {
    let at = rfc3339(FIRST + minutes * 60.0);
    let own = machine("rent-pur3w9-1796490109", "RUNNING", "big", ("fast", 1000.0));
    serde_json::to_string(&sample(&at, &[own], 5000.0)).expect("the sample is JSON") + "\n"
}

/// Rent as a pass `now` minutes after [`FIRST`] says it, of samples
/// read at each of `minutes`, as the collection writes it.
fn said_at(minutes: &[f64], now: f64) -> Value {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    for minutes in minutes {
        add(&renting.samples, listed(*minutes).as_bytes());
    }
    let now = FIRST + now * 60.0;
    let rent = pass(&history, Some(&renting), &zone, now).expect("rent is said");
    serde_json::to_value(&rent).expect("rent is JSON")
}

/// The day's and the month's figure as rent says them, and the key of
/// minutes uncounted.
fn floors(rent: &Value) -> (&str, &str, &Value) {
    let said = |figure: &str| rent["said"][figure].as_str().unwrap_or("no words");
    (said("today"), said("month"), &rent["uncounted"])
}

/// The notes that say minutes or hours count nothing.
fn uncounted_notes(rent: &Value) -> Vec<&str> {
    let notes = rent["notes"].as_array().map_or(&[][..], Vec::as_slice);
    let notes = notes.iter().filter_map(Value::as_str);
    notes
        .filter(|note| note.contains("count nothing"))
        .collect()
}

// A day and a month whose every minute up to the last list lies
// between two samples under an hour apart say their figures as they
// always did, and the key says no minute uncounted: written, so a
// reader tells a day counted whole from a watch that never asked.
#[test]
fn a_day_counted_whole_says_its_figure_bare_and_no_minute_uncounted() {
    let rent = said_at(&[-10.0, 40.0, 90.0, 140.0], 150.0);
    assert_eq!(
        floors(&rent),
        (
            "about $8.17",
            "about $8.17",
            &json!({"today": 0.0, "month": 0.0})
        ),
        "a day and a month counted whole were said as short, or the key didn't say none"
    );
    assert_eq!(
        uncounted_notes(&rent),
        Vec::<&str>::new(),
        "a day counted whole was noted as short"
    );
}

// On 15 December the sampler took no list for five hours and three
// quarters, and the day's figure read «about $450» with the 343
// minutes it left out said only in a note under it. Two samples over
// an hour apart count nothing between them, so the day's and the
// month's figure are then a floor, and say so themselves; the key
// holds the minutes, and the note says them once where the month's
// are the day's.
#[test]
fn minutes_between_two_samples_too_far_apart_make_the_figures_a_floor() {
    let rent = said_at(&[-10.0, 40.0, 140.0, 146.0], 150.0);
    assert_eq!(
        floors(&rent),
        (
            "about $2.68+",
            "about $2.68+",
            &json!({"today": 100.0, "month": 100.0})
        ),
        "a day with a hundred minutes uncounted didn't say its figures as a floor, or the \
         key didn't hold the minutes"
    );
    assert_eq!(
        uncounted_notes(&rent),
        [
            "Of today up to the last listing, 100 minutes lay between no two samples and count \
          nothing."
        ],
        "the minutes uncounted weren't noted once"
    );
}

// A list over an hour old says nothing of now, so the minutes since
// it are in no figure either: the day's and the month's are a floor
// from the second the rate is unsaid, though every minute up to that
// list was counted and the key says so.
#[test]
fn a_list_over_an_hour_old_makes_the_figures_a_floor() {
    let said = |now: f64| {
        let rent = said_at(&[-10.0, 40.0, 90.0], now);
        let rate = rent["rate"].is_number();
        let (today, month, uncounted) = floors(&rent);
        (rate, today.to_owned(), month.to_owned(), uncounted.clone())
    };
    let whole = json!({"today": 0.0, "month": 0.0});
    let figure = |said: &str| (said.to_owned(), said.to_owned(), whole.clone());
    let (bare, floor) = (figure("about $5.25"), figure("about $5.25+"));
    assert_eq!(
        [said(150.0), said(150.0 + 1.0 / 60.0)],
        [
            (true, bare.0, bare.1, bare.2),
            (false, floor.0, floor.1, floor.2)
        ],
        "a list an hour old said its day short, or one a second older said it whole"
    );
}

// A list last read before the day began leaves no minute of the day
// before it, and the count never goes under nought: the day's spent
// nothing that was counted and says no figure, and the month's, short
// of the hours since, is a floor.
#[test]
fn a_list_last_read_yesterday_says_no_minutes_under_nought() {
    let rent = said_at(&[-10.0, 40.0, 90.0], 1470.0);
    assert_eq!(
        floors(&rent),
        ("", "about $5.25+", &json!({"today": 0.0, "month": 0.0})),
        "a list last read the day before said minutes under nought, a figure for a day \
         it counted nothing of, or the month whole"
    );
}

// Nothing reaches back before the first sample, so a history begun
// mid-month says a month short of its days before, and a day short of
// its hours before: both a floor. The month's note says hours, where
// the minutes of thirteen days are no figure to read.
#[test]
fn a_history_begun_inside_the_month_says_the_month_as_a_floor() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    for minutes in [40.0, 25.0, 10.0] {
        add(&renting.samples, line(minutes, "RUNNING").as_bytes());
    }
    let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    let rent = serde_json::to_value(&rent).expect("rent is JSON");
    assert_eq!(
        floors(&rent),
        (
            "about $1.75+",
            "about $1.75+",
            &json!({"today": 830.0, "month": 19550.0})
        ),
        "a history begun on the month's fourteenth day said the month whole"
    );
    assert_eq!(
        uncounted_notes(&rent),
        [
            "Of today up to the last listing, 830 minutes lay between no two samples and \
             count nothing.",
            "Of this month up to the last listing, 326 hours lay between no two samples and \
             count nothing."
        ],
        "the month's uncounted hours weren't noted beside the day's minutes"
    );
}

// Where no sample speaks of now nothing says how many minutes went
// uncounted, and the key is left out, as it is of rent unread: a nought
// there would say a day counted whole.
#[test]
fn rent_with_no_last_sample_and_rent_unread_say_no_minutes() {
    let before = said_at(&[], 150.0);
    let unread = serde_json::to_value(none_read(Vec::new())).expect("rent is JSON");
    assert_eq!(
        [before.get("uncounted"), unread.get("uncounted")],
        [None, None],
        "rent that counted nothing, or rent unread, said how many minutes it left out"
    );
    assert_eq!(
        floors(&before),
        ("", "", &Value::Null),
        "rent before a first sample said a figure"
    );
}
