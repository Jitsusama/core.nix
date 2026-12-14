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

/// A pass and what it told the journal, the samples' path said as
/// `samples`. A line that names a place is held to the place the
/// history keeps as it is said: the saying comes before the
/// forgetting, so a watch stopped between the two says it again.
fn told(history: &History, renting: &Renting) -> (Result<usize, String>, Vec<String>) {
    let path = renting.samples.display().to_string();
    let mut said = Vec::new();
    let mut journal = |line: String| {
        let kept = history.meta(READ).unwrap_or_default();
        let names = line.contains("had stopped");
        if names && !line.contains(&format!("had stopped {kept} bytes in")) {
            said.push(format!("said of a place kept as {kept:?} by then: {line}"));
        } else {
            said.push(line.replace(&path, "samples"));
        }
    };
    let counted = took(history, renting, NOW, MOST, &mut journal);
    (counted, said)
}

/// What a pass says as it forgets where a reading had stopped, `place`
/// bytes in: `what` became of the file, what comes `next`, and what is
/// `counted` again.
fn left(what: &str, place: u64, next: &str, counted: &str) -> Vec<String> {
    let stopped = format!("where its reading had stopped {place} bytes in");
    vec![format!(
        "the machines' samples file samples {what}, {stopped}: {next}; {counted}"
    )]
}

const AGAIN: (&str, &str) = (
    "is read again from its start",
    "it was cut short or written anew, or the history doesn't know it",
);
const STANDS: &str = "no sample at or before the last one counted is counted again";
const UNREAD: &str = "no last sample counted is kept that reads, so any span it holds that was \
                      counted before is counted again";
const UNREAD_AWAY: &str = "no last sample counted is kept that reads, so a span counted before \
                           is counted again if the file holds it again";
const AHEAD_OF: &str = "the last sample counted is stamped ahead of the clock, so nothing the \
                        file holds as its reading begins again is counted";
const NEVER: &str = "no sample was counted before, so none is counted again";

// A history with hours counted and no last sample kept is no history
// a pass of this watch leaves: other hands took the row, or a build
// that keeps it under other letters. A file begun again under it
// counts every span it holds over the hours kept, and the pass says
// so; taken for a history that counted nothing, it said that none is
// counted again, over a month's rent trebled (round 000417, F6). The
// notes say the same of it, and not that no sample was read.
#[test]
fn a_history_with_hours_and_no_last_sample_says_what_is_counted_again() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    let gone = "DELETE FROM meta WHERE key = ?1";
    history.db.execute(gone, [LAST]).expect("the last goes");
    let rent = rent(&history, &renting, &Zone::utc(), NOW).expect("the hours read");
    let noted = rent.notes.last().cloned();
    let again = told(&history, &renting);
    assert_eq!(
        (again, told(&history, &renting), month(&history, &renting)),
        (
            (Ok(2), left(AGAIN.0, 2 * a_line(), AGAIN.1, UNREAD)),
            (Ok(0), Vec::new()),
            2.625
        ),
        "under hours kept and no last sample, a file begun again didn't count its spans \
         again, or the pass said none was, or said it twice"
    );
    assert_eq!(
        noted.as_deref(),
        Some(
            "No last sample is kept, though hours counted are, so nothing is said of now: \
             the next sample read takes its place, and a file read from its start is \
             counted again."
        ),
        "hours kept under no last sample were noted as no sample read yet"
    );
}

// A file emptied or gone under a last sample that doesn't read counts
// nothing at the pass that forgets its place, so that pass says a
// second count as what comes if the file holds again what was
// counted. The pass that then counts it again finds no place kept,
// and says so all the same, once: said as fact at the first and
// unsaid at the second, the journal spoke where no figure moved and
// was silent where the month's rent doubled (round 000417, F18).
#[test]
fn a_file_back_under_a_last_sample_that_does_not_read_is_said_as_it_counts_again() {
    let read = |emptied: bool| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let history = History::memory();
        add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
        take(&history, &renting, NOW, MOST).expect("two samples are taken");
        history.set_meta(LAST, "not a sample").expect("it is kept");
        if emptied {
            std::fs::write(&renting.samples, "").expect("the samples are emptied");
        } else {
            std::fs::remove_file(&renting.samples).expect("the samples are taken away");
        }
        let away = [told(&history, &renting), told(&history, &renting)];
        add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
        let back = [told(&history, &renting), told(&history, &renting)];
        (away, back, month(&history, &renting))
    };
    let quiet = || (Ok(0), Vec::new());
    let begun = format!(
        "the machines' samples file samples is read from its start, where no place in it \
         was kept; {UNREAD}"
    );
    let wanted = |what, next| {
        (
            [
                (Ok(0), left(what, 2 * a_line(), next, UNREAD_AWAY)),
                quiet(),
            ],
            [(Ok(1), vec![begun.clone()]), quiet()],
            1.75,
        )
    };
    assert_eq!(
        [read(true), read(false)],
        [
            wanted("is empty", "what it gains is read from its start"),
            wanted("is gone", "if it comes back it is read from its start"),
        ],
        "a file emptied or gone under a last sample that doesn't read said a second count \
         as fact, or the pass that counted it again said nothing, or said it twice"
    );
}

