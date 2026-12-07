//! The tests of a period cut one way: told by a stand-in watch on the
//! socket, read from a history held or let go, and cut off.

use super::*;
use crate::cli::help;
use crate::cli::tests::{config_in, ran};
use std::path::Path;
use terminal_kit::Environment;

/// A watch on `dir`'s socket that answers its one connection's ask with
/// `told`, and what it was asked.
fn telling(dir: &Path, told: &Value) -> std::thread::JoinHandle<String> {
    telling_as(dir, format!("{told}\n"))
}

/// A watch on `dir`'s socket that answers its one connection's ask with
/// `answer` as it's given, and what it was asked.
fn telling_as(dir: &Path, answer: String) -> std::thread::JoinHandle<String> {
    use std::io::{BufRead, Write};
    let socket = config_in(dir).socket();
    // A watch told before leaves its socket behind, as a stopped one does.
    let _ = std::fs::remove_file(&socket);
    let listener = std::os::unix::net::UnixListener::bind(socket).expect("a socket to listen on");
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a connection");
        let mut asked = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("an ask");
        // A command that passed the answer over, past the cap, has gone
        // before it's all written; what it made of it is the test's.
        let _ = stream.write_all(answer.as_bytes());
        asked
    })
}

/// How long a stand-in watch is given to answer where it does: its thread
/// may wait its turn past the command's half second on a machine busy with
/// other tests, and a tally refused for being late would pass a test of
/// one refused for its age or its days.
///
/// Every bound on a wall time in this file is the time the fault it
/// rules out would take, never what a quiet machine takes with a margin:
/// a machine busy with other tests ran two seconds past such a margin.
const ANSWERED: Duration = Duration::from_secs(10);

fn tally_at(at: f64) -> Value {
    tally_of(at, crate::time::Zone::utc().day(at))
}

/// A tally summed at `at` for the one day `day`.
fn tally_of(at: f64, today: i64) -> Value {
    tally_over(at, today, today)
}

/// A tally summed at `at` for the days `from` to `to`.
fn tally_over(at: f64, from: i64, to: i64) -> Value {
    json!({"id": 1, "tally": {
        "at": at, "from": from, "to": to, "total": 3.0, "estimated": false,
        "source": "billed",
        "names": [["orchard", 1.0, false, 0], ["proxy", 2.0, false, 0]],
    }})
}

// A period cut one way is laid out from what the watch's last pass
// summed, while it answers and that pass is recent, and says so, rather
// than reading the whole history again, which a busy disk held past 170
// seconds on 28 November.
#[test]
fn a_cut_is_laid_out_from_what_the_watch_summed() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let now = crate::time::now();
    let asked = telling(dir.path(), &tally_at(now));
    let report =
        told_report(&config, Period::Today, Cut::Budget, now, ANSWERED).expect("a report told");
    let asked: Value = serde_json::from_str(&asked.join().expect("the watch")).expect("JSON");
    assert_eq!(asked["ask"], "tally", "{asked}");
    assert_eq!(asked["report"], "today/budget", "{asked}");
    let rows: Vec<&str> = report.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        rows,
        ["proxy", "orchard"],
        "the tally's names weren't its rows"
    );
    assert!(
        report
            .notes
            .last()
            .is_some_and(|note| note.starts_with("As the watch's pass at ")),
        "the report didn't say whose sums it laid out: {:?}",
        report.notes
    );
    // Through the command, a watch telling it answers at once, though the
    // history is held so that a read of it would be cut off.
    let holder = holding(&config.history());
    let _asked = telling(dir.path(), &tally_at(now));
    let began = std::time::Instant::now();
    let ran = ran(dir.path(), &["report", "today", "by", "budget", "--json"]);
    drop(holder);
    assert_eq!(
        ran.exit,
        Exit::Done,
        "the command read past the tally: {}",
        ran.stderr
    );
    // A read of the held history would have run to its deadline.
    assert!(
        began.elapsed() < READ_WITHIN,
        "a tally told at once took as long as a read cut off: {:?}",
        began.elapsed()
    );
}

