//! The samples file gone wrong, and hours other than today's.

use super::tests::{NOW, add, line, renting_at, round};
use super::*;
use crate::rent::tests::{machine, sample};
use std::path::Path;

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
// from it when the file grows: its opening is kept as it was written,
// so the file isn't taken for one cut short and read from its start.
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
    let mut file = std::fs::File::open(&renting.samples).expect("the samples open");
    let length = file.metadata().expect("the samples have a length").len();
    assert_eq!(
        read_to(&history, &mut file, length).ok(),
        Some(length),
        "a file whose last line read is no text was taken for one cut short"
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

// A quarter of an hour counted today, one yesterday, one sixty-one days
// ago and one sixty-three: today holds the first, the month the first
// two, and the hours kept the first three, since an hour past sixty-two
// days old is kept no longer.
#[test]
fn today_and_the_month_are_told_apart_and_old_hours_go() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    let day = 24.0 * 60.0;
    for before in [63.0 * day, 61.0 * day, 26.0 * 60.0, 10.0] {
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
        (2.625, "2026-08-14T14:00:00Z"),
        "an hour past sixty-two days old was kept, or a newer one wasn't"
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

// A samples path that names a folder is no file to read: its reading
// ends there, and the notes say the samples weren't taken in and why,
// where they said only that no sample had been read yet, and don't say
// it isn't there, as a file gone is said. The why keeps its end, the
// reason, where a long path used to fill all that's said of it, and
// opens with a mark where its front was cut, and only there, so the
// path's end isn't read as a whole path nor a whole why as an end.
#[test]
fn a_samples_path_that_is_no_plain_file_is_said_and_not_read() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let long = dir.path().join("s".repeat(220));
    std::fs::create_dir(&long).expect("a folder of a long name is made");
    let (history, zone) = (History::memory(), Zone::utc());
    let why = |path: &Path| {
        let rent = pass(&history, Some(&renting_at(path)), &zone, NOW).expect("rent is said");
        let opens = "The samples weren't taken in this pass, so nothing new is counted: ";
        let said = rent.notes.iter().find_map(|note| note.strip_prefix(opens));
        said.map(str::to_owned).unwrap_or_default()
    };
    assert_eq!(
        (
            why(dir.path()).ends_with(" isn't a plain file."),
            why(dir.path()).starts_with('…')
        ),
        (true, false),
        "a path that's no plain file wasn't said in the notes, with why and whole: {}",
        why(dir.path())
    );
    assert_eq!(
        (
            why(&long).chars().count(),
            why(&long).starts_with('…'),
            why(&long).ends_with(" isn't a plain file.")
        ),
        (WHY + 2, true, true),
        "the why of a long path wasn't cut to its end, the reason, and marked as cut: {}",
        why(&long)
    );
    let rent = pass(&history, Some(&renting_at(dir.path())), &zone, NOW).expect("rent is said");
    assert!(
        !rent.notes.iter().any(|note| note.contains("isn't there")),
        "a folder at the samples path was said as a file that isn't there: {:?}",
        rent.notes
    );
}

// A pipe at the samples path is opened without waiting and then asked
// what it is, in one look: it isn't read, and the pass ends, where an
// opening that waited for the pipe's writer would stop the whole watch.
// The reading runs apart here, so one that waits is seen and not
// waited on: an opening that waits never ends, so the two minutes it is
// given are no quiet machine's margin. The pipe is laid by this program
// itself and by no child: in runs that started one, a timed socket read
// in another case was broken off, by what isn't found; rustix lays a
// pipe on Linux alone, where the watch runs.
#[cfg(target_os = "linux")]
#[test]
fn a_pipe_at_the_samples_path_is_not_waited_on() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let path = dir.path().join("samples.jsonl");
    let laid = rustix::fs::mkfifoat(rustix::fs::CWD, &path, Mode::RUSR | Mode::WUSR);
    assert_eq!(laid, Ok(()), "no pipe was laid at the samples path");
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let said = take(&History::memory(), &renting_at(&path), NOW, MOST);
        let _ = tell.send(said);
    });
    let said = told.recv_timeout(std::time::Duration::from_secs(120));
    assert_eq!(
        said.ok()
            .and_then(Result::err)
            .map(|why| why.ends_with(" isn't a plain file")),
        Some(true),
        "a pipe at the samples path was waited on, or was read as a file"
    );
}

