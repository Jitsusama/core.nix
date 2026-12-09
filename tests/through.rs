//! A session opened through the room beside the machine that holds it,
//! each end run as its own process against a stand-in node: the room's,
//! as SSH runs it for a pinned key that asks `attach --on MACHINE ID`,
//! and the asker's, `mycelium attach --through ROOM CELL`; and the
//! room's as a provider's program runs it, a plain command that says
//! `--through-here`.
//!
//! Long because both ends ask one stand-in node and run its stand-in
//! programs, which a second file would have to lay out again.
//!
//! Round council-20261206T214342956-000066 (F3, F12, F14, F17, F22,
//! F32): the pieces were tested apart, and nothing showed them wired,
//! so the one key a room serves could have gone unread with every test
//! still passing.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

/// What skiff's node says joins tern's hold from a terminal there: the
/// join over its own link, wrapped to join again; what joins a second
/// by words of this program's that are no such wrap; and what joins a
/// third by a program its login doesn't find.
const ON_SKIFF: &str = concat!(
    r#"{"id":"02f9","address":"FAR001","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55aaaa","attach":["mycelium","--realm","work","attach","--on","tern","#,
    r#""5e55aaaa","--","ssh","-t","--","worker@192.0.2.9","mycelium","--realm","work","#,
    r#""attach","5e55aaaa"],"at":"2026-12-06T21:00:00Z"},"#,
    r#"{"id":"03a1","address":"FAR002","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55bbbb","attach":["mycelium","--realm","work","ssh","--acts"],"#,
    r#""at":"2026-12-06T21:00:00Z"},"#,
    r#"{"id":"04c7","address":"FAR003","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55cccc","attach":["no-such-program-to-join-by","run","tern"],"#,
    r#""at":"2026-12-06T21:00:00Z"}"#,
);

/// What kestrel's node says of the same hold, read as `$state`, which
/// no link of its own reaches; of one held on osprey, another machine
/// its link reaches; and of one held on skiff, which it joins over its
/// link, by a way that ends when the link dies.
///
/// Round council-20261206T224446246-000069 (F9): osprey's is said
/// before skiff's, so a way taken from the first words the node says,
/// and not from the room's, dials the wrong machine. Round
/// council-20261206T231819663-000070 (F7): and skiff's first session
/// is held by nothing, so a way taken from the room's first session
/// alone finds none.
macro_rules! on_kestrel {
    ($state:literal) => {
        concat!(
            r#"{"id":"02f9","address":"FAR001","machine":"tern","groups":[],"state":""#,
            $state,
            r#"","held":"5e55aaaa","at":"2026-12-06T21:00:00Z"},"#,
            r#"{"id":"01d3","address":"NEAR00","machine":"osprey","groups":[],"state":"busy","#,
            r#""held":"5e550000","attach":["mycelium","--realm","work","attach","--on","#,
            r#""osprey","5e550000","--","ssh","-t","-o","ServerAliveInterval=5","-o","#,
            r#""ServerAliveCountMax=3","--","worker@192.0.2.5","mycelium","--realm","work","#,
            r#""attach","5e550000"],"at":"2026-12-06T21:00:00Z"},"#,
            r#"{"id":"03c8","address":"NEAR02","machine":"skiff","groups":[],"state":"idle","#,
            r#""at":"2026-12-06T21:00:00Z"},"#,
            r#"{"id":"04b2","address":"NEAR01","machine":"skiff","groups":[],"state":"busy","#,
            r#""held":"5e551111","attach":["mycelium","--realm","work","attach","--on","skiff","#,
            r#""5e551111","--","ssh","-t","-o","ServerAliveInterval=5","-o","#,
            r#""ServerAliveCountMax=3","--","worker@192.0.2.7","mycelium","--realm","work","#,
            r#""attach","5e551111"],"at":"2026-12-06T21:00:00Z"}"#,
        )
    };
}

const ON_KESTREL: &str = on_kestrel!("unreachable");

/// The cell kestrel's node lists for tern's session.
const CELL: &str = concat!(
    r#"{"key":"session:FAR001","id":"02f9","address":"FAR001","title":"Far Harbour","#,
    r#""state":"busy","machine":"tern","groups":[]}"#,
);

/// A stand-in node: the machine it says it is, the sessions it says,
/// whether it says where it keeps what it shares, and what it refuses
/// the ask for its folders with, where it says none of them.
#[derive(Clone, Copy)]
struct Node {
    here: &'static str,
    sessions: &'static str,
    shares: bool,
    unsaid: Option<&'static str>,
}

/// Skiff's node, as a room's: it shares quests.
const SKIFF: Node = Node {
    here: "skiff",
    sessions: ON_SKIFF,
    shares: true,
    unsaid: None,
};

/// What a node is asked for where it keeps its folders.
const KEEPS: &str = r#"{"Keeps":{}}"#;

/// What `node` answers `line`, its folders all under `dir`.
fn answer(node: Node, dir: &Path, line: &str) -> String {
    if line == r#""Sessions""# {
        return format!(r#"{{"Ok":{{"Sessions":[{}]}}}}"#, node.sessions);
    }
    if line == r#""Machine""# {
        let machine = serde_json::json!({
            "name": node.here, "measured_at": "2026-12-06T21:00:00Z",
            "state": "ready", "arch": "x86_64", "cpu": {},
        });
        return serde_json::json!({"Ok": {"Machine": machine}}).to_string();
    }
    if line == KEEPS {
        if let Some(why) = node.unsaid {
            return serde_json::json!({ "Err": why }).to_string();
        }
        let under = |name: &str| dir.join(name);
        let mut keeps = serde_json::json!({
            "steers": under("steers"), "waiting": under("waiting"),
            "parked": under("parked"), "held": under("held"),
            "mesh": under("mesh"), "state": under("state"),
        });
        if node.shares {
            keeps["shares"] = serde_json::json!({
                "quests": under("quests"), "scratch": under("scratch"), "home": under("home"),
            });
        }
        return serde_json::json!({"Ok": {"Keeps": keeps}}).to_string();
    }
    let id = line
        .split(r#""id":"#)
        .nth(1)
        .and_then(|rest| rest.split([',', '}']).next())
        .unwrap_or("0");
    if line.contains(r#""ask":"hello""#) {
        return format!(
            r#"{{"id":{id},"version":1,"domain":"node","state":"answering","kinds":{{}}}}"#
        );
    }
    let records = if line.contains(r#""kind":"session""#) {
        CELL
    } else if line.contains(r#""kind":"machine""#) {
        r#"{"name":"kestrel","state":"ready"},{"name":"skiff","state":"ready"}"#
    } else {
        ""
    };
    format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
}

