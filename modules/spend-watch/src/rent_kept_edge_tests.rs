//! What the rent reading says and writes at its edges: a clock that
//! moves between passes, a kept sample that doesn't read, a pass let
//! take nothing, a file cut to where its reading stopped, hours that
//! can't be summed, and the count of lines unread with the keys a
//! history before this one holds.

use super::odd_tests::{a_line, lines, lines_unread, month};
use super::tests::{NOW, add, line, renting_at, round, take};
use super::*;
use crate::rent::tests::{machine, sample};

// The ahead note says the stamp and what the clock read at the pass
// that first met the sample ahead, both to the second, so it holds
// still for as long as the clock stays wrong: said with each pass's
// clock it differed at every pass, and the collection, written only
// when its text differs, was written again each idle pass. All of rent
// holds still with it from pass to pass, over hours already kept, and
// the history is written of once: one row at the pass that meets the
// sample and none after. An hour on the note is the same and nothing
// more is written, while the last twenty hours have moved on by the
// one clock hour, this hour's rent nothing yet. Before a pass has met it the note says the stamp
// alone; once the sample isn't ahead the reading is forgotten, and one
// met ahead again is said with the clock of that meeting.
#[test]
fn the_ahead_note_holds_still_while_the_clock_stays_wrong() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let zone = Zone::named("America/Vancouver").expect("a zone off UTC");
    let counted = line(30.0, "RUNNING") + &line(15.0, "RUNNING");
    add(&renting.samples, counted.as_bytes());
    let counted = take(&history, &renting, NOW, MOST);
    let big = machine("rent-pur3w9-1796490109", "RUNNING", "big", ("fast", 1000.0));
    let listed = sample("2026-10-15T00:30:00.25Z", &[big], 5000.0);
    let listed = serde_json::to_string(&listed).expect("the sample is JSON") + "\n";
    add(&renting.samples, listed.as_bytes());
    let early = take(&history, &renting, NOW + 36_000.0, MOST);
    let ahead = |read: &str| {
        format!(
            "The last sample counted is stamped 2026-10-15T00:30:00Z, ahead of the clock{read}: \
             nothing is said of now, and a reading from the file's start passes over every \
             line the file has held whole since that reading began while the stamp stays \
             ahead."
        )
    };
    let says = |rent: &Rent, note: &str| rent.notes.iter().any(|said| said == note);
    let unmet = rent(&history, &renting, &zone, NOW).expect("the hours read");
    let passed = |now: f64| pass(&history, Some(&renting), &zone, now).expect("rent is said");
    let before = history.written();
    let first = passed(NOW + 89.5);
    let (kept, written) = (history.meta(MET), history.written());
    let later = passed(NOW + 300.0);
    let rows = (written - before, history.written() - written);
    let met = ahead(", which read 2026-10-14T14:31:29Z when that was first seen");
    assert_eq!(
        (
            (counted, early, first.month > 0.0),
            says(&unmet, &ahead("")),
            says(&first, &met),
            (first == later, rows)
        ),
        ((Ok(1), Ok(0), true), true, true, (true, (1, 0))),
        "the ahead note didn't hold still over hours kept, or the history wasn't written of \
         once: {first:?} then {later:?}"
    );
    let hour_on = passed(NOW + 3600.0);
    assert_eq!(
        (
            first.notes == hour_on.notes,
            history.written() - written,
            hour_on.hours[..19].to_vec(),
            hour_on.hours.last().copied()
        ),
        (true, 0, first.hours[1..].to_vec(), Some(0.0)),
        "an hour on the note moved or the history was written of, or the last hours didn't \
         move on by the one clock hour: {hour_on:?}"
    );
    passed(NOW + 36_000.0);
    let forgotten = history.meta(MET);
    let again = passed(NOW + 7200.0);
    let met_again = ahead(", which read 2026-10-14T16:30:00Z when that was first seen");
    assert_eq!(
        (kept.as_deref(), forgotten, says(&again, &met_again)),
        (
            Some("2026-10-15T00:30:00Z 2026-10-14T14:31:29Z"),
            None,
            true
        ),
        "a reading wasn't kept with its sample's stamp, or was kept past its sample: {again:?}"
    );
}