// A last sample kept by a pass whose clock ran ten hours fast is let
// go once the clock is right, where every true sample after it was
// passed over until the clock caught up with it.
#[test]
fn a_kept_last_sample_ahead_of_the_clock_is_let_go() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
    assert_eq!(
        take(&history, &renting, NOW + 36_000.0, MOST),
        Ok(0),
        "a first sample was counted as a span"
    );
    add(&renting.samples, line(25.0, "RUNNING").as_bytes());
    add(&renting.samples, line(10.0, "RUNNING").as_bytes());
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(1),
        "a last sample kept ahead of the clock passed over the true ones after it"
    );
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    assert_eq!(
        rent.seen, "2026-10-14T14:20:00Z",
        "the last sample counted wasn't the latest true one"
    );
}

/// The month's rent as the hours kept say it at `NOW`.
fn month(history: &History, renting: &Renting) -> f64 {
    let rent = rent(history, renting, &Zone::utc(), NOW).expect("the hours read");
    round(rent.month)
}

/// A samples file of `lines` counted, taken away for a pass and written
/// again as it was: what the count and the pass without it said, and
/// the month's rent once counted.
fn written_again(
    history: &History,
    renting: &Renting,
    lines: &[String],
) -> (Result<usize, String>, Result<usize, String>, f64) {
    add(&renting.samples, lines.concat().as_bytes());
    let first = take(history, renting, NOW, MOST);
    let counted = month(history, renting);
    std::fs::remove_file(&renting.samples).expect("the samples are taken away");
    let gone = take(history, renting, NOW, MOST);
    add(&renting.samples, lines.concat().as_bytes());
    (first, gone, counted)
}

// A file read again from its start, as one taken away for a pass and
// written again as it was, counts nothing a second time though the
// clock has gone back behind the last sample counted: that sample
// stands as the mark of what was counted whatever the clock says, where
// letting it go counted the file's older spans again.
#[test]
fn a_file_read_again_from_its_start_counts_nothing_twice() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let lines = [40.0, 25.0, 10.0].map(|minutes| line(minutes, "RUNNING"));
    let (first, gone, counted) = written_again(&history, &renting, &lines);
    let again = take(&history, &renting, NOW - 1200.0, MOST);
    assert_eq!(
        (first, gone, again, month(&history, &renting)),
        (Ok(2), Ok(0), Ok(0), counted),
        "a file read again from its start under a clock gone back was counted twice"
    );
}

// A file longer than a pass takes is read again from its start over
// more than one pass, and the last sample counted stands through all of
// them: five lines read again a line at a pass under a clock gone back,
// where the second pass let the mark go and counted the rest of the
// file again. Once the file's old length is passed the reading is as
// any other, and a sample after the last is counted from it: five
// minutes more, where a mark moved back by the reading would add twenty.
#[test]
fn a_file_read_again_a_pass_at_a_time_counts_nothing_twice() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let lines = [70.0, 55.0, 40.0, 25.0, 10.0].map(|minutes| line(minutes, "RUNNING"));
    let (first, gone, counted) = written_again(&history, &renting, &lines);
    let a_line = u64::try_from(lines[0].len()).expect("a line's length is a count of bytes");
    let again: Vec<Result<usize, String>> = (0..5)
        .map(|_| take(&history, &renting, NOW - 1200.0, a_line))
        .collect();
    assert_eq!(
        (first, gone, again, month(&history, &renting)),
        (Ok(4), Ok(0), vec![Ok(0); 5], counted),
        "a file read again a pass at a time under a clock gone back was counted twice"
    );
    add(&renting.samples, line(5.0, "RUNNING").as_bytes());
    assert_eq!(
        (
            take(&history, &renting, NOW, MOST),
            month(&history, &renting)
        ),
        (Ok(1), round(counted + 3.5 / 12.0)),
        "a sample after a file read again wasn't counted from the last one counted"
    );
}