/// What a stand-in node was asked, a line each.
type Asked = Arc<Mutex<Vec<String>>>;

/// Puts `body` in place as the program `name` under `dir`'s `bin`, by
/// a child process, since another test's fork holding the file open
/// for writing would keep it from running.
fn program(dir: &Path, name: &str, body: &str) {
    let text = dir.join(format!("{name}.sh"));
    fs::write(&text, format!("#!/bin/sh\n{body}")).expect("the program is written");
    let put = Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join("bin").join(name))
        .status()
        .expect("install runs");
    assert!(put.success(), "{name} is put in place");
}

/// `node` standing at a socket under `dir`, in a folder its account's
/// alone as a node's is, with the state folder it names made; and each
/// line it is asked. Beside it, first on the search path each end is
/// given, stand a `mycelium` that is not this one and says so, and an
/// `ssh` that keeps the words it is given, a line each run, and ends
/// 7: but as a way that dropped ends, 255, the once a file `drops`
/// stands beside it.
fn stood(dir: &Path, node: Node) -> (PathBuf, Asked) {
    for folder in ["run", "state", "bin"] {
        fs::create_dir(dir.join(folder)).expect("a folder under the test's own");
    }
    fs::set_permissions(dir.join("run"), fs::Permissions::from_mode(0o700)).expect("its alone");
    program(dir, "mycelium", "echo the search path ran\n");
    let (runs, drops) = (dir.join("ssh-runs"), dir.join("drops"));
    let ssh = format!(
        "printf '%s\\n' \"$*\" >> '{runs}'\n\
         if [ -e '{drops}' ]; then rm '{drops}'; exit 255; fi\n\
         exit 7\n",
        runs = runs.display(),
        drops = drops.display(),
    );
    program(dir, "ssh", &ssh);
    let socket = dir.join("run").join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    let asked = Asked::default();
    let (heard, folder) = (Arc::clone(&asked), dir.to_owned());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let (heard, folder) = (Arc::clone(&heard), folder.clone());
            std::thread::spawn(move || {
                let mut writing = stream.try_clone().expect("the socket clones");
                for line in BufReader::new(stream).lines() {
                    let Ok(line) = line else { break };
                    let said = answer(node, &folder, &line);
                    heard.lock().expect("what it was asked").push(line);
                    if writeln!(writing, "{said}").is_err() {
                        break;
                    }
                }
            });
        }
    });
    (socket, asked)
}

/// Each run of the stand-in `ssh` under `dir`, its words a line.
fn ssh_runs(dir: &Path) -> Vec<String> {
    let runs = fs::read_to_string(dir.join("ssh-runs")).unwrap_or_default();
    runs.lines().map(str::to_owned).collect()
}

/// `mycelium`, asking the node at `socket`, with the stand-ins under
/// `dir` first on its search path and nothing of the login this test
/// runs in: its own state folder is `xdg-state/mycelium` under `dir`,
/// which is not the one the stand-in node says it keeps.
fn mycelium(dir: &Path, socket: &Path) -> Command {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(dir.join("bin")).chain(std::env::split_paths(&path)))
            .expect("a search path");
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .env("PATH", path)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir.join("run"))
        .env("XDG_STATE_HOME", dir.join("xdg-state"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_GONE")
        .env_remove("MYCELIUM_REACHED")
        // Set at all, every key asking a session on another machine
        // here would be a way's, and its maker's none.
        .env_remove("MYCELIUM_FROM_A_WAY")
        .stdin(Stdio::null());
    command
}

/// What `room`, `mycelium ssh --from` as SSH runs it for a pinned key,
/// does asked `asked`, and what it said on its standard error.
fn served(room: &mut Command, asked: &str) -> (Output, String) {
    let ran = room
        .env("SSH_ORIGINAL_COMMAND", asked)
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (ran, said)
}

/// What the room whose node stands at `socket` does as SSH runs it for
/// `from`'s pinned key asking `asked`, by a line that names no state
/// folder, as a room's lines name none.
fn asking(dir: &Path, socket: &Path, from: &str, asked: &str) -> (Output, String) {
    served(mycelium(dir, socket).args(["ssh", "--from", from]), asked)
}

/// Each refusal the state folder `state` keeps, by whose key and why.
fn refusals(state: &Path) -> Vec<(String, String)> {
    let kept = fs::read_to_string(state.join("refused-keys.jsonl")).unwrap_or_default();
    kept.lines()
        .map(|line| {
            let line: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            let word = |name: &str| line[name].as_str().expect("a word").to_owned();
            (word("from"), word("why"))
        })
        .collect()
}

/// The refusals kept in the state folder the stand-in node under `dir`
/// says it keeps.
fn refused(dir: &Path) -> Vec<(String, String)> {
    refusals(&dir.join("state"))
}

/// Whether the node was asked where it keeps its folders and nothing
/// else: no session of its is read, by any ask.
fn asked_only_what_it_keeps(asked: &Asked) -> bool {
    let asked = asked.lock().expect("what it was asked");
    !asked.is_empty() && asked.iter().all(|line| line == KEEPS)
}

const TERNS: &str = "mycelium --realm work attach --on tern 5e55aaaa";
const ONLY: &str = "this machine opens a session on another only for the machine that made it";

/// What a key not read as the maker's is told, `from` being the name
/// it is pinned to.
fn unread_as_maker(from: &str) -> String {
    format!(
        "mycelium: {ONLY}, and it doesn't read {from} as that one now: why is kept among the \
         keys it refused\n"
    )
}

#[test]
fn a_room_becomes_for_its_makers_key_the_words_its_node_says_join_over_its_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), SKIFF);
    fs::write(dir.path().join("state").join("made-by"), "kestrel\n").expect("laid");
    // Round council-20261206T221624510-000067 (F4): the record read is
    // the one in the folder its node says, not this login's own.
    let own = dir.path().join("xdg-state").join("mycelium");
    fs::create_dir_all(&own).expect("the login's own state folder");
    fs::write(own.join("made-by"), "osprey\n").expect("another's, where no node looks");

    let (ran, said) = asking(dir.path(), &socket, "kestrel", TERNS);

    assert_eq!(ran.status.code(), Some(7), "it became them: {said}");
    assert_eq!(
        ssh_runs(dir.path()),
        [
            "-o EscapeChar=none -o BatchMode=yes -o ConnectTimeout=5 -T -- worker@192.0.2.9 \
             mycelium --realm work attach 5e55aaaa"
        ],
        "its node's own words past the wrap that joins again, asking no terminal there and \
         nothing of its person, waiting five seconds at most to be answered, and no word of \
         the asker's"
    );
    assert_eq!(refused(dir.path()), [], "and nothing is kept as refused");
}

