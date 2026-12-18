//! An agents' machine's starts, as `mycelium starts ACT ROOM` asks this
//! machine's node to have the machine stop, resume or list them: the ask
//! reaches the node as said, and each way it ends is one word on stdout and
//! a status of its own, with why on one line of stderr.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::mpsc;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the command has to ask and to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// The socket of this machine's node under `home`, its folder made.
fn socket_in(home: &Path) -> PathBuf {
    let runtime = home.join("r").join("mycelium");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&runtime)
        .expect("its runtime folder is made");
    runtime.join("work.sock")
}

/// A node under `home` that answers each ask with the next of
/// `answers`, a line of its own, and goes unanswering once they are
/// spent; what it hears each ask as.
fn node(home: &Path, answers: Vec<String>) -> mpsc::Receiver<String> {
    let socket = socket_in(home);
    let (heard, asked) = mpsc::channel();
    let listens = socket.clone();
    std::thread::spawn(move || {
        let node = UnixListener::bind(listens).expect("a node's socket");
        let mut answers = answers.into_iter();
        for stream in node.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_err() || heard.send(line).is_err() {
                return;
            }
            if let Some(answer) = answers.next() {
                let _ = stream.write_all(format!("{answer}\n").as_bytes());
            }
        }
    });
    made(&home.join("r"), &socket, PATIENCE);
    asked
}

/// How `mycelium` ends run with `words` under `home`: its status,
/// what it printed and what it said of why.
fn ended(home: &Path, words: &[&str]) -> (Option<i32>, String, String) {
    told(&mycelium(home, words).output().expect("the command runs"))
}

/// A command's ending as [`ended`] answers it.
fn told(ended: &Output) -> (Option<i32>, String, String) {
    let printed = String::from_utf8_lossy(&ended.stdout).into_owned();
    let failed = String::from_utf8_lossy(&ended.stderr).into_owned();
    (ended.status.code(), printed, failed)
}

/// The answer that tern ended an ask as `ended`, JSON.
fn answer(ended: &str) -> String {
    format!("{{\"Ok\":{{\"StartsOf\":{{\"machine\":\"tern\",\"ended\":{ended}}}}}}}")
}

// The person stops agents' starts by a word said where they work,
// and until 10 December 2026 that word reached no room: this command
// asks this machine's node to have a room's node stop its own.
#[test]
fn starts_asks_this_machines_node_to_have_a_worker_machine_stop_resume_or_list_its_starts() {
    let home = tempfile::tempdir().expect("a home");
    let begun = "{\"folder\":\"/work/harbour\",\"session\":\"s-harbour\"}";
    let answers = vec![
        answer("{\"stopped\":{\"newest\":[]}}"),
        answer("{\"allowed\":{\"newest\":[]}}"),
        answer(&format!("{{\"allowed\":{{\"newest\":[{begun},{begun}]}}}}")),
        // A worker that names no starts begun lately lists none.
        answer("{\"stopped\":{}}"),
    ];
    let asked = node(home.path(), answers);

    let (status, printed, failed) = ended(home.path(), &["starts", "stop", "tern"]);
    assert_eq!(
        (status, printed.as_str(), failed.as_str()),
        (Some(0), "stopped\n", ""),
        "how the room's starts stand after it, one word, ending well"
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"StartsOf\":{\"machine\":\"tern\",\"act\":\"stop\"}}\n"),
        "the node is asked for the room by its name, and told of no machine that asked"
    );

    let (status, printed, failed) = ended(home.path(), &["starts", "resume", "tern"]);
    assert_eq!(
        (status, printed.as_str(), failed.as_str()),
        (Some(0), "allowed\n", "")
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"StartsOf\":{\"machine\":\"tern\",\"act\":\"resume\"}}\n")
    );

    let (status, printed, failed) = ended(home.path(), &["starts", "list", "tern"]);
    assert_eq!(
        (status, printed, failed.as_str()),
        (Some(0), format!("allowed\n{begun}\n{begun}\n"), ""),
        "the word alone on the first line, then each session begun there lately on a \
         line of its own"
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"StartsOf\":{\"machine\":\"tern\",\"act\":\"list\"}}\n")
    );

    // A machine's name is another node's word, so whatever asks says
    // `--` before it.
    let (status, printed, failed) = ended(home.path(), &["starts", "list", "--", "-tern"]);
    assert_eq!(
        (status, printed.as_str(), failed.as_str()),
        (Some(0), "stopped\n", "")
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"StartsOf\":{\"machine\":\"-tern\",\"act\":\"list\"}}\n"),
        "what follows it is the room, whatever it opens with"
    );
}

