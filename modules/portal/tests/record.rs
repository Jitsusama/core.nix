//! The program the window runs for `:Record`, run as the binary: a
//! session's record written as a page from its log in a folder of
//! the test's own, and written on as the log grows; and how it ends
//! for a session with no log there, which the window tells by its
//! code from any other end. Run as the binary since the window runs
//! it so, and goes by what it writes and how it ends alone. A
//! session with no log there is asked of the node at the socket it's
//! named (`afar`).

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use test_pace::Timed;

#[path = "record/afar.rs"]
mod afar;

/// How long an idle host may take to start the program and have it
/// read a log of a few lines, or read again one it looks at four
/// times a second.
const PATIENCE: Duration = Duration::from_secs(10);

/// A sessions folder of one test's own, gone again once the test is.
struct Folder(PathBuf);

impl Folder {
    /// An empty one, named for `test`.
    fn of(test: &str) -> Self {
        let named = format!("portal-record-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder is made");
        Self(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The program asked for `session`, with pi's logs looked for under
/// `folder`, and nothing else in its environment but where it says
/// what comes of a record: a socket of the test's own, where one
/// is bound, and never the journal of the machine it runs on.
fn asked(folder: &Folder, session: &str) -> Command {
    let mut program = Command::new(env!("CARGO_BIN_EXE_portal-record"));
    program.arg(session).env_clear();
    program.env("PI_CODING_AGENT_SESSION_DIR", &folder.0);
    program.env("PORTAL_JOURNAL", folder.0.join(JOURNAL));
    program
}

/// What the journal's socket is called under a test's folder.
const JOURNAL: &str = "journal";

/// A socket standing in for the login's journal under `folder`,
/// bound before the program starts so its first entry is heard.
fn journal(folder: &Folder) -> UnixDatagram {
    let heard = UnixDatagram::bind(folder.0.join(JOURNAL)).expect("a socket to hear on");
    let waited = heard.set_read_timeout(Some(PATIENCE));
    waited.expect("a wait that ends");
    heard
}

/// The next `many` entries the program sent to the journal, fewer
/// where an idle host's time passes with none, and the word each
/// says it is of a record's.
fn recorded(heard: &UnixDatagram, many: usize) -> (Vec<String>, Vec<String>) {
    let mut entry = vec![0; 64 * 1024];
    let (mut entries, mut words) = (Vec::new(), Vec::new());
    while let Some(read) = (entries.len() < many)
        .then(|| heard.recv(&mut entry).ok())
        .flatten()
    {
        let said = String::from_utf8_lossy(&entry[..read]).into_owned();
        let word = said
            .lines()
            .find_map(|line| line.strip_prefix("PORTAL_RECORDED="));
        words.push(word.unwrap_or_default().to_owned());
        entries.push(said);
    }
    (entries, words)
}

/// The program running, and each row it writes as it writes it.
struct Running {
    program: Child,
    rows: Receiver<String>,
    written: Vec<String>,
}

impl Running {
    fn start(mut asked: Command) -> Self {
        let mut program = asked
            .stdout(Stdio::piped())
            .spawn()
            .expect("the program runs");
        let out = program.stdout.take().expect("what it writes is piped");
        Self::heard(program, out)
    }

    /// Starts it writing to a terminal of the test's own, `wide`
    /// squares across, as the window runs it.
    fn on_a_terminal(mut asked: Command, wide: u16) -> Self {
        let (ours, its) = terminal(wide);
        let program = asked.stdout(its).spawn().expect("the program runs");
        Self::heard(program, ours)
    }

    /// The `program` and each row it writes to `out`.
    fn heard(program: Child, out: impl Read + Send + 'static) -> Self {
        let (tell, rows) = mpsc::channel();
        thread::spawn(move || {
            for row in BufReader::new(out).lines().map_while(Result::ok) {
                // A test that has ended hears nothing more.
                let _ = tell.send(row);
            }
        });
        Self {
            program,
            rows,
            written: Vec::new(),
        }
    }

    /// Hears what it writes until a row holds `wanted`, by the time
    /// an idle host has.
    fn until(&mut self, wanted: &str) {
        let started = Timed::start();
        while !self.written.iter().any(|row| row.contains(wanted)) {
            assert!(
                started.within(PATIENCE),
                "it never wrote {wanted:?}, and wrote {:?}: it {}",
                self.written,
                started.said(PATIENCE)
            );
            if let Ok(row) = self.rows.recv_timeout(Duration::from_millis(100)) {
                self.written.push(row);
            }
        }
    }

    /// The code it ended with, by the time an idle host has.
    fn ended(&mut self) -> Option<i32> {
        let started = Timed::start();
        loop {
            if let Some(ended) = self.program.try_wait().expect("it is asked after") {
                return ended.code();
            }
            assert!(started.within(PATIENCE), "it never ended");
            thread::sleep(Duration::from_millis(10));
        }
    }
}

/// A terminal `wide` squares across: the end its holder reads, and
/// the end a program writes to.
fn terminal(wide: u16) -> (fs::File, OwnedFd) {
    let (mut ours, mut its) = (0, 0);
    let mut size = libc::winsize {
        ws_row: 24,
        ws_col: wide,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // Each is asked for as one that may be written, which macOS
    // has them be and Linux takes as well.
    let (name, set) = (std::ptr::null_mut(), std::ptr::null_mut());
    // SAFETY: the two numbers and the size are this function's own
    // and outlive the call, and no name or settings are asked for.
    let opened = unsafe { libc::openpty(&raw mut ours, &raw mut its, name, set, &raw mut size) };
    assert_eq!(opened, 0, "a terminal is opened");
    // SAFETY: each is an open descriptor nothing else holds.
    let (ours, its) = unsafe { (fs::File::from_raw_fd(ours), OwnedFd::from_raw_fd(its)) };
    // The holder's end is kept as a copy of it, which no program
    // started here is handed as the end first opened is: one that
    // held its own terminal's far end would keep it from going.
    let ours = ours.try_clone().expect("the holder's end is copied");
    (ours, its)
}

impl Drop for Running {
    /// It runs until its terminal goes, which a pipe never does.
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

/// Session s1's log under `folder`, holding `entries` a line each.
fn logged(folder: &Folder, entries: &[Value]) -> PathBuf {
    let log = folder.0.join("--src--/2026-12-10T21-36-00-000Z_s1.jsonl");
    fs::create_dir_all(log.parent().expect("a log is in a folder")).expect("its folder");
    let lines: Vec<String> = entries.iter().map(|entry| format!("{entry}\n")).collect();
    fs::write(&log, lines.concat()).expect("a log is written");
    log
}

/// A log of s1 under `folder` that holds his first words, «Run the
/// gate».
fn first_words(folder: &Folder) -> PathBuf {
    let entries = [
        json!({"type": "session", "version": 3, "cwd": "/src"}),
        json!({"type": "message", "id": "e1", "parentId": null,
            "message": {"role": "user", "content": "Run the gate"}}),
    ];
    logged(folder, &entries)
}

/// The program running on a log of s1 that holds his first words,
/// once it has written them; and the log.
fn begun(folder: &Folder) -> (Running, PathBuf) {
    let log = first_words(folder);
    let mut running = Running::start(asked(folder, "s1"));
    running.until("Run the gate");
    (running, log)
}

/// Adds the model's answer to his first words, «It passed.», to the
/// log.
fn answers(log: &Path) {
    let replied = json!({"type": "message", "id": "e2", "parentId": "e1",
        "message": {"role": "assistant", "content": [{"type": "text", "text": "It passed."}]}});
    added(log, &replied);
}

/// Adds `entry` to the log, a line.
fn added(log: &Path, entry: &Value) {
    let mut held = fs::OpenOptions::new()
        .append(true)
        .open(log)
        .expect("a log");
    writeln!(held, "{entry}").expect("a line is added");
}

#[test]
fn a_session_s_log_is_written_as_a_page_and_written_on_as_it_grows() {
    let folder = Folder::of("grows");
    let (mut running, log) = begun(&folder);
    answers(&log);
    running.until("It passed.");
}

/// What begins an update a terminal draws only once it has ended,
/// and what ends it.
const BEGUN: &str = "\u{1b}[?2026h";
const ENDED: &str = "\u{1b}[?2026l";

#[test]
fn a_page_s_first_rows_are_one_update_of_a_terminal_s_and_a_pipe_s_as_they_are() {
    let folder = Folder::of("at-once");
    let log = first_words(&folder);
    let mut running = Running::on_a_terminal(asked(&folder, "s1"), 139);
    running.until("Run the gate");
    answers(&log);
    running.until("It passed.");
    let written = running.written.join("\n");
    let at = |words: &str| written.find(words).unwrap_or(usize::MAX);
    assert!(
        at(BEGUN) < at("Run the gate") && at("Run the gate") < at(ENDED),
        "his first words came outside the update: {written:?}"
    );
    assert!(
        at(ENDED) < at("It passed."),
        "the update never ended before the page grew: {written:?}"
    );
    // A row the page gains is written as it comes: the terminal
    // holds the page by then, and is drawn at its end.
    let updates = written.matches(BEGUN).count();
    assert_eq!(updates, 1, "a row gained was an update too: {written:?}");
    // A pipe draws nothing, and is written no word of an update.
    let piped = Folder::of("at-once-piped");
    let (running, _) = begun(&piped);
    let held = running.written.iter().any(|row| row.contains(BEGUN));
    assert!(!held, "a pipe was written an update: {:?}", running.written);
}

#[test]
fn a_log_s_newest_entries_are_a_terminal_s_page_before_the_whole_and_no_pipe_s() {
    let folder = Folder::of("newest-here");
    // The talk began in a log this one rolled over from, read after
    // this one's end: the harness carried his first words here from it.
    let log = first_words(&folder);
    let older = log.with_file_name("2026-12-09T21-36-00-000Z_s0.jsonl");
    let began = json!({"type": "message", "id": "e0", "parentId": null,
        "message": {"role": "user", "content": "Start the day"}});
    let carried = json!({"type": "message", "id": "e1", "parentId": "e0",
        "message": {"role": "user", "content": "Run the gate"}});
    fs::write(&older, format!("{began}\n{carried}\n")).expect("the log before is written");
    let rolled = json!({"type": "custom", "id": "r1", "customType": "session-rollover",
        "data": {"parentSession": older, "parentLeaf": "e1"}});
    added(&log, &rolled);
    let heard = journal(&folder);
    let mut running = Running::on_a_terminal(asked(&folder, "s1"), 139);
    running.until("Start the day");
    // The journal is told of that first page, and then of the whole.
    let (entries, words) = recorded(&heard, 3);
    assert_eq!(words, ["asked", "page", "whole"], "said: {entries:?}");
    let of = ", the end of its log here\n";
    assert!(entries[1].contains(of), "what its page was of: {entries:?}");
    let written = running.written.join("\n");
    let at = |words: &str| written.find(words).unwrap_or(usize::MAX);
    let (owed, newest) = (at("still being read"), at("Run the gate"));
    assert!(
        owed < newest && newest < at("Start the day"),
        "its newest first, under what is owed: {written:?}"
    );
    // The whole takes that page's place, and owes nothing.
    let owed = written.matches("still being read").count();
    assert_eq!(owed, 1, "the whole says more is owed: {written:?}");
    running.written.clear();
    running.until("Run the gate");
    // A pipe keeps what it is written, and is written the whole.
    let mut piped = Running::start(asked(&folder, "s1"));
    piped.until("Run the gate");
    let owed = |row: &String| row.contains("still being read");
    let any = piped.written.iter().any(owed);
    assert!(!any, "a pipe was told more is owed: {:?}", piped.written);
}

#[test]
fn when_he_typed_a_thing_is_said_over_it_as_the_machine_s_zone_reads_the_moment() {
    let folder = Folder::of("when");
    let entries = [
        json!({"type": "session", "version": 3, "cwd": "/src"}),
        json!({"type": "message", "id": "e1", "message": {"role": "user",
            "content": "Run the gate", "timestamp": 1_733_234_401_000_i64}}),
    ];
    logged(&folder, &entries);
    // Two in the afternoon at Greenwich on Tuesday the third of
    // December 2024, read five hours behind it: a zone said whole by
    // its name, so the case reads no file of zones.
    let mut asked = asked(&folder, "s1");
    asked.env("TZ", "EST5");
    let mut running = Running::start(asked);
    running.until("Tue 3 Dec 09:00");
    running.until("Run the gate");
}

#[test]
fn a_terminal_resized_at_the_width_it_had_isn_t_written_the_page_again() {
    let folder = Folder::of("resized");
    let (mut running, log) = begun(&folder);
    // A pipe says no width before the signal or after it, as a
    // terminal made another height alone says the one it had.
    let program = libc::pid_t::try_from(running.program.id()).expect("its number");
    // SAFETY: it signals the one program this test started and
    // still holds, and takes no pointer.
    let told = unsafe { libc::kill(program, libc::SIGWINCH) };
    assert_eq!(told, 0, "the program is told its terminal was resized");
    answers(&log);
    running.until("It passed.");
    let first = |row: &&String| row.contains("Run the gate");
    let times = running.written.iter().filter(first).count();
    assert_eq!(times, 1, "written again: {:?}", running.written);
}

#[test]
fn a_session_with_no_log_on_this_machine_ends_it_as_not_found() {
    let folder = Folder::of("nowhere");
    let ran = asked(&folder, "s1").output().expect("the program runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    // The code the window says a record on another machine by
    // (`terminal_kit::Exit::NotFound`).
    assert_eq!(ran.status.code(), Some(66), "how it ended: {said}");
    let nowhere = "no log of s1 is on this machine";
    assert!(said.contains(nowhere), "what it said: {said:?}");
    assert_eq!(ran.stdout, b"", "it wrote a page of no log");
    // With no session named it's told how it's asked.
    let unasked = asked(&folder, "s1").arg("s2").output().expect("it runs");
    assert_eq!(unasked.status.code(), Some(64), "two sessions named");
    let unasked = asked(&folder, "s1").arg("--node").output();
    let unasked = unasked.expect("it runs");
    assert_eq!(unasked.status.code(), Some(64), "an option it doesn't take");
    let unasked = asked(&folder, "s1").args(["--keeps", "many"]).output();
    let unasked = unasked.expect("it runs");
    assert_eq!(unasked.status.code(), Some(64), "rows that are no count");
    // A log that goes from under its page ends it the same.
    let (mut running, log) = begun(&folder);
    fs::remove_file(log).expect("the log is removed");
    assert_eq!(running.ended(), Some(66), "how a log gone ended it");
}

#[test]
fn a_record_longer_than_its_terminal_keeps_says_how_many_rows_came_before() {
    let folder = Folder::of("long");
    let said = |nth: usize| {
        let text = format!("reply {nth}");
        json!({"type": "message", "id": format!("e{nth}"), "message":
            {"role": "assistant", "content": [{"type": "text", "text": text}]}})
    };
    logged(&folder, &(1..=12).map(said).collect::<Vec<Value>>());
    let mut asked = asked(&folder, "s1");
    asked.args(["--keeps", "10"]);
    let mut running = Running::start(asked);
    running.until("reply 12");
    let first = running.written.first().expect("a first row");
    let before = "5 rows came before these, and aren't kept here";
    assert!(first.contains(before), "its first row: {first:?}");
    let oldest = running.written.iter().any(|row| row.contains("reply 5"));
    assert!(!oldest, "a row not kept was written: {:?}", running.written);
}

#[test]
fn what_comes_of_a_log_s_record_is_told_the_journal_with_its_session() {
    let folder = Folder::of("journalled-here");
    let heard = journal(&folder);
    // A terminal's first page of a log read whole is all of it.
    first_words(&folder);
    let _running = Running::on_a_terminal(asked(&folder, "s1"), 139);
    let (entries, words) = recorded(&heard, 3);
    assert_eq!(words, ["asked", "page", "whole"], "said: {entries:?}");
    let of = ", its whole log here\n";
    assert!(entries[1].contains(of), "its page: {entries:?}");
}

#[test]
fn a_log_here_that_holds_no_line_yet_is_a_page_that_gains_and_no_node_s_to_say_none_of() {
    let folder = Folder::of("nothing-here");
    let heard = journal(&folder);
    let log = logged(
        &folder,
        &[json!({"type": "session", "version": 3, "cwd": "/src"})],
    );
    // Into a pipe, which a talk a node said none of would end.
    let mut running = Running::start(asked(&folder, "s1"));
    let (entries, words) = recorded(&heard, 3);
    assert_eq!(words, ["asked", "page", "whole"], "said: {entries:?}");
    let typed = json!({"role": "user", "content": "Run the gate"});
    added(
        &log,
        &json!({"type": "message", "id": "e1", "message": typed}),
    );
    running.until("Run the gate");
}

/// The program given `notes` in a file under `folder`, as the window
/// hands them over, each word ended by a NUL, with nothing in its
/// environment but the zone its clock reads the time in.
fn told(folder: &Folder, notes: &[&str]) -> Command {
    let file = folder.0.join("notes");
    let words: String = notes.iter().flat_map(|word| [word, "\0"]).collect();
    fs::write(&file, words).expect("the notes are written");
    let mut program = Command::new(env!("CARGO_BIN_EXE_portal-record"));
    program.arg("--notes").arg(file).env_clear();
    program.env("TZ", "UTC");
    program
}

#[test]
fn notes_are_read_from_their_file_once_and_written_as_a_page_into_a_pipe() {
    let folder = Folder::of("notes");
    let notes = [
        ["1797000362", "the gate", "no command foo"],
        ["1797000400", "walk", "nothing sent"],
    ];
    let mut program = told(&folder, &notes.concat());
    let ran = program.output().expect("the program runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(0), "how it ended: {said}");
    // Nothing reads them twice, so the file is gone once they are
    // read, and asked again there is none to read.
    let left = folder.0.join("notes").exists();
    assert!(!left, "the file of notes was left behind");
    let again = program.output().expect("the program runs");
    let said = String::from_utf8_lossy(&again.stderr);
    assert_eq!(again.status.code(), Some(1), "no file: {said}");
    assert!(said.contains("couldn't be read"), "what it said: {said:?}");
    let page = String::from_utf8_lossy(&ran.stdout);
    let rows = [
        " Fri 11 Dec",
        " 14:46:02  the gate  no command foo",
        " 14:46:40  walk      nothing sent",
    ];
    for row in rows {
        assert!(page.contains(row), "no row {row:?}: {page:?}");
    }
    // With none to write the page says so, and is still a page.
    let none = told(&folder, &[]).output().expect("the program runs");
    assert_eq!(none.status.code(), Some(0), "no notes at all");
    let page = String::from_utf8_lossy(&none.stdout);
    assert!(page.contains("told you nothing yet"), "the page: {page:?}");
}

#[test]
fn notes_that_aren_t_three_words_each_or_come_with_a_session_are_asked_wrongly() {
    let folder = Folder::of("notes-not-threes");
    let ran = told(&folder, &["1797000362", "the gate"]).output();
    let ran = ran.expect("the program runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "two words: {said}");
    assert!(
        said.contains("three words a note"),
        "what it said: {said:?}"
    );
    assert_eq!(ran.stdout, b"", "it wrote a page of no notes");
    let ran = told(&folder, &["noon", "the gate", "said"]).output();
    let ran = ran.expect("the program runs");
    assert_eq!(ran.status.code(), Some(64), "a when that is no count");
    let ran = told(&folder, &[]).arg("s1").output();
    let ran = ran.expect("the program runs");
    assert_eq!(ran.status.code(), Some(64), "a session and notes");
    // A link laid where the file is named is followed to nothing.
    let file = folder.0.join("notes");
    fs::write(folder.0.join("his"), "1797000362\0his\0own\0").expect("a file is written");
    std::os::unix::fs::symlink(folder.0.join("his"), &file).expect("a link is laid");
    let mut linked = Command::new(env!("CARGO_BIN_EXE_portal-record"));
    let ran = linked.arg("--notes").arg(&file).env_clear().output();
    let ran = ran.expect("the program runs");
    assert_eq!(ran.status.code(), Some(1), "a link was read through");
    assert_eq!(ran.stdout, b"", "it wrote a page from a link");
    assert!(
        folder.0.join("his").exists(),
        "what the link named was removed"
    );
}