// Round council-20261206T224446246-000069 (F1, F8): the terminal a
// key's client asks through was held raw by nothing a test read.
// Round council-20261206T231819663-000070 (F1, F5, F10): a Mac takes
// a terminal away from whatever holds it once its session's leader
// ends, so the modes a room left one in can't be read after it
// there, and this is read on Linux alone; and raw is more than three
// modes, so those that would swallow Ctrl+S, Enter and Ctrl+V are
// read too.
#[cfg(target_os = "linux")]
#[test]
fn a_room_asked_from_a_terminal_holds_it_raw_for_the_join_and_as_found_where_none_runs() {
    use rustix::termios::{InputModes, LocalModes, tcgetattr};
    use std::os::fd::AsFd as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), SKIFF);
    fs::write(dir.path().join("state").join("made-by"), "kestrel\n").expect("laid");
    let cooked = LocalModes::ICANON | LocalModes::ECHO | LocalModes::ISIG | LocalModes::IEXTEN;
    let steered = InputModes::IXON | InputModes::ICRNL;
    // What the room ended with, asked `asked` from a terminal found
    // cooked, and the modes it left that terminal in.
    let from_a_terminal = |asked: &str| {
        let (_terminal, pts) = pty_process::blocking::open().expect("a terminal");
        let kept = pts
            .as_fd()
            .try_clone_to_owned()
            .expect("the terminal, kept open");
        let found = tcgetattr(&kept).expect("its modes");
        assert!(
            found.local_modes.contains(cooked) && found.input_modes.contains(steered),
            "a terminal is found cooked"
        );
        let mut room = mycelium(dir.path(), &socket);
        room.args(["ssh", "--from", "kestrel"])
            .env("SSH_ORIGINAL_COMMAND", asked);
        let ended = pty_process::blocking::Command::from(room)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn(pts)
            .expect("mycelium runs")
            .wait()
            .expect("it ends");
        let left = tcgetattr(&kept).expect("its modes");
        (ended.code(), left.local_modes, left.input_modes)
    };

    let (code, left, input) = from_a_terminal(TERNS);
    assert_eq!(code, Some(7), "it became the join");
    assert!(
        !left.intersects(cooked) && !input.intersects(steered),
        "which found the terminal raw, so each key typed is passed on as typed, echoed by \
         the session alone: {left:?} {input:?}"
    );

    let unfound = "mycelium --realm work attach --on tern 5e55cccc";
    let (code, left, input) = from_a_terminal(unfound);
    assert_eq!(code, Some(1), "nothing ran");
    assert!(
        left.contains(cooked) && input.contains(steered),
        "and the terminal is left as it was found: {left:?} {input:?}"
    );
}

// Round council-20261207T055706156-000066 (F1, F2, F7, F16, F19):
// the terminal a plain command is given was held raw by nothing a
// test read, and was left raw once the join ended, since the room
// became the join: a person's own shell, or a provider's program
// that lends its terminal and keeps it, then heard no Ctrl+C. Read
// on Linux alone, as the key's is above.
#[cfg(target_os = "linux")]
#[test]
fn a_room_asked_plainly_from_a_terminal_holds_it_raw_while_the_join_runs_and_leaves_it_as_found() {
    use rustix::termios::{InputModes, LocalModes, tcgetattr};
    use std::os::fd::AsFd as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), SKIFF);
    // An SSH that keeps the modes it finds its terminal in.
    let modes = dir.path().join("modes");
    let ssh = format!("stty -a > '{}'\nexit 7\n", modes.display());
    program(dir.path(), "ssh", &ssh);
    let cooked = LocalModes::ICANON | LocalModes::ECHO | LocalModes::ISIG | LocalModes::IEXTEN;
    let steered = InputModes::IXON | InputModes::ICRNL;
    // What the room ended with, asked plainly for the hold `id` from a
    // terminal found cooked, and the modes it left that terminal in.
    let from_a_terminal = |id: &str| {
        let (_terminal, pts) = pty_process::blocking::open().expect("a terminal");
        let kept = pts
            .as_fd()
            .try_clone_to_owned()
            .expect("the terminal, kept open");
        let found = tcgetattr(&kept).expect("its modes");
        assert!(
            found.local_modes.contains(cooked) && found.input_modes.contains(steered),
            "a terminal is found cooked"
        );
        let mut room = mycelium(dir.path(), &socket);
        room.args(["attach", "--on", "tern", id, "--through-here"]);
        let ended = pty_process::blocking::Command::from(room)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn(pts)
            .expect("mycelium runs")
            .wait()
            .expect("it ends");
        let left = tcgetattr(&kept).expect("its modes");
        (ended.code(), left.local_modes, left.input_modes)
    };

    let (code, left, input) = from_a_terminal("5e55aaaa");
    assert_eq!(code, Some(7), "it ended as the join did");
    let during = fs::read_to_string(&modes).expect("the modes the join found");
    let unset = |mode: &str| during.split_whitespace().any(|word| word == mode);
    assert!(
        ["-icanon", "-echo", "-isig", "-ixon", "-icrnl"]
            .into_iter()
            .all(unset),
        "which found the terminal raw, so each key typed is passed on as typed: {during}"
    );
    assert!(
        left.contains(cooked) && input.contains(steered),
        "and once the join ended the terminal is as it was found: {left:?} {input:?}"
    );

    let (code, left, input) = from_a_terminal("5e55cccc");
    assert_eq!(code, Some(1), "nothing ran");
    assert!(
        left.contains(cooked) && input.contains(steered),
        "and the terminal is left as it was found: {left:?} {input:?}"
    );
}

