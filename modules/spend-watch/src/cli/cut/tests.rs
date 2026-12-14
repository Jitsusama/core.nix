//! The tests of a period cut one way: told by a stand-in watch on the
//! socket, read from a history held or let go, and cut off.
//!
//! Every bound on a wall time in this file is the time the fault it
//! rules out would take, never what a quiet machine takes with a margin:
//! a machine busy with other tests ran two seconds past such a margin.
//! Where the fault is waiting on a stand-in watch, the test reads how far
//! the watch had got, by the watch's own count, and never how long the
//! ask took ([`lingering`]): the watch's pace is a clock, but one the
//! same busy machine slows along with the ask it is held against.
//! Where it is waiting on the history's holder, ten seconds as the
//! database has it, the test's history is made to wait far longer
//! ([`HELD_WAITS`]): a machine with every core busy took 13.4 s over a
//! report cut off at four on 7 December, past any bound near those ten.

use super::*;
use crate::cli::help;
use crate::cli::tests::{config_in, ran};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use terminal_kit::Environment;

/// A watch on `dir`'s socket that answers its one connection's ask with
/// `told`, and what it was asked.
fn telling(dir: &Path, told: &Value) -> std::thread::JoinHandle<String> {
    telling_as(dir, format!("{told}\n"))
}