// A reading kept for another sample, as a pass ended before it could
// forget one leaves, one that doesn't read, one in the shape kept
// before or one no clock behind the sample could have read isn't said
// of this sample: the pass that meets this one ahead keeps its own.
#[test]
fn a_reading_kept_for_another_sample_is_not_said_of_this_one() {
    let said = |left: &str| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let history = History::memory();
        add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
        let early = take(&history, &renting, NOW + 36_000.0, MOST);
        history.set_meta(MET, left).expect("a reading is kept");
        let rent = pass(&history, Some(&renting), &Zone::utc(), NOW).expect("rent is said");
        let own = "which read 2026-10-14T14:30:00Z when that was first seen";
        (
            early,
            history.meta(MET),
            rent.notes.iter().any(|note| note.contains(own)),
        )
    };
    let own = || {
        let kept = "2026-10-15T00:30:00Z 2026-10-14T14:30:00Z".to_owned();
        (Ok(0), Some(kept), true)
    };
    assert_eq!(
        [
            said("2026-10-13T00:30:00Z 2026-10-12T14:30:00Z"),
            said("2026-10-15T00:30:00Z then"),
            said("soon"),
            said("2026-10-14T14:31:00Z"),
            said("2026-10-15T00:30:00Z 2031-01-01T00:00:00Z")
        ],
        [own(), own(), own(), own(), own()],
        "a reading kept for another sample, one that doesn't read, one in the shape kept \
         before or one no clock behind the sample read was said of this one"
    );
}

// The notes hold to that by themselves, where the pass's own keeping
// failed and left what was kept: said straight after a value is left,
// with no pass between to replace it, another sample's reading, one
// that doesn't read, one in the shape kept before and one no clock
// behind the sample could have read each leave the stamp said alone. A
// reading kept for this sample by another hand is said, to the second
// and in the clock's own form, never as the text kept. The bound is
// the five minutes a sample may be ahead: a reading the five minutes
// behind the stamp is one the sample wasn't ahead of, and one a second
// further behind is said.
#[test]
fn the_notes_say_a_kept_reading_only_of_its_own_sample() {
    let said = |left: &str| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let history = History::memory();
        add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
        take(&history, &renting, NOW + 36_000.0, MOST).expect("the sample is taken");
        history.set_meta(MET, left).expect("a reading is kept");
        let rent = rent(&history, &renting, &Zone::utc(), NOW).expect("the hours read");
        let ahead = |note: &&String| note.contains("ahead of the clock");
        let note = rent
            .notes
            .iter()
            .find(ahead)
            .expect("the ahead note is said");
        let read = note.split_once(", which read ").map(|(_, read)| read);
        read.and_then(|read| read.split_once(' '))
            .map(|(read, _)| read.to_owned())
    };
    assert_eq!(
        [
            said("2026-10-13T00:30:00Z 2026-10-12T14:30:00Z"),
            said("2026-10-15T00:30:00Z then"),
            said("soon"),
            said("2026-10-14T14:31:00Z"),
            said("2026-10-15T00:30:00Z 2031-01-01T00:00:00Z"),
            said("2026-10-15T00:30:00Z 2026-10-14T14:29:30.5Z"),
            said("2026-10-15T00:30:00Z 2026-10-15T00:25:00Z"),
            said("2026-10-15T00:30:00Z 2026-10-15T00:24:59Z")
        ],
        [
            None,
            None,
            None,
            None,
            None,
            Some("2026-10-14T14:29:30Z".to_owned()),
            None,
            Some("2026-10-15T00:24:59Z".to_owned())
        ],
        "the notes said a reading that wasn't this sample's or couldn't be, or one kept for \
         it as the text kept, or held the reading to a bound that isn't the five minutes"
    );
}

