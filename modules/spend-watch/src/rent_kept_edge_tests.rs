//! What the rent reading says and writes at its edges: a clock that
//! moves between passes, a kept sample that doesn't read, a pass let
//! take nothing, and a file cut to where its reading stopped.

use super::odd_tests::{a_line, lines};
use super::tests::{NOW, add, renting_at};
use super::*;
use crate::rent::tests::{machine, sample};

// The ahead note says the stamp to the second and the clock to the
// minute, so it reads the same at every pass of one minute: said to
// the millisecond it differed each pass, and the collection, written
// only when its text differs, was written again each pass for as long
// as a clock stayed wrong. A stamp with a fraction and a clock with
// one read in one form.
#[test]
fn the_ahead_note_says_the_clock_to_the_minute_and_the_stamp_to_the_second() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let zone = Zone::named("America/Vancouver").expect("a zone off UTC");
    let big = machine("rent-pur3w9-1796490109", "RUNNING", "big", ("fast", 1000.0));
    let listed = sample("2026-10-15T00:30:00.25Z", &[big], 5000.0);
    let listed = serde_json::to_string(&listed).expect("the sample is JSON") + "\n";
    add(&renting.samples, listed.as_bytes());
    let early = take(&history, &renting, NOW + 36_000.0, MOST);
    let said = |now: f64| {
        let rent = rent(&history, &renting, &zone, now).expect("the hours read");
        rent.notes
    };
    let ahead = "The last sample counted is stamped 2026-10-15T00:30:00Z, ahead of the clock, \
                 which reads 2026-10-14T14:30:00Z to the minute: nothing is said of now, and \
                 a file read from its start counts nothing older than that stamp.";
    let (first, later) = (said(NOW + 0.123), said(NOW + 59.5));
    assert_eq!(
        (
            early,
            first.iter().any(|note| note == ahead),
            first == later
        ),
        (Ok(0), true, true),
        "the ahead note wasn't one form, or moved within a minute: {first:?} then {later:?}"
    );
}

// A kept last sample whose stamp doesn't read is said as that, where
// the notes said no sample had been read yet over hours already kept,
// which sent a reader to the sampler.
#[test]
fn a_kept_last_sample_that_does_not_read_is_said_as_that() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
    let counted = take(&history, &renting, NOW, MOST);
    let kept = history.meta(LAST).expect("a last sample is kept");
    let mut kept: serde_json::Value = serde_json::from_str(&kept).expect("it reads");
    kept["at"] = "no stamp".into();
    let unread = history.set_meta(LAST, &kept.to_string());
    let rent = rent(&history, &renting, &Zone::utc(), NOW).expect("the hours read");
    let odd = "The last sample kept doesn't read, so nothing is said of now: the next sample \
               read takes its place, and a file read from its start is counted again.";
    let none = "No sample has been read yet, so nothing is counted.";
    assert_eq!(
        (
            counted,
            unread,
            rent.notes.iter().any(|note| note == odd),
            rent.notes.iter().any(|note| note == none)
        ),
        (Ok(1), Ok(()), true, false),
        "a kept last sample that didn't read wasn't said as that: {:?}",
        rent.notes
    );
}

// A pass let take no byte takes nothing and leaves the file for the
// next, where it went on to keep where a reading of nothing stopped
// and failed inside the history's transaction.
#[test]
fn a_pass_let_take_nothing_takes_nothing() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
    let none = take(&history, &renting, NOW, 0);
    assert_eq!(
        (none, take(&history, &renting, NOW, MOST)),
        (Ok(0), Ok(1)),
        "a pass let take nothing didn't leave the file for the next"
    );
}

// A file cut to where its reading stopped, part-way through a reading
// from its start, is written of once: the pass that meets it short
// lowers the kept length, its only row, and the next writes none. It
// guards against a length never lowered and against one written every
// pass.
#[test]
fn a_file_cut_to_where_its_reading_stopped_is_written_of_once() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let five = lines(&[70.0, 55.0, 40.0, 25.0, 10.0]);
    add(&renting.samples, five.as_bytes());
    let mut said = Vec::new();
    let mut pass = |most: u64| {
        said.push(take(&history, &renting, NOW, most));
        history.written()
    };
    let begun = pass(a_line());
    std::fs::write(&renting.samples, lines(&[70.0])).expect("the samples are cut");
    let (cut, after) = (pass(MOST), pass(MOST));
    assert_eq!(
        (said, cut - begun, after - cut),
        (vec![Ok(0), Ok(0), Ok(0)], 1, 0),
        "a file cut to where its reading stopped wasn't written of once"
    );
}
