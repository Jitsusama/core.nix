//! A stop's record, as `mycelium stops` asks this machine's node to
//! have a worker keep one or drop one: the act reaches the node as
//! said, and each way it ends is one word on stdout and a status of
//! its own, with why on one line of stderr.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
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
    format!("{{\"Ok\":{{\"Stops\":{{\"machine\":\"tern\",\"ended\":{ended}}}}}}}")
}

// A lead's line, 10 December 2026: a stop the person said where they
// work reached no room. The tool that hears one asks this command,
// for each room, to have the room's node keep its record.
#[test]
fn stops_asks_this_machines_node_to_have_a_worker_machine_keep_a_record_or_drop_one() {
    let home = tempfile::tempdir().expect("a home");
    let answers = ["\"kept\"", "\"kept\"", "\"dropped\"", "\"dropped\""];
    let answers = answers.map(answer).to_vec();
    let asked = node(home.path(), answers);
    let record = "{\"words\":\"halt\",\"shadow\":false,\"id\":\"stop-1\",\"said_by\":null}";
    let keeps = "{\"Stops\":{\"machine\":\"tern\",\"act\":{\"keep\":\
                 {\"id\":\"stop-1\",\"shadow\":false,\"words\":\"halt\"}}}}\n";

    let (status, printed, failed) = ended(home.path(), &["stops", "keep", "tern", record]);
    assert_eq!(
        (status, printed.as_str(), failed.as_str()),
        (Some(0), "kept\n", ""),
        "one word and nothing more, ending well"
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok(keeps),
        "the node is asked for the room with the record's fields as a room keeps them, \
         and told of no machine that asked"
    );

    // A record is the person's words: read from the input, it is in
    // no list of what runs.
    let mut reading = mycelium(home.path(), &["stops", "keep", "tern", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command runs");
    let mut input = reading.stdin.take().expect("its input");
    input.write_all(record.as_bytes()).expect("it is told");
    drop(input);
    let (status, printed, failed) = told(&reading.wait_with_output().expect("it ends"));
    assert_eq!(
        (status, printed.as_str(), failed.as_str()),
        (Some(0), "kept\n", "")
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok(keeps),
        "a record read from the input is asked as one said"
    );

    let (status, printed, failed) = ended(home.path(), &["stops", "drop", "tern", "stop-1"]);
    assert_eq!(
        (status, printed.as_str(), failed.as_str()),
        (Some(0), "dropped\n", "")
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"Stops\":{\"machine\":\"tern\",\"act\":{\"drop\":\"stop-1\"}}}\n")
    );

    // A stop's id may open with a dash, so whatever asks says `--`
    // before the machine.
    let words = ["stops", "drop", "--", "tern", "-stop-1"];
    let (status, printed, failed) = ended(home.path(), &words);
    assert_eq!(
        (status, printed.as_str(), failed.as_str()),
        (Some(0), "dropped\n", "")
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"Stops\":{\"machine\":\"tern\",\"act\":{\"drop\":\"-stop-1\"}}}\n"),
        "what follows it is the room and the id, whatever each opens with"
    );
}