/// What each pass says of the samples under a last sample kept ten
/// hours ahead of the clock: each step writes the file anew (`true`) or
/// adds to it, and then takes at most so many bytes of it at `NOW`.
fn under_a_mark_ahead(steps: &[(bool, String, u64)]) -> Vec<Result<usize, String>> {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
    let early = take(&history, &renting, NOW + 36_000.0, MOST);
    assert_eq!(early, Ok(0), "a first sample was counted as a span");
    let pass = |(anew, bytes, most): &(bool, String, u64)| {
        if *anew {
            std::fs::write(&renting.samples, bytes).expect("the samples are written anew");
        } else {
            add(&renting.samples, bytes.as_bytes());
        }
        take(&history, &renting, NOW, *most)
    };
    steps.iter().map(pass).collect()
}

/// The samples read so many `minutes` before `NOW`, a line each, as one.
pub(super) fn lines(minutes: &[f64]) -> String {
    let line = |minutes: &f64| line(*minutes, "RUNNING");
    minutes.iter().map(line).collect()
}

/// A line's length, which every line of [`lines`] has.
pub(super) fn a_line() -> u64 {
    u64::try_from(lines(&[70.0]).len()).expect("a line's length is a count of bytes")
}

// The mark stands to the length the file had as its reading from the
// start began and no further, a line at a time: a pass that begins
// short of that length and reads past it counts what the file gained
// after, where the whole pass was read under the mark and two true
// spans were passed over unsaid. So too a file met ending in a line
// part-written: that line, ended since, ends past the length, and is
// the first the mark is let go for.
#[test]
fn the_pass_that_crosses_a_file_read_again_counts_what_it_gained_after() {
    let crossed = under_a_mark_ahead(&[
        (true, lines(&[70.0, 55.0]), a_line()),
        (false, lines(&[40.0, 25.0, 10.0]), MOST),
    ]);
    let ending = lines(&[55.0]);
    let (half, rest) = ending.split_at(ending.len() / 2);
    let part_written = under_a_mark_ahead(&[
        (true, lines(&[70.0]) + half, MOST),
        (false, rest.to_owned() + &lines(&[40.0, 25.0]), MOST),
    ]);
    assert_eq!(
        (crossed, part_written),
        (vec![Ok(0), Ok(2)], vec![Ok(0), Ok(2)]),
        "what a file gained past its length as it was read again was held under the mark"
    );
}

// A file cut at its tail while it is read again is held to no length it
// no longer has: five lines read again a line at a pass, cut to the
// first after one pass, and what it gains then is counted, where the
// length kept from before held the mark until the file grew back past
// it.
#[test]
fn a_file_cut_short_as_it_is_read_again_holds_the_mark_no_longer() {
    let said = under_a_mark_ahead(&[
        (true, lines(&[70.0, 55.0, 40.0, 25.0, 10.0]), a_line()),
        (true, lines(&[70.0]), MOST),
        (false, lines(&[40.0, 25.0, 10.0, 5.0]), MOST),
    ]);
    assert_eq!(
        said,
        [Ok(0), Ok(0), Ok(3)],
        "a file cut short as it was read again held the mark to its old length"
    );
}

// A cut that leaves lines unread inside the new length holds the mark
// over them still: five lines read again a line at a pass, cut to the
// first three after one pass. The second and third lines, the third
// ending exactly at the new length, are passed over, and the first line
// the file gains lets the mark go. It guards against a length lowered
// too far, to nothing or to where the reading stopped, which lets the
// mark go at the second line and counts the third again.
#[test]
fn a_file_cut_as_it_is_read_again_is_held_to_the_length_it_has() {
    let said = under_a_mark_ahead(&[
        (true, lines(&[70.0, 55.0, 40.0, 25.0, 10.0]), a_line()),
        (true, lines(&[70.0, 55.0, 40.0]), a_line()),
        (false, String::new(), a_line()),
        (false, lines(&[5.0, 2.0]), MOST),
    ]);
    assert_eq!(
        said,
        [Ok(0), Ok(0), Ok(0), Ok(1)],
        "a file cut as it was read again wasn't held to the length it has"
    );
}

