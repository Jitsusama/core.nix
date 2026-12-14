//! The samples file taken in, and what the hours kept then say of rent.

use super::odd_tests::{a_line, lines, month};
use super::*;
use crate::rent::tests::{machine, renting, sample};
use std::io::Write;
use std::path::Path;

pub(super) const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// The table of rent.rs's cases, its samples at `path`.
pub(super) fn renting_at(path: &Path) -> Renting {
    Renting {
        samples: path.to_owned(),
        ..renting()
    }
}

/// One line of the samples: the list read `minutes` before NOW, of one
/// big machine with a thousand GB of fast disk, three dollars an hour
/// while it runs, and five thousand GB of loose slow disk, fifty cents.
pub(super) fn line(minutes: f64, state: &str) -> String {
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

/// Adds `bytes` to the end of the file at `path`.
pub(super) fn add(path: &Path, bytes: &[u8]) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the samples open");
    file.write_all(bytes).expect("the samples are written");
}

/// To the tenth of a cent.
pub(super) fn round(dollars: f64) -> f64 {
    (dollars * 1000.0).round() / 1000.0
}

// Three samples a quarter of an hour apart, across the hour: half an
// hour at three and a half dollars an hour, shared by the two clock
// hours it lay in, the machine's own apart from the loose disks'.
// Before any sample, with no file there, rent says nothing spent, no
// rate, and why: rent read, its zeros counted over twenty hours, and
// so not marked unread, with no stamp of a sample to date it by.
#[test]
fn rent_is_summed_from_the_spans_between_samples() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    let before = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    assert_eq!(
        (before.unread, before.hours.len(), before.seen.as_str()),
        (false, 20, ""),
        "rent before any sample was marked unread, didn't say its twenty hours, or said \
         when a sample was seen"
    );
    assert_eq!(
        (before.rate, before.month, &before.notes[2..]),
        (
            None,
            0.0,
            &[
                "The samples file isn't there, so nothing new is counted.".to_owned(),
                "No sample has been read yet, so nothing is counted.".to_owned()
            ][..]
        ),
        "rent before any sample didn't say nothing, or didn't say why"
    );
    for minutes in [40.0, 25.0, 10.0] {
        add(&renting.samples, line(minutes, "RUNNING").as_bytes());
    }
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(2),
        "three samples aren't two spans"
    );
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(0),
        "a file read was read again"
    );
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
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
// list last read over an hour ago says no rate now. Each machine of
// it goes on being said as that list had it, its own rate and that it
// runs, and the loose disks with them, under the stamp of that last
// list, which is the one handle a reader of a machine has on it.
#[test]
fn a_gap_past_an_hour_counts_nothing_and_is_said() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    for minutes in [180.0, 100.0, 90.0] {
        add(&renting.samples, line(minutes, "RUNNING").as_bytes());
    }
    let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    assert_eq!(
        (rent.rate, round(rent.today), rent.said.rate.as_str()),
        (None, 0.583, ""),
        "a span past an hour was counted, or a list long unread said a rate now"
    );
    let own = |one: &Rented| (round(one.rate), one.running);
    let own: Vec<(f64, bool)> = rent.machines.values().map(own).collect();
    assert_eq!(
        (own, round(rent.loose), rent.seen.as_str()),
        (vec![(3.0, true)], 0.5, "2026-10-14T13:00:00Z"),
        "a list long unread didn't go on saying each machine as it had it, and the loose \
         disks, under its stamp"
    );
    let said = rent.notes.join(" ");
    assert!(
        said.contains("last listed at 13:00") && said.contains("770 minutes"),
        "the notes didn't say when the list was last read and how long went unseen: {said}"
    );
}

// The hour past which a list says no rate now is an hour to the
// second: a list read an hour ago still says what the account costs an
// hour, and one read a second before that says none, each machine's
// own still said and the notes saying when it was last listed. The
// guide gives a reader that hour as its bound, so it is held from both
// sides here, to the second, where nothing between ten and ninety
// minutes was.
#[test]
fn a_list_says_a_rate_now_for_an_hour_and_no_longer() {
    let said = |minutes: f64| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let (history, zone) = (History::memory(), Zone::utc());
        add(&renting.samples, line(minutes, "RUNNING").as_bytes());
        let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
        let own: Vec<f64> = rent.machines.values().map(|one| round(one.rate)).collect();
        let listed = rent
            .notes
            .iter()
            .any(|note| note.contains("last listed at"));
        (rent.rate.map(round), own, listed)
    };
    assert_eq!(
        [said(59.9), said(60.0), said(60.0 + 1.0 / 60.0)],
        [
            (Some(3.5), vec![3.0], false),
            (Some(3.5), vec![3.0], false),
            (None, vec![3.0], true)
        ],
        "a list an hour old or less didn't say a rate now, or one older said it, dropped \
         its machines' own or didn't say when it was last listed"
    );
}

