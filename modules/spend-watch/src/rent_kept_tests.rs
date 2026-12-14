//! The samples file taken in, and what the hours kept then say of rent.

use super::*;
use crate::rent::tests::{machine, renting, sample};
use std::io::Write;
use std::path::Path;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// The table of rent.rs's cases, its samples at `path`.
fn renting_at(path: &Path) -> Renting {
    Renting {
        samples: path.to_owned(),
        ..renting()
    }
}

/// One line of the samples: the list read `minutes` before NOW, of one
/// big machine with a thousand GB of fast disk, three dollars an hour
/// while it runs, and five thousand GB of loose slow disk, fifty cents.
fn line(minutes: f64, state: &str) -> String {
    let listed = sample(
        &rfc3339(NOW - minutes * 60.0),
        &[machine(
            "rent-pur3w9-1796490109",
            state,
            "big",
            ("fast", 1000.0),
        )],
        5000.0,
    );
    serde_json::to_string(&listed).expect("the sample is JSON") + "\n"
}

/// Adds `text` to the end of the file at `path`.
fn add(path: &Path, text: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the samples open");
    file.write_all(text.as_bytes())
        .expect("the samples are written");
}

/// To the tenth of a cent.
fn round(dollars: f64) -> f64 {
    (dollars * 1000.0).round() / 1000.0
}

// Three samples a quarter of an hour apart, across the hour: half an
// hour at three and a half dollars an hour, shared by the two clock
// hours it lay in, the machine's own apart from the loose disks'.
#[test]
fn rent_is_summed_from_the_spans_between_samples() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    assert_eq!(
        pass(&history, Some(&renting), &zone, NOW),
        None,
        "rent was said before any sample"
    );
    for minutes in [40.0, 25.0, 10.0] {
        add(&renting.samples, &line(minutes, "RUNNING"));
    }
    assert_eq!(
        take(&history, &renting),
        Ok(2),
        "three samples aren't two spans"
    );
    assert_eq!(
        take(&history, &renting),
        Ok(0),
        "a file read was read again"
    );
    let rent = rent(&history, &renting, &zone, NOW)
        .expect("the hours read")
        .expect("rent is said");
    let hours: Vec<f64> = rent.hours.iter().copied().map(round).collect();
    assert_eq!(
        (
            rent.rate.map(round),
            round(rent.today),
            round(rent.month),
            round(rent.loose)
        ),
        (Some(3.5), 1.75, 1.75, 0.5),
        "the spans weren't summed at what the list cost an hour"
    );
    assert_eq!(
        (hours.len(), &hours[17..]),
        (20, &[0.0, 0.583, 1.167][..]),
        "the last twenty hours didn't share the spans by their minutes in each"
    );
    assert_eq!(
        (rent.said.rate.as_str(), rent.said.today.as_str()),
        ("about $3.50 an hour", "about $1.75"),
        "rent wasn't said as about"
    );
    let own = rent.machines.get("rent-pur3w9-1796490109");
    assert_eq!(
        own.map(|own| {
            let asked = own.asked_by.as_str();
            (round(own.rate), round(own.today), own.running, asked)
        }),
        Some((3.0, 1.5, true, "PUR3W9")),
        "a machine's own rent wasn't its shape's and its disks', or didn't say who asked"
    );
    assert_eq!(
        (rent.seen.as_str(), rent.from.as_str()),
        ("2026-10-14T14:20:00Z", "2026-10-14T13:00:00Z"),
        "rent didn't say when the list was last read and from when it counts"
    );
    assert_eq!(
        own.map(|own| own.since.as_str()),
        Some("2026-10-01T12:00:00.25Z"),
        "a machine didn't say when it was made"
    );
}

// Two samples more than an hour apart say nothing of what ran between
// them: the span counts nothing and is said as minutes unseen, and a
// list last read over an hour ago says no rate now.
#[test]
fn a_gap_past_an_hour_counts_nothing_and_is_said() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    for minutes in [180.0, 100.0, 90.0] {
        add(&renting.samples, &line(minutes, "RUNNING"));
    }
    let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    assert_eq!(
        (rent.rate, round(rent.today), rent.said.rate.as_str()),
        (None, 0.583, ""),
        "a span past an hour was counted, or a list long unread said a rate now"
    );
    let said = rent.notes.join(" ");
    assert!(
        said.contains("last listed at 13:00") && said.contains("770 minutes"),
        "the notes didn't say when the list was last read and how long went unseen: {said}"
    );
}

// A file cut short behind the watch, though it has grown past where
// reading stopped, is read from its start, and what was counted isn't
// counted again; a line that doesn't read is counted and said, and one
// not yet ended waits.
#[test]
fn a_file_cut_short_is_read_again_and_a_bad_line_is_said() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    add(&renting.samples, &line(40.0, "RUNNING"));
    add(&renting.samples, &line(25.0, "RUNNING"));
    assert_eq!(
        take(&history, &renting),
        Ok(1),
        "two samples aren't one span"
    );
    let (kept, stopped) = (line(25.0, "RUNNING"), line(10.0, "TERMINATED"));
    let coming = line(5.0, "TERMINATED");
    let (begun, ended) = coming.split_at(coming.len() / 2);
    let cut = format!("{kept}{stopped}not a sample\n{begun}");
    std::fs::write(&renting.samples, cut).expect("the samples are cut");
    assert_eq!(
        take(&history, &renting),
        Ok(1),
        "a file cut short wasn't read from its start, a sample counted before the cut was \
         counted again, or a line not ended was read"
    );
    add(&renting.samples, ended);
    assert_eq!(
        take(&history, &renting),
        Ok(1),
        "the line ended since wasn't read"
    );
    let rent = rent(&history, &renting, &zone, NOW)
        .expect("the hours read")
        .expect("rent is said");
    // A quarter of an hour running, a quarter in which it stopped,
    // counted as half of it running, and five minutes stopped; its disks
    // and the loose ones pay throughout.
    assert_eq!(
        (round(rent.today), rent.rate.map(round)),
        (round(0.25 * 3.5 + 0.25 * 2.5 + 1.5 / 12.0), Some(1.5)),
        "a machine that stopped between two samples didn't count half the span"
    );
    assert!(
        rent.notes
            .iter()
            .any(|note| note == "Lines of the samples that didn't read: 1."),
        "a line that didn't read wasn't said: {:?}",
        rent.notes
    );
}
