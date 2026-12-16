//! What `mycelium sessions`, `mycelium messages` and `mycelium health`
//! print to each of their readers: a program, through a pipe or asking
//! for JSON by name, the line of JSON each always printed; and a person
//! at a terminal a table or a list set to its width.

use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long a command at a terminal is given to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// Three sessions, the latest address first, the first working on more
/// than a narrow terminal has room for, and the last on the machine
/// asked.
const SESSIONS: &str = concat!(
    r#"{"id":"02f9","address":"ZED999","machine":"osprey","title":"Far","#,
    r#""working_on":"Keeping the link to the far machine up while it moves between networks","#,
    r#""groups":[],"state":"idle","at":"2026-12-01T09:00:00.000Z"},"#,
    r#"{"id":"01a1","address":"ABC123","machine":"kestrel","title":"Near","#,
    r#""working_on":"A table","groups":[],"state":"busy","at":"2026-12-01T09:00:00.000Z"},"#,
    r#"{"id":"03c2","address":"MID555","machine":"skiff","title":"Here","#,
    r#""working_on":"The node","groups":[],"state":"ended","at":"2026-12-01T09:00:00.000Z"}"#,
);

/// Two messages, the older first: a question to one group, and an
/// answer with no intent, to two, in two lines.
const MESSAGES: &str = concat!(
    r#"{"id":"1-ABC123-1-0a0a0a0a","at":"2026-12-01T09:30:00.000Z","from":"ABC123","#,
    r#""groups":["peer.zed999"],"intent":"question","text":"Is the link up?"},"#,
    r#"{"id":"2-ZED999-1-0b0b0b0b","at":"2026-12-02T11:58:00.000Z","from":"ZED999","#,
    r#""groups":["peer.abc123","quest.link"],"text":"It is.\nSince noon."}"#,
);

/// Three machines, the one asked among them, one of the others out of
/// reach.
const MACHINES: &str = concat!(
    r#"{"name":"skiff","measured_at":"2026-12-01T09:00:00Z","state":"ready","#,
    r#""arch":"x86_64","cpu":{}},"#,
    r#"{"name":"osprey","measured_at":"2026-12-01T09:00:00Z","state":"ready","#,
    r#""arch":"x86_64","cpu":{}},"#,
    r#"{"name":"kestrel","measured_at":"2026-12-01T09:00:00Z","state":"unreachable","#,
    r#""arch":"x86_64","cpu":{}},"#,
    r#"{"name":"tern","measured_at":"2026-12-01T09:00:00Z","state":"unreachable","#,
    r#""arch":"x86_64","cpu":{}}"#,
);

/// What a stand-in node knows of, each as the records its answer lists.
#[derive(Clone)]
struct Knows {
    sessions: String,
    messages: String,
}

impl Knows {
    /// The sessions and the messages above.
    fn both() -> Self {
        Self {
            sessions: SESSIONS.to_owned(),
            messages: MESSAGES.to_owned(),
        }
    }

    /// What it answers `line`: its sessions, its messages and the
    /// machines, each as a node's socket does; a refusal of the
    /// messages of a group that names nobody, and of anything else.
    fn answer(&self, line: &str) -> String {
        if line == r#""Sessions""# {
            return format!(r#"{{"Ok":{{"Sessions":[{}]}}}}"#, self.sessions);
        }
        if line == r#""Machines""# {
            return format!(r#"{{"Ok":{{"Machines":[{MACHINES}]}}}}"#);
        }
        if line.starts_with(r#"{"Messages":"#) && !line.contains("nobody") {
            return format!(r#"{{"Ok":{{"Messages":[{}]}}}}"#, self.messages);
        }
        REFUSED.to_owned()
    }
}

/// The stand-in's refusal of what it doesn't answer.
const REFUSED: &str = r#"{"Err":"it answers its sessions, its messages and the machines alone"}"#;

/// A home whose machine goes by `skiff`, and a worker socket under it
/// that answers each line asked as `knows` does.
fn home(knows: &Knows) -> (tempfile::TempDir, PathBuf) {
    let home = tempfile::tempdir().expect("a home");
    let state = home.path().join("s/mycelium");
    fs::create_dir_all(&state).expect("the state folder");
    fs::write(state.join("machine"), "skiff\n").expect("the machine's name");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.path().join("r"))
        .expect("its runtime folder is made");
    let worker = home.path().join("worker.sock");
    let listener = UnixListener::bind(&worker).expect("a worker socket");
    let knows = knows.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let knows = knows.clone();
            std::thread::spawn(move || answered(&knows, stream));
        }
    });
    (home, worker)
}