// A watch that answers without a line break and closes its end before
// the command has read it all is still heard: the answer is read to the
// close. macOS refuses the half-close once the peer has gone, which
// would drop the answer; this reaches that only when the watch closes
// before the command half-closes, a race it seldom wins, so on either
// system it checks mostly that the close ends the read.
#[test]
fn a_tally_told_and_closed_is_heard() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let now = crate::time::now();
    for _ in 0..20 {
        let asked = telling_as(dir.path(), tally_at(now).to_string());
        let told = told_report(&config, Period::Today, Cut::Budget, now, ANSWERED);
        asked.join().expect("the watch");
        assert!(
            told.is_some(),
            "an answer whose watch had closed was dropped"
        );
    }
}

// A watch answering a byte at a time is given the half second for the
// whole answer, not for each read, and one past the cap is passed over
// however soon it's told, though a line follows it.
#[test]
fn a_tally_told_slowly_or_at_length_is_passed_over() {
    use std::io::{BufRead, Write};
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let now = crate::time::now();
    let listener =
        std::os::unix::net::UnixListener::bind(config.socket()).expect("a socket to listen on");
    let trickling = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a connection");
        let mut asked = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("an ask");
        // For three seconds, past the half second the ask is given, then
        // closed, so the read the command left behind ends too.
        for _ in 0..30 {
            if stream.write_all(b" ").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    let told = told_report(&config, Period::Today, Cut::Budget, now, TOLD_WITHIN);
    // Given up on while the watch still trickles, whatever the machine's
    // load makes of either: an ask held for each read would end only
    // with the trickle.
    let trickles_on = !trickling.is_finished();
    assert!(told.is_none(), "a tally told a byte at a time was laid out");
    assert!(
        trickles_on,
        "a watch answering a byte at a time held the ask until it closed"
    );
    trickling.join().expect("the trickling watch");
    // Blanks before a tally are still JSON, so only the cap passes it by.
    let padded = format!("{}{}\n", " ".repeat(TOLD_AT_MOST), tally_at(now));
    let asked = telling_as(dir.path(), padded);
    let told = told_report(&config, Period::Today, Cut::Budget, now, ANSWERED);
    let _ = asked.join();
    assert!(told.is_none(), "an answer past the cap was laid out");
    // Nor does one that never breaks its line, which is otherwise read
    // to the close.
    let unbroken = format!("{}{}", " ".repeat(TOLD_AT_MOST), tally_at(now));
    let asked = telling_as(dir.path(), unbroken);
    let told = told_report(&config, Period::Today, Cut::Budget, now, ANSWERED);
    let _ = asked.join();
    assert!(
        told.is_none(),
        "an answer past the cap with no line break was laid out"
    );
    let within = format!("{}{}\n", " ".repeat(1 << 20), tally_at(now));
    let asked = telling_as(dir.path(), within);
    let told = told_report(&config, Period::Today, Cut::Budget, now, ANSWERED);
    asked.join().expect("the watch");
    assert!(told.is_some(), "an answer within the cap was passed over");
}

// A watch whose last pass is older than its word is trusted for is
// passed over for a read of the history.
#[test]
fn a_cut_from_a_pass_long_gone_is_read_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let long_gone = crate::time::now() - WRITTEN_LASTS - 60.0;
    let asked = telling(dir.path(), &tally_at(long_gone));
    let config = config_in(dir.path());
    let told = told_report(
        &config,
        Period::Today,
        Cut::Budget,
        crate::time::now(),
        ANSWERED,
    );
    asked.join().expect("the watch");
    assert!(told.is_none(), "a pass long gone was laid out");
    // Nor is a watch that says nothing waited on long.
    std::fs::remove_file(config.socket()).expect("the watch's socket was left");
    let _listening =
        std::os::unix::net::UnixListener::bind(config.socket()).expect("a socket to listen on");
    let began = std::time::Instant::now();
    assert!(
        told_report(
            &config,
            Period::Today,
            Cut::Budget,
            crate::time::now(),
            TOLD_WITHIN
        )
        .is_none(),
        "a watch that said nothing was laid out"
    );
    // A watch that never speaks would else be waited on for good.
    assert!(
        began.elapsed() < ANSWERED,
        "a watch that said nothing was waited on {:?}",
        began.elapsed()
    );
    let report = ran(dir.path(), &["report", "today", "by", "budget", "--json"]);
    assert_eq!(report.exit, Exit::Done, "{}", report.stderr);
}