// Whatever asks holds the stop itself and goes on by how the ask
// ended: again later, by another road, or not at all. A status or a
// word shared by two of them would have it guess.
#[test]
fn stops_ends_each_way_with_a_word_and_a_status_of_its_own_and_says_why() {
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
        answer("\"no-folder\""),
        // A node here from before the ask reads no such request.
        "{\"Err\":\"not a request: unknown variant `Stops`\"}".to_owned(),
        // One that refuses in words of its own.
        "{\"Err\":\"tern is no machine this node made\"}".to_owned(),
        // One that answers another ask's answer.
        "{\"Ok\":\"Carrying\"}".to_owned(),
    ]);
    let asked = node(home.path(), answers);
    let drops = ["stops", "drop", "tern", "stop-1"];
    for (_, word, status) in &ways {
        assert_eq!(
            ended(home.path(), &drops),
            (
                Some(*status),
                format!("{word}\n"),
                format!("mycelium: {word}: as tern said\n")
            ),
            "{word}: the word alone is printed, and why is one line of stderr"
        );
    }
    let (status, printed, failed) = ended(home.path(), &drops);
    assert_eq!((status, printed.as_str()), (Some(78), "no-folder\n"));
    assert!(
        failed.starts_with("mycelium: no-folder: its node was told of no stops folder"),
        "{failed}"
    );
    assert_eq!(
        ended(home.path(), &drops),
        (
            Some(76),
            "too-old\n".to_owned(),
            "mycelium: too-old: this machine's node is from before the ask (not a request: \
             unknown variant `Stops`)\n"
                .to_owned()
        ),
        "a node that reads no such request is from before it, and whoever asked falls back"
    );
    // The asker's finding, 10 December 2026: what asks reads
    // `refused` as the room having answered, so in reach. A refusal
    // said here, with no link tried, is told apart from it.
    assert_eq!(
        ended(home.path(), &drops),
        (
            Some(64),
            "unasked\n".to_owned(),
            "mycelium: unasked: tern is no machine this node made\n".to_owned()
        ),
        "what the node here refuses in its own words asked the room nothing"
    );
    let (status, printed, failed) = ended(home.path(), &drops);
    assert_eq!((status, printed.as_str()), (Some(75), "unknown\n"));
    assert!(
        failed.starts_with(
            "mycelium: unknown: this machine's node answered something other than how a \
             stop's record ended, so the record may be kept or dropped or as it was"
        ),
        "what it did with the ask can't be read from another ask's answer: {failed}"
    );
    // A node that reads the ask and goes may have handed it on.
    let (status, printed, failed) = ended(home.path(), &drops);
    assert_eq!((status, printed.as_str()), (Some(75), "unknown\n"));
    assert!(
        failed.starts_with(
            "mycelium: unknown: this machine's node was asked and didn't answer, so the \
             record may be kept or dropped or as it was: "
        ),
        "{failed}"
    );
    assert_eq!(
        asked.try_iter().count(),
        ways.len() + 5,
        "each was asked once"
    );
}