// Every byte read under the mark counts toward the length, a blank
// line's too: two lines and a line's length of blank ones read again,
// and the first sample gained after ends past the length and lets the
// mark go. It guards against a count of line ends that runs short,
// which holds the mark over the first samples gained, unsaid.
#[test]
fn blank_lines_read_under_the_mark_count_toward_the_length() {
    let blank = "\n".repeat(lines(&[70.0]).len());
    let said = under_a_mark_ahead(&[
        (true, lines(&[70.0, 55.0]) + &blank, a_line()),
        (false, lines(&[40.0, 25.0, 10.0]), MOST),
    ]);
    assert_eq!(
        said,
        [Ok(0), Ok(2)],
        "blank lines read under the mark weren't counted toward the kept length"
    );
}

// A kept last sample whose stamp doesn't read is no mark: the first
// sample read takes its place and is counted from, where it was held
// as a mark that the next line past the kept length let go, and the
// true sample that had replaced it went with it, its span uncounted.
#[test]
fn a_kept_last_sample_that_does_not_read_is_no_mark() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, lines(&[70.0, 55.0]).as_bytes());
    let first = take(&history, &renting, NOW, a_line());
    let kept = history.meta(LAST).expect("a last sample is kept");
    let mut kept: serde_json::Value = serde_json::from_str(&kept).expect("it reads");
    kept["at"] = "no stamp".into();
    let unread = history.set_meta(LAST, &kept.to_string());
    add(&renting.samples, lines(&[40.0, 25.0]).as_bytes());
    assert_eq!(
        (first, unread, take(&history, &renting, NOW, MOST)),
        (Ok(0), Ok(()), Ok(2)),
        "a kept last sample that didn't read was held as a mark and took a true one with it"
    );
}

// A file that gained nothing is written of never, whether read whole or
// cut behind its reading, read again from its start and met again. It
// guards against a lowering that writes for a file at its kept length,
// as every file read from its start and not grown since is, every
// pass; the lowering as a pass's one row has a case of its own.
#[test]
fn a_file_that_gained_nothing_is_written_of_never() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, lines(&[70.0, 55.0, 40.0]).as_bytes());
    let mut said = Vec::new();
    let mut pass = || {
        said.push(take(&history, &renting, NOW, MOST));
        history.written()
    };
    let (whole, idle) = (pass(), pass());
    std::fs::write(&renting.samples, lines(&[70.0])).expect("the samples are cut");
    let (cut, after) = (pass(), pass());
    assert_eq!(
        (said, idle - whole, after - cut),
        (vec![Ok(2), Ok(0), Ok(0), Ok(0)], 0, 0),
        "a pass over a file that gained nothing wrote of it"
    );
}

// A hold over several passes ends at the kept length as one over a
// single pass does: five lines read again a line at a pass under the
// mark, and the samples the file gains then are counted. It guards
// against a hold let go a line early, for the line that ends exactly at
// the kept length, and against one that never ends.
#[test]
fn a_mark_held_over_several_passes_is_let_go_past_the_file_read_again() {
    let mut steps = vec![(true, lines(&[70.0, 55.0, 40.0, 25.0, 10.0]), a_line())];
    steps.extend((0..4).map(|_| (false, String::new(), a_line())));
    steps.push((false, lines(&[5.0, 2.0]), MOST));
    let mut held = vec![Ok(0); 5];
    held.push(Ok(1));
    assert_eq!(
        under_a_mark_ahead(&steps),
        held,
        "a mark held over several passes wasn't let go past the file read again"
    );
}

