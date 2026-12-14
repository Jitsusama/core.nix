//! What a pass tells the journal of the samples file's place and of
//! its own failing, and how the cases of both hear it.

use super::odd_tests::{a_line, lines, month};
use super::tests::{NOW, add, line, renting_at, unknown};
use super::*;
use std::path::Path;

/// What a pass did and what it told the journal.
pub(super) type Told<T> = (T, Vec<String>);

/// What `pass` did and told the journal, the samples' path said as
/// `samples`. A line that names a place is held to the place the
/// history keeps as it is said: the saying comes before the
/// forgetting, so a watch stopped between the two says it again.
pub(super) fn heard<T>(
    history: &History,
    renting: &Renting,
    pass: impl FnOnce(&mut dyn FnMut(String)) -> T,
) -> Told<T> {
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
    let did = pass(&mut journal);
    (did, said)
}

/// A taking in of the samples at `now` and what it told the journal
/// ([`heard`]).
pub(super) fn told_at(
    history: &History,
    renting: &Renting,
    now: f64,
) -> Told<Result<usize, String>> {
    heard(history, renting, |say| {
        took(history, renting, now, MOST, say)
    })
}

/// [`told_at`] NOW.
pub(super) fn told(history: &History, renting: &Renting) -> Told<Result<usize, String>> {
    told_at(history, renting, NOW)
}

/// What a pass says as it forgets where a reading had stopped, `place`
/// bytes in: `what` became of the file, what comes `next`, and what is
/// `counted` again.
pub(super) fn left(what: &str, place: u64, next: &str, counted: &str) -> Vec<String> {
    let stopped = format!("where its reading had stopped {place} bytes in");
    vec![format!(
        "the machines' samples file samples {what}, {stopped}: {next}; {counted}"
    )]
}

pub(super) const AGAIN: (&str, &str) = (
    "is read again from its start",
    "it was cut short or written anew, or the history doesn't know it",
);
pub(super) const STANDS: &str = "no sample at or before the last one counted is counted again";
pub(super) const UNREAD: &str = "no last sample counted is kept that reads, so a span counted \
                                 before is counted again if the file read from its start \
                                 holds it";
pub(super) const AHEAD_OF: &str = "the last sample counted is stamped ahead of the clock, so \
                                   no sample at or before it is counted when the file is read \
                                   from its start, which is every sample it holds while the \
                                   clock is behind that stamp";
pub(super) const NEVER: &str = "no sample was counted before, so none is counted again";

/// Keeps the place a reading stopped at from being written, so a pass
/// that would keep or forget it fails, until it is [`let_go`].
pub(super) fn held(history: &History) {
    held_at(history, READ);
}

/// Keeps `key` from being written, as [`held`] does the place.
fn held_at(history: &History, key: &str) {
    let held = format!(
        "CREATE TRIGGER held BEFORE INSERT ON meta WHEN NEW.key = '{key}' \
         BEGIN SELECT RAISE(ABORT, 'held'); END"
    );
    history.db.execute_batch(&held).expect("the key is held");
}

/// A history whose hours can't be asked though its tables are made:
/// the hours counted are a view of a table since dropped, which the
/// making of the tables leaves as it is.
fn unasked() -> History {
    let history = History::memory();
    let view = "CREATE TABLE gone (hour INTEGER); \
                CREATE VIEW rent_seen AS SELECT hour FROM gone; DROP TABLE gone";
    history
        .db
        .execute_batch(view)
        .expect("the hours are a view");
    history
}

/// Lets the place be written again ([`held`]).
pub(super) fn let_go(history: &History) {
    let free = "DROP TRIGGER held";
    history.db.execute_batch(free).expect("it is let go");
}

/// Stamps the last sample kept ten hours ahead of NOW.
pub(super) fn stamped_ahead(history: &History) {
    let kept = history.meta(LAST).expect("a last sample is kept");
    let mut last: serde_json::Value = serde_json::from_str(&kept).expect("it is JSON");
    last["at"] = rfc3339(NOW + 36_000.0).into();
    let ahead = last.to_string();
    history.set_meta(LAST, &ahead).expect("it is kept");
}