/// A watch on `dir`'s socket that answers its one connection's ask with
/// `answer` as it's given, and what it was asked. One nothing asks
/// within [`ASKED_WITHIN`] ends in a panic, which a test fails by once
/// it joins the watch, as each does: a command that stopped asking the
/// watch would else hang that test for good, or pass it two minutes
/// late.
fn telling_as(dir: &Path, answer: String) -> std::thread::JoinHandle<String> {
    use std::io::{BufRead, Write};
    let socket = config_in(dir).socket();
    // A watch told before leaves its socket behind, as a stopped one does.
    let _ = std::fs::remove_file(&socket);
    let listener = std::os::unix::net::UnixListener::bind(socket).expect("a socket to listen on");
    std::thread::spawn(move || {
        // Stopped from the start: it looks for its ask two minutes.
        let mut stream = connection(&listener, &AtomicBool::new(true))
            .expect("an ask of the stand-in watch within two minutes");
        let mut asked = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("an ask ended within two minutes of its connection");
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
const ANSWERED: Duration = Duration::from_secs(10);

/// How long a connection waits on the holder of a test's history where
/// the test tells that wait from a busy machine's slowness: two minutes,
/// thirty deadlines, so the bound is one no load has come near and the
/// test still ends as soon as the report is cut off.
const HELD_WAITS: Duration = Duration::from_secs(120);

/// How many tenths of a second a stand-in watch that lingers keeps its
/// connection, unless it's stopped first: ten seconds at its quickest,
/// so an ask that waits on the watch to its close is told from one that
/// gave up by how far the watch had got, whatever a busy machine makes
/// of either's time. One that writes nothing counts its own turns.
const LINGERS: usize = 100;

/// A stand-in watch that keeps its one connection open, and how many
/// turns it has taken on it.
struct Lingering {
    times: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    watch: std::thread::JoinHandle<bool>,
}

impl Lingering {
    /// How many turns the watch had taken by now, of [`LINGERS`]: all
    /// of them only where the ask outlasted the watch, since the last is
    /// counted before the close. None where nothing ever connected to
    /// it, which a command that stopped asking the watch would leave.
    /// The watch is stopped and waited on.
    fn answered(self) -> Option<usize> {
        let times = self.times.load(Ordering::SeqCst);
        self.stop.store(true, Ordering::SeqCst);
        let connected = self.watch.join().expect("the lingering watch");
        connected.then_some(times)
    }
}

/// How long a stand-in watch that's been stopped goes on looking for
/// its connection, and how long one waits on a connection for its ask:
/// the ask is made on a thread of its own, which a busy machine can
/// keep from its turn past the command's giving up, and no load has
/// come near two minutes. Only a command that never asks, or connects
/// and never ends its ask, waits it out, and then fails its test.
const ASKED_WITHIN: Duration = Duration::from_secs(120);

/// The one connection made to `listener`, or none where none came
/// within [`ASKED_WITHIN`] of its being stopped. A watch that waited in
/// `accept` would hang a test whose command never asked, and one that
/// read a connection with no bound would hang on an ask never ended, so
/// a read of it gives up after as long.
fn connection(listener: &UnixListener, stopped: &AtomicBool) -> Option<UnixStream> {
    listener
        .set_nonblocking(true)
        .expect("a listener that doesn't wait");
    let mut stopped_at = None;
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                // macOS hands the listener's not waiting on to the stream.
                stream
                    .set_nonblocking(false)
                    .expect("a connection that waits");
                stream
                    .set_read_timeout(Some(ASKED_WITHIN))
                    .expect("a read that gives up");
                // A command that connects and stops reading would else
                // hold a watch writing a long answer for good.
                stream
                    .set_write_timeout(Some(ASKED_WITHIN))
                    .expect("a write that gives up");
                return Some(stream);
            }
            Err(empty) if empty.kind() == std::io::ErrorKind::WouldBlock => {
                if stopped.load(Ordering::SeqCst) {
                    let since = *stopped_at.get_or_insert_with(std::time::Instant::now);
                    if since.elapsed() >= ASKED_WITHIN {
                        return None;
                    }
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(other) => panic!("the stand-in watch couldn't take a connection: {other}"),
        }
    }
}

/// A watch on `listener` that reads its one connection's ask and then
/// writes `each` to it every tenth of a second, until it's stopped or
/// has done so [`LINGERS`] times, and only then closes. Its thread
/// ends with whether anything connected to it.
fn lingering(listener: UnixListener, each: &'static [u8]) -> Lingering {
    use std::io::{BufRead, Write};
    let times = Arc::new(AtomicUsize::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let (counted, stopped) = (Arc::clone(&times), Arc::clone(&stop));
    let watch = std::thread::spawn(move || {
        let Some(mut stream) = connection(&listener, &stopped) else {
            return false;
        };
        let mut asked = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("an ask");
        for _ in 0..LINGERS {
            // A command that gave up and went is no fault of the watch's.
            if stopped.load(Ordering::SeqCst) || stream.write_all(each).is_err() {
                break;
            }
            counted.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(100));
        }
        true
    });
    Lingering { times, stop, watch }
}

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
    // Through the command, a watch telling it is laid out, though the
    // history is held so that a read of it would be cut off. The command
    // gives the watch half a second, which a stand-in's thread can miss
    // on a machine busy with other tests, so it's tried five times: a
    // command that never lays the tally out is cut off at each, and one
    // that is done laid it out, since a read of the held history can't
    // be. A command that lays it out only one time in five passes too.
    // That is the cost of the tries. No stand-in here is joined: a
    // command that never asks one is cut off five times of five, which
    // fails this at once, where a join would wait two minutes for each.
    let holder = holding(&config.history());
    let mut said = Vec::new();
    for _ in 0..5 {
        let _asked = telling(dir.path(), &tally_at(crate::time::now()));
        let ran = ran(dir.path(), &["report", "today", "by", "budget", "--json"]);
        if ran.exit == Exit::Done {
            said.clear();
            break;
        }
        said.push(ran.stderr);
    }
    drop(holder);
    assert!(
        said.is_empty(),
        "the command read past the tally five times of five: {said:?}"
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
/// A watch whose first read is broken off, as by a signal's handler
/// running, and whose next reads say `said`.
struct BrokenOff<'a> {
    broken: bool,
    said: &'a [u8],
}

impl std::io::Read for BrokenOff<'_> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        if !self.broken {
            self.broken = true;
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let count = self.said.len().min(into.len());
        into[..count].copy_from_slice(&self.said[..count]);
        self.said = &self.said[count..];
        Ok(count)
    }
}

// A read broken off said nothing, so it is made again, where it was
// taken for a watch that gave no answer and the history was read in
// its place, slower and unsaid.
#[test]
fn a_read_broken_off_is_made_again_and_not_taken_for_no_answer() {
    let mut watch = BrokenOff {
        broken: false,
        said: b"{\"tally\":1}\nmore",
    };
    assert_eq!(
        first_line(&mut watch),
        Some(b"{\"tally\":1}".to_vec()),
        "a read broken off was taken for a watch that gave no answer"
    );
}

