//! The command line's tests: each refusal and exit, run through the kit
//! as a caller would see them.

use super::*;
use terminal_kit::{Ending, Environment};

pub(super) fn config_in(dir: &Path) -> Config {
    serde_json::from_value(json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": dir.join("state"), "zone": "UTC", "runtime": dir,
    }))
    .expect("a config this test writes reads")
}

/// The command run over a line, in a pipe, with its config in `dir`.
pub(super) fn ran(dir: &Path, line: &[&str]) -> Ending {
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
    let flag = ran(dir.path(), &["budgets", "--sesion", "x"]);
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

// `--wait` is listed under `report` alone, and one reading takes it for
// every leaf: `sessions` is the report by session, and waits as it does.
// The kit refuses only an option no level lists, so the line still
// starts, and where the wait has no place it's this command's reading
// that says so, in its own words.
#[test]
fn wait_is_read_by_the_commands_own_reading_at_every_leaf() {
    let dir = tempfile::tempdir().expect("a folder");
    let (waited, plain) = (
        ran(dir.path(), &["sessions", "--wait", "--json"]),
        ran(dir.path(), &["sessions", "--json"]),
    );
    assert_eq!(
        (waited.exit, &waited.stdout),
        (plain.exit, &plain.stdout),
        "sessions --wait didn't end as sessions does: {}",
        waited.stderr
    );
    for (line, reason) in [
        (&["--wait"][..], "--wait is for a period cut one way alone"),
        (&["budgets", "--wait"], "--wait is for reports alone"),
    ] {
        let refused = ran(dir.path(), line);
        assert_eq!(refused.exit, Exit::Usage, "{line:?}: {}", refused.stderr);
        assert!(
            refused.stderr.contains(reason),
            "{line:?} wasn't refused by the command's own reading: {}",
            refused.stderr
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

/// Writes the config `ran` reads under `dir`, its sessions at
/// `dir`'s `sessions`, and answers it as read.
fn sessions_in(dir: &Path) -> Config {
    let written = json!({
        "sessions": dir.join("sessions"), "runs": "/none", "registry": dir,
        "quests": "/none", "state": dir.join("state"), "zone": "UTC", "runtime": dir,
    });
    std::fs::write(dir.join("config.json"), written.to_string()).expect("the config is written");
    serde_json::from_value(written).expect("a config this test writes reads")
}

// An import that couldn't list this machine's own sessions read none of
// them: it fails, and says the logs weren't read rather than that the
// history couldn't be, with how many turns the history holds, since
// every other log was read first. One that passed over a folder among
// them ends well and says how many, to a person and to a program,
// where it said its turns as if all were read.
// The words are read from the function that makes them, since a
// command's own answer goes to the process's output and not the kit's.
#[test]
fn an_import_says_what_it_couldnt_list() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = sessions_in(dir.path());
    let sessions = config.sessions.clone();
    std::os::unix::fs::symlink("sessions", &sessions).expect("sessions that lead to themselves");
    let barred = ran(dir.path(), &["import"]);
    assert_eq!(barred.exit, Exit::Failed, "{}", barred.stderr);
    assert!(
        barred.stderr.contains("pi's logs couldn't all be read")
            && barred.stderr.contains("this machine's own sessions")
            && barred.stderr.contains("; the history holds 0 turns")
            && !barred.stderr.contains("the history couldn't be read"),
        "an import over sessions it couldn't list didn't say so: {}",
        barred.stderr
    );
    std::fs::remove_file(&sessions).expect("the sessions' link is removed");
    std::fs::create_dir(&sessions).expect("the sessions are made");
    let history = History::memory();
    assert_eq!(
        crate::daemon::catch_up(&history, &config),
        Ok(0),
        "a whole import's read counted something passed over"
    );
    std::os::unix::fs::symlink("project", sessions.join("project")).expect("a project barred");
    assert_eq!(
        crate::daemon::catch_up(&history, &config),
        Ok(1),
        "an import's read didn't count the folder it passed over"
    );
    let short = ran(dir.path(), &["import"]);
    assert_eq!(short.exit, Exit::Done, "{}", short.stderr);
    assert_eq!(
        [
            imported(3, 1.26, 0),
            imported(3, 1.26, 1),
            imported(3, 1.26, 2)
        ],
        [
            "3 turns held, read in 1.3 s.\n",
            "3 turns held, read in 1.3 s. 1 log or folder couldn't be read and was passed over.\n",
            "3 turns held, read in 1.3 s. 2 logs or folders couldn't be read and were passed \
             over.\n",
        ],
        "an import didn't say how many logs or folders its read passed over"
    );
    assert_eq!(
        import_facts(3, 1.25, 2),
        json!({"turns": 3, "read_seconds": 1.25, "passed_over": 2}),
        "an import didn't answer a program how many logs or folders its read passed over"
    );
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

// A period's cut of a history of an older shape is read with no deadline,
// by the read that moves it, so a move isn't cut off partway: with no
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

// Beside a daemon, a read and a period's cut that find the history
// damaged leave it where it is for the daemon to build again, and are to
// try again, so neither sets it aside from under the daemon.
#[test]
fn a_damaged_history_beside_a_daemon_is_left_to_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = config_in(dir.path()).history();
    std::fs::create_dir_all(path.parent().expect("a state folder")).expect("it's made");
    let damaged = b"not a history, though it holds what one did".repeat(200);
    std::fs::write(&path, &damaged).expect("the damaged history is written");
    let _held = crate::daemon::lock(&dir.path().join("state")).expect("the lock is free");
    for line in [&["findings"][..], &["report", "today", "by", "budget"]] {
        let read = ran(dir.path(), line);
        assert_eq!(read.exit, Exit::TryAgain, "{line:?}: {}", read.stderr);
        // Only the words a history left for its holder gives point at a
        // restart; a busy one points at trying again in a moment.
        assert!(
            read.stderr.contains("systemctl --user restart spend-watch"),
            "{line:?} wasn't told a restart builds the history: {}",
            read.stderr
        );
        assert_eq!(
            std::fs::read(&path).expect("the history is still there"),
            damaged,
            "{line:?} moved or wrote over the damaged history"
        );
    }
    let mut left: Vec<_> = std::fs::read_dir(path.parent().expect("a state folder"))
        .expect("the state folder reads")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    left.sort();
    assert_eq!(
        left,
        ["history.db", "lock"],
        "a reader set the history aside"
    );
}

// With no daemon, a period's cut that finds the history damaged builds it
// again in the read with no deadline, so the build isn't cut off partway.
#[test]
fn a_cut_of_a_damaged_history_with_no_daemon_builds_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = config_in(dir.path()).history();
    std::fs::create_dir_all(path.parent().expect("a state folder")).expect("it's made");
    std::fs::write(&path, b"not a history".repeat(400)).expect("it's written");
    let read = ran(dir.path(), &["report", "today", "by", "budget"]);
    assert_eq!(read.exit, Exit::Done, "{}", read.stderr);
    History::open_taking(&path, || -> Result<Option<()>, String> {
        panic!("the cut left a history that doesn't read")
    })
    .expect("the history built again reads");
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