// A pass a minute before midnight is recent a minute after it, but it
// summed yesterday, so it isn't today's, nor is a week's or a month's at
// their turn.
#[test]
fn a_tally_of_other_days_is_read_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let now = crate::time::now();
    let yesterday = crate::time::Zone::utc().day(now) - 1;
    let asked = telling(dir.path(), &tally_of(now - 120.0, yesterday));
    let told = told_report(&config, Period::Today, Cut::Budget, now, ANSWERED);
    asked.join().expect("the watch");
    assert!(told.is_none(), "yesterday's tally was laid out as today's");
    // A week's first day stays at the day's turn and only its last moves,
    // so a week summed to yesterday is passed over for one to today, and
    // one that is to today is laid out; one from another first day is
    // another week, whatever its last.
    let today = crate::time::Zone::utc().day(now);
    let monday = crate::time::Zone::week_start(today);
    for (from, to, laid_out) in [
        (monday, today - 1, false),
        (monday - 7, today, false),
        (monday, today, true),
    ] {
        let asked = telling(dir.path(), &tally_over(now - 120.0, from, to));
        let told = told_report(&config, Period::ThisWeek, Cut::Budget, now, ANSWERED);
        asked.join().expect("the watch");
        assert_eq!(
            told.is_some(),
            laid_out,
            "a week's tally from {from} to {to} on {today}"
        );
    }
}

/// A connection holding the history at `path` as a writer keeps it, so
/// that nothing else can read it until the connection is dropped.
fn holding(path: &Path) -> rusqlite::Connection {
    drop(History::open(path).expect("a history is made"));
    let holder = rusqlite::Connection::open(path).expect("the history opens");
    holder
        .execute_batch("PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE; SELECT 1 FROM meta;")
        .expect("the history is held");
    holder
}

// --wait reads a period's cut past the deadline, so a history held a
// second past it is read once it's let go, where without it the report
// is cut off, as `a_cut_of_a_history_held_is_cut_off_in_time` holds.
#[test]
fn a_wait_reads_past_the_deadline() {
    let dir = tempfile::tempdir().expect("a folder");
    let holder = holding(&config_in(dir.path()).history());
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(READ_WITHIN + Duration::from_secs(1));
        drop(holder);
    });
    let began = std::time::Instant::now();
    let waited = ran(dir.path(), &["report", "today", "by", "budget", "--wait"]);
    let took = began.elapsed();
    letting_go.join().expect("the hold let go");
    assert_eq!(
        waited.exit,
        Exit::Done,
        "a wait was cut off or refused: {}",
        waited.stderr
    );
    assert!(
        took > READ_WITHIN,
        "a held history was read in {took:?}, so the wait was never tested"
    );
}

// --wait reads a period's cut whole; anywhere else it would be ignored
// without a word, so it's refused.
#[test]
fn a_wait_with_nothing_to_wait_for_is_refused() {
    let dir = tempfile::tempdir().expect("a folder");
    for line in [
        &["report", "waste", "--wait"][..],
        &["--wait"],
        &["sessions", "01a1271f", "--wait"],
        &["budgets", "--wait"],
    ] {
        let refused = ran(dir.path(), line);
        assert_eq!(refused.exit, Exit::Usage, "{line:?}: {}", refused.stderr);
        assert!(
            refused.stderr.contains("--wait"),
            "{line:?}: {}",
            refused.stderr
        );
    }
}

// A history held by another writer keeps even the look at its shape
// waiting ten seconds, and the deadline counts that wait too, as a hold
// on the Mac's own history showed on 28 November.
#[test]
fn a_cut_of_a_history_held_is_cut_off_in_time() {
    let dir = tempfile::tempdir().expect("a folder");
    let holder = holding(&config_in(dir.path()).history());
    let began = std::time::Instant::now();
    let report = ran(dir.path(), &["report", "today", "by", "budget"]);
    let took = began.elapsed();
    assert_eq!(report.exit, Exit::TryAgain, "{}", report.stderr);
    assert!(
        report.stderr.contains("longer than 4 s"),
        "cut off for another reason: {}",
        report.stderr
    );
    // Not cut off, the report would wait as long as the database waits
    // on the holder; a busy machine ran 6.1 s here on 7 December, past
    // the two seconds over the deadline this once allowed.
    assert!(
        took < crate::history::WAIT,
        "a held history kept the report {took:?}"
    );
    drop(holder);
}

