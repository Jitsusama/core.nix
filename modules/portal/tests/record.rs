//! The program the window runs for `:Record`, run as the binary: a
//! session's record written as a page from its log in a folder of
//! the test's own, and written on as the log grows; and how it ends
//! for a session with no log there, which the window tells by its
//! code from any other end. Run as the binary since the window runs
//! it so, and goes by what it writes and how it ends alone. It asks
//! no node anything, so no node stands in here.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde_json::json;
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
/// `folder` and nothing else in its environment.
fn asked(folder: &Folder, session: &str) -> Command {
    let mut program = Command::new(env!("CARGO_BIN_EXE_portal-record"));
    program.arg(session).env_clear();
    program.env("PI_CODING_AGENT_SESSION_DIR", &folder.0);
    program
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
}

impl Drop for Running {
    /// It runs until its terminal goes, which a pipe never does.
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

#[test]
fn a_session_s_log_is_written_as_a_page_and_written_on_as_it_grows() {
    let folder = Folder::of("grows");
    let log = folder.0.join("--src--/2026-12-10T21-36-00-000Z_s1.jsonl");
    fs::create_dir_all(log.parent().expect("a log is in a folder")).expect("its folder");
    let entries = [
        json!({"type": "session", "version": 3, "cwd": "/src"}),
        json!({"type": "message", "id": "e1",
            "message": {"role": "user", "content": "Run the gate"}}),
    ];
    let lines: Vec<String> = entries.iter().map(|entry| format!("{entry}\n")).collect();
    fs::write(&log, lines.concat()).expect("a log is written");
    let mut running = Running::start(asked(&folder, "s1"));
    running.until("Run the gate");
    let replied = json!({"type": "message", "id": "e2", "parentId": "e1",
        "message": {"role": "assistant", "content": [{"type": "text", "text": "It passed."}]}});
    let mut held = fs::OpenOptions::new()
        .append(true)
        .open(&log)
        .expect("a log");
    writeln!(held, "{replied}").expect("a line is added");
    running.until("It passed.");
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
}