#[test]
fn a_tally_told_slowly_or_at_length_is_passed_over() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let now = crate::time::now();
    let listener = UnixListener::bind(config.socket()).expect("a socket to listen on");
    // A byte each tenth of a second, past the half second the ask is
    // given; stopped once the ask has ended, so the read the command
    // left behind ends too.
    let trickling = lingering(listener, b" ");
    let began = std::time::Instant::now();
    let told = told_report(&config, Period::Today, Cut::Budget, now, TOLD_WITHIN);
    let (took, answered) = (began.elapsed(), trickling.answered());
    assert!(told.is_none(), "a tally told a byte at a time was laid out");
    // An ask held for each read would end only with the watch, every
    // byte of it written and counted.
    assert!(
        answered.is_some_and(|times| times < LINGERS),
        "a watch answering a byte at a time was never asked, or held the ask to its close: \
         {answered:?} of {LINGERS} turns, {took:?} on"
    );
    // Blanks before a tally are still JSON, so only the cap passes it by.
    let padded = format!("{}{}\n", " ".repeat(TOLD_AT_MOST), tally_at(now));
    let asked = telling_as(dir.path(), padded);
    let told = told_report(&config, Period::Today, Cut::Budget, now, ANSWERED);
    asked.join().expect("the watch asked, its answer padded");
    assert!(told.is_none(), "an answer past the cap was laid out");
    // Nor does one that never breaks its line, which is otherwise read
    // to the close.
    let unbroken = format!("{}{}", " ".repeat(TOLD_AT_MOST), tally_at(now));
    let asked = telling_as(dir.path(), unbroken);
    let told = told_report(&config, Period::Today, Cut::Budget, now, ANSWERED);
    asked.join().expect("the watch asked, its answer unbroken");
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
    // Nor is a watch that says nothing waited on to its close.
    std::fs::remove_file(config.socket()).expect("the watch's socket was left");
    let listener = UnixListener::bind(config.socket()).expect("a socket to listen on");
    let silent = lingering(listener, b"");
    let began = std::time::Instant::now();
    let later = crate::time::now();
    let told = told_report(&config, Period::Today, Cut::Budget, later, TOLD_WITHIN);
    let (took, answered) = (began.elapsed(), silent.answered());
    assert!(told.is_none(), "a watch that said nothing was laid out");
    assert!(
        answered.is_some_and(|times| times < LINGERS),
        "a watch that said nothing was never asked, or was waited on to its close: \
         {answered:?} of {LINGERS} turns, {took:?} on"
    );
    // Through the command too, with a watch that takes no connection.
    std::fs::remove_file(config.socket()).expect("the silent watch's socket was left");
    let _listening = UnixListener::bind(config.socket()).expect("a socket to listen on");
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
    let history = config_in(dir.path()).history();
    let holder = holding(&history);
    crate::history::waits_long(&history, HELD_WAITS);
    let began = std::time::Instant::now();
    let report = ran(dir.path(), &["report", "today", "by", "budget"]);
    let took = began.elapsed();
    // The wait is given by the history's path, so a command that read
    // another would wait ten seconds on nothing and pass with the fault.
    let read = Config::read(&dir.path().join("config.json")).expect("the command's config");
    assert_eq!(
        read.history(),
        history,
        "the command read another history than the one made to wait"
    );
    assert_eq!(report.exit, Exit::TryAgain, "{}", report.stderr);
    assert!(
        report.stderr.contains("longer than 4 s"),
        "cut off for another reason: {}",
        report.stderr
    );
    // A deadline that left the wait on the holder uncounted would cut
    // the report off only once that wait was given up, with the same
    // words: two minutes here, where a busy machine's report took 6.1 s
    // and then 13.4 s on 7 December.
    assert!(
        took < HELD_WAITS,
        "a held history kept the report {took:?}, as long as a wait on its holder"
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