// Round council-20261207T064420250-000068 (F1, F9, F18, F20; F6,
// F23): a signal sent to the plain command itself ended it where it
// stood, so the terminal it held raw stayed raw and the SSH it ran
// went on with nothing waiting on it. Whoever lends the command its
// terminal ends it so: a provider's program, a shell closing, a
// person's `kill`. The signal is the join's to take, and the command
// ends as a shell says one a signal ended, 128 and the signal.
#[cfg(target_os = "linux")]
#[test]
fn a_room_asked_plainly_and_signalled_ends_its_join_and_leaves_the_terminal_as_found() {
    use rustix::termios::{InputModes, LocalModes, tcgetattr};
    use std::os::fd::AsFd as _;
    use std::time::{Duration, Instant};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), SKIFF);
    // An SSH that says which process it is and then waits, as a join
    // a person is working in does.
    let pid = dir.path().join("ssh-pid");
    let ssh = format!("echo $$ > '{}'\nexec sleep 600\n", pid.display());
    program(dir.path(), "ssh", &ssh);
    let cooked = LocalModes::ICANON | LocalModes::ECHO | LocalModes::ISIG | LocalModes::IEXTEN;
    let steered = InputModes::IXON | InputModes::ICRNL;
    let kill = |signal: &str, process: &str| {
        Command::new("kill")
            .args([signal, process])
            .stderr(Stdio::null())
            .status()
            .expect("kill runs")
            .success()
    };
    for (signal, ends) in [("-TERM", 143), ("-HUP", 129), ("-INT", 130)] {
        let _ = fs::remove_file(&pid);
        let (_terminal, pts) = pty_process::blocking::open().expect("a terminal");
        let kept = pts
            .as_fd()
            .try_clone_to_owned()
            .expect("the terminal, kept open");
        let mut room = mycelium(dir.path(), &socket);
        room.args(["attach", "--on", "tern", "5e55aaaa", "--through-here"]);
        let mut room = pty_process::blocking::Command::from(room)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn(pts)
            .expect("mycelium runs");
        let by = Instant::now() + Duration::from_secs(30);
        let join = loop {
            let said = fs::read_to_string(&pid).unwrap_or_default();
            if said.ends_with('\n') {
                break said.trim().to_owned();
            }
            assert!(Instant::now() < by, "the join never started");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(
            kill(signal, &room.id().to_string()),
            "the room is signalled"
        );
        let ended = room.wait().expect("it ends");
        let left = tcgetattr(&kept).expect("its modes");
        // Read before anything is asserted, and the join ended here
        // where the room left it, so a failure leaves none behind.
        let went_on = kill("-0", &join);
        let _ = kill("-KILL", &join);
        assert_eq!(
            ended.code(),
            Some(ends),
            "{signal}: the room ends as a shell says a join that signal ended"
        );
        assert!(!went_on, "{signal}: the join was ended and waited for");
        assert!(
            left.local_modes.contains(cooked) && left.input_modes.contains(steered),
            "{signal}: the terminal is left as it was found: {left:?}"
        );
    }
}

// Round council-20261207T055706156-000066 (F6, F9, F17): no maker is
// looked for on the plain path because no key can say its word, and
// nothing held that: a pinned key saying it, the maker's own among
// them, is refused as no ask a key makes, with no session read.
#[test]
fn a_pinned_key_that_says_the_plain_commands_word_is_refused_and_nothing_is_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asked) = stood(dir.path(), SKIFF);
    fs::write(dir.path().join("state").join("made-by"), "kestrel\n").expect("laid");
    let plain = format!("{TERNS} --through-here");

    for from in ["kestrel", "osprey"] {
        let (ran, said) = asking(dir.path(), &socket, from, &plain);
        assert_eq!(
            ran.status.code(),
            Some(1),
            "{from}'s key is refused: {said}"
        );
    }

    assert_eq!(ssh_runs(dir.path()), [""; 0], "nothing is run");
    let asked = asked.lock().expect("what it was asked");
    assert!(
        asked.iter().all(|line| line != r#""Sessions""#),
        "and no session is read for either: {asked:?}"
    );
}

// Round council-20261207T055706156-000066 (F5, F10, F23): the one
// wrong use run was stopped by the command line's own reading, with
// the code alone read; the refusal worded here, for a machine named
// and no hold, was run by nothing.
#[test]
fn a_room_asked_plainly_with_no_hold_named_says_what_the_word_takes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asked) = stood(dir.path(), SKIFF);

    let (ran, said) = attach(dir.path(), &socket, &["--on", "tern", "--through-here"]);

    assert_eq!(ran.status.code(), Some(64), "it is asked wrongly: {said}");
    assert!(
        said.contains("attach --through-here takes --on, a machine, and a hold's id"),
        "and says what it takes: {said}"
    );
    let (ran, said) = attach(dir.path(), &socket, &["--through-here", "5e55aaaa"]);
    assert_eq!(
        ran.status.code(),
        Some(64),
        "as it is with no machine: {said}"
    );
    assert!(said.contains("--on"), "which it says it needs: {said}");
    assert_eq!(
        asked.lock().expect("what it was asked").len(),
        0,
        "the node is asked nothing"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");
}

// Round council-20261207T055706156-000066 (F4, F11, F20): a provider's
// program names no code for a way that dropped, so through a room it
// reaches the join is tried again only where the program itself ends
// as a dropped way does, 255, and any other code ends it.
#[test]
fn a_join_through_a_programs_room_is_tried_again_only_where_the_program_ends_as_a_drop() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let by_a_program = Node {
        sessions: ON_KESTREL_BY_A_PROGRAM,
        ..KESTREL
    };
    let (socket, _) = stood(dir.path(), by_a_program);
    let (runs, drops) = (dir.path().join("link-runs"), dir.path().join("drops"));
    let link = format!(
        "printf '%s\\n' \"$*\" >> '{runs}'\n\
         if [ -e '{drops}' ]; then rm '{drops}'; exit 255; fi\n\
         exit 7\n",
        runs = runs.display(),
        drops = drops.display(),
    );
    program(dir.path(), "skiff-link", &link);
    fs::write(&drops, "").expect("the way drops the once");

    let (ran, said) = attach(dir.path(), &socket, &["--through", "skiff", "FAR001"]);

    assert_eq!(
        ran.status.code(),
        Some(7),
        "it ends as the second try did: {said}"
    );
    assert!(
        said.contains("Lost the link to tern at "),
        "the drop is said: {said}"
    );
    let asked = "run sandbox-1 -- mycelium --realm work attach --on tern 5e55aaaa --through-here";
    assert_eq!(
        fs::read_to_string(&runs).unwrap_or_default(),
        format!("{asked}\n{asked}\n"),
        "skiff is asked again after the drop, and no more once a try ends otherwise"
    );
}

// Round council-20261207T055706156-000066 (F12, F22): what answers at
// the socket chooses the words a plain ask runs, and a provider's
// program may name the command no runtime folder, so it looks in the
// temporary one, where any account could stand a socket. A key's ask
// refused such a folder; the plain one asked whatever answered.
#[test]
fn a_room_asked_plainly_asks_only_what_answers_in_a_folder_its_logins_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asked) = stood(dir.path(), SKIFF);
    let run = dir.path().join("run");
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).expect("open to others");

    let (code, said) = asked_plainly(dir.path(), &socket, "5e55aaaa");

    assert_eq!(code, Some(1), "nothing is opened: {said}");
    assert!(
        said.contains(" is open to others, so what answers there isn't asked")
            && said.ends_with(", so no session on tern is opened through this machine now\n"),
        "it says the folder, and what that keeps back: {said}"
    );
    assert_eq!(
        asked.lock().expect("what it was asked").len(),
        0,
        "what answers there is asked nothing"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");

    // A node that isn't there is said with the socket asked, since the
    // login a program gives may look where its node doesn't serve.
    fs::set_permissions(&run, fs::Permissions::from_mode(0o700)).expect("its alone");
    let nowhere = run.join("none.sock");
    let (code, said) = asked_plainly(dir.path(), &nowhere, "5e55aaaa");
    assert_eq!(code, Some(1), "nothing is opened: {said}");
    let asked_at = format!(
        "mycelium: this machine's node, asked at {}, didn't say ",
        nowhere.display()
    );
    assert!(
        said.starts_with(&asked_at)
            && said.ends_with(", so no session on tern is opened through this machine now\n"),
        "it says where it asked: {said}"
    );
}

