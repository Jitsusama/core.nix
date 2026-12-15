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
pub(super) const AHEAD_OF: &str = "the last sample counted is stamped ahead of the clock, so a \
                                   reading from the file's start passes over every line the \
                                   file has held whole since that reading began while the \
                                   stamp stays ahead, and over every sample at or before it \
                                   once it no longer is";
pub(super) const NEVER: &str = "no sample was counted before, so none is counted again";

/// Keeps the place a reading stopped at from being written, so a pass
/// that would keep or forget it fails, until it is [`let_go`].
pub(super) fn held(history: &History) {
    held_at(history, READ);
}

/// How a failing to write a key kept from it ends ([`held_at`]).
const HELD: &str = "held";

/// Keeps `key` from being written, as [`held`] does the place.
fn held_at(history: &History, key: &str) {
    let held = format!(
        "CREATE TRIGGER held BEFORE INSERT ON meta WHEN NEW.key = '{key}' \
         BEGIN SELECT RAISE(ABORT, '{HELD}'); END"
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

/// What a pass says as it takes a first sample `at` bytes in with no
/// last sample in hand, `why` it has none, and what comes `after`
/// by where the sample lies ([`within`], [`PAST`], [`UNHELD`]).
fn taken(at: u64, why: &str, after: &str) -> String {
    format!(
        "the machines' samples file samples has a sample taken {at} bytes in where {why}: \
         the span up to it isn't counted, and {after}"
    )
}

/// What a line of a first sample taken says where it lies within the
/// `held` bytes the file has held since its reading from the start
/// began.
pub(super) fn within(held: u64) -> String {
    format!(
        "it lies within the {held} bytes the file has held since its reading from the start \
         began, so any span after it that was counted before is counted again"
    )
}

/// What such a line says of a sample past all of that: what the
/// length tells, and what it can't. The length is the least the file
/// was met at, so the words hold of a file cut and grown again too.
pub(super) const PAST: &str = "it lies past the least the file has been met holding since its \
                               reading from the start began, so what follows it was written \
                               since, and is counted again only if the writer wrote again \
                               what was counted before";

/// What a pass says as it meets the file holding `to` bytes, fewer
/// than the `from` its reading from the start began over, where that
/// reading goes on.
fn met_short(from: u64, to: u64) -> String {
    format!(
        "the machines' samples file samples is met holding {to} bytes, fewer than the {from} \
         its reading from the start began over: it was cut short or written anew inside \
         that reading, so a sample taken past {to} bytes may be one counted before"
    )
}

/// What such a line says where the history keeps no such length.
const UNHELD: &str = "any span after it that was counted before is counted again";

/// What a pass says as it takes a first sample `at` bytes in where no
/// last sample counted is kept that reads, and what comes `after`.
pub(super) fn begun(at: u64, after: &str) -> String {
    taken(at, "no last sample counted is kept that reads", after)
}

/// What a pass says as it takes a first sample `at` bytes in past a
/// last sample stamped ahead of the clock, let go, and what comes
/// `after`.
fn freed(at: u64, after: &str) -> String {
    let why = "the last sample counted, stamped ahead of the clock, is let go";
    taken(at, why, after)
}

// The mark a last sample stamped ahead of the clock makes stands only
// to the length the file had as its reading from the start began. The
// line of the place forgotten says that bound, and the pass that lets
// the mark go for a line past it says so as it takes a first sample,
// with where: a file met part-written and grown, or one that gained
// samples as it was read a pass at a time, has what it grew by
// counted under that same clock. Said as «every sample it holds while
// the clock is behind that stamp», the first line promised what the
// next pass undid, and that pass said nothing of a span it counted
// again (round 000435, F2, F7, F12, F17). The part-written file
// counts a span again, seventy to fifty-five twice: its first sample
// lies within what the file held as the reading began, and the line
// says so. The file crossed a pass at a time is the healthy case: its
// first sample lies past that length and the one span it counts was
// never counted (round 000440, F8, F14). The length alone can't tell
// that case from the part-written file's own history met a write
// sooner, whole at a line's end: the same seventy to fifty-five is
// counted twice and the sample lies past the length. So the line of
// a sample past it says what was gained and what it can't know, that
// a writer may have written again what was counted; said as «gained
// since» alone, it told whoever read the journal that nothing was
// counted twice, of the likelier way a file written anew is met
// (round 000448, F5, F14).
#[test]
fn the_pass_that_lets_a_stamp_ahead_go_says_where_and_the_line_before_claims_no_more() {
    // Each is written anew, then added to.
    let heard_over = |[(anew, first), (gained, most)]: [(String, u64); 2]| {
        heard_under_a_stamp_ahead(&[(true, anew, first), (false, gained, most)])
    };
    // The span counted before the stamp, seventy minutes back to
    // fifty-five, met part-written and grown: counted again.
    let ending = lines(&[70.0]);
    let (half, rest) = ending.split_at(ending.len() / 2);
    let part_written = heard_over([
        (lines(&[85.0]) + half, MOST),
        (rest.to_owned() + &lines(&[55.0]), MOST),
    ]);
    let crossed = heard_over([
        (lines(&[85.0, 70.0]), a_line()),
        (lines(&[55.0, 40.0]), MOST),
    ]);
    // The part-written file's own samples, met whole at a line's end.
    let met_whole = heard_over([(lines(&[85.0]), MOST), (lines(&[70.0, 55.0]), MOST)]);
    let wanted = |at: u64, after: &str| {
        let forgot = left(AGAIN.0, 2 * a_line(), AGAIN.1, AHEAD_OF);
        (vec![(Ok(0), forgot), (Ok(1), vec![freed(at, after)])], 1.75)
    };
    let half = u64::try_from(half.len()).expect("half a line's length is a count of bytes");
    assert_eq!(
        (part_written, crossed, met_whole),
        (
            wanted(a_line(), &within(a_line() + half)),
            wanted(2 * a_line(), PAST),
            wanted(a_line(), PAST)
        ),
        "the pass that let a stamp ahead go past the length its reading began at said \
         nothing of the span it counted again, or not where, or said a sample past that \
         length as within it, or the line before it claimed more than that length"
    );
}

/// What each pass did and said under a last sample stamped ahead, over
/// a history that counted seventy minutes back to fifty-five, and the
/// month after: each step writes the file anew or adds to it, and
/// takes at most so many bytes.
fn heard_under_a_stamp_ahead(
    steps: &[(bool, String, u64)],
) -> (Vec<Told<Result<usize, String>>>, f64) {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (renting, history) = unknown(dir.path());
    stamped_ahead(&history);
    let mut passes = Vec::new();
    for (anew, bytes, most) in steps {
        if *anew {
            std::fs::write(&renting.samples, bytes).expect("the samples are written anew");
        } else {
            add(&renting.samples, bytes.as_bytes());
        }
        passes.push(heard(&history, &renting, |say| {
            took(&history, &renting, NOW, *most, say)
        }));
    }
    (passes, month(&history, &renting))
}

// A file cut and written again inside a reading from the start is
// said by the length it has then, as it is counted by it: five lines
// read again a line at a pass, cut to the first after one pass, then
// grown by what it held. The pass that meets it short lowers the
// length kept, so the sample that lets the stamp go lies past it,
// though the file held it as the reading began, and seventy to
// fifty-five is counted a second time. The line says «past» with what
// the length can't know, and no case heard it: every case that lowers
// the length took without a journal (round 000448, F1). The pass that
// lowers the length says so, from what to what, since it alone knows
// the file was cut: said by the later line alone, a healthy recovery
// and a second count read the same (round 000454, F21, F2). Cut inside
// a line, the sample lies within the lowered length, and the line
// says that number (F9). The month is a second count kept on purpose:
// the watch can't know the writer wrote again what it held (F11).
#[test]
fn a_file_cut_and_grown_again_inside_a_reading_is_said_by_the_length_it_has() {
    let five = lines(&[85.0, 70.0, 55.0, 40.0, 25.0]);
    let ending = lines(&[70.0]);
    let (half, rest) = ending.split_at(ending.len() / 2);
    let at_a_line = heard_under_a_stamp_ahead(&[
        (true, five.clone(), a_line()),
        (true, lines(&[85.0]), MOST),
        (false, lines(&[70.0, 55.0]), MOST),
    ]);
    let inside_a_line = heard_under_a_stamp_ahead(&[
        (true, five, a_line()),
        (true, lines(&[85.0]) + half, MOST),
        (false, rest.to_owned() + &lines(&[55.0]), MOST),
    ]);
    let half = u64::try_from(half.len()).expect("half a line's length is a count of bytes");
    let wanted = |to: u64, after: &str| {
        let forgot = left(AGAIN.0, 2 * a_line(), AGAIN.1, AHEAD_OF);
        let short = vec![met_short(5 * a_line(), to)];
        let first = vec![freed(a_line(), after)];
        (vec![(Ok(0), forgot), (Ok(0), short), (Ok(1), first)], 1.75)
    };
    assert_eq!(
        (at_a_line, inside_a_line),
        (
            wanted(a_line(), PAST),
            wanted(a_line() + half, &within(a_line() + half))
        ),
        "a file cut and grown again inside a reading from the start wasn't said as it \
         was met short, or its first sample wasn't said by the length it has, with what \
         that length can't know, as it counted seventy to fifty-five a second time"
    );
}

// A clock put right over a file only added to lets the stamp ahead go
// at the first line the file gained, and counts nothing again. The
// pass that takes the first sample after says the span up to it is
// lost and that what follows was written since, counted again only
// if the writer wrote again what was counted, once: said as «any
// span after it that was counted before is counted again», every
// such recovery read as a second count, and no case heard it (round
// 000440, F7). A gained line that is no sample lets the stamp go and
// keeps nothing of that, so the pass that then takes a first sample
// says it, where that sample begins (F3). A history that keeps no
// length the reading began at can't say where the sample lies, and
// says what it said before.
#[test]
fn a_clock_put_right_over_a_file_only_added_to_says_where_its_first_sample_lies() {
    let heard_after = |gained: &[&str], unheld: bool| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let history = History::memory();
        add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
        let mut passes = vec![told_at(&history, &renting, NOW + 36_000.0)];
        if unheld {
            let gone = "DELETE FROM meta WHERE key = ?1";
            history.db.execute(gone, [ANEW]).expect("the length goes");
        }
        for lines in gained {
            add(&renting.samples, lines.as_bytes());
            passes.push(told(&history, &renting));
        }
        passes.push(told(&history, &renting));
        passes
    };
    let quiet = || (Ok(0), Vec::new());
    let two = lines(&[25.0, 10.0]);
    let first = |at: u64, after: &str| (Ok(1), vec![freed(at, after)]);
    assert_eq!(
        (
            heard_after(&[&two], false),
            heard_after(&["not a sample\n", &two], false),
            heard_after(&[&two], true)
        ),
        (
            vec![quiet(), first(a_line(), PAST), quiet()],
            vec![quiet(), quiet(), first(a_line() + 13, PAST), quiet()],
            vec![quiet(), first(a_line(), UNHELD), quiet()]
        ),
        "a clock put right over a file only added to said nothing of the span lost, or \
         said a sample past the length as within it, or said it twice, or a \
         line that is no sample spent the saying, or a history without the length said \
         where the sample lies"
    );
}

// The pass that lets a stamp ahead go keeps nothing of that until it
// keeps the sample it took: while the history can't be written the
// stamp stays kept ahead, so each pass lets it go again and says the
// line before it fails, and once the sample is kept, no more. Each
// failing is held to be the place's, kept from being written: cut to
// whether the taking failed, the case passed whatever failed it
// (round 000448, F6).
// The guide says so of both reasons for the line, and only the other
// had a case (round 000440, F22).
#[test]
fn a_stamp_let_go_is_said_at_each_pass_that_fails_to_keep_the_sample_it_took() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
    let ahead = told_at(&history, &renting, NOW + 36_000.0);
    add(&renting.samples, lines(&[25.0, 10.0]).as_bytes());
    held(&history);
    let said = || {
        let (counted, said) = told(&history, &renting);
        (counted.map_err(|why| why.ends_with(HELD)), said)
    };
    let unkept = [said(), said()];
    let_go(&history);
    let first = || vec![freed(a_line(), PAST)];
    assert_eq!(
        (ahead, unkept, [said(), said()]),
        (
            (Ok(0), Vec::new()),
            [(Err(true), first()), (Err(true), first())],
            [(Ok(1), first()), (Ok(0), Vec::new())]
        ),
        "a stamp ahead let go wasn't said at each pass that failed to keep the sample it \
         took and once as it was kept, or a pass that failed kept the letting go"
    );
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
        (part, whole, month(&history, &renting))
    };
    let quiet = || (Ok(0), Vec::new());
    // The month tells the span after the stamp, ten minutes, from the
    // one before it counted again, fifteen, which one count can't
    // (round 000435, F3, F8).
    let wanted = |counted, said: Vec<String>, month: f64| {
        let forgot = left(AGAIN.0, 2 * a_line(), AGAIN.1, counted);
        ([(Ok(0), forgot), quiet()], [(Ok(1), said), quiet()], month)
    };
    assert_eq!(
        [read(false), read(true)],
        [
            wanted(UNREAD, vec![begun(0, &within(3 * a_line()))], 1.75),
            wanted(AHEAD_OF, Vec::new(), 1.458)
        ],
        "a pass that took no line of a file written anew claimed a count, or the pass \
         that took its first sample didn't say the one it made, or counted a span at or \
         before a stamp the clock had passed"
    );
}

