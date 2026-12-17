//! What a session is told, whole, where the node behind its worker
//! socket was started before it took what the session asked: each
//! command a session asks that socket by, run as a worker machine's
//! process against a socket whose node knows none of its asks.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// What a worker socket's node from before an ask answers it.
const UNKNOWN: &str = "not an ask of the worker socket: unknown variant `Asked`, expected \
                       `Presence`";

/// What a node from before it read the realm answers a read of its
/// own machine's cells: one session, and neither that the asker reads
/// the realm nor why it doesn't.
fn cells() -> serde_json::Value {
    let here = serde_json::json!({
        "key": "session:HERE01", "id": "01a1", "address": "HERE01", "title": "Here",
        "state": "busy", "machine": "skiff", "groups": [],
    });
    serde_json::json!({"Ok": {"Cells": {
        "realm": "work",
        "sessions": [here],
        "machines": [{"name": "skiff", "state": "ready"}],
    }}})
}

/// A worker socket under `dir` whose node is from before every ask
/// but the one for its own machine's cells: it answers that one with
/// [`cells`], and every other line of every connection with
/// [`UNKNOWN`].
fn older(dir: &Path) -> PathBuf {
    let socket = dir.join("worker.sock");
    let listening = UnixListener::bind(&socket).expect("it binds");
    std::thread::spawn(move || {
        for stream in listening.incoming() {
            let stream = stream.expect("a client comes");
            std::thread::spawn(move || {
                let mut writing = &stream;
                for line in BufReader::new(&stream).lines().map_while(Result::ok) {
                    let answer = match line.as_str() {
                        r#"{"Cells":{}}"# => cells(),
                        _ => serde_json::json!({"Err": UNKNOWN}),
                    };
                    if writeln!(writing, "{answer}").is_err() {
                        break;
                    }
                }
            });
        }
    });
    socket
}

/// What `mycelium --realm work` and `words` did with nothing on its
/// input, held in that realm with no node's socket in its reach and
/// told the worker socket [`older`] opens under `dir`.
fn asked(dir: &Path, words: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command.args(["--realm", "work"]).args(words);
    command.env_remove("AGENTS_RUNTIME_DIR");
    command.env("MYCELIUM_REALM", "work");
    command.env("MYCELIUM_WORKER_SOCKET", older(dir));
    command.envs(["HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"].map(|name| (name, dir)));
    command.stdin(Stdio::null());
    command.output().expect("the command runs")
}

/// The words a session is told of `what` its node was started before,
/// whole, up to the node's own reason.
fn told(what: &str) -> String {
    format!(
        "the node here was started before it {what} through its worker socket, and a session \
         starts no node: tell your orchestrator, as a finding, that this machine's node runs a \
         build from before it"
    )
}

// A session starts no node, on a worker machine or on any other, so
// a restart is a call that fails from where it stands. Each ask a
// session makes of the worker socket says who to tell, in the same
// words whatever was asked, and then the node's own reason. What a
// receptor's reader asks there is no session's, and is no row here.
#[test]
fn each_ask_a_node_from_before_didnt_take_says_who_to_tell_and_then_the_nodes_reason() {
    let carry = "carry QEST-20261112-HARBOR --to tern --itself --why short";
    let asks = [
        ("sensed --cell 7WRKR1", "said what a cell senses"),
        ("sessions", "read the realm"),
        ("run --need machine=tern -- echo hi", "took a run"),
        (carry, "took a session's carry of itself"),
        ("hyphae list -o json", "answered a read of its hyphae"),
    ];
    for (words, what) in asks {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let words: Vec<&str> = words.split(' ').collect();
        let ran = asked(dir.path(), &words);
        let said = String::from_utf8_lossy(&ran.stderr);
        let whole = format!("{} ({UNKNOWN})", told(what));
        assert!(
            !ran.status.success() && said.contains(&whole),
            "{words:?} fails, told {whole:?}: {ran:?}"
        );
    }
}

// A node from before it read the realm says its own machine's cells
// and no reason why, so the command draws those and says of them, in
// one line, whose they are and who to tell of the node.
#[test]
fn cells_drawn_of_this_machine_alone_for_a_node_from_before_say_who_to_tell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ran = asked(dir.path(), &["cells", "-o", "json"]);
    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    let line = format!(
        "mycelium: these are this machine's cells alone: {}\n",
        told("read the realm")
    );
    assert!(
        ran.status.success() && printed.contains("HERE01"),
        "its own machine's cells are drawn: {ran:?}"
    );
    assert!(
        said.contains(&line),
        "and it is told whose they are and who to tell, with no reason of the node's: {said}"
    );
}

// A socket named by `--socket` is asked whatever it is, and a worker
// socket asked a run as a node's own socket takes one refuses it
// whatever its node's age, in its parser's words. That is no node
// from before: the command says what the socket is, then the
// socket's reason, and ends on the one run a worker socket takes.
#[test]
fn a_run_a_named_worker_socket_refused_is_told_what_it_is_and_the_run_it_takes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("worker.sock");
    let socket = socket.to_str().expect("its path is text");
    let words = ["--socket", socket, "run", "--need", "cores=2", "--", "true"];
    let ran = asked(dir.path(), &words);
    let whole = format!(
        "mycelium: the socket asked is a worker socket, and this run was asked of it as a \
         node's own socket takes one, so it ran nowhere ({UNKNOWN}). A worker socket takes a \
         run only from a session its node holds, asked with no socket named, of one machine \
         by name and nothing more: `mycelium run --need machine=MACHINE -- COMMAND`\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stderr),
        whole,
        "wanted the refusal to say what the socket is and end on the run it takes"
    );
    assert_eq!(
        ran.status.code(),
        Some(255),
        "wanted it to end as a run that ran nowhere: {ran:?}"
    );
}
