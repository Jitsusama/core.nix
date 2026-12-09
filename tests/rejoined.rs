//! `mycelium attach --on MACHINE`, as a window on a session elsewhere runs
//! it: joined again each time SSH drops, ending as the join there ends or
//! once the node says the session has, and staying, where somebody is at
//! its terminal, on a session still running whose join ended otherwise.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

/// Puts `body` in place as the program `name` in `dir`, by a child
/// process, since another test's fork holding the file open for writing
/// would keep it from running.
fn program(dir: &Path, name: &str, body: &str) {
    let text = dir.join(format!("{name}.sh"));
    fs::write(&text, format!("#!/bin/sh\n{body}")).expect("the program is written");
    let put = Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join(name))
        .status()
        .expect("install runs");
    assert!(put.success(), "{name} is put in place");
}

/// An `ssh` in `dir` that keeps the words it was given and drops the
/// first `drops` times it runs, as SSH ends when its link does, then runs
/// its words past `-t -- MACHINE` as that machine would; and a `mycelium`
/// there that joins by saying so and ending 3.
fn stand_ins(dir: &Path, drops: u32) {
    stand_ins_ending(
        dir,
        drops,
        "echo 'Connection to skiff closed.' >&2\nexit 255",
    );
}

/// The stand-ins of [`stand_ins`], whose `ssh` ends as the shell's
/// words `ends` say the first `times` times it runs.
fn stand_ins_ending(dir: &Path, times: u32, ends: &str) {
    program(
        dir,
        "ssh",
        &format!(
            "printf '%s\\n' \"$*\" >> '{asked}'\n\
             tries=$(($(wc -l < '{asked}')))\n\
             if [ \"$tries\" -le {times} ]; then\n\
             {ends}\n\
             fi\n\
             while [ \"$1\" != -- ]; do shift; done\n\
             shift 2\n\
             exec \"$@\"\n",
            asked = dir.join("asked").display()
        ),
    );
    program(dir, "mycelium", "echo \"joined by $*\"\nexit 3\n");
}

/// What `mycelium --realm work attach ...` asked as `words`, with the
/// stand-ins in `dir` first on its `PATH` and its node at `node`.
fn attaching(dir: &Path, node: &Path, words: &[&str]) -> Command {
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "--socket"])
        .arg(node)
        .arg("attach")
        .args(words)
        .env("PATH", path)
        .stdin(Stdio::null());
    command
}

/// The words SSH was given, a line each try.
fn asked(dir: &Path) -> String {
    fs::read_to_string(dir.join("asked")).expect("ssh was run")
}

#[test]
fn a_join_whose_link_drops_joins_again_and_ends_as_the_join_there_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 2);
    let began = Instant::now();

    let joined: Output = attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &[
            "--on",
            "skiff",
            "--first-wait",
            "2000",
            "5e55",
            "--",
            "ssh",
            "-t",
            "--",
            "skiff",
            "mycelium",
            "--realm",
            "work",
            "attach",
            "5e55",
        ],
    )
    .output()
    .expect("mycelium runs");

    assert_eq!(
        String::from_utf8_lossy(&joined.stderr),
        "Connection to skiff closed.\nReconnecting to skiff.\n\
         Connection to skiff closed.\nReconnecting to skiff.\n",
        "each drop says it reconnects, once"
    );
    assert_eq!(
        String::from_utf8_lossy(&joined.stdout),
        "joined by --realm work attach 5e55\n",
        "it joined on the third try"
    );
    assert_eq!(
        joined.status.code(),
        Some(3),
        "passing on how the join there ended"
    );
    assert_eq!(
        asked(dir.path()),
        "-o ServerAliveInterval=5 -o ServerAliveCountMax=3 -t -- skiff mycelium --realm work \
         attach 5e55\n"
            .repeat(3),
        "each try runs the words it was given, kept alive so a way that dies unsaid drops"
    );
    // Told to wait two seconds, then four, it can't end before six
    // however loaded the machine; a window's own second and two would
    // end in three, so a lower bound tells them apart where an upper one
    // loses to load.
    assert!(
        began.elapsed() >= Duration::from_secs(6),
        "waiting as it was told to, not the second and two of a window's"
    );
}

/// Answers each ask at `socket` as a node listing `sessions` does.
fn node_listing(socket: &Path, sessions: &serde_json::Value) {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let reply = serde_json::json!({"Ok": {"Sessions": sessions}}).to_string();
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let Ok(client) = client else { return };
            let mut asked = String::new();
            let _ = BufReader::new(&client).read_line(&mut asked);
            let _ = writeln!(&client, "{reply}");
        }
    });
}