// Two samples say what ran between them for an hour to the second as
// well: a span of an hour less a second and one of the hour are each
// counted, at three and a half dollars an hour, and one a second
// longer counts nothing. It is the same hour as a list's, and no case
// held the span's own side of it.
#[test]
fn a_span_is_counted_up_to_an_hour_and_no_longer() {
    let counted = |seconds: f64| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let history = History::memory();
        for minutes in [10.0 + seconds / 60.0, 10.0] {
            add(&renting.samples, line(minutes, "RUNNING").as_bytes());
        }
        let spans = take(&history, &renting, NOW, MOST);
        (spans, month(&history, &renting))
    };
    assert_eq!(
        [counted(3599.0), counted(3600.0), counted(3601.0)],
        [(Ok(1), 3.499), (Ok(1), 3.5), (Ok(0), 0.0)],
        "a span of an hour or less wasn't counted for what it ran, or one a second past \
         the hour was"
    );
}

// How the last line read opened is what a file is known by at the next
// pass, so a history that keeps where its reading stopped and not that
// opening, or keeps it empty, knows no file: the file is read from its
// start. An opening not kept was read as matching, so a file written
// anew and grown past where the old one's reading stopped was taken
// for the old one, and its first lines went unread and unsaid: here
// the two lines that don't read, and the length its reading from the
// start began at; and what was counted isn't counted again, by the
// last sample counted and by nothing kept of the file. No pass of this
// watch leaves a place past the file's start without its opening, each
// writing the two together; one that took nothing keeps the start and
// no opening, and a history written by other hands may keep anything.
#[test]
fn a_history_without_how_its_last_line_opened_reads_the_file_from_its_start() {
    let read = |emptied: bool| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let history = History::memory();
        let two = line(70.0, "RUNNING") + &line(55.0, "RUNNING");
        add(&renting.samples, two.as_bytes());
        let counted = take(&history, &renting, NOW, MOST);
        let forgotten = if emptied {
            history.set_meta(LINE, "").map(|()| 1)
        } else {
            let gone = "DELETE FROM meta WHERE key = ?1";
            history.db.execute(gone, [LINE]).map_err(sql)
        };
        let anew = format!("not a sample\nnor this\n{two}{}", line(40.0, "RUNNING"));
        std::fs::write(&renting.samples, &anew).expect("the samples are written anew");
        let again = take(&history, &renting, NOW, MOST);
        let began = history.meta(ANEW) == Some(anew.len().to_string());
        let unread = history.meta(LINES_UNREAD);
        let spent = round(month(&history, &renting));
        (counted, forgotten, again, unread, began, spent)
    };
    let from_its_start = (Ok(1), Ok(1), Ok(1), Some("2".to_owned()), true, 1.75);
    assert_eq!(
        [read(false), read(true)],
        [from_its_start.clone(), from_its_start],
        "a file written anew under a history that kept no opening of its last line, or \
         an empty one, wasn't read from its start: its first lines went unread, or what \
         was counted was counted again"
    );
}

/// A history over two samples read, then left without how its last
/// line opened, and the file grown by a third sample: what a pass
/// begins again.
fn unknown(dir: &Path) -> (Renting, History) {
    let renting = renting_at(&dir.join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
    take(&history, &renting, NOW, MOST).expect("two samples are taken");
    let gone = "DELETE FROM meta WHERE key = ?1";
    history.db.execute(gone, [LINE]).expect("the opening goes");
    add(&renting.samples, line(40.0, "RUNNING").as_bytes());
    (renting, history)
}

// A file begun again is begun once: the pass that begins it keeps how
// its last line opens, so the next knows the file, takes nothing and
// writes nothing. It guards against a history a pass leaves as it
// found it, which would begin the file again every pass, and against
// one that counts again what the last sample counted.
#[test]
fn a_file_begun_again_is_known_at_the_next_pass_and_written_of_no_more() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    let again = take(&history, &renting, NOW, MOST);
    let opens = history
        .meta(LINE)
        .is_some_and(|opening| !opening.is_empty());
    let (began, wrote) = (history.meta(ANEW), history.written());
    let next = take(&history, &renting, NOW, MOST);
    assert_eq!(
        (again, opens, next, history.written() - wrote),
        (Ok(1), true, Ok(0), 0),
        "a file begun again wasn't known at the next pass, which took or wrote something"
    );
    assert_eq!(
        (history.meta(ANEW), round(month(&history, &renting))),
        (began, 1.75),
        "the length a reading from the start began at moved at the pass after, or what \
         was counted before the file was begun again was counted twice"
    );
}