// A sample half a second past the five minutes, met by a pass whose
// clock holds a fraction, is kept with what the clock read cut to its
// whole second, never rounded: rounded up, the reading would sit the
// five minutes from the stamp, be read as one the sample wasn't ahead
// of, go unsaid and be kept again each pass. The next pass, a quarter
// second on, says the same and writes nothing.
#[test]
fn a_sample_just_past_the_allowance_is_met_by_the_clock_s_whole_second() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, line(-5.0, "RUNNING").as_bytes());
    take(&history, &renting, NOW + 36_000.0, MOST).expect("the sample is taken");
    let zone = Zone::utc();
    let passed = |now: f64| pass(&history, Some(&renting), &zone, now).expect("rent is said");
    let first = passed(NOW - 0.5);
    let (kept, written) = (history.meta(MET), history.written());
    let later = passed(NOW - 0.25);
    let met = "which read 2026-10-14T14:29:59Z when that was first seen";
    assert_eq!(
        (
            kept.as_deref(),
            first.notes.iter().any(|note| note.contains(met)),
            first == later,
            history.written() - written
        ),
        (
            Some("2026-10-14T14:35:00Z 2026-10-14T14:29:59Z"),
            true,
            true,
            0
        ),
        "a sample just past the five minutes wasn't kept with the clock's whole second, or \
         its reading went unsaid or was kept again: {first:?} then {later:?}"
    );
}

/// A history whose hours can't be summed: the table of what was seen
/// is of another shape.
fn unsummed() -> History {
    let history = History::memory();
    history
        .db
        .execute("CREATE TABLE rent_seen (other TEXT)", [])
        .expect("a table of another shape is made");
    history
}

/// How a note says the hours weren't summed, before why.
const UNSUMMED: &str = "The machines' rent couldn't be summed this pass, so none is said: ";

// Hours that can't be summed say rent unread and why, where the pass
// said no rent at all and left the reason to the journal: a reader
// took that for an account renting nothing. It is held whole: the mark
// of unread is what tells its zeros from ones counted, its hours are
// none where rent read says twenty, and its one note opens with the
// history's own reason.
#[test]
fn hours_that_cannot_be_summed_say_rent_unread_and_why() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let rent = pass(&unsummed(), Some(&renting), &Zone::utc(), NOW).expect("rent is said");
    let why = rent
        .notes
        .first()
        .and_then(|note| note.strip_prefix(UNSUMMED));
    assert!(
        rent.notes.len() == 1 && why.is_some_and(|why| why.starts_with("no such column: hour")),
        "hours that couldn't be summed didn't say why in one note, its reason first: {:?}",
        rent.notes
    );
    let none = String::new;
    let unread = Rent {
        unread: true,
        rate: None,
        today: 0.0,
        month: 0.0,
        uncounted: None,
        hours: Vec::new(),
        machines: BTreeMap::new(),
        loose: 0.0,
        seen: none(),
        from: none(),
        said: Said {
            rate: none(),
            today: none(),
            month: none(),
        },
        notes: Vec::new(),
        unpriced: None,
    };
    assert_eq!(
        Rent {
            notes: Vec::new(),
            ..rent
        },
        unread,
        "hours that couldn't be summed said rent that isn't marked unread, or a figure, \
         an hour or a sample seen with it"
    );
}

// Where the samples weren't taken in either, rent unread says that
// too, after why the hours didn't sum: the pass's own words promise
// it in the notes, and it went to the journal alone.
#[test]
fn rent_unread_says_too_that_the_samples_were_not_taken_in() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(dir.path());
    let rent = pass(&unsummed(), Some(&renting), &Zone::utc(), NOW).expect("rent is said");
    let opens = [
        UNSUMMED,
        "The samples weren't taken in this pass, so nothing new is counted: ",
    ];
    let said: Vec<bool> = opens
        .iter()
        .zip(&rent.notes)
        .map(|(opens, note)| note.starts_with(opens))
        .collect();
    assert_eq!(
        (rent.unread, rent.notes.len(), said),
        (true, 2, vec![true, true]),
        "rent unread over samples not taken in didn't say both whys: {:?}",
        rent.notes
    );
}