/// Answers each line asked on `stream` as `knows` does, until it hangs
/// up.
fn answered(knows: &Knows, stream: UnixStream) {
    let mut writing = stream.try_clone().expect("the socket clones");
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        if writeln!(writing, "{}", knows.answer(&line)).is_err() {
            break;
        }
    }
}

/// `mycelium` asked `words` of the realm `work` under `home`, told the
/// worker socket at `worker`, as a node tells each program it holds,
/// its times read in UTC and nothing inked.
fn mycelium(home: &Path, worker: &Path, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work"])
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env("MYCELIUM_REALM", "work")
        .env("TZ", "UTC")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null());
    command
}

/// What `words` print into a pipe, asked of a node that `knows`, the
/// command having ended well.
fn piped(knows: &Knows, words: &[&str]) -> String {
    let (home, worker) = home(knows);
    let ran = mycelium(home.path(), &worker, words)
        .output()
        .expect("mycelium runs");
    assert!(ran.status.success(), "{words:?} ends well: {ran:?}");
    String::from_utf8(ran.stdout).expect("its answer is text")
}

/// What `words` print at a terminal `columns` wide, asked of a node
/// that `knows`, the command having ended well. All it says is read to
/// its terminal's end on a thread of its own that reads before it runs:
/// one system keeps what a program wrote for a reader that comes once it
/// has gone, and another may not, or may hold the program until it is
/// read.
fn at_a_terminal(knows: &Knows, words: &[&str], columns: &str) -> String {
    let (home, worker) = home(knows);
    let (mut terminal, its_end) = pty_process::blocking::open().expect("a terminal");
    let mut command = mycelium(home.path(), &worker, words);
    command.env("COLUMNS", columns);
    let (tell, shown) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut all, mut some) = (Vec::new(), [0; 4096]);
        while let Ok(read @ 1..) = terminal.read(&mut some) {
            all.extend_from_slice(&some[..read]);
        }
        let _ = tell.send(String::from_utf8_lossy(&all).replace('\r', ""));
    });
    let mut running = pty_process::blocking::Command::from(command)
        .spawn(its_end)
        .expect("the command runs at the terminal");
    let deadline = Instant::now() + PATIENCE;
    let code = loop {
        if let Some(ended) = running.try_wait().expect("it is looked at") {
            break ended.code();
        }
        if Instant::now() >= deadline {
            running.kill().expect("it is ended");
            panic!("{words:?} ran past {PATIENCE:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let said = shown
        .recv_timeout(PATIENCE)
        .expect("its terminal ends as it does");
    assert_eq!(code, Some(0), "{words:?} ends well: {said}");
    said
}

/// The line of JSON `mycelium sessions` prints of [`SESSIONS`].
fn sessions_line() -> String {
    format!("{{\"Ok\":{{\"Sessions\":[{SESSIONS}]}}}}\n")
}

// A program reads each of these through a pipe, so what a pipe gets is
// the line of JSON it always was, whatever a terminal is shown.
#[test]
fn a_pipe_reads_each_as_the_line_of_json_it_always_was() {
    let knows = Knows::both();
    assert_eq!(piped(&knows, &["sessions"]), sessions_line());
    assert_eq!(
        piped(&knows, &["messages"]),
        format!("{{\"Ok\":{{\"Messages\":[{MESSAGES}]}}}}\n")
    );
    let health = piped(&knows, &["health"]);
    assert_eq!(health.lines().count(), 1, "health is one line: {health}");
    let health: serde_json::Value = serde_json::from_str(&health).expect("a line of JSON");
    assert_eq!(
        health["links"],
        serde_json::json!([
            {"machine": "kestrel", "state": "down"},
            {"machine": "osprey", "state": "up"},
            {"machine": "tern", "state": "down"},
        ]),
        "each link, as the line says it: {health}"
    );
}

// JSON asked for by name is JSON wherever it goes: an agent asks for it
// at a terminal too, and reads the same line there.
#[test]
fn json_asked_for_by_name_is_the_same_line_at_a_terminal() {
    let knows = Knows::both();
    for asked in [&["-o", "json"][..], &["--output", "json"], &["--json"]] {
        let words = [&["sessions"][..], asked].concat();
        assert_eq!(
            at_a_terminal(&knows, &words, "80"),
            sessions_line(),
            "{words:?}"
        );
    }
}

// A refusal is no answer to draw, so a terminal is shown it as it came.
#[test]
fn a_refusal_is_shown_a_terminal_as_it_came() {
    let said = at_a_terminal(&Knows::both(), &["messages", "quest.nobody"], "80");
    assert_eq!(said, format!("{REFUSED}\n"));
}