/// What a pass says as it takes a first sample where no last sample
/// counted is kept that reads.
pub(super) fn begun() -> String {
    "the machines' samples file samples has a sample taken where no last sample counted is \
     kept that reads, so any span read from there on that was counted before is counted \
     again"
        .to_owned()
}

// The line of a place forgotten claims no count, whatever became of
// the file, since the pass that says it may take nothing: a file
// written anew and met holding a part line was told «is counted
// again», or «nothing the file holds as its reading begins again is
// counted», by a pass that took no line, and under the stamp ahead a
// later pass's clock then counted what it said wouldn't be (round
// 000432, F5, F2). The pass that takes a first sample under no last
// one that reads says the count, and one under a stamp the clock has
// passed counts what comes after it.
#[test]
fn a_place_forgotten_claims_no_count_of_a_file_met_holding_a_part_line() {
    let read = |ahead: bool| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let (renting, history) = unknown(dir.path());
        if ahead {
            stamped_ahead(&history);
        } else {
            history.set_meta(LAST, "not a sample").expect("it is kept");
        }
        std::fs::write(&renting.samples, b"{\"at\"").expect("a part line is written");
        let part = [told(&history, &renting), told(&history, &renting)];
        std::fs::write(&renting.samples, lines(&[70.0, 55.0])).expect("the samples are written");
        add(&renting.samples, line(-610.0, "RUNNING").as_bytes());
        let later = NOW + 40_000.0;
        let whole = [
            told_at(&history, &renting, later),
            told_at(&history, &renting, later),
        ];
        (part, whole)
    };
    let quiet = || (Ok(0), Vec::new());
    let wanted = |counted, said: Vec<String>| {
        let forgot = left(AGAIN.0, 2 * a_line(), AGAIN.1, counted);
        ([(Ok(0), forgot), quiet()], [(Ok(1), said), quiet()])
    };
    assert_eq!(
        [read(false), read(true)],
        [wanted(UNREAD, vec![begun()]), wanted(AHEAD_OF, Vec::new())],
        "a pass that took no line of a file written anew claimed a count, or the pass \
         that took its first sample didn't say the one it made"
    );
}

// The count is said by the pass that takes a first sample, not by
// one that takes bytes: a first line that is no sample spent the
// once-only line on a pass that counted nothing and kept a place
// past the start, so the pass that then counted again said nothing
// (round 000432, F9).
#[test]
fn a_first_line_that_is_no_sample_leaves_the_count_to_the_pass_that_takes_one() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    history.set_meta(LAST, "not a sample").expect("it is kept");
    add(&renting.samples, b"not a sample\n");
    let no_sample = told(&history, &renting);
    add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
    let sampled = [told(&history, &renting), told(&history, &renting)];
    assert_eq!(
        (no_sample, sampled),
        (
            (Ok(0), Vec::new()),
            [(Ok(1), vec![begun()]), (Ok(0), Vec::new())]
        ),
        "a first line that is no sample was told a count, or the pass that then took \
         a first sample under no last one that reads said nothing"
    );
}

// A file begun with no place kept, under a last sample that doesn't
// read, is said by the pass that takes a line of it, as it goes to
// count: said as the place was looked for, it spoke at every pass of
// a file holding no whole line yet, each time of a count that hadn't
// come (round 000422, F1). While the history can't be written the
// pass says it again above its own failing, and once it is kept, no
// more.
#[test]
fn a_file_begun_with_no_place_kept_is_said_by_the_pass_that_takes_a_line_of_it() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    history.set_meta(LAST, "not a sample").expect("it is kept");
    add(&renting.samples, b"{\"at\"");
    let part = [told(&history, &renting), told(&history, &renting)];
    std::fs::write(&renting.samples, lines(&[70.0, 55.0])).expect("the samples are written");
    held(&history);
    let said = || {
        let (counted, said) = told(&history, &renting);
        (counted.ok(), said)
    };
    let unkept = [said(), said()];
    let_go(&history);
    let quiet = || (Ok(0), Vec::new());
    assert_eq!(
        (part, unkept, [said(), said()]),
        (
            [quiet(), quiet()],
            [(None, vec![begun()]), (None, vec![begun()])],
            [(Some(1), vec![begun()]), (Some(0), Vec::new())]
        ),
        "a file begun with no place kept was said by a pass that took no line of it, or \
         wasn't said at each pass that failed to keep it and once as it was counted"
    );
}