// Round council-20261207T064420250-000068 (F2): a socket named with
// no folder has none to look at, so nothing was judged and whatever
// answered there was asked: it is in the folder the command stands
// in, which any account may have made. And the refusal carried the
// words of the other asker, a link's dialled end, of where a node
// keeps its folders (F7).
#[test]
fn a_room_asked_plainly_at_a_socket_named_with_no_folder_judges_the_one_it_stands_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_, asked) = stood(dir.path(), SKIFF);
    let run = dir.path().join("run");
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).expect("open to others");

    let ran = mycelium(dir.path(), Path::new("node.sock"))
        .current_dir(&run)
        .args(["attach", "--on", "tern", "5e55aaaa", "--through-here"])
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr);

    assert_eq!(ran.status.code(), Some(1), "nothing is opened: {said}");
    assert!(
        said.ends_with(
            ": . is open to others, so what answers there isn't asked, so no session on tern \
             is opened through this machine now\n"
        ),
        "it says the folder it stands in, and only what that keeps back: {said}"
    );
    assert_eq!(
        asked.lock().expect("what it was asked").len(),
        0,
        "what answers there is asked nothing"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");
}

// Round council-20261207T064420250-000068 (F7, F22): a folder of
// another account's was said to be open to others, which names no
// cure a login can act on: its own runtime folder isn't the one
// looked in. The filesystem's root is another account's wherever a
// test runs as no administrator.
#[test]
fn a_room_asked_plainly_in_another_accounts_folder_says_whose_it_is() {
    use std::os::unix::fs::MetadataExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (..) = stood(dir.path(), SKIFF);
    let (owner, this) = (
        fs::metadata("/").expect("the root").uid(),
        rustix::process::geteuid().as_raw(),
    );
    if owner == this {
        return;
    }

    let (code, said) = asked_plainly(dir.path(), Path::new("/none.sock"), "5e55aaaa");

    assert_eq!(code, Some(1), "nothing is opened: {said}");
    let whose = format!(
        ": / is account {owner}'s and not this one's ({this}), so what answers there isn't \
         asked, so no session on tern is opened through this machine now\n"
    );
    assert!(said.ends_with(&whose), "it says whose it is: {said}");
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");
}

// Round council-20261207T055706156-000066 (F21): a room of a build
// from before `--through-here` ends 64 on its own usage error, for a
// word the person never typed, and nothing here said it was the
// room's build.
#[test]
fn a_room_that_ends_as_one_asked_wrongly_is_said_to_be_of_a_build_from_before_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let by_a_program = Node {
        sessions: ON_KESTREL_BY_A_PROGRAM,
        ..KESTREL
    };
    let (socket, _) = stood(dir.path(), by_a_program);
    program(dir.path(), "skiff-link", "exit 64\n");

    let (ran, said) = attach(dir.path(), &socket, &["--through", "skiff", "FAR001"]);

    assert_eq!(ran.status.code(), Some(64), "it ends as skiff did: {said}");
    assert!(
        said.contains("mycelium: skiff ended as one asked wrongly")
            && said.contains("`--through-here`, its build is from before that word"),
        "and says whose build that may be: {said}"
    );
}

// Round council-20261206T224446246-000069 (F3, F11, F24): a room whose
// node says none of its folders read no record, so it refused no key
// for what it is, and kept that it had among the keys it refused.
#[test]
fn a_room_whose_node_says_no_folders_says_so_to_any_key_and_keeps_no_refusal() {
    for (unsaid, told) in [
        (
            "not a request: unknown variant `Keeps`, expected one of `Sessions`, `Machine`",
            "mycelium: this machine's node is of a build from before this one, and doesn't \
             say where it keeps the record of which machine made it: this machine opens a \
             session on another once its node is started again\n",
        ),
        (
            "not now",
            "mycelium: this machine opens no session on another now, as its node didn't say \
             where it keeps the record of which machine made it: this machine's node refused \
             (not now), so where it keeps its folders can't be told\n",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let silent = Node {
            unsaid: Some(unsaid),
            ..SKIFF
        };
        let (socket, asked) = stood(dir.path(), silent);
        fs::write(dir.path().join("state").join("made-by"), "kestrel\n").expect("laid");

        for from in ["kestrel", "osprey"] {
            let (ran, said) = asking(dir.path(), &socket, from, TERNS);
            assert_eq!(ran.status.code(), Some(1), "{from}, {unsaid}: {said}");
            assert_eq!(said, told, "{from}: the same to any key, and of no record");
        }

        assert!(
            asked_only_what_it_keeps(&asked),
            "{unsaid}: no session is read: {asked:?}"
        );
        assert_eq!(ssh_runs(dir.path()), [""; 0], "{unsaid}: none is run");
        let own = dir.path().join("xdg-state").join("mycelium");
        assert_eq!(
            (refused(dir.path()), refusals(&own)),
            (vec![], vec![]),
            "{unsaid}: and no key is kept as refused, in either folder"
        );
    }
}

#[test]
fn a_room_tells_a_key_that_isnt_its_makers_only_that_and_asks_its_node_of_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asked) = stood(dir.path(), SKIFF);
    fs::write(dir.path().join("state").join("made-by"), "kestrel\n").expect("laid");
    let own = dir.path().join("xdg-state").join("mycelium");
    fs::create_dir_all(&own).expect("the login's own state folder");
    fs::write(own.join("made-by"), "osprey\n").expect("its own name, where no node looks");

    for hold in [TERNS, "mycelium --realm work attach --on tern 00000000"] {
        let (ran, said) = asking(dir.path(), &socket, "osprey", hold);
        assert_eq!(ran.status.code(), Some(1), "{hold} is refused: {said}");
        assert_eq!(
            said,
            unread_as_maker("osprey"),
            "{hold}: the same whatever is held where"
        );
    }
    assert!(
        asked_only_what_it_keeps(&asked),
        "no session is read, by any ask: {asked:?}"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");
    let why = format!("{ONLY}, which osprey isn't: kestrel is kept as that one");
    assert_eq!(
        refused(dir.path()),
        [
            ("osprey".to_owned(), why.clone()),
            ("osprey".to_owned(), why)
        ],
        "a line each, with the maker it reads, for the room's own person"
    );
    assert_eq!(
        refusals(&own),
        [],
        "kept beside the record its node keeps, not in the login's own folder"
    );
}

