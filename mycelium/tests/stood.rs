//! How a machine's take went, as `mycelium stood` asks it of this
//! machine's node: the answer is printed alone, a line of JSON, and
//! a refusal prints nothing and fails saying why.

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

/// How tern's take went, as the node here answers it for tern.
const STOOD: &str = "{\"machine\":\"tern\",\"at\":\"2026-12-07T06:20:00Z\",\
    \"path\":\"/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-mycelium\",\
    \"commit\":\"2222222222222222222222222222222222222222\",\"revision\":1796609999,\
    \"since\":\"2026-12-07T06:00:00Z\",\"took\":\"2026-12-07T05:59:58Z\",\"passed_on\":false,\
    \"proved\":\"2026-12-07T06:00:09Z\",\"restarts\":0,\"went_back\":null,\"before\":2,\
    \"now\":2,\"lender\":null,\"kept\":true}";

/// Why the node here refuses to say it for wren.
const UNREACHED: &str = "no link reaches wren now";

/// What a worker socket whose node is from before it said how a take
/// went answers the ask.
const OLDER: &str = "not an ask of the worker socket: unknown variant `Stood`, expected one \
    of `Presence`, `Cells`";

/// What a worker socket answers an ask that it doesn't know and that
/// is no ask of how a take went.
const OTHER: &str = "not an ask of the worker socket: unknown variant `Take`, expected one \
    of `Presence`, `Cells`";

/// What a worker chose to refuse in, said by the node here under that
/// worker's name.
const CHOSEN: &str = "gull answered: not an ask of the worker socket: unknown variant `Stood`";

// Z3U3FS 53ade50b, 7 December 2026: what moves `proved` reads each
// room's own word of its take from a program, so the word is one
// line of JSON with nothing around it, and a refusal is no line at
// all and an end that isn't zero, never a line that reads as a room.
#[test]
fn stood_prints_what_a_machine_says_of_its_take_alone_and_fails_where_none_is_said() {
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
            let answer = if line.contains("\"tern\"") {
                format!("{{\"Ok\":{{\"Stood\":{STOOD}}}}}\n")
            } else if line.contains("\"gull\"") {
                format!("{{\"Err\":\"{OLDER}\"}}\n")
            } else {
                format!("{{\"Err\":\"{UNREACHED}\"}}\n")
            };
            if read.is_err() || heard.send(line).is_err() {
                return;
            }
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    made(&home.path().join("r"), &socket, PATIENCE);
    let ended = mycelium(home.path(), &["stood", "tern"])
        .output()
        .expect("the command runs");
    let failed = String::from_utf8_lossy(&ended.stderr);
    assert!(
        ended.status.success(),
        "it ends {}, saying: {failed}",
        ended.status
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"Stood\":{\"machine\":\"tern\"}}\n"),
        "the node is asked for the room named"
    );
    assert_eq!(
        String::from_utf8_lossy(&ended.stdout),
        format!("{STOOD}\n"),
        "the room's word is printed as it was answered, on one line, with nothing around it"
    );
    let ended = mycelium(home.path(), &["stood", "wren"])
        .output()
        .expect("the command runs");
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"Stood\":{\"machine\":\"wren\"}}\n"),
        "the node is asked for the other room"
    );
    assert!(
        !ended.status.success() && ended.stdout.is_empty(),
        "a room that isn't reached fails the command, and prints no line: {ended:?}"
    );
    let failed = String::from_utf8_lossy(&ended.stderr);
    assert!(failed.contains(UNREACHED), "and says why: {failed}");
    // Council 000199 (F2, F16, F23): at a node's own socket those
    // words are a room's, passed on by a node from before it said
    // them under the room's name, and say nothing of a worker socket
    // here, so nobody is told to restart this node.
    let ended = mycelium(home.path(), &["stood", "gull"])
        .output()
        .expect("the command runs");
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"Stood\":{\"machine\":\"gull\"}}\n"),
        "the node is asked for a third room"
    );
    let failed = String::from_utf8_lossy(&ended.stderr);
    assert!(
        !ended.status.success() && ended.stdout.is_empty() && failed.contains(OLDER),
        "it fails, prints no line and says what was answered: {failed}"
    );
    assert!(
        !failed.contains("a hand restarts it"),
        "a node's own socket is never said to want a restart for it: {failed}"
    );
}

// KP0L6A 4b166023, 7 December 2026: whoever judges a build good for
// every room runs on any of them, where a session has no node socket
// and asks the worker socket its node named to it. Council 000198
// (F1, F5): nothing ran the command there, nor showed which refusal
// it reads as a node from before the ask.
#[test]
fn stood_on_a_machine_asks_the_worker_socket_its_session_was_told() {
    let home = tempfile::tempdir().expect("a home");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.path().join("r"))
        .expect("its runtime folder is made");
    let worker = home.path().join("worker.sock");
    let node = UnixListener::bind(&worker).expect("a worker socket");
    let (heard, asked) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in node.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            let answer = if line.contains("\"tern\"") {
                format!("{{\"Ok\":{{\"Stood\":{STOOD}}}}}\n")
            } else if line.contains("\"wren\"") {
                format!("{{\"Err\":\"{UNREACHED}\"}}\n")
            } else if line.contains("\"gull\"") {
                format!("{{\"Err\":\"{CHOSEN}\"}}\n")
            } else if line.contains("\"grebe\"") {
                format!("{{\"Err\":\"{OTHER}\"}}\n")
            } else {
                format!("{{\"Err\":\"{OLDER}\"}}\n")
            };
            if read.is_err() || heard.send(line).is_err() {
                return;
            }
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    // With no node socket under its home, as a session on a worker.
    let stood = |machine: &str| {
        let ended = mycelium(home.path(), &["stood", machine])
            .env("MYCELIUM_WORKER_SOCKET", &worker)
            .env("MYCELIUM_REALM", "work")
            .output()
            .expect("the command runs");
        assert_eq!(
            asked.recv_timeout(PATIENCE),
            Ok(format!("{{\"Stood\":{{\"machine\":\"{machine}\"}}}}\n")),
            "the worker socket is asked the line a node's own socket takes"
        );
        let failed = String::from_utf8_lossy(&ended.stderr).into_owned();
        (ended.status.success(), ended.stdout, failed)
    };
    let (went, printed, failed) = stood("tern");
    assert!(went, "it ends well, saying: {failed}");
    assert_eq!(
        String::from_utf8_lossy(&printed),
        format!("{STOOD}\n"),
        "the room's word is printed as the worker socket answered it, alone on one line"
    );
    let hint = "a hand restarts it on this build";
    for (machine, says, hinted) in [
        ("wren", UNREACHED, false),
        ("gull", CHOSEN, false),
        // Council 000199 (F7): the words for another ask it doesn't
        // know say nothing of the node's age.
        ("grebe", "unknown variant `Take`", false),
        ("heron", "unknown variant `Stood`", true),
    ] {
        let (went, printed, failed) = stood(machine);
        assert!(
            !went && printed.is_empty() && failed.contains(says),
            "asked of {machine} it fails, prints no line and says why: {failed}"
        );
        assert_eq!(
            failed.contains(hint),
            hinted,
            "only a node from before the ask is said to want a restart: {failed}"
        );
    }
}