// Under a last sample stamped ahead of the clock, a file emptied or
// gone counts nothing at the pass that forgets its place, and what it
// counts when it is back is judged by that pass's clock: with the
// stamp still ahead, nothing the file holds; with it ahead no longer,
// what comes after it. The pass that forgets says what holds under
// either: said as «nothing the file holds as its reading begins
// again is counted», a later clock's verdict was given as fact
// (round 000422, F2).
#[test]
fn a_file_away_under_a_last_sample_ahead_says_what_holds_whenever_it_is_back() {
    let read = |emptied: bool, later: bool| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let (renting, history) = unknown(dir.path());
        stamped_ahead(&history);
        if emptied {
            std::fs::write(&renting.samples, "").expect("the samples are emptied");
        } else {
            std::fs::remove_file(&renting.samples).expect("the samples are taken away");
        }
        let away = [told(&history, &renting), told(&history, &renting)];
        add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
        // Ten minutes past the stamp, and read an hour and more past it.
        add(&renting.samples, line(-610.0, "RUNNING").as_bytes());
        let now = if later { NOW + 40_000.0 } else { NOW };
        let back = told_at(&history, &renting, now);
        (away, back, month(&history, &renting))
    };
    // The month tells the span after the stamp, ten minutes, from the
    // one before it counted again, fifteen, which one count can't
    // (round 000432, F1).
    let wanted = |what, next, counted: usize| {
        let said = left(what, 2 * a_line(), next, AHEAD_OF);
        let month = if counted == 0 { 0.875 } else { 1.458 };
        (
            [(Ok(0), said), (Ok(0), Vec::new())],
            (Ok(counted), Vec::new()),
            month,
        )
    };
    let (empty, gone) = (
        ("is empty", "what it gains is read from its start"),
        ("is gone", "if it comes back it is read from its start"),
    );
    assert_eq!(
        [
            read(true, false),
            read(true, true),
            read(false, false),
            read(false, true)
        ],
        [
            wanted(empty.0, empty.1, 0),
            wanted(empty.0, empty.1, 1),
            wanted(gone.0, gone.1, 0),
            wanted(gone.0, gone.1, 1),
        ],
        "a file emptied or gone under a last sample ahead of the clock said what a later \
         pass's clock decides, or counted a sample at or before that stamp once back"
    );
}

// What of the last sample stands only words a line, so hours that
// can't be asked fail no taking in: they are taken for kept, the
// place of a file gone is forgotten with a second count said as what
// may come, and the pass goes on to the summing, which fails on the
// same hours and tells the journal why. On main the taking failed
// before the place was forgotten, at every pass (round 000422, F14).
// It is a pass that is run, through tables made: the case before ran
// none (round 000432, F6).
#[test]
fn hours_that_cannot_be_asked_fail_no_taking_and_the_summing_says_why() {
    let history = unasked();
    history.set_meta(READ, "7").expect("a place is kept");
    let renting = renting_at(Path::new("/nowhere/samples.jsonl"));
    let (rent, said) = heard(&history, &renting, |say| {
        passed(&history, &renting, &Zone::utc(), NOW, say)
    });
    let away = left(
        "is gone",
        7,
        "if it comes back it is read from its start",
        UNREAD,
    );
    let summing = "summing the machines' rent: ";
    let why = said.get(1).and_then(|line| line.strip_prefix(summing));
    assert_eq!(
        (
            &said[..1],
            why.map(|why| why.contains("gone")),
            said.len(),
            history.meta(READ).as_deref()
        ),
        (&away[..], Some(true), 2, Some("0")),
        "hours that couldn't be asked failed the taking in, or the place wasn't \
         forgotten with a second count said as what may come, or the summing didn't \
         tell the journal why: {said:?}"
    );
    assert!(
        rent.unread && rent.notes.len() == 1,
        "hours that couldn't be summed after a taking that didn't fail said rent read, \
         or that the samples weren't taken in: {:?}",
        rent.notes
    );
}