// Machine security's row
// R-a-ways-key-under-the-makers-name-attaches-to-a-session (HBZALA
// fee457a0, 7 December 2026) and councils 000172 (F12) and 000174
// (F1, F7, F14, F20): a key pinned from a way passed on is the word
// of whichever machine passed the way on, under whatever name it
// chose, so a room beside could say a way under the maker's name
// and be opened a session on a third machine as the maker. A room
// reads its maker only over a key a hand pinned: the line saying a
// way, in any word or in none, is told what any key not the maker's
// is, its node is asked of no session, nothing is run, and why is
// kept beside the record for the room's own person.
#[test]
fn a_room_opens_no_session_on_another_for_a_ways_key_under_its_makers_name() {
    for word in ["1", "", "0"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (socket, asked) = stood(dir.path(), SKIFF);
        fs::write(dir.path().join("state").join("made-by"), "kestrel\n").expect("laid");

        let (ran, said) = served(
            mycelium(dir.path(), &socket)
                .args(["ssh", "--from", "kestrel"])
                .env("MYCELIUM_FROM_A_WAY", word),
            TERNS,
        );

        assert_eq!(
            ran.status.code(),
            Some(1),
            "its line saying {word:?}: it is refused: {said}"
        );
        assert_eq!(
            said,
            unread_as_maker("kestrel"),
            "its line saying {word:?}: told what any key not the maker's is"
        );
        assert!(
            asked_only_what_it_keeps(&asked),
            "its line saying {word:?}: no session is read: {asked:?}"
        );
        assert_eq!(
            ssh_runs(dir.path()),
            [""; 0],
            "its line saying {word:?}: and nothing is run"
        );
        let why = format!(
            "{ONLY}, and kestrel's key here was pinned from a way passed on to this machine, \
             which is the word of whichever machine passed it on: it is read as that one \
             only over a key a hand pinned"
        );
        assert_eq!(
            refused(dir.path()),
            [("kestrel".to_owned(), why)],
            "its line saying {word:?}: why is kept for the room's own person"
        );
    }
}

#[test]
fn a_room_whose_record_names_no_maker_laid_opens_for_none() {
    let unshared = Node {
        shares: false,
        ..SKIFF
    };
    for (node, record, mark, why) in [
        (
            SKIFF,
            Some("kestrel\n"),
            true,
            "kestrel is kept as the one that did on its own first word",
        ),
        (
            SKIFF,
            None,
            false,
            "no machine is kept as the one that made this one",
        ),
        (
            unshared,
            Some("kestrel\n"),
            false,
            "this machine's node shares nothing",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (socket, asked) = stood(dir.path(), node);
        let state = dir.path().join("state");
        if let Some(record) = record {
            fs::write(state.join("made-by"), record).expect("laid");
        }
        if mark {
            fs::write(state.join("said-made-by"), "kestrel").expect("marked");
        }

        let (ran, said) = asking(dir.path(), &socket, "kestrel", TERNS);

        assert_eq!(ran.status.code(), Some(1), "{why}: {said}");
        assert_eq!(
            said,
            unread_as_maker("kestrel"),
            "{why}: told nothing of the record, in the words any other key is told"
        );
        let kept = refused(dir.path());
        assert!(
            matches!(kept.as_slice(), [(from, kept)]
                if from == "kestrel" && kept.starts_with(&format!("{ONLY}, and {why}"))),
            "{why}: kept whole for the room's own person: {kept:?}"
        );
        assert!(
            asked_only_what_it_keeps(&asked),
            "{why}: no session is read: {asked:?}"
        );
        assert_eq!(ssh_runs(dir.path()), [""; 0], "{why}: none is run");
    }
}

// Round council-20261206T224446246-000069 (F19): the record is the one
// in the folder the node keeps, where the making laid it and the node
// reads its home, whatever folder a key's line names: an end's first
// word writes the record in the folder its line names, so read there,
// a line could name a folder that names its own key the maker's.
#[test]
fn a_room_whose_line_names_a_state_folder_reads_its_maker_where_its_node_keeps_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), SKIFF);
    let named = dir.path().join("named");
    fs::create_dir(&named).expect("the folder its line names");
    fs::write(named.join("made-by"), "osprey\n").expect("another's");
    fs::write(dir.path().join("state").join("made-by"), "kestrel\n").expect("laid");
    let by = |from: &str| {
        let mut room = mycelium(dir.path(), &socket);
        room.args(["ssh", "--from", from, "--state"]).arg(&named);
        served(&mut room, TERNS)
    };

    let (ran, said) = by("kestrel");
    assert_eq!(ran.status.code(), Some(7), "its maker is served: {said}");

    let (ran, said) = by("osprey");
    assert_eq!(ran.status.code(), Some(1), "no other is: {said}");
    assert_eq!(said, unread_as_maker("osprey"));
    assert_eq!(
        (refusals(&named).len(), refused(dir.path()).len()),
        (0, 1),
        "and the refusal is kept beside the record read, in its node's folder"
    );
}

#[test]
fn a_room_tells_its_maker_what_it_lacks_and_keeps_no_refusal_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), SKIFF);
    fs::write(dir.path().join("state").join("made-by"), "kestrel\n").expect("laid");

    let absent = "mycelium --realm work attach --on tern 00000000";
    let (ran, said) = asking(dir.path(), &socket, "kestrel", absent);

    assert_eq!(ran.status.code(), Some(1), "nothing is opened: {said}");
    assert_eq!(
        said, "mycelium: this machine's node reads no session held as 00000000 on tern\n",
        "which of the three it lacked"
    );

    // Round council-20261206T221624510-000067 (F13): words its login
    // can't run are said, so a room whose login lacks the program is
    // told apart from one whose node says none.
    let unfound = "mycelium --realm work attach --on tern 5e55cccc";
    let (ran, said) = asking(dir.path(), &socket, "kestrel", unfound);
    assert_eq!(ran.status.code(), Some(1), "nothing is opened: {said}");
    assert!(
        said.starts_with(
            "mycelium: `no-such-program-to-join-by run tern`, which this machine's node says \
             joins it, didn't run: "
        ),
        "the words that didn't run: {said}"
    );

    // Round council-20261206T224446246-000069 (F2, F18, F23): words
    // that open as this program's own and aren't the wrap round this
    // hold's join are run by nothing: run whole, they would wait here
    // to join again, by SSH that asks a terminal.
    let unread = "mycelium --realm work attach --on tern 5e55bbbb";
    let (ran, said) = asking(dir.path(), &socket, "kestrel", unread);
    assert_eq!(ran.status.code(), Some(1), "nothing is opened: {said}");
    assert_eq!(
        said,
        "mycelium: `mycelium --realm work ssh --acts`, which this machine's node says joins \
         it, is no join over a link as this build reads one, so it isn't run\n",
        "the words it wouldn't run, and nothing of them on its standard output: {:?}",
        String::from_utf8_lossy(&ran.stdout)
    );
    assert!(ran.stdout.is_empty(), "neither program of that name ran");

    assert_eq!(
        refused(dir.path()),
        [],
        "its maker's key asked nothing it may not, so none is kept as refused"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");
}

