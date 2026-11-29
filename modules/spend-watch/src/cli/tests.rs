//! The command line's tests: each refusal and exit, run through the kit
//! as a caller would see them.

use super::cut::{
    READ_WITHIN, TOLD_WITHIN, cut_off, given_when_cut_off, last_written, told_report,
};
use super::*;
use std::time::Duration;
use terminal_kit::{Ending, Environment};

fn config_in(dir: &Path) -> Config {
    serde_json::from_value(json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": dir.join("state"), "zone": "UTC", "runtime": dir,
    }))
    .expect("a config this test writes reads")
}

/// The command run over a line, in a pipe, with its config in `dir`.
fn ran(dir: &Path, line: &[&str]) -> Ending {
    let config = dir.join("config.json");
    if !config.exists() {
        let written = json!({
            "sessions": "/none", "runs": "/none", "registry": dir, "quests": "/none",
            "state": dir.join("state"), "zone": "UTC", "runtime": dir,
        });
        std::fs::write(&config, written.to_string()).expect("the config is written");
    }
    let mut args = vec!["--config".to_owned(), config.display().to_string()];
    args.extend(line.iter().map(|word| (*word).to_owned()));
    let help = help();
    terminal_kit::run(
        &help,
        "0",
        &Environment::of([false; 3], &[]),
        args,
        |context| act(context, &help),
    )
}

// The daemon's last word on the budgets answers while a daemon listens
// and the word is within the trust, and not once it's older, from a
// shape this one doesn't write, from the future, or once no daemon
// listens, so a stopped daemon's file falls back to a pass of the
// command's own.
#[test]
fn the_budgets_are_answered_from_the_last_pass_while_recent() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let at = crate::time::parse("2026-10-14T12:00:00Z").expect("an instant");
    assert_eq!(written_budgets(&config, at), None);
    let write = |v: u32| {
        let written = json!({"v": v, "at": "2026-10-14T12:00:00Z", "budgets": []});
        std::fs::write(dir.path().join("budgets.json"), written.to_string())
            .expect("the budgets are written");
    };
    write(crate::standing::VERSION);
    assert_eq!(
        written_budgets(&config, at),
        None,
        "a file no daemon listens beside was taken as how the budgets stand"
    );
    let listening =
        std::os::unix::net::UnixListener::bind(config.socket()).expect("a socket to listen on");
    let answered = written_budgets(&config, at + WRITTEN_LASTS).expect("recent enough");
    assert_eq!(answered["budgets"], json!([]), "{answered}");
    assert_eq!(written_budgets(&config, at + WRITTEN_LASTS + 1.0), None);
    assert_eq!(written_budgets(&config, at - 1.0), None);
    write(crate::standing::VERSION + 1);
    assert_eq!(written_budgets(&config, at), None);
    write(crate::standing::VERSION);
    drop(listening);
    assert_eq!(
        written_budgets(&config, at),
        None,
        "a stopped daemon's file was taken as how the budgets stand"
    );
}

// A mistyped command, period or cut is the command line's mistake,
// and says the nearest it knows.
#[test]
fn a_wrong_word_is_a_usage_mistake_naming_the_nearest() {
    let dir = tempfile::tempdir().expect("a folder");
    let command = ran(dir.path(), &["budgts"]);
    assert_eq!(command.exit, Exit::Usage, "{}", command.stderr);
    assert!(command.stderr.contains("budgets"), "{}", command.stderr);
    let cut = ran(dir.path(), &["report", "last", "week", "by", "modle"]);
    assert_eq!(cut.exit, Exit::Usage, "{}", cut.stderr);
    assert!(cut.stderr.contains("model"), "{}", cut.stderr);
    let flag = ran(dir.path(), &["report", "--sesion", "x"]);
    assert_eq!(flag.exit, Exit::Usage, "{}", flag.stderr);
    assert!(flag.stderr.contains("--session"), "{}", flag.stderr);
}