// What keeps a file begun again from counting twice is the last sample
// counted, and nothing kept of the file. So a history that knows no
// file and holds no last sample that reads counts the file's spans
// again: three samples, two spans, over the one counted before. That
// is said, once, by the pass that begins the file again, with where
// its reading had stopped; the pass after says nothing, the place
// forgotten. A file never read past its start is begun without a
// word, as every pass before a first line begins it.
#[test]
fn a_file_begun_again_with_no_last_sample_counts_its_spans_again_and_says_so() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    history.set_meta(LAST, "not a sample").expect("it is kept");
    let mut file = std::fs::File::open(&renting.samples).expect("the samples open");
    let length = 3 * a_line();
    let mut begun = || place::resumed(&history, &mut file, length, false, &renting.samples);
    let said = format!(
        "{} is read again from its start, where its reading had stopped {} bytes in: it \
         was cut short or written anew, or the history doesn't know it; no last sample \
         counted reads, so the spans it holds are counted again",
        renting.samples.display(),
        2 * a_line()
    );
    assert_eq!(
        (begun(), begun()),
        (Ok((0, Some(said))), Ok((0, None))),
        "a file read before and begun again wasn't said so once, with where its reading \
         had stopped and that its spans are counted again"
    );
    assert_eq!(
        (
            take(&history, &renting, NOW, MOST),
            round(month(&history, &renting))
        ),
        (Ok(2), 2.625),
        "with no last sample that reads, a file begun again didn't count its spans again"
    );
    let told = |place, marked| place::begun_again(place, marked, Path::new("samples"));
    let marked = told(Some(7), true).unwrap_or_default();
    assert!(
        marked.starts_with("samples is read again from its start")
            && marked.ends_with("; no sample at or before the last one counted is counted again"),
        "a file begun again under a last sample that reads said its spans counted again, \
         or nothing: {marked}"
    );
    assert_eq!(
        [told(None, false), told(Some(0), true)],
        [None, None],
        "a file never read past its start was said to be read again"
    );
}

// A pass that ends on a blank line knows its file by the last line
// that says something, and the next takes nothing and writes nothing.
// Kept as the opening, the blank line knew a file by a newline: a file
// written anew with a line ending at that byte, and grown past where
// the reading stopped, was taken for the one read, and its first line
// went unread and unsaid.
#[test]
fn a_file_ending_on_a_blank_line_is_known_by_the_last_line_that_says_something() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let two = lines(&[70.0, 55.0]) + "\n";
    add(&renting.samples, two.as_bytes());
    let first = take(&history, &renting, NOW, MOST);
    let wrote = history.written();
    let second = take(&history, &renting, NOW, MOST);
    assert_eq!(
        (first, second, history.written() - wrote),
        (Ok(1), Ok(0), 0),
        "a file ending on a blank line wasn't known at the next pass, which took or \
         wrote something"
    );
    let anew = format!("{}\n{}", "x".repeat(two.len() - 1), line(40.0, "RUNNING"));
    std::fs::write(&renting.samples, &anew).expect("the samples are written anew");
    let again = take(&history, &renting, NOW, MOST);
    assert_eq!(
        (again, history.meta(LINES_UNREAD), history.meta(ANEW)),
        (Ok(1), Some("1".to_owned()), Some(anew.len().to_string())),
        "a file written anew with a line ending where the old one's blank line stood was \
         taken for the old one: its first line went unread and unsaid"
    );
}

// A file cut short behind the watch, though it has grown past where
// reading stopped, is read from its start, and what was counted isn't
// counted again; a line that doesn't read is counted and said, and one
// not yet ended waits. Cut a second time with the same bad line still
// in it, that line is counted once, as the file stands, and not once a
// cut.
#[test]
fn a_file_cut_short_is_read_again_and_a_bad_line_is_said() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    add(&renting.samples, line(40.0, "RUNNING").as_bytes());
    add(&renting.samples, line(25.0, "RUNNING").as_bytes());
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(1),
        "two samples aren't one span"
    );
    let (kept, stopped) = (line(25.0, "RUNNING"), line(10.0, "TERMINATED"));
    let coming = line(5.0, "TERMINATED");
    let (begun, ended) = coming.split_at(coming.len() / 2);
    let cut = format!("{kept}{stopped}not a sample\n{begun}");
    std::fs::write(&renting.samples, cut).expect("the samples are cut");
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(1),
        "a file cut short wasn't read from its start, a sample counted before the cut was \
         counted again, or a line not ended was read"
    );
    add(&renting.samples, ended.as_bytes());
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(1),
        "the line ended since wasn't read"
    );
    let unread = "Lines of the samples as they stand that didn't read, or were stamped ahead of \
                  the clock: 1.";
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    // A quarter of an hour running, a quarter in which it stopped,
    // counted as half of it running, and five minutes stopped; its disks
    // and the loose ones pay throughout.
    assert_eq!(
        (round(rent.today), rent.rate.map(round)),
        (round(0.25 * 3.5 + 0.25 * 2.5 + 1.5 / 12.0), Some(1.5)),
        "a machine that stopped between two samples didn't count half the span"
    );
    assert!(
        rent.notes.iter().any(|note| note == unread),
        "a line that didn't read wasn't said: {:?}",
        rent.notes
    );
    std::fs::write(&renting.samples, format!("not a sample\n{coming}"))
        .expect("the samples are cut again");
    let again = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    assert!(
        again.notes.iter().any(|note| note == unread),
        "a bad line still in a file cut again wasn't counted once: {:?}",
        again.notes
    );
}