// Samples that weren't taken in this pass leave the hours kept before
// saying their rent: read, so not marked, and whole as the pass before
// said it, every figure, hour, machine and note of it, with why the
// samples weren't taken in as its one note more. Marked unread there,
// a month of kept hours went unsaid the moment the samples' path
// couldn't be read. Held by the hours' count and two figures alone,
// twenty zeros or a sample no longer seen passed for the rent kept.
#[test]
fn samples_not_taken_in_leave_the_kept_hours_saying_their_rent_unmarked() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    for minutes in [40.0, 25.0, 10.0] {
        add(&renting.samples, line(minutes, "RUNNING").as_bytes());
    }
    let opens = "The samples weren't taken in this pass, so nothing new is counted: ";
    let said = |renting: &Renting| pass(&history, Some(renting), &zone, NOW).expect("rent is said");
    let (taken, mut untaken) = (said(&renting), said(&renting_at(dir.path())));
    let why = untaken.notes.pop().unwrap_or_default();
    assert_eq!(
        (
            (taken.unread, taken.hours.len(), taken.seen.is_empty()),
            (round(taken.month), taken.rate.map(round)),
            (
                why.starts_with(opens),
                why.ends_with(" isn't a plain file.")
            ),
        ),
        ((false, 20, false), (1.75, Some(3.5)), (true, true)),
        "rent read wasn't said with its hours and figures, or rent over samples not \
         taken in didn't say why as its last note: {why}"
    );
    assert_eq!(
        untaken, taken,
        "rent over samples not taken in wasn't, but for why, the rent the pass before \
         said: marked unread, or a figure, an hour, a machine or a note of it lost"
    );
}

// The end of why is cut by letters, never bytes, and marked as cut,
// and why that fits is said whole: a path may hold letters of more
// than one byte, which a cut by bytes would count short or split. Why
// of just the most letters said is whole and unmarked, and one letter
// more is cut by that one and marked.
#[test]
fn the_end_of_why_is_cut_by_letters_and_marked_only_when_cut() {
    let long = "é".repeat(WHY) + "fin";
    let cut = ending(&long);
    assert_eq!(
        (
            cut.chars().count(),
            cut.starts_with('…'),
            cut.ends_with("éfin"),
            ending("short").as_str()
        ),
        (WHY + 1, true, true, "short"),
        "why wasn't cut to its last letters and marked, or why that fits was cut: {cut}"
    );
    let (fits, over) = ("é".repeat(WHY), "é".repeat(WHY + 1));
    let cut = ending(&over);
    assert_eq!(
        (
            ending(&fits) == fits,
            cut.chars().count(),
            cut.starts_with('…')
        ),
        (true, WHY + 1, true),
        "why of just the most letters was cut or marked, or one letter more wasn't: {cut}"
    );
}

// A kept last sample that doesn't read, by its stamp or whole, is said
// as that, where the notes said no sample had been read yet over hours
// already kept, which sent a reader to the sampler. It is no mark, so
// what a file read from its start under it still holds is counted
// again: two samples of three already counted, written anew, count
// their one span a second time.
#[test]
fn a_kept_last_sample_that_does_not_read_is_said_and_marks_nothing() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, lines(&[70.0, 55.0, 40.0]).as_bytes());
    let counted = take(&history, &renting, NOW, MOST);
    let before = month(&history, &renting);
    let kept = history.meta(LAST).expect("a last sample is kept");
    let mut kept: serde_json::Value = serde_json::from_str(&kept).expect("it reads");
    kept["at"] = "no stamp".into();
    let said = |last: &str| {
        history.set_meta(LAST, last).expect("the last is kept");
        let rent = rent(&history, &renting, &Zone::utc(), NOW).expect("the hours read");
        let odd = "The last sample kept doesn't read, so nothing is said of now: the next \
                   sample read takes its place, and a file read from its start is counted again.";
        let none = "No sample has been read yet, so nothing is counted.";
        let says = |note: &str| rent.notes.iter().any(|said| said == note);
        let figures = (rent.rate, rent.hours.len(), round(rent.month));
        (says(odd), says(none), rent.seen.is_empty(), figures)
    };
    let (no_sample, no_stamp) = (said("no sample"), said(&kept.to_string()));
    std::fs::write(&renting.samples, lines(&[70.0, 55.0])).expect("the samples are written anew");
    let again = take(&history, &renting, NOW, MOST);
    let gained = round(month(&history, &renting) - before);
    assert_eq!(
        (counted, no_sample, no_stamp, again, gained),
        (
            Ok(2),
            (true, false, true, (None, 20, 1.75)),
            (true, false, true, (None, 20, 1.75)),
            Ok(1),
            0.875
        ),
        "a kept last sample that didn't read wasn't said as that, said when a sample was \
         seen, said a rate now, dropped its hours or what they had counted, or marked \
         what was counted"
    );
}

