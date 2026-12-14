//! The samples file gone wrong, and hours other than today's.

use super::tests::{NOW, add, line, renting_at, round};
use super::*;
use crate::rent::tests::{machine, sample};

/// What the notes say of `count` lines that didn't read.
fn unread(count: u64) -> String {
    format!(
        "Lines of the samples as they stand that didn't read, or were stamped ahead of the \
         clock: {count}."
    )
}

// A sample stamped ten hours ahead of the clock is passed over as a line
// that didn't read: taken, it would be the last counted, and the true
// samples after it would be passed over until the clock caught up.
#[test]
fn a_sample_stamped_ahead_of_the_clock_is_passed_over() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    for minutes in [40.0, -600.0, 25.0, 10.0] {
        add(&renting.samples, line(minutes, "RUNNING").as_bytes());
    }
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(2),
        "a sample stamped ahead of the clock stopped the ones after it being counted"
    );
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    assert_eq!(
        (rent.seen.as_str(), rent.notes.contains(&unread(1))),
        ("2026-10-14T14:20:00Z", true),
        "a sample stamped ahead was taken as the last, or wasn't said: {:?}",
        rent.notes
    );
}

// A line that's no text is passed over as any line that doesn't read,
// where it used to stop the reading for good, and the reading goes on
// from it when the file grows.
#[test]
fn a_line_that_is_no_text_is_passed_over() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    add(&renting.samples, line(40.0, "RUNNING").as_bytes());
    add(&renting.samples, line(25.0, "RUNNING").as_bytes());
    add(&renting.samples, b"\xff\xfe\xfd\n");
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(1),
        "a line that's no text stopped the samples before it being counted"
    );
    add(&renting.samples, line(10.0, "RUNNING").as_bytes());
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(1),
        "the reading didn't go on past a line that's no text"
    );
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    assert!(
        rent.notes.contains(&unread(1)),
        "a line that's no text wasn't said once: {:?}",
        rent.notes
    );
}

// A pass takes in no more than it is given to, and a line longer than
// that is passed over a pass's worth at a time rather than waited on
// for good: here three thousand bytes with no line's end, read 1024 at
// a pass, then two samples.
#[test]
fn a_line_longer_than_a_pass_takes_is_passed_over() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    add(&renting.samples, "x".repeat(3000).as_bytes());
    add(&renting.samples, b"\n");
    add(&renting.samples, line(40.0, "RUNNING").as_bytes());
    add(&renting.samples, line(25.0, "RUNNING").as_bytes());
    let counted: Vec<Result<usize, String>> = (0..5)
        .map(|_| take(&history, &renting, NOW, 1024))
        .collect();
    assert_eq!(
        counted,
        [Ok(0), Ok(0), Ok(0), Ok(1), Ok(0)],
        "a line longer than a pass takes wasn't passed over a pass at a time"
    );
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    assert!(
        rent.notes.contains(&unread(3)),
        "the three passes' worth of a line too long weren't said: {:?}",
        rent.notes
    );
}

// A quarter of an hour counted today, one yesterday, one last month and
// one seventy days ago: today holds the first, the month the first two,
// and the hours kept the first three, since an hour past two months old
// is kept no longer.
#[test]
fn today_and_the_month_are_told_apart_and_old_hours_go() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    let day = 24.0 * 60.0;
    for before in [70.0 * day, 15.0 * day, 26.0 * 60.0, 10.0] {
        add(&renting.samples, line(before + 15.0, "RUNNING").as_bytes());
        add(&renting.samples, line(before, "RUNNING").as_bytes());
    }
    let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    assert_eq!(
        (round(rent.today), round(rent.month)),
        (0.875, 1.75),
        "today's rent and the month's weren't told apart"
    );
    let kept: f64 = history
        .db
        .query_row("SELECT SUM(ran + disks) FROM rent_hours", [], |row| {
            row.get(0)
        })
        .expect("the hours kept are summed");
    assert_eq!(
        (round(kept), rent.from.as_str()),
        (2.625, "2026-09-29T14:00:00Z"),
        "an hour past two months old was kept, or a newer one wasn't"
    );
}

// A list of things the table prices at nothing says no rate in words,
// where it used to say « an hour» with no figure before it.
#[test]
fn nothing_priced_says_no_rate_in_words() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let mut renting = renting_at(&dir.path().join("samples.jsonl"));
    renting.shapes.clear();
    renting.disks.clear();
    let (history, zone) = (History::memory(), Zone::utc());
    add(&renting.samples, line(25.0, "RUNNING").as_bytes());
    add(&renting.samples, line(10.0, "RUNNING").as_bytes());
    let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    assert_eq!(
        (rent.rate, rent.said.rate.as_str()),
        (Some(0.0), ""),
        "a rate of nothing was put into words"
    );
}

// The names of what the table doesn't price come from the file, so at
// most eight are said, each cut to forty characters, and the rest are
// counted.
#[test]
fn the_unpriced_are_named_within_bounds() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    let machines: Vec<serde_json::Value> = (0..10)
        .map(|count| {
            let shape = format!("{count}{}", "s".repeat(50));
            machine(&format!("rent-{count}"), "RUNNING", &shape, ("", 0.0))
        })
        .collect();
    let listed = sample(&rfc3339(NOW - 600.0), &machines, 0.0);
    let text = serde_json::to_string(&listed).expect("the sample is JSON") + "\n";
    add(&renting.samples, text.as_bytes());
    let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    let note = rent.notes.last().cloned().unwrap_or_default();
    assert!(
        note.contains(&format!("7{} and 2 more, which", "s".repeat(39)))
            && !note.contains(&"s".repeat(40)),
        "the unpriced weren't named eight at most and forty characters each: {note}"
    );
}