// A history kept before the file's length was, as every watch's is when
// that key first comes, holds a mark ahead to the clock alone where the
// reading goes on: the true samples after it are counted. It guards
// against a missing length read as one never passed, which would hold
// the mark for good.
#[test]
fn a_history_without_the_kept_length_lets_a_mark_ahead_go() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
    let early = take(&history, &renting, NOW + 36_000.0, MOST);
    let gone = history
        .db
        .execute("DELETE FROM meta WHERE key = ?1", [ANEW]);
    add(&renting.samples, lines(&[25.0, 10.0]).as_bytes());
    assert_eq!(
        (early, gone.ok(), take(&history, &renting, NOW, MOST)),
        (Ok(0), Some(1), Ok(1)),
        "a history without the kept length held a mark ahead of the clock"
    );
}

// The last sample counted stands only until the file read again is
// passed: one kept by a pass whose clock ran ten hours fast stands
// while a file cut short behind it is read from its start, and is let
// go for the samples the file gains after, where one that stood on
// would pass every true sample over until the clock caught up.
#[test]
fn a_kept_last_sample_ahead_is_let_go_once_the_file_read_again_is_passed() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
    let early = take(&history, &renting, NOW + 36_000.0, MOST);
    std::fs::write(&renting.samples, line(40.0, "RUNNING")).expect("the samples are cut");
    let cut = take(&history, &renting, NOW, MOST);
    add(&renting.samples, line(25.0, "RUNNING").as_bytes());
    add(&renting.samples, line(10.0, "RUNNING").as_bytes());
    assert_eq!(
        (early, cut, take(&history, &renting, NOW, MOST)),
        (Ok(0), Ok(0), Ok(1)),
        "a last sample kept ahead of the clock stood on past the file read again"
    );
}

// A last sample kept ahead of the clock is said as that, with its
// stamp and the clock's reading in one form, year and all and both in
// UTC whatever the zone, so how far apart they are shows at a glance,
// since which of the two is wrong isn't known; where the notes
// said no sample had been read yet, which sent a reader to the sampler
// and not to the clock.
#[test]
fn a_kept_last_sample_ahead_of_the_clock_is_said_and_not_as_no_sample() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let zone = Zone::named("America/Vancouver").expect("a zone off UTC");
    add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
    let early = take(&history, &renting, NOW + 36_000.0, MOST);
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    let ahead = "The last sample counted is stamped 2026-10-15T00:30:00Z, ahead of the clock, \
                 which reads 2026-10-14T14:30:00Z to the minute: nothing is said of now, and \
                 a file read from its start counts nothing older than that stamp.";
    let none = "No sample has been read yet, so nothing is counted.";
    assert_eq!(
        (
            early,
            rent.notes.iter().any(|note| note == ahead),
            rent.notes.iter().any(|note| note == none)
        ),
        (Ok(0), true, false),
        "a last sample kept ahead of the clock wasn't said as that: {:?}",
        rent.notes
    );
}

// A samples file that stays away is met every pass, and is written of
// once: the second pass finds its count and its place already at
// nothing and writes no row.
#[test]
fn a_samples_file_that_stays_away_is_written_of_once() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let first = take(&history, &renting, NOW, MOST);
    let written = history.written();
    let again = take(&history, &renting, NOW, MOST);
    assert_eq!(
        (first, again, history.written()),
        (Ok(0), Ok(0), written),
        "a samples file that stays away was written of again by a second pass"
    );
}

// The allowance on the last sample kept is the same five minutes: one
// kept six seconds short of that ahead of the clock still says when
// the machines were last listed and passes over the older samples
// after it, and one six seconds past it says nothing of now and is let
// go.
#[test]
fn a_kept_last_sample_s_allowance_is_five_minutes_from_both_sides() {
    let kept = |ahead: f64| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let (history, zone) = (History::memory(), Zone::utc());
        add(&renting.samples, line(-ahead, "RUNNING").as_bytes());
        let early = take(&history, &renting, NOW + 600.0, MOST);
        let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
        add(&renting.samples, line(25.0, "RUNNING").as_bytes());
        add(&renting.samples, line(10.0, "RUNNING").as_bytes());
        let later = take(&history, &renting, NOW, MOST);
        (early, rent.seen.is_empty(), later)
    };
    assert_eq!(
        (kept(4.9), kept(5.1)),
        ((Ok(0), false, Ok(0)), (Ok(0), true, Ok(1))),
        "the allowance on the last sample kept wasn't five minutes from both sides"
    );
}