// A pass let take no byte takes nothing and keeps nothing of where a
// reading stopped, leaving the file for the next, where it went on to
// keep where a reading of nothing stopped and failed inside the
// history's transaction.
#[test]
fn a_pass_let_take_nothing_takes_nothing() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
    let none = take(&history, &renting, NOW, 0);
    let stopped = (history.meta(LINE), history.meta(LINE_AT));
    assert_eq!(
        (none, stopped, take(&history, &renting, NOW, MOST)),
        (Ok(0), (None, None), Ok(1)),
        "a pass let take nothing didn't leave the file for the next"
    );
}

// A file cut to where its reading stopped, part-way through a reading
// from its start, is written of once: the pass that meets it short
// lowers the kept length to the file's, its only row, and the next
// writes none. It guards against a length never lowered, one lowered
// to something else and one written every pass.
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
        (said, cut - begun, after - cut, history.meta(ANEW)),
        (vec![Ok(0), Ok(0), Ok(0)], 1, 0, Some(a_line().to_string())),
        "a file cut to where its reading stopped wasn't written of once, to its length"
    );
}

// The count of lines that didn't read is of the file as it stands, so
// it goes with a file emptied and with one taken away, where it stood
// on from a file no longer there.
#[test]
fn the_count_of_lines_unread_goes_with_a_file_emptied_or_gone() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    let said = || {
        let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
        rent.notes.contains(&lines_unread(1))
    };
    add(&renting.samples, b"not a sample\n");
    let first = (said(), history.meta("rent_unread"));
    std::fs::write(&renting.samples, "").expect("the samples are emptied");
    let emptied = said();
    add(&renting.samples, b"not a sample\n");
    let again = said();
    std::fs::remove_file(&renting.samples).expect("the samples are taken away");
    assert_eq!(
        (first, emptied, again, said()),
        ((true, Some("1".to_owned())), false, true, false),
        "the count of lines that didn't read wasn't kept as its figure, or outlived a file \
         emptied or gone"
    );
}

/// The last sample kept over [`older_file`], as the watch wrote it when
/// this was written (14 December 2026): the list read at 14:05, of ours
/// alone, a machine's disk bearing an empty name.
const OLDER_LAST: &str = concat!(
    r#"{"at":"2026-10-14T14:05:00Z","machines":[{"name":"rent-pur3w9-1796490109","#,
    r#""state":"RUNNING","shape":"big","made":"2026-10-01T05:00:00.250-07:00","#,
    r#""disks":[{"name":"","kind":"fast","gb":1000.0}]}],"#,
    r#""unattached":[{"name":"rent-loose","kind":"slow","gb":5000.0}]}"#
);

/// The seven keys a history holds of the samples file, by their
/// letters and never by the constants, with what the watch wrote under
/// each, when this was written, over [`older_file`] read at NOW and
/// then under a clock gone back fifty minutes, which meets the last
/// sample ahead: the sample as a line, the bytes read (two lines of
/// 259 and one of 13), the hex of how the last line read opens and the
/// byte it begins at, the length the file had as its reading began,
/// the lines unread, and the last sample's stamp with what the clock
/// read as it was met ahead. They are what a machine's history holds
/// now, so a build that writes otherwise has stopped reading it.
const OLDER: [(&str, &str); 7] = [
    ("rent_last", OLDER_LAST),
    ("rent_read", "531"),
    ("rent_read_line", "6e6f7420612073616d706c650a"),
    ("rent_read_line_at", "518"),
    ("rent_read_anew", "531"),
    ("rent_unread", "1"),
    (
        "rent_ahead_met",
        "2026-10-14T14:05:00Z 2026-10-14T13:40:00Z",
    ),
];

/// The samples file the keys of [`OLDER`] are of: two samples a
/// quarter of an hour apart and a line that doesn't read. Its bytes
/// are of [`OLDER_LAST`]'s letters and not of what this build writes
/// a sample as, so the figures of [`OLDER`] hold whatever a sample is
/// written as later.
fn older_file(renting: &Renting) {
    let first = OLDER_LAST.replacen("T14:05:00Z", "T13:50:00Z", 1);
    let file = format!("{first}\n{OLDER_LAST}\nnot a sample\n");
    add(&renting.samples, file.as_bytes());
}

