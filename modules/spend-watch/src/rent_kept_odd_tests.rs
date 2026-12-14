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
// opens with a mark where its front was cut, so the path's end isn't
// read as a whole path.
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
    assert!(
        why(dir.path()).ends_with(" isn't a plain file."),
        "a path that's no plain file wasn't said in the notes, with why: {}",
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
// itself, since a child's ending raises a signal in a program whose
// other cases read sockets on a timer; rustix lays one on Linux alone,
// where the watch runs.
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
// any other, and a sample after the last is counted.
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
        take(&history, &renting, NOW, MOST),
        Ok(1),
        "a sample after a file read again wasn't counted from the last one counted"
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
// stamp, where the notes said no sample had been read yet, which sent
// a reader to the sampler and not to the clock.
#[test]
fn a_kept_last_sample_ahead_of_the_clock_is_said_and_not_as_no_sample() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    add(&renting.samples, line(-600.0, "RUNNING").as_bytes());
    let early = take(&history, &renting, NOW + 36_000.0, MOST);
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    let ahead = "The last sample counted is stamped 00:30 tomorrow, ahead of the clock: nothing \
                 is said of now, and a file read from its start counts nothing older than that.";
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
// stopped twin listed first and a running one after it say the one
// shape's rate, that it runs, and one machine's quarter of an hour.
#[test]
fn a_stopped_machine_s_running_twin_makes_the_name_run() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let (history, zone) = (History::memory(), Zone::utc());
    let twin = |state: &str| machine("rent-twin-1", state, "big", ("", 0.0));
    for minutes in [25.0, 10.0] {
        let twins = [twin("TERMINATED"), twin("RUNNING")];
        let listed = sample(&rfc3339(NOW - minutes * 60.0), &twins, 0.0);
        let line = serde_json::to_string(&listed).expect("the sample is JSON") + "\n";
        add(&renting.samples, line.as_bytes());
    }
    let counted = take(&history, &renting, NOW, MOST);
    let rent = rent(&history, &renting, &zone, NOW).expect("the hours read");
    let said = rent.machines.get("rent-twin-1");
    assert_eq!(
        (
            counted,
            said.map(|one| (round(one.rate), one.running, round(one.month * 4.0)))
        ),
        (Ok(1), Some((2.0, true, 2.0))),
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
