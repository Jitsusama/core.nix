//! The program the window runs for `:Record`, run as the binary: a
//! session's record written as a page from its log in a folder of
//! the test's own, and written on as the log grows; and how it ends
//! for a session with no log there, which the window tells by its
//! code from any other end. Run as the binary since the window runs
//! it so, and goes by what it writes and how it ends alone. A
//! session with no log there is asked of the node at the socket it's
//! named, which a socket of the test's own stands in for, answering
//! as mycelium's PROTOCOL.md has a node answer an ask for entries:
//! no node is run.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::net::{UnixDatagram, UnixListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use test_pace::Timed;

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

/// What a stand-in node is given as a line to say nothing more of
/// an answer and not hang up, for longer than any case waits.
const HOLD: &str = "hold";

/// A node standing in at a socket under `folder`: it answers each
/// ask in turn with the lines given for it and hangs up. Gives the
/// socket.
fn node(folder: &Folder, answers: Vec<Vec<String>>) -> PathBuf {
    let socket = folder.0.join("node");
    let listener = UnixListener::bind(&socket).expect("a socket is bound");
    thread::spawn(move || {
        for answer in answers {
            let Ok((mut asker, _)) = listener.accept() else {
                return;
            };
            let heard = asker.try_clone().expect("the connection, to read");
            let _ = BufReader::new(heard).read_line(&mut String::new());
            for line in answer {
                if line == HOLD {
                    thread::sleep(PATIENCE * 3);
                }
                // A program that has ended hears nothing more.
                let _ = writeln!(asker, "{line}");
            }
        }
    });
    socket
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

/// A piece of the reader's output as the node says one, in base64:
/// each of these is one entry as the harness's reader says it, a
/// line, `{"type":"entry","entry":{…}}`. The first is e1, a message
/// of the user's that reads «Run the gate»; the second e2, the
/// assistant's after it, «It passed.».
const TYPED: &str = "\
    eyJ0eXBlIjoiZW50cnkiLCJlbnRyeSI6eyJ0eXBlIjoibWVzc2FnZSIsImlkIjoiZTEiLCJtZXNzYWdl\
    Ijp7InJvbGUiOiJ1c2VyIiwiY29udGVudCI6IlJ1biB0aGUgZ2F0ZSJ9fX0K";
const REPLIED: &str = "\
    eyJ0eXBlIjoiZW50cnkiLCJlbnRyeSI6eyJ0eXBlIjoibWVzc2FnZSIsImlkIjoiZTIiLCJwYXJlbnRJ\
    ZCI6ImUxIiwibWVzc2FnZSI6eyJyb2xlIjoiYXNzaXN0YW50IiwiY29udGVudCI6W3sidHlwZSI6InRl\
    eHQiLCJ0ZXh0IjoiSXQgcGFzc2VkLiJ9XX19fQo=";

/// A node's answer that says `pieces` of a record and that it
/// ended, which one whose last piece is [`HOLD`] never comes to.
fn saying(pieces: &[&str]) -> Vec<String> {
    let entering = json!({"Ok": {"Entering": {"machine": "kestrel"}}}).to_string();
    let said = pieces.iter().map(|piece| match *piece {
        HOLD => HOLD.to_owned(),
        piece => json!({ "Out": piece }).to_string(),
    });
    let mut answer: Vec<String> = std::iter::once(entering).chain(said).collect();
    answer.push("\"Ended\"".to_owned());
    answer
}

/// The program asked for `s1`, which has no log in a folder of the
/// test's own, with a node standing in that answers each ask in
/// turn with the pieces given for it.
fn asked_afar(test: &str, pieces: &[&[&str]]) -> (Running, Folder) {
    let folder = Folder::of(test);
    (afar(&folder, pieces), folder)
}

/// As `asked_afar`, in a `folder` the test has made.
fn afar(folder: &Folder, pieces: &[&[&str]]) -> Running {
    let answers = pieces.iter().map(|pieces| saying(pieces)).collect();
    let socket = node(folder, answers);
    let mut asked = asked(folder, "s1");
    asked.arg("--socket").arg(&socket);
    Running::start(asked)
}

#[test]
fn a_session_with_no_log_here_is_asked_of_the_node_and_written_on_as_it_says_more() {
    let (mut running, _folder) = asked_afar("afar", &[&[TYPED], &[REPLIED]]);
    running.until("Run the gate");
    running.until("It passed.");
}

/// Where a reader that knows the words that ask for less says it
/// is caught up, a line as the node says one, in base64: having
/// said e2 alone with an entry before it, and having said e1, the
/// log's first.
const NEWEST: &str = "\
    eyJ0eXBlIjoiY2F1Z2h0LXVwIiwibGFzdCI6ImUyIiwiZmlyc3QiOiJlMiIsImVhcmxpZXIiOnRydWV9\
    Cg==";
const FIRST: &str = "\
    eyJ0eXBlIjoiY2F1Z2h0LXVwIiwibGFzdCI6ImUxIiwiZmlyc3QiOiJlMSIsImVhcmxpZXIiOmZhbHNl\
    fQo=";

#[test]
fn a_record_read_from_its_newest_is_written_again_whole_once_the_talk_before_is_read() {
    // The newest entry, then the one before it, then nothing gained.
    let pieces: [&[&str]; 3] = [&[REPLIED, NEWEST], &[TYPED, FIRST], &[]];
    let (mut running, _folder) = asked_afar("newest", &pieces);
    running.until("Run the gate");
    let before = running.written.join("\n");
    // The newest came a piece before the reader said more is
    // before it, so it was written once without that said.
    let (owed, newest) = (before.find("still being read"), before.rfind("It passed."));
    assert!(
        owed.is_some() && owed < newest,
        "its newest first, under what is owed: {before:?}"
    );
    running.written.clear();
    running.until("It passed.");
    let whole = running.written.join("\n");
    assert!(
        !whole.contains("still being read"),
        "nothing owed: {whole:?}"
    );
}

#[test]
fn a_record_the_node_is_still_saying_is_written_as_far_as_it_has_come() {
    let (mut running, _folder) = asked_afar("coming", &[&[TYPED, HOLD]]);
    running.until("Run the gate");
}

#[test]
fn what_a_record_read_afar_gains_is_written_as_a_node_that_follows_it_says_it() {
    // The node says an entry of its second answer and doesn't end
    // it, as one that follows the log: an asker that waited for
    // the answer's end would write the entry only then.
    let (mut running, _folder) = asked_afar("followed", &[&[TYPED], &[REPLIED, HOLD]]);
    running.until("Run the gate");
    running.until("It passed.");
}

#[test]
fn a_record_the_node_refuses_stays_on_a_terminal_as_a_page_that_says_why_whole() {
    let folder = Folder::of("refused-shown");
    // Longer than a line into a pipe is cut to.
    let no_reader = "its node was given no reader of entries, ".repeat(7);
    let refusal = format!("kestrel refused the entries: {no_reader}and that is all");
    let socket = node(&folder, vec![vec![json!({"Err": refusal}).to_string()]]);
    let mut asked = asked(&folder, "s1");
    asked.arg("--socket").arg(&socket);
    let mut running = Running::on_a_terminal(asked, 400);
    running.until("this session's record can't be read from here");
    running.until("kestrel refused the entries");
    let whole = running
        .written
        .iter()
        .any(|row| row.contains("and that is all"));
    assert!(whole, "the why was cut: {:?}", running.written);
    // The page is the window's to leave: the program stays under it.
    thread::sleep(Duration::from_millis(300));
    let ended = running.program.try_wait().expect("it is asked after");
    assert_eq!(ended, None, "the page went from under him");
}

#[test]
fn a_record_the_node_refused_is_asked_for_again_and_written_once_the_node_says_it() {
    let folder = Folder::of("refused-again");
    // A link that is down as he opens the record, twice over, and
    // then up.
    let refusal = "that session runs on kestrel: no link reaches kestrel now";
    let refused = vec![json!({"Err": refusal}).to_string()];
    let answers = vec![refused.clone(), refused, saying(&[TYPED])];
    let socket = node(&folder, answers);
    let mut asked = asked(&folder, "s1");
    asked.arg("--socket").arg(&socket);
    let mut running = Running::on_a_terminal(asked, 139);
    running.until("no link reaches kestrel now");
    running.until("The node is asked again");
    running.until("Run the gate");
    // The same refusal a second time is what he reads already, and
    // a screen written again at each would be cleared under him.
    let said = |words: &str| {
        let rows = running.written.iter();
        rows.filter(|row| row.contains(words)).count()
    };
    assert_eq!(
        said("no link reaches kestrel now"),
        1,
        "the refusal, once: {:?}",
        running.written
    );
    // The page takes the refusal's place as the one update that
    // clears it, and is begun as no second inside that.
    let updates = running.written.join("\n").matches(BEGUN).count();
    assert_eq!(updates, 1, "the page, once: {:?}", running.written);
}

#[test]
fn a_page_that_stays_ends_once_its_terminal_is_gone_though_nothing_hangs_up_on_it() {
    let folder = Folder::of("refused-gone");
    let refusal = json!({"Err": "kestrel refused the entries"}).to_string();
    let socket = node(&folder, vec![vec![refusal]]);
    let mut asked = asked(&folder, "s1");
    asked.arg("--socket").arg(&socket);
    // Eighty across is what a terminal that is gone is read as, so
    // its width never says that it went, and a program that leads
    // no session, as this one, is sent no hang-up as it goes.
    let (mut ours, its) = terminal(80);
    let program = asked.stdout(its).spawn().expect("the program runs");
    drop(asked);
    let mut running = Running {
        program,
        rows: mpsc::channel().1,
        written: Vec::new(),
    };
    // The page is read here, so the terminal is the test's to close.
    let shown = thread::spawn(move || {
        let (mut said, mut piece) = (String::new(), [0; 1024]);
        while !said.contains("kestrel refused") {
            let read = ours.read(&mut piece).expect("its terminal is read");
            said.push_str(&String::from_utf8_lossy(&piece[..read]));
        }
        ours
    });
    let started = Timed::start();
    while !shown.is_finished() {
        assert!(started.within(PATIENCE), "the page was never written");
        thread::sleep(Duration::from_millis(10));
    }
    drop(shown.join().expect("the terminal is given back"));
    running.ended();
}

#[test]
fn a_record_the_node_refuses_ends_it_as_not_found_in_the_node_s_words_alone() {
    let folder = Folder::of("refused");
    let refusal = "that session runs on kestrel: no link reaches kestrel now";
    let socket = node(&folder, vec![vec![json!({"Err": refusal}).to_string()]]);
    let ran = asked(&folder, "s1").arg("--socket").arg(&socket).output();
    let ran = ran.expect("the program runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(66), "how it ended: {said}");
    // The window says the last line the program wrote as its why.
    assert_eq!(said, format!("{refusal}\n"), "what it said");
    assert_eq!(ran.stdout, b"", "it wrote a page of no record");
    // A socket no node listens at is said the same way.
    let nowhere = folder.0.join("nowhere");
    let ran = asked(&folder, "s1").arg("--socket").arg(&nowhere).output();
    let ran = ran.expect("the program runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(66), "how it ended: {said}");
    let unasked = format!("the node at {} couldn't be asked", nowhere.display());
    assert!(said.starts_with(&unasked), "what it said: {said:?}");
    assert_eq!(said.lines().count(), 1, "one line: {said:?}");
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
fn a_record_with_the_talk_before_it_owed_isn_t_told_the_journal_as_read_whole() {
    let folder = Folder::of("journalled-owed");
    let heard = journal(&folder);
    let _running = afar(&folder, &[&[REPLIED, NEWEST], &[HOLD]]);
    let (_, words) = recorded(&heard, 3);
    assert_eq!(words, ["asked", "page", "newest"], "what came of it");
    let soon = heard.set_read_timeout(Some(Duration::from_millis(500)));
    soon.expect("a wait that ends");
    assert_eq!(recorded(&heard, 1).1, [""; 0], "nothing more is said");
}

#[test]
fn how_a_node_gave_a_record_and_that_it_follows_it_is_told_the_journal() {
    let folder = Folder::of("journalled-afar");
    let heard = journal(&folder);
    // The newest entry, the one before it, and then a follow the
    // node answers and goes on with.
    let pieces: [&[&str]; 3] = [&[REPLIED, NEWEST], &[TYPED, FIRST], &[HOLD]];
    let mut running = afar(&folder, &pieces);
    running.until("Run the gate");
    let (entries, words) = recorded(&heard, 5);
    let said = ["asked", "page", "newest", "whole", "followed"];
    assert_eq!(words, said, "what was said: {entries:?}");
    let of = ", what the node says of it\n";
    assert!(entries[1].contains(of), "what its page was of: {entries:?}");
}

#[test]
fn a_record_a_node_refuses_or_gives_from_its_first_entry_is_told_the_journal_so() {
    let folder = Folder::of("journalled-refused");
    let heard = journal(&folder);
    let refusal = "that session runs on kestrel: no link reaches kestrel now";
    let refused = vec![json!({"Err": refusal}).to_string()];
    // A link that is down twice over, and then a node from before
    // the words that ask for a record's newest.
    let answers = vec![refused.clone(), refused, saying(&[TYPED])];
    let socket = node(&folder, answers);
    let mut asked = asked(&folder, "s1");
    asked.arg("--socket").arg(&socket);
    let mut running = Running::on_a_terminal(asked, 139);
    running.until("Run the gate");
    let (entries, words) = recorded(&heard, 4);
    let said = ["asked", "refused", "page", "whole"];
    assert_eq!(words, said, "a refusal the once: {entries:?}");
    let why = format!(": {refusal}\nPRIORITY=4\n");
    assert!(entries[1].contains(&why), "why, as odd: {entries:?}");
    let how = ", from its first entry: the node gave no newest first\n";
    assert!(entries[3].contains(how), "how it came: {entries:?}");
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