// A last sample stamped ahead of the clock keeps a file begun again
// from counting anything it holds as that reading begins, and the
// pass says that: said as a mark that stands, the journal's one line
// read as nothing lost where the file's spans were dropped (round
// 000417, F21).
#[test]
fn a_file_begun_again_under_a_last_sample_ahead_of_the_clock_says_nothing_is_counted() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    let kept = history.meta(LAST).expect("a last sample is kept");
    let mut last: serde_json::Value = serde_json::from_str(&kept).expect("it is JSON");
    last["at"] = rfc3339(NOW + 36_000.0).into();
    history
        .set_meta(LAST, &last.to_string())
        .expect("it is kept");
    let again = told(&history, &renting);
    assert_eq!(
        (again, told(&history, &renting), month(&history, &renting)),
        (
            (Ok(0), left(AGAIN.0, 2 * a_line(), AGAIN.1, AHEAD_OF)),
            (Ok(0), Vec::new()),
            0.875
        ),
        "a file begun again under a last sample ahead of the clock counted something, or \
         the pass didn't say once that nothing it holds is counted"
    );
}

// While the history can't keep the forgetting, the place stays kept
// and each pass says it again, above its own failing: the saying
// comes first. Forgotten first, a pass stopped between the two said
// it never. Once the forgetting is kept it is said no more. And the
// line opens as no failed pass's does, nor as part of one, so a
// search of the journal for either finds none of the other.
#[test]
fn a_place_the_history_cannot_forget_is_said_at_each_pass_until_it_is_forgotten() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    let held = "CREATE TRIGGER held BEFORE INSERT ON meta WHEN NEW.key = 'rent_read' \
                BEGIN SELECT RAISE(ABORT, 'held'); END";
    history.db.execute_batch(held).expect("the place is held");
    let said = || {
        let (counted, said) = told(&history, &renting);
        (counted.ok(), said)
    };
    let unkept = [said(), said()];
    history
        .db
        .execute_batch("DROP TRIGGER held")
        .expect("it is let go");
    let line = left(AGAIN.0, 2 * a_line(), AGAIN.1, STANDS);
    assert_eq!(
        (unkept, [said(), said()]),
        (
            [(None, line.clone()), (None, line.clone())],
            [(Some(1), line), (Some(0), Vec::new())]
        ),
        "a place the history couldn't forget wasn't said at each failing pass, or was \
         said again once forgotten"
    );
    assert!(
        !FAILED.contains(place::OPENS.trim_end()) && !place::OPENS.contains(FAILED.trim_end()),
        "a line of the samples file and a failed pass's open one within the other: \
         {:?} and {FAILED:?}",
        place::OPENS
    );
}

// A file blank from its start has nothing to be known by but its
// last newline, which is kept as its opening: the passes after take
// nothing, say nothing and write nothing, and a blank line more moves
// only the place. With the place moved alone from the start, as past
// it, no opening was kept, and every pass forgot the place and said
// so (round 000417, F7).
#[test]
fn a_file_blank_from_its_start_is_known_by_its_newline_and_says_nothing() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, b"\n");
    let first = told(&history, &renting);
    let wrote = history.written();
    let next = [told(&history, &renting), told(&history, &renting)];
    let unwritten = history.written() - wrote;
    add(&renting.samples, b"\n");
    let grown = told(&history, &renting);
    let quiet = || (Ok(0), Vec::new());
    assert_eq!(
        (first, next, unwritten, grown),
        (quiet(), [quiet(), quiet()], 0, quiet()),
        "a file blank from its start said something, or the passes after its first took \
         or wrote something"
    );
    assert_eq!(
        (
            history.meta(LINE),
            history.meta(LINE_AT),
            history.meta(READ)
        ),
        (
            Some("0a".to_owned()),
            Some("0".to_owned()),
            Some("2".to_owned())
        ),
        "a file blank from its start isn't known by its first newline, or a blank line \
         more didn't move where its reading stopped"
    );
}