/// Kestrel's node, the machine a person asks from.
const KESTREL: Node = Node {
    here: "kestrel",
    sessions: ON_KESTREL,
    shares: false,
    unsaid: None,
};

/// `mycelium attach` with `words` after it, asked of kestrel's node.
fn attach(dir: &Path, socket: &Path, words: &[&str]) -> (Output, String) {
    let ran = mycelium(dir, socket)
        .arg("attach")
        .args(words)
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (ran, said)
}

/// What skiff is asked, by the way kestrel's node says there, whole:
/// with a terminal asked of skiff, whose line for its maker's key
/// gives one (round council-20261206T224446246-000069, F12).
const ASKED_OF_SKIFF: &str = "-o ConnectTimeout=15 -t -o ServerAliveInterval=5 -o \
                              ServerAliveCountMax=3 -- worker@192.0.2.7 mycelium --realm work \
                              attach --on tern 5e55aaaa";

#[test]
fn a_cell_no_link_reaches_is_asked_of_the_room_named_by_the_way_the_node_says_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), KESTREL);

    let (ran, said) = attach(
        dir.path(),
        &socket,
        &["--through", "skiff", "far", "harbour"],
    );

    assert_eq!(
        ran.status.code(),
        Some(7),
        "it ends as the join through skiff does: {said}"
    );
    assert!(
        said.contains(
            "mycelium: joining FAR001 (Far Harbour) on tern, held as 5e55aaaa, through skiff\n"
        ),
        "the session picked, and the room, are said first: {said}"
    );
    assert_eq!(
        ssh_runs(dir.path()),
        [ASKED_OF_SKIFF],
        "skiff is dialled once as the node dials it, and not osprey, and asked for tern's hold"
    );
}

// Round council-20261206T224446246-000069 (F10): a way that dropped as
// its session ended was replayed by no test, so a join that asked
// skiff again for a session that is no more passed every one.
#[test]
fn a_cell_opened_through_a_room_that_ended_as_the_way_dropped_is_said_and_asked_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ended = Node {
        sessions: on_kestrel!("ended"),
        ..KESTREL
    };
    let (socket, _) = stood(dir.path(), ended);
    fs::write(dir.path().join("drops"), "").expect("the way drops once");

    let (ran, said) = attach(dir.path(), &socket, &["--through", "skiff", "FAR001"]);

    assert_eq!(
        ran.status.code(),
        Some(0),
        "it ends as a session does: {said}"
    );
    assert!(
        said.contains("5e55aaaa has ended."),
        "its node reads the session ended, and that is said: {said}"
    );
    assert_eq!(
        ssh_runs(dir.path()),
        [ASKED_OF_SKIFF],
        "and skiff is asked no second time"
    );
}

// Round council-20261206T221624510-000067 (F9): nothing replayed a
// drop, so a join run once and never again, or one that asked its node
// of the session on the wrong machine, passed every test.
#[test]
fn a_cell_opened_through_a_room_is_joined_again_when_the_way_drops() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), KESTREL);
    fs::write(dir.path().join("drops"), "").expect("the way drops once");

    let (ran, said) = attach(dir.path(), &socket, &["--through", "skiff", "FAR001"]);

    assert_eq!(
        ran.status.code(),
        Some(7),
        "it ends as the second join does: {said}"
    );
    assert!(
        said.contains("Lost the link to tern at ")
            && said.contains(".\nTrying again (try 1). Ctrl+C closes this window.\n"),
        "its node still reads the session on tern, and that is said: {said}"
    );
    assert_eq!(
        ssh_runs(dir.path()),
        [ASKED_OF_SKIFF.to_owned(), ASKED_OF_SKIFF.to_owned()],
        "skiff is asked again in the same words, by a way that ends when it dies"
    );
}

/// What kestrel's node says once a link of its own reaches tern too:
/// the words that join tern's hold over that link, beside those that
/// join skiff's.
const ON_KESTREL_REACHING_TERN: &str = concat!(
    r#"{"id":"02f9","address":"FAR001","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55aaaa","attach":["mycelium","--realm","work","attach","--on","tern","#,
    r#""5e55aaaa","--","ssh","-t","--","worker@192.0.2.9","mycelium","--realm","work","#,
    r#""attach","5e55aaaa"],"at":"2026-12-06T21:00:00Z"},"#,
    r#"{"id":"04b2","address":"NEAR01","machine":"skiff","groups":[],"state":"busy","#,
    r#""held":"5e551111","attach":["mycelium","--realm","work","attach","--on","skiff","#,
    r#""5e551111","--","ssh","-t","-o","ServerAliveInterval=5","-o","#,
    r#""ServerAliveCountMax=3","--","worker@192.0.2.7","mycelium","--realm","work","#,
    r#""attach","5e551111"],"at":"2026-12-06T21:00:00Z"}"#,
);

// A session opened through a room is joined by the way to that room,
// which may stand where no link of this machine's node reaches the
// session's machine. Were the way swapped for the node's own words
// once it says some, the window would be left on them when that link
// went, the node then saying none, where the way through the room
// still reached it. So a join through a room keeps its way, whatever
// its node comes to say joins the session.
#[test]
fn a_cell_opened_through_a_room_keeps_its_way_though_the_node_says_words_that_join_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let reaching = Node {
        sessions: ON_KESTREL_REACHING_TERN,
        ..KESTREL
    };
    let (socket, _) = stood(dir.path(), reaching);
    // The node's folder is its account's alone, as a node makes its
    // own, so nothing but the join's own way keeps it from the words
    // said there.
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700))
        .expect("the folder is made this account's alone");
    fs::write(dir.path().join("drops"), "").expect("the way drops once");

    let (ran, said) = attach(dir.path(), &socket, &["--through", "skiff", "FAR001"]);

    assert_eq!(
        ran.status.code(),
        Some(7),
        "it ends as the second join does: {said}"
    );
    assert_eq!(
        ssh_runs(dir.path()),
        [ASKED_OF_SKIFF.to_owned(), ASKED_OF_SKIFF.to_owned()],
        "skiff is asked again in the same words, and tern is dialled by none of the node's"
    );
    assert!(
        !said.contains("the node's words"),
        "and nothing is said of the node's words: {said}"
    );
}