// Two machines of one name, as the cloud lets two zones hold, are each
// in the rate as they are in a span, under the one name: where the
// span counted two and the rate one, the hour said didn't match the
// hours summed.
#[test]
fn machines_of_one_name_are_each_in_the_rate() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    let twin = || machine("rent-twin-1", "RUNNING", "big", ("", 0.0));
    for minutes in [25.0, 10.0] {
        let listed = sample(&rfc3339(NOW - minutes * 60.0), &[twin(), twin()], 0.0);
        let line = serde_json::to_string(&listed).expect("the sample is JSON") + "\n";
        add(&renting.samples, line.as_bytes());
    }
    assert_eq!(
        take(&history, &renting, NOW, MOST),
        Ok(1),
        "the span between two samples wasn't counted"
    );
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    assert_eq!(
        (
            round(rent.month * 4.0),
            rent.rate.map(round),
            rent.machines.len()
        ),
        (4.0, Some(4.0), 1),
        "two machines of one name were two in a span and one in the rate"
    );
}

// Of two machines of one name the one that runs makes the name run,
// whichever is listed first, and the name's rent is taken once: a
// stopped twin and a running one, listed either way round, say the one
// shape's rate, that it runs, and one machine's quarter of an hour.
#[test]
fn a_stopped_machine_s_running_twin_makes_the_name_run() {
    let said = |states: [&str; 2]| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let (history, zone) = (History::memory(), Zone::utc());
        let twins = states.map(|state| machine("rent-twin-1", state, "big", ("", 0.0)));
        for minutes in [25.0, 10.0] {
            let listed = sample(&rfc3339(NOW - minutes * 60.0), &twins, 0.0);
            let line = serde_json::to_string(&listed).expect("the sample is JSON") + "\n";
            add(&renting.samples, line.as_bytes());
        }
        let counted = take(&history, &renting, NOW, MOST);
        let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
        let twin = rent.machines.get("rent-twin-1");
        let said = twin.map(|one| (round(one.rate), one.running, round(one.month * 4.0)));
        (counted, said)
    };
    let runs = (Ok(1), Some((2.0, true, 2.0)));
    assert_eq!(
        (
            said(["TERMINATED", "RUNNING"]),
            said(["RUNNING", "TERMINATED"])
        ),
        (runs.clone(), runs),
        "a stopped machine's running twin didn't make the name run, at one shape's rate"
    );
}

// The clock's allowance is five minutes: a sample stamped six seconds
// short of that ahead is taken, and one six seconds past it is passed
// over and said.
#[test]
fn the_clock_s_allowance_is_five_minutes_from_both_sides() {
    let taken = |ahead: f64| {
        let dir = tempfile::tempdir().expect("a folder is made");
        let renting = renting_at(&dir.path().join("samples.jsonl"));
        let (history, zone) = (History::memory(), Zone::utc());
        add(&renting.samples, line(10.0, "RUNNING").as_bytes());
        add(&renting.samples, line(-ahead, "RUNNING").as_bytes());
        let counted = take(&history, &renting, NOW, MOST);
        let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
        (counted, rent.notes.contains(&unread(1)))
    };
    assert_eq!(
        (taken(4.9), taken(5.1)),
        ((Ok(1), false), (Ok(0), true)),
        "the clock's allowance wasn't five minutes from both sides"
    );
}

// The count of lines that didn't read is of the file as it stands, so
// it goes with a file emptied and with one taken away, where it stood
// on from a file no longer there.
#[test]
fn the_unread_count_goes_with_a_file_emptied_or_gone() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    let said = || {
        let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
        rent.notes.contains(&unread(1))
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