/// A history seeded with [`OLDER`] by its letters, as a watch before
/// this one left it, but for three: its count of lines unread is
/// five, the length its reading from the start began at is one the
/// file has since been cut under, and its last line read opens as
/// `opening` says. The key `without` is left out, as it is to a watch
/// that looks for it under other letters.
fn older(without: &str, opening: &str) -> History {
    let history = History::memory();
    let other = [
        ("rent_unread", "5"),
        ("rent_read_anew", "100000"),
        ("rent_read_line", opening),
    ];
    let seeded = OLDER.iter().chain(&other);
    for (key, value) in seeded.filter(|(key, _)| *key != without) {
        history.set_meta(key, value).expect("the key is seeded");
    }
    history
}

/// What `history` says over [`older_file`] grown by a sample and a
/// line unread, under a clock gone back an hour, and then by one more
/// sample with the clock right again: the notes of each pass, the
/// month's rent after both, and the meeting it is left holding.
fn passed_on(history: &History) -> (Vec<String>, Vec<String>, f64, Option<String>) {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let zone = Zone::utc();
    older_file(&renting);
    add(&renting.samples, line(70.0, "RUNNING").as_bytes());
    add(&renting.samples, b"not a sample\n");
    let back = pass(history, Some(&renting), &zone, NOW - 3600.0).expect("rent is said");
    add(&renting.samples, line(10.0, "RUNNING").as_bytes());
    let right = pass(history, Some(&renting), &zone, NOW).expect("rent is said");
    let met = history.meta("rent_ahead_met");
    (back.notes, right.notes, round(right.month), met)
}

// What this build keeps under each of the seven keys is, letter for
// letter and figure for figure, what a watch before this one kept:
// held against literals, since a history this build wrote and read
// back would pass whatever a key was renamed to or its value reshaped
// as, where a history a machine already holds would stop reading. The
// literals are what machines hold: a build that fails this is mended,
// and [`OLDER`] is never edited to match it, only joined by a second
// set, dated, once machines hold that too. The keys under `rent` that
// these two passes write are those seven and no other, so one a plain
// pass comes to write is met here too; one written only on a path
// these passes don't take is not.
#[test]
fn this_watch_keeps_its_keys_as_a_watch_before_it_did() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    older_file(&renting);
    for now in [NOW, NOW - 3000.0] {
        pass(&history, Some(&renting), &zone, now).expect("rent is said");
    }
    let wrote: Vec<(&str, Option<String>)> = OLDER
        .iter()
        .map(|(key, _)| (*key, history.meta(key)))
        .collect();
    let before: Vec<(&str, Option<String>)> = OLDER
        .iter()
        .map(|(key, value)| (*key, Some((*value).to_owned())))
        .collect();
    assert_eq!(
        wrote, before,
        "a history kept over two samples, a line unread and a clock gone back doesn't \
         hold each key by the letters, or in the shape, a watch before this one kept: \
         mend the build, and never edit the literals to match it"
    );
    let rents = "SELECT key FROM meta WHERE key LIKE 'rent%' ORDER BY key";
    let mut rents = history.db.prepare(rents).expect("the keys are asked for");
    let held = rents.query_map([], |row| row.get::<_, String>(0));
    let held: Result<Vec<String>, _> = held.expect("the keys are read").collect();
    let held = held.expect("each key reads");
    let mut named: Vec<&str> = OLDER.iter().map(|(key, _)| *key).collect();
    named.sort_unstable();
    assert_eq!(
        held, named,
        "the history holds a key under rent that a watch before this one didn't keep"
    );
}