// The count is said by the pass that takes a first sample, not by
// one that takes bytes: a first line that is no sample spent the
// once-only line on a pass that counted nothing and kept a place
// past the start, so the pass that then counted again said nothing
// (round 000432, F9). The samples here were gained after the reading
// began, at thirteen bytes, and the line says so with what the
// length can't know; a file met whole, opening with a line that is no sample, has
// its first sample past the start and within what was held, and there
// the line does claim one (round 000440, F10, F14).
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
            [(Ok(1), vec![begun(13, PAST)]), (Ok(0), Vec::new())]
        ),
        "a first line that is no sample was told a count, or the pass that then took \
         a first sample under no last one that reads said nothing, or not where, or \
         said a sample past the length as within it"
    );
    let whole = dir.path().join("whole.jsonl");
    let (renting, history) = (renting_at(&whole), History::memory());
    history.set_meta(LAST, "not a sample").expect("it is kept");
    add(&renting.samples, b"not a sample\n");
    add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
    assert_eq!(
        told(&history, &renting),
        (Ok(1), vec![begun(13, &within(13 + 2 * a_line()))]),
        "a first sample past the start of a file read whole from its start wasn't said \
         as within what the file held, where what follows may be counted again"
    );
}

// A file begun with no place kept, under a last sample that doesn't
// read, is said by the pass that takes a first sample of it, as it
// takes it: said as the place was looked for, it spoke at every pass
// of a file holding no whole line yet, each time of a count that
// hadn't come (round 000422, F1). While the history can't be written
// the pass says it again before it fails, each failing held to be the
// place's (round 000448, F6), and once it is kept,
// no more.
#[test]
fn a_file_begun_with_no_place_kept_is_said_by_the_pass_that_takes_a_first_sample_of_it() {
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
        (counted.map_err(|why| why.ends_with(HELD)), said)
    };
    let unkept = [said(), said()];
    let_go(&history);
    let quiet = || (Ok(0), Vec::new());
    let first = || begun(0, &within(2 * a_line()));
    assert_eq!(
        (part, unkept, [said(), said()]),
        (
            [quiet(), quiet()],
            [(Err(true), vec![first()]), (Err(true), vec![first()])],
            [(Ok(1), vec![first()]), (Ok(0), Vec::new())]
        ),
        "a file begun with no place kept was said by a pass that took no sample of it, or \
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

// What of the last sample stands only words a line, so asking it
// under hours that can't be asked fails no pass: they are taken for
// kept, the place of a file gone is forgotten with a second count
// said as what may come, and the pass goes on to the summing, which
// fails on the same hours and tells the journal why. On main the
// taking failed before the place was forgotten, at every pass (round
// 000422, F14). It is a pass that is run, through tables made: the
// case before ran none (round 000432, F6).
#[test]
fn a_file_gone_under_hours_that_cannot_be_asked_is_forgotten_and_the_summing_says_why() {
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

// With the file there the same hours do fail the taking, once the
// file holds a whole line to take: the hours can't be written, at
// every pass, since the place is never kept. A pass that takes a
// first sample says so, then its own failing, then the summing's, a
// line each; the case before ran no file, and read as if no taking
// failed on such hours (round 000435, F19). A file whose one line is
// no sample fails the same with no sample said, so what fails is the
// writing of the hours and not one span's keeping alone; a file
// holding no whole line yet fails no taking, and only the summing
// speaks (round 000440, F2, F9). Each failing line is held to why,
// the table the hours are a view of being gone: cut to its opening
// alone, the case passed whatever made the taking fail (F17).
#[test]
fn a_file_there_under_hours_that_cannot_be_asked_fails_its_taking_at_every_pass() {
    let passes = |holds: &str| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        add(&renting.samples, holds.as_bytes());
        let history = unasked();
        let pass = || {
            let (rent, said) = heard(&history, &renting, |say| {
                passed(&history, &renting, &Zone::utc(), NOW, say)
            });
            let opens = |line: &String| {
                let opening = [FAILED, "summing the machines' rent: "];
                let found = opening.into_iter().find(|opens| line.starts_with(opens));
                // The table's name alone, not the library's words of
                // it: no other line under these openings names it
                // (round 000448, F17; round 000454, F6, F13).
                let gone = line.contains("gone");
                let hours = found.filter(|_| gone);
                hours.map_or_else(|| line.clone(), str::to_owned)
            };
            (rent.unread, said.iter().map(opens).collect::<Vec<_>>())
        };
        ([pass(), pass()], history.meta(LAST))
    };
    let (failed, summing) = (FAILED.to_owned(), "summing the machines' rent: ".to_owned());
    let each = |said: Vec<String>| ([(true, said.clone()), (true, said)], None);
    let first = begun(0, &within(2 * a_line()));
    assert_eq!(
        [
            passes(&lines(&[70.0, 55.0])),
            passes("not a sample\n"),
            passes("{\"at\"")
        ],
        [
            each(vec![first, failed.clone(), summing.clone()]),
            each(vec![failed, summing.clone()]),
            each(vec![summing])
        ],
        "a file there under hours that couldn't be asked didn't fail its taking at each \
         pass once it held a whole line, a line each for a sample taken, the taking and \
         the summing, or failed a taking that had no line to take"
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