// A command asked with the wrong words, or a flag meant for another,
// is refused before anything is read.
#[test]
fn a_command_asked_wrongly_is_refused() {
    let dir = tempfile::tempdir().expect("a folder");
    let extra = ran(dir.path(), &["refresh", "now"]);
    assert_eq!(extra.exit, Exit::Usage, "{}", extra.stderr);
    let session = ran(dir.path(), &["findings", "--session", "s1"]);
    assert_eq!(session.exit, Exit::Usage, "{}", session.stderr);
    let form = ran(dir.path(), &["budgets", "--format", "csv"]);
    assert_eq!(form.exit, Exit::Usage, "{}", form.stderr);
    let instant = ran(dir.path(), &["tokens", "replay", "noon", "later"]);
    assert_eq!(instant.exit, Exit::Usage, "{}", instant.stderr);
}

// A config that isn't there is missing, one that won't read is a
// config fault, and the file check-config is asked of is its input.
#[test]
fn each_config_fault_has_its_own_exit() {
    let dir = tempfile::tempdir().expect("a folder");
    let help = help();
    let missing = terminal_kit::run(
        &help,
        "0",
        &Environment::of([false; 3], &[("HOME", "/nonexistent")]),
        vec!["findings".to_owned()],
        |context| act(context, &help),
    );
    assert_eq!(missing.exit, Exit::NotFound, "{}", missing.stderr);
    let bad = dir.path().join("bad.json");
    std::fs::write(&bad, "{").expect("the bad config is written");
    let path = bad.display().to_string();
    let unread = ran(dir.path(), &["--config", &path, "findings"]);
    assert_eq!(unread.exit, Exit::Config, "{}", unread.stderr);
    let checked = ran(dir.path(), &["check-config", &path]);
    assert_eq!(checked.exit, Exit::BadInput, "{}", checked.stderr);
    let absent = ran(dir.path(), &["check-config", "/nonexistent/config.json"]);
    assert_eq!(absent.exit, Exit::NotFound, "{}", absent.stderr);
}

// A feed's line that breaks the contract is bad input, said with its
// line; a file that isn't there is missing.
#[test]
fn a_feed_breaking_the_contract_is_bad_input() {
    let dir = tempfile::tempdir().expect("a folder");
    let feed = dir.path().join("feed.jsonl");
    std::fs::write(&feed, "\nnot json\n").expect("the feed is written");
    let path = feed.display().to_string();
    let broken = ran(dir.path(), &["contract", "check", &path]);
    assert_eq!(broken.exit, Exit::BadInput, "{}", broken.stderr);
    assert!(broken.stderr.contains(":2"), "{}", broken.stderr);
    let absent = ran(dir.path(), &["contract", "check", "/nonexistent/feed"]);
    assert_eq!(absent.exit, Exit::NotFound, "{}", absent.stderr);
}

// Going to a session no longer open is its being missing, so the
// shell can tell an ended session from a terminal that failed.
#[test]
fn going_to_a_session_not_open_is_missing() {
    let dir = tempfile::tempdir().expect("a folder");
    let gone = ran(dir.path(), &["sessions", "01a1", "go"]);
    assert_eq!(gone.exit, Exit::NotFound, "{}", gone.stderr);
}

// The words notices wrote before each resource took its own command
// still answer, exactly as the new ones do, since a notice outlives a
// switch.
#[test]
fn the_old_words_answer_as_the_new_ones() {
    let dir = tempfile::tempdir().expect("a folder");
    for (old, new) in [
        (vec!["go", "01a1"], vec!["sessions", "01a1", "go"]),
        (
            vec!["findings", "expect", "burn:s1"],
            vec!["findings", "burn:s1", "expect"],
        ),
    ] {
        let (was, is) = (ran(dir.path(), &old), ran(dir.path(), &new));
        assert_eq!(
            (was.exit, &was.stdout, &was.stderr),
            (is.exit, &is.stdout, &is.stderr),
            "{old:?} should answer as {new:?} does"
        );
    }
}

// A session or a finding that isn't there is missing, and says where to
// look, rather than an empty answer.
#[test]
fn one_session_or_finding_not_there_is_missing() {
    let dir = tempfile::tempdir().expect("a folder");
    let session = ran(dir.path(), &["sessions", "01a1"]);
    assert_eq!(session.exit, Exit::NotFound, "{}", session.stderr);
    assert!(
        session.stderr.contains("spend-watch sessions"),
        "a missing session should say where to look: {}",
        session.stderr
    );
    let finding = ran(dir.path(), &["findings", "burn:s1"]);
    assert_eq!(finding.exit, Exit::NotFound, "{}", finding.stderr);
    assert!(
        finding.stderr.contains("spend-watch findings"),
        "a missing finding should say where to look: {}",
        finding.stderr
    );
}

