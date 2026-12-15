//! What `mycelium node --glimpse` takes: a daemon's name, the kinds
//! the node reads of it and its socket, each refused past its shape
//! before the node starts.

use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use rustix::process::{Pid, Signal, kill_process};

/// How long a node given a wrong start line has to end: one that takes
/// it serves on, and is stopped once this is spent.
const PATIENCE: Duration = Duration::from_secs(30);

/// How `mycelium node` ends and what it says, given `words`, in a home
/// of its own; a node still running past [`PATIENCE`] fails the case.
fn node_given(words: &[&str]) -> (ExitStatus, String) {
    let home = tempfile::tempdir().expect("a home");
    let node = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .arg("node")
        .args(words)
        .env_clear()
        .env("HOME", home.path())
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("XDG_RUNTIME_DIR", home.path().join("run"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let pid = Pid::from_child(&node);
    let (ended, ending) = mpsc::channel();
    std::thread::spawn(move || ended.send(node.wait_with_output()));
    let (ran, stopped) = if let Ok(ran) = ending.recv_timeout(PATIENCE) {
        (ran, false)
    } else {
        let _ = kill_process(pid, Signal::KILL);
        (ending.recv().expect("the stopped node is waited on"), true)
    };
    let ran = ran.expect("the node is waited on");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert!(!stopped, "the node took the start line and ran on: {said}");
    (ran.status, said)
}

#[test]
fn a_glimpse_past_its_shape_is_refused_saying_why() {
    let shape = "NAME:KIND,KIND=PATH, the daemon's name, the kinds the node reads of it and \
                 its socket";
    let seventeen = (0..17).map(|kind| format!("k{kind}")).collect::<Vec<_>>();
    let many = format!("agents:{}=/run/a.sock", seventeen.join(","));
    let kinds = "it names 1 to 16 kinds and none twice, each 1 to 32 lowercase letters, \
                 digits and `-`";
    for (said, why) in [
        ("agents:sessions", "it says no `=`".to_owned()),
        ("agents=/run/a.sock", "it says no `:`".to_owned()),
        (
            "Agents:sessions=/run/a.sock",
            "a daemon's name is 1 to 32 lowercase letters, digits and `-`".to_owned(),
        ),
        ("agents:=/run/a.sock", kinds.to_owned()),
        ("agents:a,a=/run/a.sock", kinds.to_owned()),
        (many.as_str(), kinds.to_owned()),
        (
            "agents:sessions=run/a.sock",
            "\"run/a.sock\" doesn't begin at `/`: give the socket's path whole".to_owned(),
        ),
    ] {
        let (ran, told) = node_given(&["--glimpse", said]);
        assert_eq!(ran.code(), Some(64), "{said} is a wrong start line: {told}");
        assert!(
            told.contains(&format!("{shape}: {why}")),
            "{said}: told {told}"
        );
    }
}

#[test]
fn two_glimpses_of_one_daemon_are_a_wrong_start_line() {
    let (ran, told) = node_given(&[
        "--realm",
        "work",
        "--glimpse",
        "agents:sessions=/run/a.sock",
        "--glimpse",
        "agents:turns=/run/b.sock",
    ]);
    assert_eq!(ran.code(), Some(64), "the node doesn't start: {told}");
    assert!(
        told.contains(
            "--glimpse names the daemon agents twice: name each once, with every kind read of it"
        ),
        "told why: {told}"
    );
}
