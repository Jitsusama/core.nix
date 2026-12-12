//! `mycelium attach OLD`, the id of a hold nothing is held as any
//! more, asked of a stand-in node whose one row leads on from it and
//! with a real holder holding the hold the row leads to: the join
//! says where it is led and joins that hold from a terminal, to its
//! program's end; and a machine's key asking the same id is led
//! nowhere and asks the node nothing.

use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::os::fd::AsFd as _;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long anything here has to happen before the test gives up.
const PATIENCE: Duration = Duration::from_secs(30);

/// The hold a boot ended, whose id a window kept.
const OLD: &str = "0e500e50";

/// The hold its session stands in since.
const NEW: &str = "7bf12940";

/// The stand-in node's own machine, skiff, as `Machine` asks it.
const MACHINE: &str = concat!(
    r#"{"Ok":{"Machine":{"name":"skiff","measured_at":"2026-12-05T21:00:00Z","#,
    r#""state":"ready","arch":"x86_64","cpu":{}}}}"#,
);

/// The row of skiff's session 5E55AB, titled Harbour work, with
/// `more` of its words after those.
fn row(more: &str) -> String {
    format!(
        r#"{{"id":"0193-5e55","address":"5E55AB","machine":"skiff","title":"Harbour work","groups":[],"state":"idle","at":"2026-12-10T23:20:00Z",{more}}}"#
    )
}

/// That row saying it is held as [`NEW`] and stood in [`OLD`] before.
fn stood() -> String {
    row(&format!(r#""held":"{NEW}","held_before":["{OLD}"]"#))
}

/// That row saying its session was begun again after the boot that
/// ended it in [`OLD`], and that [`NEW`] resumes it.
fn resumed() -> String {
    row(&format!(
        r#""returning":{{"state":"asked","was":"{OLD}","hold":"{NEW}"}}"#
    ))
}

/// A process that is stopped when the test is done with it.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended already has nothing to stop.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A temporary home short enough for the sockets kept under it, as
/// tests/joined.rs makes one.
fn short_home() -> tempfile::TempDir {
    const ROOMY: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary home in {}: {error}", within.display()))
}

/// A stand-in node's socket under `home` whose sessions are the one
/// `session`, and each line it was asked, as it was asked it: its
/// sessions as `Sessions` asks them and its machine, skiff, and
/// nothing else.
fn node(home: &Path, session: &str) -> (PathBuf, mpsc::Receiver<String>) {
    let path = home.join("node.sock");
    let listener = UnixListener::bind(&path).expect("a node's socket");
    let sessions = format!(r#"{{"Ok":{{"Sessions":[{session}]}}}}"#);
    let (asked, heard) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let _ = BufReader::new(&stream).read_line(&mut line);
            let answer = match line.trim_end() {
                r#""Sessions""# => sessions.as_str(),
                r#""Machine""# => MACHINE,
                _ => "",
            };
            let _ = asked.send(line.trim_end().to_owned());
            let _ = writeln!(stream, "{answer}");
        }
    });
    (path, heard)
}

/// `mycelium --realm work --socket NODE`, its home `home`, with
/// nothing of the session the tests run in.
fn mycelium(home: &Path, node: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "--socket"])
        .arg(node)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_GONE")
        .env_remove("MYCELIUM_REACHED")
        .env_remove("MYCELIUM_FROM_A_WAY");
    command
}

/// A real holder of `program` as the hold [`NEW`] of the realm, its
/// runtime folder under `home`, answering once it says it holds.
fn holder(home: &Path, program: &str) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let mut holder = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .args(["--realm", "work", "holder", "--id", NEW, "--folder"])
        .arg(home)
        .args(["--", "sh", "-c", program])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the holder starts");
    let mut said = String::new();
    BufReader::new(holder.stdout.take().expect("its standard output"))
        .read_line(&mut said)
        .expect("the holder says how it went");
    assert_eq!(said.trim(), "held", "the holder holds its program");
    Running(holder)
}