// The notes' own arm for hours that can't be asked, which a pass
// reaches only if the summing before it read them: it says they
// couldn't be read and the end of why, and not that no sample was
// read yet, which is a history that counted nothing (round 000422,
// F18; 000432, F13).
#[test]
fn hours_unasked_are_noted_with_why_and_not_as_no_sample_read() {
    let renting = renting_at(Path::new("/nowhere/samples.jsonl"));
    let noted = notes(&unasked(), &renting, (None, None), &Zone::utc(), NOW);
    let unread = "No last sample is kept, and whether hours counted are couldn't be read, so \
                  nothing is said of now: ";
    let why = noted.last().and_then(|note| note.strip_prefix(unread));
    assert!(
        why.is_some_and(|why| why.contains("gone") && why.ends_with('.')),
        "hours that couldn't be asked, under no last sample, were noted as no sample \
         read yet, or without why: {noted:?}"
    );
}

// A pass that can't keep what the clock read as it met the last
// sample ahead tells the journal so, after what became of the file's
// place: no case heard it (round 000432, F7).
#[test]
fn a_pass_says_the_reading_of_a_sample_met_ahead_it_could_not_keep() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    stamped_ahead(&history);
    held_at(&history, MET);
    let (_, said) = heard(&history, &renting, |say| {
        passed(&history, &renting, &Zone::utc(), NOW, say)
    });
    let place = left(AGAIN.0, 2 * a_line(), AGAIN.1, AHEAD_OF);
    let keeping = "keeping when the last sample was met ahead of the clock: ";
    let why = said.get(1).and_then(|line| line.strip_prefix(keeping));
    assert_eq!(
        (&said[..1], why.map(str::is_empty), said.len()),
        (&place[..], Some(false), 2),
        "a pass that couldn't keep the reading of a sample met ahead didn't tell the \
         journal so after the file's place: {said:?}"
    );
}

// A pass that fails to take the samples in tells the journal what
// became of the file's place first and then that it failed, each a
// line of its own: no case heard the second, which only `pass` says
// (round 000422, F8). The notes say the samples weren't taken in.
#[test]
fn a_pass_that_fails_says_the_place_and_then_its_failing() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    held(&history);
    let (rent, said) = heard(&history, &renting, |say| {
        passed(&history, &renting, &Zone::utc(), NOW, say)
    });
    let place = left(AGAIN.0, 2 * a_line(), AGAIN.1, STANDS);
    let failing = said
        .get(1)
        .map(|line| line.split_at(FAILED.len().min(line.len())));
    assert_eq!(
        (
            &said[..1],
            failing.map(|(opens, why)| (opens, why.is_empty())),
            said.len()
        ),
        (&place[..], Some((FAILED, false)), 2),
        "a pass that failed didn't tell the journal the place and then its failing, a \
         line each: {said:?}"
    );
    let untaken = "The samples weren't taken in this pass, so nothing new is counted: ";
    assert!(
        rent.notes.iter().any(|note| note.starts_with(untaken)),
        "a pass that failed didn't note that the samples weren't taken in: {:?}",
        rent.notes
    );
}

// A line of the samples file opens as no failed pass's does, nor as
// part of one, so a search of the journal for either finds none of
// the other.
#[test]
fn a_line_of_the_samples_file_and_of_a_failed_pass_open_apart() {
    assert!(
        !FAILED.contains(place::OPENS.trim_end()) && !place::OPENS.contains(FAILED.trim_end()),
        "a line of the samples file and a failed pass's open one within the other: \
         {:?} and {FAILED:?}",
        place::OPENS
    );
}
