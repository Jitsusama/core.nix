//! A worker's brake, as `mycelium stays` asks it of this machine's node:
//! the word reaches the node as said, and what the node answers is
//! printed.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::sync::mpsc;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the command has to ask and to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// What the node here answers each ask, a line of its own.
const STANDS: &str = "{\"Ok\":{\"Stays\":{\"machine\":\"tern\",\"stands\":\"as tern read it\"}}}";

// KP0L6A a64e853f, 7 December 2026: the machine that made a room has
// it stay on the build it runs with one word, and lifts that with
// another, where a login to the room laid a file before.
#[test]
fn stays_asks_this_machines_node_to_lay_a_worker_machines_mark_and_lift_lifts_it() {
    let home = tempfile::tempdir().expect("a home");
    let runtime = home.path().join("r").join("mycelium");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&runtime)
        .expect("its runtime folder is made");
    let socket = runtime.join("work.sock");
    let (heard, asked) = mpsc::channel();
    let listens = socket.clone();
    std::thread::spawn(move || {
        let node = UnixListener::bind(listens).expect("a node's socket");
        for stream in node.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_err() || heard.send(line).is_err() {
                return;
            }
            let _ = stream.write_all(format!("{STANDS}\n").as_bytes());
        }
    });
    made(&home.path().join("r"), &socket, PATIENCE);
    for (words, said) in [
        (
            &["stays", "tern"][..],
            "{\"Stays\":{\"machine\":\"tern\"}}\n",
        ),
        (
            &["stays", "tern", "--lift"][..],
            "{\"Stays\":{\"machine\":\"tern\",\"lift\":true}}\n",
        ),
    ] {
        let ended = mycelium(home.path(), words)
            .output()
            .expect("the command runs");
        let printed = String::from_utf8_lossy(&ended.stdout);
        let failed = String::from_utf8_lossy(&ended.stderr);
        assert!(
            ended.status.success(),
            "{words:?} ends {}, saying: {failed}",
            ended.status
        );
        assert_eq!(
            asked.recv_timeout(PATIENCE).as_deref(),
            Ok(said),
            "{words:?}: the node is asked for the room, and told of no machine that asked"
        );
        assert!(
            printed.contains("as tern read it"),
            "{words:?}: what stands is printed: {printed}"
        );
    }
}

// Council 000156, 7 December 2026: a refused brake was printed as an
// answer and the command ended 0, so whatever goes on only once a
// room is held went on past a room that wasn't.
#[test]
fn stays_fails_and_prints_nothing_where_the_worker_machine_is_not_said_to_be_held() {
    let home = tempfile::tempdir().expect("a home");
    let runtime = home.path().join("r").join("mycelium");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&runtime)
        .expect("its runtime folder is made");
    let socket = runtime.join("work.sock");
    let listens = socket.clone();
    std::thread::spawn(move || {
        let node = UnixListener::bind(listens).expect("a node's socket");
        for stream in node.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            if BufReader::new(&stream).read_line(&mut line).is_err() {
                return;
            }
            let _ = stream.write_all(b"{\"Err\":\"tern is held by nobody here\"}\n");
        }
    });
    made(&home.path().join("r"), &socket, PATIENCE);
    for words in [&["stays", "tern"][..], &["stays", "tern", "--lift"][..]] {
        let ended = mycelium(home.path(), words)
            .output()
            .expect("the command runs");
        let printed = String::from_utf8_lossy(&ended.stdout);
        let failed = String::from_utf8_lossy(&ended.stderr);
        assert!(
            !ended.status.success(),
            "{words:?}: a refusal is no success, printing: {printed}"
        );
        assert_eq!(printed, "", "{words:?}: nothing is printed as an answer");
        assert!(
            failed.contains("tern is held by nobody here"),
            "{words:?}: it says why: {failed}"
        );
    }
}
