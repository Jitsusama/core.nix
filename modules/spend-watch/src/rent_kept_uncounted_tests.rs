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
            &json!({"today": 0, "month": 0})
        ),
        "a day and a month counted whole were said as short, or the key didn't say none, \
         in whole minutes"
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
            &json!({"today": 100, "month": 100})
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
// from the second the rate is unsaid. A span over an hour counts
// nothing whatever list comes after it, so from that second those
// minutes are sure, and the key counts them up to now: counting no
// further than the list, its noughts said a day counted whole for as
// long as the sampler stayed down, the very outage it was written
// for (round 000529, F26, F21, F12).
#[test]
fn a_list_over_an_hour_old_makes_the_figures_a_floor() {
    let said = |now: f64| {
        let rent = said_at(&[-10.0, 40.0, 90.0], now);
        let rate = rent["rate"].is_number();
        let (today, month, uncounted) = floors(&rent);
        (rate, today.to_owned(), month.to_owned(), uncounted.clone())
    };
    let whole = json!({"today": 0, "month": 0});
    let figure = |said: &str, key: Value| (said.to_owned(), said.to_owned(), key);
    let bare = figure("about $5.25", whole);
    let floor = figure("about $5.25+", json!({"today": 60, "month": 60}));
    assert_eq!(
        [said(150.0), said(150.0 + 1.0 / 60.0)],
        [
            (true, bare.0, bare.1, bare.2),
            (false, floor.0, floor.1, floor.2)
        ],
        "a list an hour old said its day short, or one a second older said it whole, by \
         its words or by the key"
    );
}

// A list last read the day before, and gone stale, counts today's
// minutes up to now, every one of them uncounted, where its nought
// said a day of no sample counted whole: the day's spent nothing that
// was counted and says no figure, the month's is a floor, and the
// notes say both up to now, not up to a list a day old.
#[test]
fn a_list_last_read_yesterday_counts_today_s_minutes_up_to_now() {
    let rent = said_at(&[-10.0, 40.0, 90.0], 1470.0);
    assert_eq!(
        floors(&rent),
        ("", "about $5.25+", &json!({"today": 30, "month": 1380})),
        "a list last read the day before said today's minutes counted, a figure for a \
         day it counted nothing of, or the month whole"
    );
    assert_eq!(
        uncounted_notes(&rent),
        [
            "Of today up to now, 30 minutes lay between no two samples and count nothing.",
            "Of this month up to now, 23 hours lay between no two samples and count nothing."
        ],
        "a stale list's minutes weren't noted up to now"
    );
}

// A list read ten minutes before the day's turn, and read again ten
// minutes after, still speaks of now, so the key counts up to it:
// the day holds no minute before that list, and the count never goes
// under nought.
#[test]
fn a_list_read_before_midnight_says_no_minutes_under_nought() {
    let rent = said_at(&[1390.0, 1430.0], 1450.0);
    assert_eq!(
        floors(&rent),
        ("", "about $2.33+", &json!({"today": 0, "month": 1390})),
        "a list read before the day's turn said minutes of today under nought, or over"
    );
}

// The bar of a minute uncounted is half a minute: a first sample 29
// seconds into the day leaves none and the figures bare, and one 31
// seconds in leaves one and both a floor (round 000529, F13).
#[test]
fn half_a_minute_before_the_first_sample_is_the_bar_of_a_minute_uncounted() {
    let said = |seconds: f64| {
        let rent = said_at(&[seconds / 60.0, 40.0], 45.0);
        let (today, month, uncounted) = floors(&rent);
        let floor = (today.ends_with('+'), month.ends_with('+'));
        (floor, uncounted.clone())
    };
    assert_eq!(
        [said(29.0), said(31.0)],
        [
            ((false, false), json!({"today": 0, "month": 0})),
            ((true, true), json!({"today": 1, "month": 1}))
        ],
        "29 seconds uncounted were said as a minute, or 31 as none"
    );
}

// The day after an outage the day is counted whole and the month
// still holds the hole: each figure wears its own span's sign, the
// day's bare and the month's a floor, and the month's line is said
// alone, in minutes while they are under ninety. As on 16 December,
// with the 15th's minutes still in the month (round 000529, F10).
#[test]
fn a_gap_yesterday_leaves_today_whole_and_the_month_a_floor() {
    let mut read = vec![-10.0, 40.0];
    read.extend((0..28).map(|step| 110.0 + 50.0 * f64::from(step)));
    read.push(1490.0);
    let rent = said_at(&read, 1495.0);
    assert_eq!(
        floors(&rent),
        (
            "about $2.92",
            "about $83+",
            &json!({"today": 0, "month": 70})
        ),
        "a day counted whole after a gap the day before didn't say the day bare and the \
         month a floor, each by its own minutes"
    );
    assert_eq!(
        uncounted_notes(&rent),
        [
            "Of this month up to the last listing, 70 minutes lay between no two samples and \
             count nothing."
        ],
        "the month's minutes weren't noted alone, in minutes"
    );
}

// A history that can't be asked the seconds it counted can't say how
// many minutes went uncounted, and a nought in their place would say
// every figure whole: rent is then unread, with the history's reason
// (round 000529, F1, F11).
#[test]
fn seconds_that_cannot_be_asked_say_rent_unread_and_why() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    for minutes in [-10.0, 40.0, 90.0] {
        add(&renting.samples, listed(minutes).as_bytes());
    }
    let now = FIRST + 100.0 * 60.0;
    let read = pass(&history, Some(&renting), &zone, now).expect("rent is said");
    assert!(
        !read.unread && read.uncounted.is_some(),
        "rent read of a whole history didn't count its minutes: {read:?}"
    );
    history
        .db
        .execute("ALTER TABLE rent_seen RENAME COLUMN seconds TO other", [])
        .expect("the seconds are renamed");
    let rent = pass(&history, Some(&renting), &zone, now + 30.0).expect("rent is said");
    assert!(
        rent.unread && rent.uncounted.is_none(),
        "a history that couldn't be asked its seconds said rent read: {rent:?}"
    );
    let why = "so none is said: no such column: seconds in SELECT COALESCE(SUM(seconds), 0)";
    assert!(
        rent.notes.len() == 1 && rent.notes[0].contains(why),
        "rent unread for want of its seconds didn't say why in one note, by the count of \
         minutes' own query: {:?}",
        rent.notes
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
            &json!({"today": 830, "month": 19550})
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