// Whatever asks goes on by how the ask ended: again later, by
// another road, or not at all. A status or a word shared by two of
// them would have it guess whether a worker's agents still start.
#[test]
fn starts_of_a_machine_end_each_way_with_a_word_and_a_status_of_their_own_and_say_why() {
    let home = tempfile::tempdir().expect("a home");
    let why = "{\"why\":\"as tern said\"}";
    let ways = [
        (format!("{{\"unreached\":{why}}}"), "unreached", 69),
        (format!("{{\"unknown\":{why}}}"), "unknown", 75),
        (format!("{{\"refused\":{why}}}"), "refused", 65),
        (format!("{{\"unasked\":{why}}}"), "unasked", 64),
        (format!("{{\"not-its-maker\":{why}}}"), "not-its-maker", 77),
        (format!("{{\"too-old\":{why}}}"), "too-old", 76),
    ];
    let mut answers: Vec<_> = ways.iter().map(|(ended, ..)| answer(ended)).collect();
    answers.extend([
        // A node here from before the ask reads no such request.
        "{\"Err\":\"not a request: unknown variant `StartsOf`\"}".to_owned(),
        // One that refuses in words of its own.
        "{\"Err\":\"tern is no machine this node made\"}".to_owned(),
        // One that answers another ask's answer.
        "{\"Ok\":\"Carrying\"}".to_owned(),
    ]);
    let asked = node(home.path(), answers);
    let stops = ["starts", "stop", "tern"];
    for (_, word, status) in &ways {
        assert_eq!(
            ended(home.path(), &stops),
            (
                Some(*status),
                format!("{word}\n"),
                format!("mycelium: {word}: as tern said\n")
            ),
            "{word}: the word alone is printed, and why is one line of stderr"
        );
    }
    assert_eq!(
        ended(home.path(), &stops),
        (
            Some(76),
            "too-old\n".to_owned(),
            "mycelium: too-old: this machine's node is from before the ask (not a request: \
             unknown variant `StartsOf`)\n"
                .to_owned()
        ),
        "a node that reads no such request is from before it"
    );
    assert_eq!(
        ended(home.path(), &stops),
        (
            Some(64),
            "unasked\n".to_owned(),
            "mycelium: unasked: tern is no machine this node made\n".to_owned()
        ),
        "what the node here refuses in its own words asked the room nothing"
    );
    let (status, printed, failed) = ended(home.path(), &stops);
    assert_eq!((status, printed.as_str()), (Some(75), "unknown\n"));
    assert!(
        failed.starts_with(
            "mycelium: unknown: this machine's node answered something other than how a \
             room's starts stand, so they may be stopped or allowed or as they were"
        ),
        "what it did with the ask can't be read from another ask's answer: {failed}"
    );
    // A node that reads the ask and goes may have handed it on.
    let (status, printed, failed) = ended(home.path(), &stops);
    assert_eq!((status, printed.as_str()), (Some(75), "unknown\n"));
    assert!(
        failed.starts_with(
            "mycelium: unknown: this machine's node was asked and didn't answer, so the \
             room's starts may be stopped or allowed or as they were: "
        ),
        "{failed}"
    );
    assert_eq!(
        asked.try_iter().count(),
        ways.len() + 4,
        "each was asked once"
    );
}

// This machine's own node away for the seconds a switch takes is no
// ending of the ask: the command fails as any does, and says no
// word, so whatever asks tells it from a worker no link reaches.
#[test]
fn starts_of_a_machine_fail_as_any_command_does_where_no_node_here_answers() {
    let home = tempfile::tempdir().expect("a home");
    let _ = socket_in(home.path());
    let began = std::time::Instant::now();
    let (status, printed, failed) = ended(home.path(), &["starts", "stop", "tern"]);
    assert_eq!((status, printed.as_str()), (Some(1), ""));
    assert!(
        failed.starts_with("mycelium: this machine's node couldn't be asked: "),
        "{failed}"
    );
    assert!(
        began.elapsed() < PATIENCE,
        "it waits for no node: whoever asked asks again"
    );
}