// Cut off before the history was read, a report gives what the watch
// last wrote for it and says it's to try again; with nothing written it
// gives nothing, and says that.
#[test]
fn a_cut_off_report_gives_what_the_watch_last_wrote() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let help = help();
    let cut_short = || {
        terminal_kit::run(
            &help,
            "0",
            &Environment::of([false; 3], &[]),
            vec!["report".to_owned()],
            |context| {
                cut_off(
                    context,
                    &config,
                    "today/budget",
                    Period::Today,
                    Cut::Budget,
                    "no thread could be made",
                )
            },
        )
    };
    let nothing = cut_short();
    assert_eq!(nothing.exit, Exit::TryAgain, "{}", nothing.stderr);
    // It says why it was cut off as it's told, not as a slow read, which
    // a host with no thread to read with never tried.
    assert!(
        nothing.stderr.contains("no thread could be made")
            && !nothing.stderr.contains("longer than"),
        "cut off for the wrong reason: {}",
        nothing.stderr
    );
    assert_eq!(last_written(&config, "today/budget"), None);
    assert!(nothing.stderr.contains("nothing"), "{}", nothing.stderr);
    // A name the watch wrote as a log gave it may hold the terminal's
    // escapes, or a mark that draws it backwards, and they're left out of
    // what's given, as the kit's pen leaves them out.
    let written = json!({"reports": {"today/budget": {
        "markdown": "## Spend today\u{202e} by\tbudget\u{1b}]0;owned\u{7}\u{1b}[2J\n",
    }}});
    std::fs::write(dir.path().join("collection.json"), written.to_string())
        .expect("the collection is written");
    let given = cut_short();
    assert_eq!(given.exit, Exit::TryAgain, "{}", given.stderr);
    assert!(
        given.stderr.contains("last wrote") && given.stderr.contains("--wait"),
        "{}",
        given.stderr
    );
    // Given to a person in text or markdown, never into a JSON or CSV
    // reader's stdout, which would take the markdown for its own shape.
    let words =
        |format: Format| given_when_cut_off(&format, &config, "today/budget").map(|(w, _)| w);
    let markdown = Some("## Spend today by budget]0;owned[2J\n".to_owned());
    assert_eq!(words(Format::Text), markdown);
    assert_eq!(words(Format::Own("markdown".into())), markdown);
    assert_eq!(words(Format::Own("csv".into())), None);
    assert_eq!(words(Format::Json), None);
    assert_eq!(words(Format::Jsonl), None);
}

// The try-again a cut-off report gives is a line the command takes, for
// every period, the last 30 days' included.
#[test]
fn a_cut_off_report_tries_again_with_words_it_takes() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let help = help();
    for period in Period::ALL {
        let ending = terminal_kit::run(
            &help,
            "0",
            &Environment::of([false; 3], &[]),
            vec!["report".to_owned()],
            |context| cut_off(context, &config, "x", period, Cut::Machine, &slow()),
        );
        let tried = ending
            .stderr
            .lines()
            .find_map(|line| line.trim().strip_prefix("try  spend-watch report "))
            .and_then(|rest| rest.strip_suffix(" by machine --wait"))
            .unwrap_or_else(|| panic!("no try-again for {}: {}", period.id(), ending.stderr));
        assert_eq!(
            Period::parse(tried),
            Some(period),
            "{tried:?} isn't {}",
            period.id()
        );
    }
}

// The read under the deadline leaves a damaged history to the read with
// none even where no watch holds the lock, since a build it began would be
// cut off with it. One that took the lock there would build it here, and
// the command would end the same.
#[test]
fn the_timed_read_leaves_a_damaged_history_with_the_lock_free() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let path = config.history();
    let state = path.parent().expect("a state folder");
    std::fs::create_dir_all(state).expect("it's made");
    let damaged = b"not a history".repeat(400);
    std::fs::write(&path, &damaged).expect("it's written");
    let read = timed_read(&config, Period::Today, Cut::Budget, crate::time::now());
    assert!(read.is_none(), "the timed read read a damaged history");
    assert_eq!(
        std::fs::read(&path).expect("the history is still there"),
        damaged,
        "the timed read moved or wrote over the damaged history"
    );
    let left: Vec<_> = std::fs::read_dir(state)
        .expect("the state folder reads")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(left, ["history.db"], "the timed read set the history aside");
}
