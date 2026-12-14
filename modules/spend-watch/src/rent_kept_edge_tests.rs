//! What the rent reading says and writes at its edges: a clock that
//! moves between passes, a kept sample that doesn't read, a pass let
//! take nothing, a file cut to where its reading stopped, hours that
//! can't be summed, and the count of lines unread with the keys a
//! history before this one holds.

use super::odd_tests::{a_line, lines, lines_unread, month};
use super::tests::{NOW, add, line, renting_at, round};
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
             nothing is said of now, and a file read from its start counts nothing older than \
             that stamp."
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
        (says(odd), says(none))
    };
    let (no_sample, no_stamp) = (said("no sample"), said(&kept.to_string()));
    std::fs::write(&renting.samples, lines(&[70.0, 55.0])).expect("the samples are written anew");
    let again = take(&history, &renting, NOW, MOST);
    let gained = round(month(&history, &renting) - before);
    assert_eq!(
        (counted, no_sample, no_stamp, again, gained),
        (Ok(2), (true, false), (true, false), Ok(1), 0.875),
        "a kept last sample that didn't read wasn't said as that, or marked what was counted"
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
    let first = said();
    std::fs::write(&renting.samples, "").expect("the samples are emptied");
    let emptied = said();
    add(&renting.samples, b"not a sample\n");
    let again = said();
    std::fs::remove_file(&renting.samples).expect("the samples are taken away");
    assert_eq!(
        (first, emptied, again, said()),
        (true, false, true, false),
        "the count of lines that didn't read outlived a file emptied or gone"
    );
}

// What a history kept by a watch before this one holds is read by this
// one under the same letters, so no key is to move: one moved begins
// the file again and counts its spans twice, or forgets what was
// counted. The seven are named here by their letters and never by the
// constants. This build keeps a history over a sample and a line that
// doesn't read, then under a clock gone back an hour, which meets the
// last sample ahead; each key is then there by its letters. A second
// history is seeded with them by those letters, its count of lines
// unread made three as an earlier watch may have left it, and passes
// over the same file grown by a sample and a line that doesn't read.
// The count goes on to four and the one span the file gained is
// counted once: a count seeded over no file is forgotten by the pass
// before it is said, so only a pass over a file read so far carries it.
#[test]
fn a_history_kept_before_this_one_is_read_by_the_letters_of_its_keys() {
    const KEYS: [&str; 7] = [
        "rent_last",
        "rent_read",
        "rent_read_line",
        "rent_read_line_at",
        "rent_read_anew",
        "rent_unread",
        "rent_ahead_met",
    ];
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (earlier, later, zone) = (History::memory(), History::memory(), Zone::utc());
    add(&renting.samples, line(25.0, "RUNNING").as_bytes());
    add(&renting.samples, b"not a sample\n");
    for now in [NOW, NOW - 3600.0] {
        pass(&earlier, Some(&renting), &zone, now).expect("rent is said");
    }
    let kept: Vec<Option<String>> = KEYS.iter().map(|key| earlier.meta(key)).collect();
    assert!(
        kept.iter().all(Option::is_some),
        "a history kept over a sample, a line unread and a clock gone back doesn't hold \
         each key by the letters a history before this one holds it by: {kept:?}"
    );
    for (key, value) in KEYS.iter().zip(kept.iter().flatten()) {
        later.set_meta(key, value).expect("the key is seeded");
    }
    later
        .set_meta("rent_unread", "3")
        .expect("the count is seeded");
    add(&renting.samples, line(10.0, "RUNNING").as_bytes());
    add(&renting.samples, b"not a sample\n");
    let rent = pass(&later, Some(&renting), &zone, NOW).expect("rent is said");
    assert_eq!(
        (rent.notes.contains(&lines_unread(4)), round(rent.month)),
        (true, 0.875),
        "a history seeded by its keys' letters didn't carry its count of lines unread \
         on, or didn't count the one span the file gained once: {:?}",
        rent.notes
    );
}

// A count of lines unread already at the most a count holds stays
// there at one more line that doesn't read, where adding to it
// overflowed: a count kept is whatever a history holds, and a pass
// that fails on it takes in no sample again.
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
