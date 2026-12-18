//! `mycelium attach --host KEY --session ID`, a join here of a
//! conversation a pi host on this machine holds: this machine's
//! node is told of the join for as long as it joins, naming this
//! machine as that node names it, since a hosted conversation runs
//! in no hold and only the joins said to its node tell who views it.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// How long a case waits on what a stand-in is to hear.
const WITHIN: Duration = Duration::from_secs(20);

/// The stand-in node's own machine, skiff, as `Machine` asks it.
const MACHINE: &str = concat!(
    r#"{"Ok":{"Machine":{"name":"skiff","measured_at":"2026-12-05T21:00:00Z","#,
    r#""state":"ready","arch":"x86_64","cpu":{}}}}"#,
);

/// What a stand-in node heard: a join's word, whole, and then that
/// the connection it came on closed.
#[derive(Debug, PartialEq, Eq)]
enum Heard {
    Joined(serde_json::Value),
    HungUp,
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

/// Answers what is asked on `stream` as the node of skiff: its
/// machine, and a join's word as kept, said to `heard` whole and
/// again as its connection closes.
fn answered(stream: UnixStream, heard: &Sender<Heard>) {
    let mut writing = stream.try_clone().expect("the socket clones");
    let mut joined = false;
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        let answer = if line == r#""Machine""# {
            MACHINE
        } else if line.starts_with(r#"{"Joined""#) {
            let said = serde_json::from_str(&line).expect("a join's word is JSON");
            let _ = heard.send(Heard::Joined(said));
            joined = true;
            r#"{"Ok":"Joined"}"#
        } else {
            r#"{"Err":"the stand-in node answers nothing else"}"#
        };
        if writeln!(writing, "{answer}").is_err() {
            break;
        }
    }
    if joined {
        let _ = heard.send(Heard::HungUp);
    }
}

/// A stand-in node of skiff at `socket`, saying what it hears of
/// joins.
fn node(socket: &Path) -> Receiver<Heard> {
    let listener = UnixListener::bind(socket).expect("a node's socket");
    let (says, heard) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let says = says.clone();
            std::thread::spawn(move || answered(stream, &says));
        }
    });
    heard
}

/// A stand-in pi host's socket for `key` under `home`, which reads
/// the line its first join opens with and keeps that join,
/// answering nothing, until the sender answered is let go; then it
/// hangs up and takes no other.
fn host(home: &Path, key: &str) -> Sender<()> {
    opened_host(home, key).0
}

/// The same stand-in host, and the line its first join opened
/// with, said once it is read.
fn opened_host(home: &Path, key: &str) -> (Sender<()>, Receiver<String>) {
    let folder = home.join("r").join("pi-host");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the hosts' folder");
    let listener = UnixListener::bind(folder.join(format!("{key}.sock"))).expect("a host's socket");
    let (keeps, kept) = channel::<()>();
    let (says, opened) = channel();
    std::thread::spawn(move || {
        let Ok((stream, _)) = listener.accept() else {
            return;
        };
        let mut opening = String::new();
        let mut reading = BufReader::new(stream);
        let _ = reading.read_line(&mut opening);
        let _ = says.send(opening);
        // Nothing is ever sent: this ends as the case lets go.
        let _ = kept.recv();
    });
    (keeps, opened)
}

/// `mycelium attach --host work-attended --session c0ffee`, begun
/// with the node at `node` and its home `home`, in a kitty window
/// where `kitty` names one and in no window a terminal names
/// otherwise, and in no hold this test may itself run in.
fn attaching(home: &Path, node: &Path, kitty: Option<&str>) -> Child {
    attach_in(home, node, kitty).spawn().expect("mycelium runs")
}

/// The command [`attaching`] begins.
fn attach_in(home: &Path, node: &Path, kitty: Option<&str>) -> Command {
    let words = ["attach", "--host", "work-attended", "--session", "c0ffee"];
    let mut command = mycelium_in(home, node, &words);
    if let Some(id) = kitty {
        command
            .env("KITTY_WINDOW_ID", id)
            .env("KITTY_LISTEN_ON", "unix:@kitty-41");
    }
    command
}

/// What kestrel's link key runs here, as SSH runs it for a client
/// asking to join `c0ffee` through the pi host `work-attended`, as
/// a view from kestrel does, with the node at `node` and its home
/// `home`. Its client's words end in `more`: what a client that
/// says whose view it is adds, and nothing of one that doesn't.
fn keyed_saying(home: &Path, node: &Path, more: &str) -> Command {
    let mut command = mycelium_in(home, node, &["ssh", "--from", "kestrel", "--state"]);
    command
        .arg(home.join("kept"))
        .env(
            "SSH_ORIGINAL_COMMAND",
            format!("mycelium --realm work attach --host work-attended --session c0ffee{more}"),
        )
        .env_remove("MYCELIUM_FROM_A_WAY");
    command
}