/// Waits until the holder's record of [`NEW`] under `home` says one
/// window is joined, and says whether one is: none, where `join`
/// ended before any was. It fails past the test's patience with
/// what the record said last.
fn joined(home: &Path, join: &mut Child) -> bool {
    let record = home.join(format!("r/mycelium/work.held/{NEW}.json"));
    let asked = Instant::now();
    loop {
        let said = fs::read(&record)
            .ok()
            .and_then(|said| serde_json::from_slice::<serde_json::Value>(&said).ok());
        if said.as_ref().is_some_and(|said| said["joined"] == 1) {
            return true;
        }
        if join.try_wait().expect("it is waited on").is_some() {
            return false;
        }
        assert!(
            asked.elapsed() < PATIENCE,
            "no window joined {NEW}; its record said {said:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What `mycelium attach OLD` ended with and showed, asked from a
/// terminal of the node at `node` where a holder holds [`NEW`] for a
/// program that reads one line and says it back after `led`: the
/// line `there` is typed once the holder says a window joined, so
/// the program ends only by a join that reached it, and nothing is
/// typed to a join that ended with none.
fn attached_from_a_terminal(home: &Path, node: &Path) -> (Option<i32>, String) {
    let _holder = holder(home, r#"read word; echo "led $word""#);
    let (mut terminal, pts) = pty_process::blocking::open().expect("a terminal");
    let typing = terminal
        .as_fd()
        .try_clone_to_owned()
        .expect("the terminal, to type at");
    let mut join = mycelium(home, node);
    join.args(["attach", OLD]);
    let join = pty_process::blocking::Command::from(join)
        .spawn(pts)
        .expect("mycelium runs");
    let mut join = Running(join);
    // All it shows, read to its terminal's end, on a thread of its
    // own: a join that never ended would hold a read here for good.
    let (tell, shown) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut all, mut some) = (Vec::new(), [0; 4096]);
        while let Ok(read @ 1..) = terminal.read(&mut some) {
            all.extend_from_slice(&some[..read]);
        }
        let _ = tell.send(String::from_utf8_lossy(&all).into_owned());
    });
    if joined(home, &mut join.0) {
        fs::File::from(typing)
            .write_all(b"there\n")
            .expect("a line is typed");
    }
    let shown = shown
        .recv_timeout(PATIENCE)
        .expect("the join ends and its terminal with it");
    let ended = join.0.wait().expect("it ended");
    (ended.code(), shown)
}

// Our council 000165 (F10, F11, F3, F24) of 11 December 2026: no
// case read a join that an old id led on, to the line it says first
// and to the hold itself. A boot ends a hold and the session comes
// back in another; the window that kept the old id asks it again.
#[test]
fn a_join_by_a_hold_its_session_stood_in_before_reaches_the_hold_it_stands_in_now() {
    let home = short_home();
    let (socket, asked) = node(home.path(), &stood());
    let (code, shown) = attached_from_a_terminal(home.path(), &socket);
    assert!(
        shown.contains(
            "mycelium: joining 7bf12940 in place of 0e500e50: its session 5E55AB (Harbour \
             work) stood in 0e500e50 before and its node says it is held as 7bf12940 now"
        ),
        "it says first where it is led, by both ids: {shown}"
    );
    assert!(
        shown.contains("led there")
            && shown.contains("mycelium: the session held as 7bf12940 has ended"),
        "then what was typed reaches the program held there, to its end: {shown}"
    );
    assert_eq!(code, Some(0), "and it ends as a join that joined: {shown}");
    let asked: Vec<String> = asked.try_iter().collect();
    let sessions = asked.iter().filter(|line| *line == r#""Sessions""#);
    assert_eq!(sessions.count(), 1, "its sessions asked once: {asked:?}");
}

// A machine's key asking a hold by its id is answered by the judge
// of that hold alone (our council 000165, F4 and F16): no row leads
// it on, and the node is asked nothing for it.
#[test]
fn a_key_asking_a_hold_a_row_would_lead_on_from_is_led_nowhere() {
    for session in [stood(), resumed()] {
        let home = short_home();
        let (socket, asked) = node(home.path(), &session);
        let _holder = holder(home.path(), "sleep 1000");
        let ran = mycelium(home.path(), &socket)
            .args(["ssh", "--from", "kestrel", "--state"])
            .arg(home.path().join("s"))
            .env(
                "SSH_ORIGINAL_COMMAND",
                format!("mycelium --realm work attach {OLD}"),
            )
            .stdin(Stdio::null())
            .output()
            .expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && said.contains("nothing is held as 0e500e50"),
            "refused, as nothing is held as it: {ran:?}"
        );
        assert!(
            !said.contains(NEW) && !said.contains("joining"),
            "and led to no other hold: {said}"
        );
        let asked: Vec<String> = asked.try_iter().collect();
        assert!(
            !asked.iter().any(|line| line == r#""Sessions""#),
            "the node is asked its sessions by no key: {asked:?}"
        );
    }
}

// The lead's word, 11 December 2026 (its terms (c) and (d)): between
// a new hold's start and the node's look a row says its session
// begun again (`asked`) with the hold that resumes it, and a join by
// the old id goes on to that hold too, by one line that names both.
#[test]
fn a_join_by_a_hold_its_session_returns_from_reaches_the_hold_that_resumes_it() {
    let home = short_home();
    let (socket, asked) = node(home.path(), &resumed());
    let (code, shown) = attached_from_a_terminal(home.path(), &socket);
    assert!(
        shown.contains(
            "mycelium: joining 7bf12940 in place of 0e500e50: its session 5E55AB (Harbour \
             work) was begun again after the boot that ended it in 0e500e50 and its node says \
             7bf12940 resumes it"
        ),
        "it says first where it is led, by both ids: {shown}"
    );
    assert!(
        shown.contains("led there")
            && shown.contains("mycelium: the session held as 7bf12940 has ended"),
        "then what was typed reaches the program held there, to its end: {shown}"
    );
    assert_eq!(code, Some(0), "and it ends as a join that joined: {shown}");
    assert_eq!(
        asked.try_iter().collect::<Vec<_>>(),
        [r#""Sessions""#, r#""Machine""#],
        "the node asked its sessions once, then its machine once"
    );
}