// Bare `sessions` is the week cut by session, the report's own.
#[test]
fn the_sessions_are_the_week_by_session() {
    let dir = tempfile::tempdir().expect("a folder");
    let sessions = ran(dir.path(), &["sessions", "--json"]);
    let report = ran(dir.path(), &["report", "by", "session", "--json"]);
    assert_eq!(sessions.exit, Exit::Done, "{}", sessions.stderr);
    assert_eq!(
        sessions.stdout, report.stdout,
        "sessions should be the report by session"
    );
}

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
        stream.write_all(answer.as_bytes()).expect("told");
        asked
    })
}

/// How long a stand-in watch is given to answer where it does: its thread
/// may wait its turn past the command's half second on a machine busy with
/// other tests, and a tally refused for being late would pass a test of
/// one refused for its age or its days.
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
    assert!(
        began.elapsed() < Duration::from_secs(2),
        "{:?}",
        began.elapsed()
    );
}

// A watch that answers and closes its end before the command has read
// it all is still heard: macOS refuses a socket's timeout once its peer
// has gone, which once left a whole answer unread. An answer without its
// line break is read to the close, so it's always read past that point.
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
    assert!(
        began.elapsed() < Duration::from_secs(2),
        "{:?}",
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
    // one that is to today is laid out.
    let today = crate::time::Zone::utc().day(now);
    let monday = crate::time::Zone::week_start(today);
    for (to, laid_out) in [(today - 1, false), (today, true)] {
        let asked = telling(dir.path(), &tally_over(now - 120.0, monday, to));
        let told = told_report(&config, Period::ThisWeek, Cut::Budget, now, ANSWERED);
        asked.join().expect("the watch");
        assert_eq!(
            told.is_some(),
            laid_out,
            "a week's tally from {monday} to {to} on {today}"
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

// --wait reads a period's cut whole; anywhere else it would be ignored
// without a word, so it's refused.
#[test]
fn a_wait_with_nothing_to_wait_for_is_refused() {
    let dir = tempfile::tempdir().expect("a folder");
    let waited = ran(dir.path(), &["report", "today", "by", "budget", "--wait"]);
    assert_eq!(
        waited.exit,
        Exit::Done,
        "a period cut one way refused its wait: {}",
        waited.stderr
    );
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
    assert!(
        took < READ_WITHIN + Duration::from_secs(2),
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
            |context| cut_off(context, &config, "today/budget", Period::Today, Cut::Budget),
        )
    };
    let nothing = cut_short();
    assert_eq!(nothing.exit, Exit::TryAgain, "{}", nothing.stderr);
    assert_eq!(last_written(&config, "today/budget"), None);
    assert!(nothing.stderr.contains("nothing"), "{}", nothing.stderr);
    // A name the watch wrote as a log gave it may hold the terminal's
    // escapes, and they're left out of what's given.
    let written = json!({"reports": {"today/budget": {
        "markdown": "## Spend today by budget\u{1b}]0;owned\u{7}\u{1b}[2J\n",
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
            |context| cut_off(context, &config, "x", period, Cut::Machine),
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

// Asking a daemon that isn't running is its being unavailable, so a
// caller can tell it from a failure of the ask itself.
#[test]
fn a_daemon_not_running_is_unavailable() {
    let dir = tempfile::tempdir().expect("a folder");
    let refreshed = ran(dir.path(), &["refresh", "--json"]);
    assert_eq!(refreshed.exit, Exit::Unavailable, "{}", refreshed.stderr);
    let said: Value = serde_json::from_str(&refreshed.stderr).expect("the error is JSON");
    assert_eq!(said["exit"], 69, "{said}");
}

// A second spend-watch can't import while one holds the history, and
// says to try again rather than that it failed.
#[test]
fn an_import_beside_a_running_daemon_is_to_try_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let _held = crate::daemon::lock(&dir.path().join("state")).expect("the lock is free");
    let imported = ran(dir.path(), &["import"]);
    assert_eq!(imported.exit, Exit::TryAgain, "{}", imported.stderr);
}

// A watch run beside one answering on the socket is told at once that
// one is running, rather than waiting ten minutes to take over from it.
// The watch runs on a thread of its own so one that waits fails this
// test in seconds rather than hanging the suite; the thread is left to
// the process's end then, since nothing can stop a watch from outside.
#[test]
fn a_watch_beside_a_running_one_is_to_try_again_at_once() {
    let dir = tempfile::tempdir().expect("a folder");
    let _listening = std::os::unix::net::UnixListener::bind(dir.path().join("socket"))
        .expect("the socket is bound");
    let (said, heard) = std::sync::mpsc::channel();
    let path = dir.path().to_owned();
    std::thread::spawn(move || {
        // The test has stopped listening only when it already failed.
        let _ = said.send(ran(&path, &["run"]));
    });
    let started = match heard.recv_timeout(AT_ONCE) {
        Ok(started) => started,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            panic!("a second watch waited beside a running one")
        }
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            panic!("the second watch panicked rather than answer")
        }
    };
    assert_eq!(started.exit, Exit::TryAgain, "{}", started.stderr);
}

/// How long a refusal said at once may take, even on a busy builder.
const AT_ONCE: std::time::Duration = std::time::Duration::from_secs(5);

// A watch whose wait for a held lock ran out, and a reader that met a
// busy history, are each to try again rather than told they failed.
#[test]
fn a_held_lock_past_the_wait_and_a_busy_history_are_to_try_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let state = dir.path().join("state");
    let _held = crate::daemon::lock(&state).expect("the lock is free");
    let refused = crate::daemon::lock(&state).expect_err("a second taking of the lock is refused");
    assert_eq!(
        stopped(refused).exit,
        Exit::TryAgain,
        "a watch whose wait ran out on a held lock was told it failed"
    );
    assert_eq!(
        stopped("database is locked".to_owned()).exit,
        Exit::TryAgain,
        "a watch whose wait ran out on a busy history was told it failed"
    );
    assert_eq!(
        unread("database is locked".to_owned()).exit,
        Exit::TryAgain,
        "a reader that met a busy history was told it can't be read"
    );
    assert_eq!(
        unread("file is not a database".to_owned()).exit,
        Exit::Failed,
        "a history that doesn't read was taken for a busy one"
    );
}

// The daemon brings an older history up to date as it starts, holding it
// for minutes on a large one, so a read meanwhile is to try again: not an
// unreadable history, and not a second move of it from under the daemon.
#[test]
fn a_read_while_the_daemon_moves_the_history_is_to_try_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = config_in(dir.path()).history();
    History::open(&path)
        .expect("a history is made")
        .db
        .execute("UPDATE meta SET value = '9' WHERE key = 'schema'", [])
        .expect("its shape is set back");
    let _held = crate::daemon::lock(&dir.path().join("state")).expect("the lock is free");
    let read = ran(dir.path(), &["findings"]);
    assert_eq!(read.exit, Exit::TryAgain, "{}", read.stderr);
    assert!(
        read.stderr.contains("systemctl --user status spend-watch"),
        "a lock that lasts wasn't pointed at the daemon: {}",
        read.stderr
    );
    assert_eq!(
        History::older(&path),
        Some(9),
        "the read moved the history from under the daemon"
    );
}

// A period's cut of a history of an older shape goes past the deadline
// to the read that moves it, so a move isn't cut off partway: with no
// daemon it moves the history itself, and beside one that's moving it,
// it's to try again for that rather than for a slow read.
#[test]
fn a_cut_of_a_history_of_an_older_shape_moves_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = config_in(dir.path()).history();
    History::open(&path)
        .expect("a history is made")
        .db
        .execute_batch(
            "DROP TRIGGER waste_hours_add; DROP TRIGGER waste_hours_take; DROP TABLE waste_hours;
             DROP TRIGGER hour_moves_add; DROP TRIGGER hour_moves_take; DROP TABLE hour_moves;
             DROP INDEX turns_once; DROP INDEX refusals_once; DROP INDEX unresolved_once;
             ALTER TABLE sessions DROP COLUMN machine;
             UPDATE meta SET value = '9' WHERE key = 'schema';",
        )
        .expect("the history is set back to the ninth shape");
    let held = crate::daemon::lock(&dir.path().join("state")).expect("the lock is free");
    let beside = ran(dir.path(), &["report", "today", "by", "budget"]);
    drop(held);
    assert_eq!(beside.exit, Exit::TryAgain, "{}", beside.stderr);
    assert!(
        beside
            .stderr
            .contains("systemctl --user status spend-watch"),
        "cut off for another reason: {}",
        beside.stderr
    );
    assert_eq!(
        History::older(&path),
        Some(9),
        "moved from under the daemon"
    );
    let alone = ran(dir.path(), &["report", "today", "by", "budget"]);
    assert_eq!(alone.exit, Exit::Done, "{}", alone.stderr);
    assert_eq!(
        History::older(&path),
        None,
        "the cut left the history in its old shape"
    );
}

// Beside a daemon that holds a history of this shape, a read reads.
#[test]
fn a_read_beside_a_running_daemon_reads() {
    let dir = tempfile::tempdir().expect("a folder");
    History::open(&config_in(dir.path()).history()).expect("a history is made");
    let _held = crate::daemon::lock(&dir.path().join("state")).expect("the lock is free");
    let read = ran(dir.path(), &["findings"]);
    assert_eq!(read.exit, Exit::Done, "{}", read.stderr);
}

// With no daemon, a read of a history of the ninth shape moves it itself
// and then reads, rather than waiting on a daemon that isn't there to
// move it.
#[test]
fn a_read_with_no_daemon_moves_the_history_itself() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = config_in(dir.path()).history();
    History::open(&path)
        .expect("a history is made")
        .db
        .execute_batch(
            "DROP TRIGGER waste_hours_add; DROP TRIGGER waste_hours_take; DROP TABLE waste_hours;
             DROP TRIGGER hour_moves_add; DROP TRIGGER hour_moves_take; DROP TABLE hour_moves;
             DROP INDEX turns_once; DROP INDEX refusals_once; DROP INDEX unresolved_once;
             ALTER TABLE sessions DROP COLUMN machine;
             UPDATE meta SET value = '9' WHERE key = 'schema';",
        )
        .expect("the history is set back to the ninth shape");
    let read = ran(dir.path(), &["findings"]);
    assert_eq!(read.exit, Exit::Done, "{}", read.stderr);
    assert_eq!(
        History::older(&path),
        None,
        "the read left the history in its old shape"
    );
}