// The asker's finding, 10 December 2026: what asks backs off towards
// an hour on `unreached`, which is right for a room no link reaches
// and wrong for this machine's own node away for the seconds a
// switch takes. So that is no ending of the ask: the command fails
// as any does, and says no word.
#[test]
fn stops_fails_as_any_command_does_where_no_node_here_answers_and_asks_none_again() {
    let home = tempfile::tempdir().expect("a home");
    let _ = socket_in(home.path());
    let began = std::time::Instant::now();
    let (status, printed, failed) = ended(home.path(), &["stops", "drop", "tern", "stop-1"]);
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

// What no worker keeps is refused here, before any node is asked, in
// the words a worker's node would refuse it with, and under a word and
// a status of its own: `refused` is a worker's answer, and this says
// nothing of whether the worker is in reach.
#[test]
fn stops_refuses_unasked_what_no_worker_machine_keeps() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node(home.path(), Vec::new());
    let long = format!("{{\"id\":\"a\",\"words\":\"{}\"}}", "w".repeat(40_000));
    for (words, why) in [
        (
            &["stops", "drop", "tern", "../stop-1"][..],
            "a stop's id is 1 to 200 letters, digits, `.` and `-`, the first of them no `.`, \
             and this one isn't",
        ),
        (
            &["stops", "keep", "tern", "{\"id\":\"a/b\"}"][..],
            "a stop's id is 1 to 200 letters, digits, `.` and `-`, the first of them no `.`, \
             and this one isn't",
        ),
        (
            &["stops", "keep", "tern", "{\"id\":\"a\",\"lifted\":true}"][..],
            "a room keeps no field \"lifted\" of a stop: it keeps id, shadow, said_by, where, \
             words, reaches, resumed and sent",
        ),
        (
            &["stops", "keep", "tern", "[]"][..],
            "this is no stop's record: it is no JSON object",
        ),
        (
            &["stops", "keep", "tern", long.as_str()][..],
            "a stop's record is 40021 bytes as it crosses, and a room keeps one of at most \
             32768",
        ),
    ] {
        assert_eq!(
            ended(home.path(), words),
            (
                Some(64),
                "unasked\n".to_owned(),
                format!("mycelium: unasked: {why}\n")
            ),
            "{:?}",
            &words[..3]
        );
    }
    // More than a worker keeps is read from the input only far enough
    // to be refused.
    let mut reading = mycelium(home.path(), &["stops", "keep", "tern", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command runs");
    let mut input = reading.stdin.take().expect("its input");
    let endless = format!("{{\"id\":\"a\",\"words\":\"{}", "w".repeat(1 << 20));
    // It reads so much and ends, so the rest may find no reader.
    let _ = input.write_all(endless.as_bytes());
    drop(input);
    let (status, printed, failed) = told(&reading.wait_with_output().expect("it ends"));
    assert_eq!((status, printed.as_str()), (Some(64), "unasked\n"));
    assert!(
        failed.starts_with("mycelium: unasked: this is no stop's record: ") && failed.len() < 300,
        "what it read is cut short and no record, and none of it is said back: {failed}"
    );
    assert_eq!(
        asked.try_iter().count(),
        0,
        "and the node is asked none of them"
    );
}

/// A watch of the node under `home`, once it serves: it serves once
/// it answers, since a socket bound is not yet a node that hears its
/// service manager's stop.
#[cfg(target_os = "linux")]
fn serving_at(home: &Path) -> std::os::unix::net::UnixStream {
    let socket = socket_in(home);
    made(&home.join("r"), &socket, PATIENCE);
    let mut watching = std::os::unix::net::UnixStream::connect(&socket).expect("the node answers");
    watching
        .write_all(b"{\"Watch\":{\"groups\":\">\",\"recent\":0}}\n")
        .expect("a watch asked");
    let mut first = String::new();
    BufReader::new(&watching)
        .read_line(&mut first)
        .expect("the watch answered");
    assert!(first.contains("Watching"), "it serves: {first}");
    watching
}

// A unit names the folder its worker's sessions read stops from in the
// node's environment, since a build from before the flag refuses it.
// The node starts itself again with the folder as its flag and the
// variable gone, so nothing it starts reads as told of one; a
// variable left empty tells it of none, and a folder not named whole
// from the root is said and left out, never what keeps the node
// down. Linux alone says what a process was started with.
#[cfg(target_os = "linux")]
#[test]
fn a_node_told_its_stops_folder_by_its_unit_keeps_it_from_what_it_starts() {
    for (names, whole) in [(true, true), (true, false), (false, false)] {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path();
        let _ = socket_in(home);
        let (said, stops) = (home.join("said"), home.join("stops"));
        let named = match (names, whole) {
            (true, true) => stops.as_os_str(),
            (true, false) => "state/stops".as_ref(),
            (false, _) => "".as_ref(),
        };
        let node = mycelium(home, &["node"])
            .env("MYCELIUM_STOPS", named)
            .stderr(fs::File::create(&said).expect("somewhere to say"))
            .spawn()
            .expect("the node starts");
        let _watching = serving_at(home);
        let started_with = |what: &str| {
            let read = fs::read(format!("/proc/{}/{what}", node.id())).expect("the system says");
            String::from_utf8_lossy(&read).replace('\0', " ")
        };
        let (variables, words) = (started_with("environ"), started_with("cmdline"));
        let pid = rustix::process::Pid::from_child(&node);
        rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
        let status = node.wait_with_output().expect("it ends").status;
        let said = fs::read_to_string(&said).unwrap_or_default();
        assert!(status.success(), "the node ended {status}: {said}");
        assert!(
            !variables.contains("MYCELIUM_STOPS"),
            "nothing it starts inherits the folder it was told of: {variables}"
        );
        let flag = format!("--stops={}", stops.display());
        assert_eq!(
            (words.contains(&flag), words.contains("--stops")),
            (whole, whole),
            "it serves told of the folder its unit named whole, and of none otherwise: {words}"
        );
        assert_eq!(
            said.contains("state/stops isn't named whole from the root"),
            names && !whole,
            "and says which name it was given where it keeps none for it: {said}"
        );
        assert!(!stops.exists(), "a node makes no stops folder");
    }
}