// A file begun again is begun once, and said once: the pass that
// begins it tells the journal where its reading had stopped and that
// the last sample counted keeps what was counted from counting again,
// and keeps how its last line opens, so the next knows the file, says
// nothing, takes nothing and writes nothing.
#[test]
fn a_file_begun_again_is_said_once_and_known_at_the_next_pass() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    let again = told(&history, &renting);
    let (began, wrote) = (history.meta(ANEW), history.written());
    let next = told(&history, &renting);
    assert_eq!(
        (again, next, history.written() - wrote),
        (
            (Ok(1), left(AGAIN.0, 2 * a_line(), AGAIN.1, STANDS)),
            (Ok(0), Vec::new()),
            0
        ),
        "a file begun again wasn't said so once, with where its reading had stopped and \
         that nothing is counted again, or wasn't known at the next pass, which said, \
         took or wrote something"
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
// file and holds a last sample that doesn't read, as no sample at all
// or as one whose stamp is no time, counts the file's spans again:
// three samples, two spans, over the one counted before. The pass
// that begins the file says so, once, by what it reads of the history
// itself; the pass after says nothing, the place forgotten.
#[test]
fn a_file_begun_again_under_a_last_sample_that_does_not_read_says_what_is_counted_again() {
    let read = |unstamped: bool| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let (renting, history) = unknown(dir.path());
        let kept = history.meta(LAST).expect("a last sample is kept");
        let mut last: serde_json::Value = serde_json::from_str(&kept).expect("it is JSON");
        last["at"] = "no stamp".into();
        let last = if unstamped {
            last.to_string()
        } else {
            "not a sample".to_owned()
        };
        history.set_meta(LAST, &last).expect("it is kept");
        let again = told(&history, &renting);
        (again, told(&history, &renting), month(&history, &renting))
    };
    let counted_again = (
        (Ok(2), left(AGAIN.0, 2 * a_line(), AGAIN.1, UNREAD)),
        (Ok(0), Vec::new()),
        2.625,
    );
    assert_eq!(
        [read(true), read(false)],
        [counted_again.clone(), counted_again],
        "under a last sample that doesn't read, a file begun again didn't count its \
         spans again, or the pass didn't say so once"
    );
}

// A file gone, or emptied, has the place its reading stopped at
// forgotten too, and the pass that forgets it says so, once, where
// both were silent: come back as it was under a last sample that
// doesn't read, its spans would be counted again with no word of it
// anywhere. A file whose lines never read keeps no last sample, so
// nothing of it was counted and the pass that begins it again says
// that, where it said a second count. One never read past its start
// is begun without a word, as every pass before a first line begins
// it.
#[test]
fn a_file_gone_or_emptied_or_never_counted_is_said_as_it_is() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let first = told(&history, &renting);
    add(&renting.samples, b"not a sample\nnor this\n");
    let unread = (told(&history, &renting), history.meta(LAST));
    std::fs::write(&renting.samples, lines(&[70.0, 55.0])).expect("the samples are written");
    let never = told(&history, &renting);
    assert_eq!(
        (first, unread, never),
        (
            (Ok(0), Vec::new()),
            ((Ok(0), Vec::new()), None),
            (Ok(1), left(AGAIN.0, 22, AGAIN.1, NEVER))
        ),
        "a file never read past its start was said, or one whose lines never read was \
         said to be counted again"
    );
    std::fs::write(&renting.samples, "").expect("the samples are emptied");
    let emptied = [told(&history, &renting), told(&history, &renting)];
    add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
    let back = told(&history, &renting);
    std::fs::remove_file(&renting.samples).expect("the samples are taken away");
    let gone = [told(&history, &renting), told(&history, &renting)];
    let empty = left(
        "is empty",
        2 * a_line(),
        "what it gains is read from its start",
        STANDS,
    );
    let away = left(
        "is gone",
        2 * a_line(),
        "if it comes back it is read from its start",
        STANDS,
    );
    let quiet = (Ok(0), Vec::new());
    assert_eq!(
        (emptied, back, gone),
        (
            [(Ok(0), empty), quiet.clone()],
            quiet.clone(),
            [(Ok(0), away), quiet]
        ),
        "a file emptied or gone wasn't said so once, with where its reading had stopped, \
         or was said again at the pass after"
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

// A blank line taken on a pass of its own moves where the reading
// stopped and nothing of what the file is known by: the pass before
// it kept how the last line that says something opens, and a blank
// line says no more of the file than a newline. Kept in its place, it
// made the file one known by a newline again, a pass later than the
// case above (round 000411, F7).
#[test]
fn a_blank_line_taken_alone_leaves_the_file_known_by_the_line_before_it() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let two = lines(&[70.0, 55.0]);
    add(&renting.samples, two.as_bytes());
    let first = take(&history, &renting, NOW, MOST);
    let known = (history.meta(LINE), history.meta(LINE_AT));
    add(&renting.samples, b"\n");
    let blank = take(&history, &renting, NOW, MOST);
    assert_eq!(
        (
            (first, blank),
            (history.meta(LINE), history.meta(LINE_AT)),
            history.meta(READ)
        ),
        ((Ok(1), Ok(0)), known, Some((two.len() + 1).to_string())),
        "a blank line taken alone moved what the file is known by, or didn't move where \
         its reading stopped"
    );
    let anew = format!("{}\n{}", "x".repeat(two.len()), line(40.0, "RUNNING"));
    std::fs::write(&renting.samples, &anew).expect("the samples are written anew");
    let again = take(&history, &renting, NOW, MOST);
    assert_eq!(
        (again, history.meta(LINES_UNREAD), history.meta(ANEW)),
        (Ok(1), Some("1".to_owned()), Some(anew.len().to_string())),
        "a file written anew with a line ending where the old one's lone blank line \
         stood was taken for the old one: its first line went unread and unsaid"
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