// What a history kept by a watch before this one holds is read by this
// one under the same letters, so no key is to move: one moved begins
// the file again and counts its spans twice, or forgets what was
// counted. A history is seeded with the seven as literals and passes
// over the file grown by a sample and a line unread, under a clock
// gone back an hour. The ahead note then says the seeded last sample's
// stamp and the seeded meeting's clock, which only that sample, that
// meeting and the length its reading began at, each read by its
// letters, leave standing: without the length the mark is let go and
// the sample read takes the last one's place. The count goes on from
// five to six, which the count, the bytes read and where the last
// line began give: a file begun again under that clock counts four,
// its two samples ahead among them. With the clock right again and
// one more sample, the one span since the last sample kept is counted
// and nothing before it again, and the meeting is forgotten. Each key
// is then left out in turn, and each time something a pass says moves:
// so none of them is seeded for show. Seeded as opening otherwise, the
// last line read is no longer the file's, and the file is begun again,
// four lines unread where six.
#[test]
fn a_history_kept_before_this_one_is_read_by_the_letters_of_its_keys() {
    let opening = OLDER[2].1;
    let whole = passed_on(&older("", opening));
    let met = "The last sample counted is stamped 2026-10-14T14:05:00Z, ahead of the clock, \
               which read 2026-10-14T13:40:00Z when that was first seen: nothing is said of \
               now, and a reading from the file's start passes over every line the file has \
               held whole since that reading began while the stamp stays ahead.";
    let says = |notes: &[String], count: u64| notes.contains(&lines_unread(count));
    assert_eq!(
        (
            (whole.0.iter().any(|note| note == met), says(&whole.0, 6)),
            (whole.2, says(&whole.1, 6)),
            whole.3.clone()
        ),
        ((true, true), (0.875, true), None),
        "a history seeded by its keys' letters didn't keep its last sample as the mark, \
         say the meeting it held, carry its count of lines unread on, or count the one \
         span since once: {whole:?}"
    );
    let for_show: Vec<&str> = OLDER
        .iter()
        .map(|(key, _)| *key)
        .filter(|key| passed_on(&older(key, opening)) == whole)
        .collect();
    assert_eq!(
        for_show,
        Vec::<&str>::new(),
        "a key left out of the history moved nothing a pass says, so nothing here shows \
         it read by its letters"
    );
    let anew = passed_on(&older("", "00"));
    assert_eq!(
        (says(&anew.0, 4), says(&anew.1, 4), anew.2),
        (true, true, 0.875),
        "a history whose last line read opens otherwise didn't begin the file again, or \
         counted what its last sample had: {anew:?}"
    );
}

// Where the last line read began is whatever a history holds, as its
// count is: one kept past the file's end is no place in the file, so
// the file is read from its start, begun again as the length kept for
// that says, and what was counted isn't counted again. Only a place
// past what a seek takes ever failed: one past the end that a seek
// takes read nothing there, and so began the file again already. So
// the place here is the most a figure holds, which a seek refuses:
// sought as it was kept it failed every pass for good, since nothing a
// pass does writes that key before the seeking. Where the reading
// stopped is held to the file the same way: kept past its end, the
// file is begun again and nothing there is sought.
#[test]
fn a_place_kept_past_the_file_is_read_from_the_start() {
    let read = |place: &str| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let history = History::memory();
        add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
        let counted = take(&history, &renting, NOW, MOST);
        let most = u64::MAX.to_string();
        history.set_meta(place, &most).expect("the place is kept");
        add(&renting.samples, line(40.0, "RUNNING").as_bytes());
        let again = take(&history, &renting, NOW, MOST);
        let spent = round(month(&history, &renting));
        ((counted, again, spent), history.meta(ANEW))
    };
    let from_its_start = ((Ok(1), Ok(1), 1.75), Some((3 * a_line()).to_string()));
    assert_eq!(
        [read(LINE_AT), read(READ)],
        [from_its_start.clone(), from_its_start],
        "a last line kept as beginning past the file, or a reading kept as stopped past \
         it, failed the pass, went on from there and not from the file's start, or what \
         was counted was counted again"
    );
}

// A count of lines unread already at the most a count holds stays
// there at one more line that doesn't read, where adding to it
// overflowed: a count kept is whatever a history holds. The watch as
// built, and its check, run without overflow checks (nixpkgs builds
// and tests a Rust package as a release unless told otherwise), so
// there the count wrapped to nothing and the note of lines unread
// went, unsaid; only a debug build, as `cargo test` makes, failed
// inside the history's transaction.
#[test]
fn a_count_of_lines_unread_at_its_most_stays_there() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, lines(&[70.0]).as_bytes());
    let first = take(&history, &renting, NOW, MOST);
    let most = u64::MAX.to_string();
    history
        .set_meta(LINES_UNREAD, &most)
        .expect("the count is kept");
    add(&renting.samples, b"not a sample\n");
    let second = take(&history, &renting, NOW, MOST);
    assert_eq!(
        (first, second, history.meta(LINES_UNREAD)),
        (Ok(0), Ok(0), Some(most)),
        "a count of lines unread at its most didn't stay there at one more line unread"
    );
}