#[test]
fn a_join_ends_well_once_the_node_says_the_session_has_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 1000);
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "ended",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );

    let joined = attaching(dir.path(), &node, &["--on", "skiff", "5e55"])
        .output()
        .expect("mycelium runs");

    assert_eq!(
        String::from_utf8_lossy(&joined.stderr),
        "Connection to skiff closed.\nHarbour work has ended.\n",
        "saying which session ended, and never reconnecting"
    );
    assert_eq!(
        joined.status.code(),
        Some(0),
        "an ended session ends it well"
    );
    assert_eq!(
        asked(dir.path()),
        "-t -o ServerAliveInterval=5 -o ServerAliveCountMax=3 -- skiff mycelium --realm work \
         attach 5e55\n",
        "with no words given, it joins over SSH to the machine by its name, kept alive"
    );
}

#[test]
fn ctrl_c_while_waiting_to_join_again_ends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 1000);
    let mut joining = attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "60000", "5e55"],
    )
    .stderr(Stdio::piped())
    .spawn()
    .expect("mycelium runs");
    let mut said = BufReader::new(joining.stderr.take().expect("its error output"));
    let mut line = String::new();
    while line != "Reconnecting to skiff.\n" {
        line.clear();
        assert_ne!(
            said.read_line(&mut line).expect("it says"),
            0,
            "it waits to join again"
        );
    }

    let pressed = Command::new("kill")
        .args(["-INT", &joining.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(pressed.success(), "Ctrl+C is pressed");
    let ended = joining.wait().expect("it ends");

    assert_eq!(ended.code(), Some(130), "as a shell says Ctrl+C");
    assert_eq!(asked(dir.path()).lines().count(), 1, "never trying again");
}

/// How long a window has to say what a step waits for, however loaded
/// the machine: a bound that ends a test gone wrong, never waited out
/// by one that goes right.
const PATIENCE: Duration = Duration::from_secs(120);

/// A command run on a terminal of its own, as a window runs it, with
/// somebody at its keys.
struct Window {
    runs: Child,
    terminal: Arc<pty_process::blocking::Pty>,
    heard: mpsc::Receiver<Vec<u8>>,
    said: String,
}

impl Window {
    /// `command` run with a terminal as its input, output and error
    /// output, what it says there read on a thread of its own so a
    /// wait for it can end.
    fn on(command: Command) -> Self {
        let (terminal, its) = pty_process::blocking::open().expect("a terminal");
        let runs = pty_process::blocking::Command::from(command)
            .spawn(its)
            .expect("mycelium runs");
        let terminal = Arc::new(terminal);
        let read = Arc::clone(&terminal);
        let (tell, heard) = mpsc::channel();
        std::thread::spawn(move || {
            let mut some = [0u8; 1024];
            // Ends once the command and all it started have ended, as
            // the terminal then reads as closed.
            while let Ok(count @ 1..) = (&*read).read(&mut some) {
                if tell.send(some[..count].to_vec()).is_err() {
                    return;
                }
            }
        });
        Self {
            runs,
            terminal,
            heard,
            said: String::new(),
        }
    }

    /// Whether the window says `words`, past whatever it was last
    /// waited to say, before it ends or [`PATIENCE`] does.
    fn says(&mut self, words: &str) -> bool {
        let until = Instant::now() + PATIENCE;
        loop {
            if let Some(at) = self.said.find(words) {
                self.said.drain(..at + words.len());
                return true;
            }
            let left = until.saturating_duration_since(Instant::now());
            let Ok(more) = self.heard.recv_timeout(left) else {
                return false;
            };
            self.said.push_str(&String::from_utf8_lossy(&more));
        }
    }

    /// Types `keys` at the window.
    fn press(&self, keys: &str) {
        (&*self.terminal)
            .write_all(keys.as_bytes())
            .expect("the keys are typed");
    }
}

// Joel (2026-12-09): two windows on sessions in rooms closed themselves,
// the sessions still running, and nothing was left to say which
// sessions they had been.
#[test]
fn a_window_stays_on_a_session_still_running_whose_join_ended_and_return_joins_it_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "exit 7");
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(
        window.says(
            "\"Harbour work\" is still listed running on skiff, and its join ended with 7. \
             Return joins it again, Ctrl+C closes this window."
        ),
        "the window says which session it was and how its join ended, and stays: {:?}",
        window.said
    );
    assert_eq!(
        asked(dir.path()).lines().count(),
        1,
        "joining again only once asked to"
    );
    window.press("\r");
    assert!(
        window.says("joined by --realm work attach 5e55"),
        "Return joins it again: {:?}",
        window.said
    );
    assert!(
        window
            .says("\"Harbour work\" is still listed running on skiff, and its join ended with 3."),
        "it stays again as that join ends, the session running still: {:?}",
        window.said
    );
    // Ctrl+C as the terminal hands it on: a signal to what runs there.
    window.press("\u{3}");
    let ended = window.runs.wait().expect("it ends");

    assert_eq!(ended.code(), Some(130), "as a shell says Ctrl+C");
    assert_eq!(
        asked(dir.path()).lines().count(),
        2,
        "joined once more, as Return was pressed once"
    );
}