/// `mycelium --realm work --socket NODE` and then `words`, to be
/// begun with its home `home`, in no window a terminal names and in
/// no hold this test may itself run in.
fn mycelium_in(home: &Path, node: &Path, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "--socket"])
        .arg(node)
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_GONE")
        .env_remove("MYCELIUM_REACHED")
        .env_remove("MYCELIUM_HELD")
        .env_remove("MYCELIUM_PARKED")
        .env_remove("MYCELIUM_APP_ID")
        .env_remove("KITTY_WINDOW_ID")
        .env_remove("KITTY_LISTEN_ON")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    command
}

/// Writes the record of the hold `5e551011` in `held` as its
/// holder would, whole and through a file beside it renamed into
/// place: held by this process, with `joined` terminals joined to
/// it.
fn counts(held: &Path, joined: u32) {
    let this = std::process::id();
    let record = serde_json::json!({"id": "5e551011", "command": ["mycelium"], "folder": "/",
                                    "holder": this, "pid": this,
                                    "since": "2026-12-12T04:00:00Z", "joined": joined});
    let staged = held.join(".5e551011.json.tmp");
    fs::write(&staged, record.to_string()).expect("the record is staged");
    fs::rename(&staged, held.join("5e551011.json")).expect("the record is put in place");
}

/// Waits for `attach` to end, a minute at most, so a join that
/// never ended fails its case rather than holding it.
fn ended(mut attach: Child) {
    let since = Instant::now();
    while attach.try_wait().expect("it is waited on").is_none() {
        if since.elapsed() > Duration::from_secs(60) {
            attach.kill().expect("it is stopped");
            let said = attach.wait_with_output().expect("what it said is read");
            panic!(
                "the attach never ended: {}",
                String::from_utf8_lossy(&said.stderr)
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What a node hears of a join in `window` of the conversation these
/// cases join, through the host they join it by.
fn joined_in(window: &serde_json::Value) -> Heard {
    let joined = serde_json::json!({
        "on": "skiff", "host": "work-attended", "conversation": "c0ffee", "window": window,
    });
    Heard::Joined(serde_json::json!({ "Joined": joined }))
}

/// Has the node at `heard` hear next that the join's connection
/// closed: its word of a join goes as the join does.
fn let_go(heard: &Receiver<Heard>) {
    let next = heard.recv_timeout(WITHIN);
    assert_eq!(next, Ok(Heard::HungUp), "its word goes as the join does");
}

// The person's word, 11 December 2026: a lane a cell started for a
// review he typed for waited for a second word from him. A
// conversation a pi host holds runs in no hold, so nothing counted
// who viewed it. The node counts the joins said to it (12 December
// 2026), and this is the join that says one: for as long as it
// joins, and no longer.
#[test]
fn a_join_through_a_pi_host_here_tells_its_node_for_as_long_as_it_joins() {
    let home = short_home();
    let socket: PathBuf = home.path().join("node.sock");
    let heard = node(&socket);
    let keeps = host(home.path(), "work-attended");

    let attach = attaching(home.path(), &socket, Some("7"));
    let said = heard.recv_timeout(WITHIN);
    let window = serde_json::json!({"terminal": "kitty", "id": "7", "within": "unix:@kitty-41"});
    // Whatever was heard, the host lets the join go, so it ends.
    drop(keeps);
    assert_eq!(said, Ok(joined_in(&window)), "the node is told of it");
    let_go(&heard);
    ended(attach);
}

// A terminal that names no window is a join all the same, and the
// person views the conversation in it: uncounted, the node would say
// nobody does. It names itself by its own process, as `unnamed`.
#[test]
fn a_join_through_a_pi_host_here_in_a_terminal_that_names_no_window_is_told_too() {
    let home = short_home();
    let socket: PathBuf = home.path().join("node.sock");
    let heard = node(&socket);
    let keeps = host(home.path(), "work-attended");

    let attach = attaching(home.path(), &socket, None);
    let its = attach.id().to_string();
    let said = heard.recv_timeout(WITHIN);
    let window = serde_json::json!({"terminal": "unnamed", "id": its});
    drop(keeps);
    assert_eq!(said, Ok(joined_in(&window)), "the node is told of it");
    ended(attach);
}

// A view from another machine comes through this machine's pi host
// too, asked by that machine's link key. Said to no node, a
// conversation the person looked at only from his other machine
// counted nobody here, and a sprout it asked kept nothing of him.
// It is a join here as any is, so this machine's node is told of
// it by the process that joins, for as long as it joins and no
// longer.
#[test]
fn a_join_a_link_key_asks_through_a_pi_host_here_tells_its_node_while_it_joins() {
    a_keyed_join_tells_its_node_while_it_joins("");
}

/// Holds a join a link key asks, its key's words ending in `more`,
/// to telling this machine's node of it for as long as it joins and
/// no longer.
fn a_keyed_join_tells_its_node_while_it_joins(more: &str) {
    let home = short_home();
    let socket: PathBuf = home.path().join("node.sock");
    let heard = node(&socket);
    let keeps = host(home.path(), "work-attended");

    let attach = keyed_saying(home.path(), &socket, more)
        .spawn()
        .expect("mycelium runs");
    let its = attach.id().to_string();
    let said = heard.recv_timeout(WITHIN);
    let window = serde_json::json!({"terminal": "unnamed", "id": its});
    // Whatever was heard, the host lets the join go, so it ends.
    drop(keeps);
    assert_eq!(said, Ok(joined_in(&window)), "the node is told of it");
    let_go(&heard);
    ended(attach);
}

// A view from another machine may be an agent's there, and an
// agent's view is nobody's. Its link key's words may say whose it
// is: one said an agent's joins the host as any does, and this
// machine's node is told of no join, so it counts nobody for it.
#[test]
fn a_join_a_link_key_says_is_an_agents_joins_its_host_and_tells_no_node() {
    let home = short_home();
    let socket: PathBuf = home.path().join("node.sock");
    let heard = node(&socket);
    let (keeps, opened) = opened_host(home.path(), "work-attended");

    let attach = keyed_saying(home.path(), &socket, " --by agent")
        .spawn()
        .expect("mycelium runs");
    let joined = opened.recv_timeout(WITHIN);
    let said = heard.recv_timeout(Duration::from_secs(3));
    // Whatever was heard, the host lets the join go, so it ends.
    drop(keeps);
    assert!(joined.is_ok(), "the host is joined: {joined:?}");
    assert_eq!(
        said,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout),
        "an agent's view is told to no node"
    );
    ended(attach);
}

// One its key's words say is the person's is told as a view from
// that machine was before its key said whose.
#[test]
fn a_join_a_link_key_says_is_the_persons_tells_its_node_while_it_joins() {
    a_keyed_join_tells_its_node_while_it_joins(" --by person");
}

// A node that isn't up as the join begins is told once it is: a join
// never said would be counted as nobody viewing, for as long as the
// person looked on.
#[test]
fn a_join_through_a_pi_host_here_tells_a_node_that_came_up_after_it_began() {
    let home = short_home();
    let socket: PathBuf = home.path().join("node.sock");
    let keeps = host(home.path(), "work-attended");

    let attach = attaching(home.path(), &socket, Some("7"));
    // Nothing answers at the node's socket until the join has had
    // time to ask there and find nothing.
    std::thread::sleep(Duration::from_millis(600));
    let heard = node(&socket);
    let said = heard.recv_timeout(WITHIN);
    drop(keeps);
    let told = matches!(&said, Ok(Heard::Joined(join)) if join["Joined"]["on"] == "skiff");
    assert!(told, "the node is told once it stands: {said:?}");
    ended(attach);
}

// A window's session is a hold whose own program is this join, and it runs
// on with no terminal joined to its hold: nobody is at it then. Said for as
// long as it ran, every session the person had ever opened would count as
// one viewing. So a join that is a hold's own program is said only while
// its hold counts a terminal, let go as the last leaves and said again as
// one comes.
#[test]
fn a_join_that_is_a_holds_own_program_is_told_only_while_its_hold_counts_a_terminal() {
    let home = short_home();
    let socket: PathBuf = home.path().join("node.sock");
    let heard = node(&socket);
    let keeps = host(home.path(), "work-attended");
    let held = home.path().join("held");
    fs::create_dir(&held).expect("the folder of holds");
    counts(&held, 0);

    let attach = attach_in(home.path(), &socket, None)
        .env("MYCELIUM_HELD", "5e551011")
        .env("MYCELIUM_PARKED", held.join("5e551011.parked"))
        .spawn()
        .expect("mycelium runs");
    let unviewed = heard.recv_timeout(Duration::from_secs(3));
    counts(&held, 1);
    let viewed = heard.recv_timeout(WITHIN);
    counts(&held, 0);
    let left = heard.recv_timeout(WITHIN);
    drop(keeps);
    assert_eq!(
        unviewed,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout),
        "a hold with no terminal joined is viewed by nobody"
    );
    let told = matches!(&viewed, Ok(Heard::Joined(join)) if join["Joined"]["on"] == "skiff");
    assert!(told, "said once a terminal joins its hold: {viewed:?}");
    assert_eq!(left, Ok(Heard::HungUp), "and let go as the last leaves");
    ended(attach);
}