fn long_finding() -> crate::findings::Finding {
    serde_json::from_value(json!({
        "key": "burn:2026-11-14", "detector": "burn", "severity": "note",
        "title": "a burn in a quest whose title runs well past a narrow terminal",
        "detail": "$138 in the last hour against $47 in a working hour; past what eight weeks crossed",
        "dollars": 138.0, "surprise": 2.0, "badge": "$138/h",
        "session": null, "quest": null, "action": null, "cap": false,
    }))
    .expect("a finding this test writes reads")
}

// A long title hangs under its own first word and a long detail keeps its
// inset, so neither runs past a narrow terminal, as a burn's did at 80.
#[test]
fn a_long_finding_wraps_under_its_words() {
    let said = said_finding(&long_finding(), terminal_kit::layout::Room::Cells(40));
    let lines: Vec<&str> = said.lines().collect();
    let past: Vec<&&str> = lines
        .iter()
        .filter(|line| line.chars().count() > 40)
        .collect();
    assert!(past.is_empty(), "lines past 40 cells: {past:?}\n{said}");
    assert!(
        lines[0].starts_with("note: a burn"),
        "the title follows its severity:\n{said}"
    );
    assert!(
        lines[1].starts_with("      "),
        "the title's next line hangs under it:\n{said}"
    );
    assert_eq!(
        lines.last(),
        Some(&"  key burn:2026-11-14"),
        "the key is last:\n{said}"
    );
}

// Into a pipe a finding is three lines, so grep finds a title whole.
#[test]
fn a_finding_into_a_pipe_keeps_each_part_on_one_line() {
    let said = said_finding(&long_finding(), terminal_kit::layout::Room::Unbounded);
    assert_eq!(
        said.lines().count(),
        3,
        "title, detail and key, one line each:\n{said}"
    );
}