#[test]
fn a_room_named_with_no_cell_or_with_one_nothing_goes_by_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), KESTREL);

    // Round council-20261206T221624510-000067 (F5): a name of no
    // letters is no name, where every cell's title holds it.
    for nameless in [
        &["--through", "skiff"][..],
        &["--through", "skiff", ""],
        &["--through", "skiff", " "],
    ] {
        let (ran, said) = attach(dir.path(), &socket, nameless);
        assert_eq!(
            ran.status.code(),
            Some(64),
            "{nameless:?} is asked wrongly: {said}"
        );
        assert!(
            said.contains("attach --through takes a cell's name"),
            "{nameless:?}: {said}"
        );
    }

    // Round council-20261206T224446246-000069 (F6): nor is a room's.
    for roomless in ["", " "] {
        let (ran, said) = attach(dir.path(), &socket, &["--through", roomless, "FAR001"]);
        assert_eq!(
            ran.status.code(),
            Some(64),
            "{roomless:?} is asked wrongly: {said}"
        );
        assert!(
            said.contains("attach --through takes a room's name"),
            "{roomless:?}: {said}"
        );
    }

    let (ran, said) = attach(dir.path(), &socket, &["--through", "skiff", "NOPE"]);
    assert_eq!(ran.status.code(), Some(1), "nothing is opened: {said}");
    assert_eq!(
        said, "mycelium: nothing is opened through skiff as NOPE, and no cell is named NOPE\n",
        "of no hold here, which it never looked for"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");
}

/// What kestrel's node says where it reaches skiff by a provider's
/// program: tern's hold, which no link of its own reaches, and one
/// held on skiff, joined by that program run from a terminal.
const ON_KESTREL_BY_A_PROGRAM: &str = concat!(
    r#"{"id":"02f9","address":"FAR001","machine":"tern","groups":[],"state":"unreachable","#,
    r#""held":"5e55aaaa","at":"2026-12-06T21:00:00Z"},"#,
    r#"{"id":"04b2","address":"NEAR01","machine":"skiff","groups":[],"state":"busy","#,
    r#""held":"5e551111","attach":["skiff-link","run","sandbox-1","--","mycelium","--realm","#,
    r#""work","attach","5e551111"],"at":"2026-12-06T21:00:00Z"}"#,
);

/// What a room asked as a plain command says of a hold on tern, and
/// how it ended: `mycelium attach --on tern ID --through-here`.
fn asked_plainly(dir: &Path, socket: &Path, id: &str) -> (Option<i32>, String) {
    let (ran, said) = attach(dir, socket, &["--on", "tern", id, "--through-here"]);
    (ran.status.code(), said)
}

// A room its provider's program reaches is asked as a plain command,
// which that program runs as the room's own login: under no pinned
// key, so `attach --on` dialled tern by its bare name, with a wait of
// its own and none of what the room's node says, and a session was
// opened through no such room (KP0L6A 5ad54de2).
#[test]
fn a_room_asked_as_a_plain_command_becomes_the_words_its_node_says_join_over_its_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asked) = stood(dir.path(), SKIFF);

    let (code, said) = asked_plainly(dir.path(), &socket, "5e55aaaa");

    assert_eq!(code, Some(7), "it became them: {said}");
    assert_eq!(
        ssh_runs(dir.path()),
        [
            "-o EscapeChar=none -o BatchMode=yes -o ConnectTimeout=5 -T -- worker@192.0.2.9 \
             mycelium --realm work attach 5e55aaaa"
        ],
        "its node's own words past the wrap that joins again, as a pinned key's ask is \
         served, and never tern dialled by its bare name"
    );
    let asked = asked.lock().expect("what it was asked");
    assert!(
        !asked.is_empty() && asked.iter().all(|line| line != KEEPS),
        "no record of a maker is looked for, since no key asked: whoever runs a command \
         here is this login already: {asked:?}"
    );
    assert_eq!(refused(dir.path()), [], "and nothing is kept as refused");
}

#[test]
fn a_room_asked_as_a_plain_command_says_what_it_lacks_and_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), SKIFF);

    let (code, said) = asked_plainly(dir.path(), &socket, "5e550000");
    assert_eq!(code, Some(1), "nothing is opened: {said}");
    assert_eq!(
        said, "mycelium: this machine's node reads no session held as 5e550000 on tern\n",
        "a hold its node reads none of"
    );

    let (code, said) = asked_plainly(dir.path(), &socket, "5e55bbbb");
    assert_eq!(code, Some(1), "nothing is opened: {said}");
    assert_eq!(
        said,
        "mycelium: `mycelium --realm work ssh --acts`, which this machine's node says joins \
         it, is no join over a link as this build reads one, so it isn't run\n",
        "words of this program's that are no wrap round a join"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");

    let (ran, said) = attach(dir.path(), &socket, &["--through-here", "5e55aaaa"]);
    assert_eq!(
        ran.status.code(),
        Some(64),
        "with no machine named it is asked wrongly: {said}"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");
}

#[test]
fn a_cell_is_asked_of_a_room_a_program_reaches_as_a_plain_command_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let by_a_program = Node {
        sessions: ON_KESTREL_BY_A_PROGRAM,
        ..KESTREL
    };
    let (socket, _) = stood(dir.path(), by_a_program);
    let runs = dir.path().join("link-runs");
    let link = format!("printf '%s\\n' \"$*\" >> '{}'\nexit 7\n", runs.display());
    program(dir.path(), "skiff-link", &link);

    let (ran, said) = attach(dir.path(), &socket, &["--through", "skiff", "FAR001"]);

    assert_eq!(
        ran.status.code(),
        Some(7),
        "it ends as the join through skiff does: {said}"
    );
    assert!(
        said.contains(
            "mycelium: joining FAR001 (Far Harbour) on tern, held as 5e55aaaa, through skiff\n"
        ),
        "the session picked, and the room, are said first: {said}"
    );
    assert_eq!(
        fs::read_to_string(&runs).unwrap_or_default(),
        "run sandbox-1 -- mycelium --realm work attach --on tern 5e55aaaa --through-here\n",
        "skiff is reached once by the program its node reaches it by, and asked for tern's \
         hold by the words its own node says"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and no SSH is run from here");
}
