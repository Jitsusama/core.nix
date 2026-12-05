//! `mycelium follow` run as the command a timer runs, against a socket
//! that answers as a node's does: only the command reads a node's
//! answers off the socket, names the folder it keeps in and chooses how
//! it ends, so only this shows that a refusal ends it badly, that a
//! machine's `taken` fact is read as its node writes it, that no node
//! is asked where no record names a build, which build its node is
//! started from, that a node which never answers holds no run, that
//! a run its node stops still prints what it did before, and that a
//! run which failed ends badly though nobody reads its lines.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const MYCELIUM: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-mycelium-0.1.0";
const HARNESS: &str = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-harness-0.1.0";

/// Serves `socket` as a node would, answering each client that comes
/// with the next of `answers`, and says what each asked. An answer of
/// null is none: the node goes once it has read the ask. A client that
/// hasn't come in half a minute ends it, so a command that asks less
/// than a test expects fails the test and doesn't hold it.
fn node(socket: &Path, answers: Vec<Value>) -> JoinHandle<Vec<Value>> {
    let listener = UnixListener::bind(socket).expect("the node listens");
    listener.set_nonblocking(true).expect("it waits by turns");
    std::thread::spawn(move || {
        let mut asked = Vec::new();
        for answer in answers {
            let waited = Instant::now();
            let client = loop {
                match listener.accept() {
                    Ok((client, _)) => break client,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(
                            waited.elapsed() < Duration::from_secs(30),
                            "no client came for {answer}; asked so far: {asked:?}"
                        );
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(error) => panic!("a client comes: {error}"),
                }
            };
            client
                .set_nonblocking(false)
                .expect("it reads the ask whole");
            let mut line = String::new();
            let mut reading = BufReader::new(&client);
            reading.read_line(&mut line).expect("it asks");
            asked.push(serde_json::from_str(&line).expect("an ask is JSON"));
            if !answer.is_null() {
                writeln!(&client, "{answer}").expect("it is answered");
            }
        }
        asked
    })
}

/// What a node says this machine is, with `taken` as its fact.
fn machine(taken: &Value) -> Value {
    json!({"Ok": {"Machine": {
        "name": "kestrel", "measured_at": "2026-12-05T10:00:00Z", "state": "ready",
        "os": null, "arch": "x86_64", "model": null, "cpu": {"model": null, "cores": null},
        "memory": null, "disk": null, "accelerators": null, "power": null, "room": null,
        "declared": null, "declares_nothing": true, "reached": {}, "updated": null,
        "taken": taken, "health": null,
    }}})
}

/// Writes `kind`'s record under `home` as naming `path`.
fn names(home: &Path, kind: &str, path: &str) {
    let records = home.join("records");
    std::fs::create_dir_all(&records).expect("a folder of records");
    let record = json!({"v": 1, "kind": kind, "sha": "0123abcd", "path": path, "slot": 3});
    std::fs::write(records.join(format!("{kind}.json")), record.to_string()).expect("a record");
}

/// `mycelium follow` over `home`'s records, keeping where it keeps
/// when told nowhere.
fn follow(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "--socket"])
        .arg(home.join("node.sock"))
        .args(["follow", "--records"])
        .arg(home.join("records"))
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home.join("state"));
    command
}

/// Runs `mycelium follow` over `home`'s records.
fn follows(home: &Path) -> Output {
    follow(home).output().expect("mycelium runs")
}

/// The lines `ran` printed, each as JSON.
fn lines(ran: &Output) -> Vec<Value> {
    let said = String::from_utf8_lossy(&ran.stdout);
    let lines = said.lines();
    lines
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect()
}

#[test]
fn a_build_its_node_refuses_ends_the_command_badly_and_is_kept() {
    let home = tempfile::tempdir().expect("a temporary folder");
    names(home.path(), "mycelium", MYCELIUM);
    names(home.path(), "harness", HARNESS);
    let took = json!({"kind": "harness", "path": HARNESS, "ended": "took",
        "at": "2026-12-05T10:00:02Z"});
    let answers = vec![
        machine(&Value::Null),
        json!({"Err": "its cache holds no such path"}),
        json!({"Ok": {"Taken": took}}),
    ];
    let node = node(&home.path().join("node.sock"), answers);
    let ran = follows(home.path());
    assert_eq!(
        ran.status.code(),
        Some(1),
        "a refusal fails the run: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = lines(&ran);
    let did = |line: &Value| {
        (
            line["kind"].clone(),
            line["did"].clone(),
            line["ended"].clone(),
        )
    };
    assert_eq!(
        said.iter().map(did).collect::<Vec<_>>(),
        [
            (json!("mycelium"), json!("asked"), json!("refused")),
            (json!("harness"), json!("asked"), json!("took")),
        ],
        "{said:?}"
    );
    assert_eq!(said[0]["why"], "its cache holds no such path");
    assert_eq!(
        node.join().expect("the node ends"),
        [
            json!("Machine"),
            json!({"Take": {"machine": "kestrel", "kind": "mycelium", "path": MYCELIUM}}),
            json!({"Take": {"machine": "kestrel", "kind": "harness", "path": HARNESS}}),
        ],
        "its own node is asked, by the name it says this machine has"
    );
    let kept = home.path().join("state/mycelium/followed");
    let kept = |kind: &str| -> Value {
        let held = std::fs::read(kept.join(format!("{kind}.json"))).expect("a kept file");
        serde_json::from_slice(&held).expect("kept as JSON")
    };
    assert_eq!(
        (
            kept("mycelium")["ended"].clone(),
            kept("mycelium")["asks"].clone()
        ),
        (json!("refused"), json!(1)),
        "kept in mycelium's own folder where none is named"
    );
    assert_eq!(kept("harness")["at"], "2026-12-05T10:00:02Z");
}

#[test]
fn what_its_node_says_it_took_is_followed_without_asking() {
    let home = tempfile::tempdir().expect("a temporary folder");
    names(home.path(), "harness", HARNESS);
    let took = json!({"kind": "harness", "path": HARNESS, "ended": "took",
        "at": "2026-12-05T09:00:00Z"});
    let node = node(&home.path().join("node.sock"), vec![machine(&took)]);
    let ran = follows(home.path());
    assert_eq!(
        ran.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = lines(&ran);
    assert_eq!(
        (said[1]["did"].clone(), said[1]["ended"].clone()),
        (json!("settled"), json!("took")),
        "the fact is read as a node writes it: {said:?}"
    );
    assert_eq!(node.join().expect("the node ends"), [json!("Machine")]);
}

#[test]
fn with_no_record_no_node_is_asked_and_a_record_unread_ends_it_badly() {
    let home = tempfile::tempdir().expect("a temporary folder");
    std::fs::create_dir(home.path().join("records")).expect("a folder of records");
    let ran = follows(home.path());
    assert_eq!(
        ran.status.code(),
        Some(0),
        "no node answers at its socket, and none is needed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = lines(&ran);
    assert_eq!(said.len(), 2, "a line a kind: {said:?}");
    assert!(
        said.iter()
            .all(|line| line["did"] == "nothing" && line["why"] == "no record names one"),
        "{said:?}"
    );

    std::fs::write(home.path().join("records/harness.json"), "{").expect("half a record");
    let ran = follows(home.path());
    assert_eq!(ran.status.code(), Some(1), "half a record fails the run");
    assert_eq!(lines(&ran)[1]["did"], "unread");
}

// A run that stopped where its node didn't say which machine this is
// printed none of what it had done before: a record it couldn't read
// went unsaid in the timer's journal for as long as the node was down.
#[test]
fn what_a_run_did_before_its_node_went_unanswered_is_still_printed() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home, "harness", HARNESS);
    std::fs::write(home.join("records/mycelium.json"), "{").expect("half a record");
    // No node listens at its socket.
    let ran = follows(home);
    assert_eq!(
        ran.status.code(),
        Some(1),
        "a node that doesn't answer ends the run badly"
    );
    let said = lines(&ran);
    assert_eq!(said.len(), 1, "the line of the kind before: {said:?}");
    assert_eq!(
        (&said[0]["kind"], &said[0]["did"]),
        (&json!("mycelium"), &json!("unread")),
        "{said:?}"
    );
    assert!(
        !ran.stderr.is_empty(),
        "and why it stopped is said after, as it was"
    );

    // Why it stopped ends the run badly by itself, where nothing
    // before it failed.
    std::fs::remove_file(home.join("records/mycelium.json")).expect("the half record goes");
    let ran = follows(home);
    assert_eq!(ran.status.code(), Some(1), "a stop alone ends it badly");
    let said = lines(&ran);
    assert_eq!(said.len(), 1, "the line of the kind before: {said:?}");
    assert_eq!(said[0]["did"], "nothing", "{said:?}");
    assert!(!ran.stderr.is_empty(), "and why it stopped is said");

    // And where nobody reads what it prints any more: a reader that
    // left has read all it wanted of the lines, not of why it stopped.
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let unread = follow(home)
        .stdout(writer)
        .stderr(std::process::Stdio::piped())
        .output()
        .expect("mycelium runs");
    assert_eq!(
        unread.status.code(),
        Some(1),
        "a stop ends it badly with its lines unread: {}",
        String::from_utf8_lossy(&unread.stderr)
    );
    assert!(!unread.stderr.is_empty(), "and why it stopped is said");
}

// A run that reached every kind but failed one ended well where the
// reader of its lines had left: the line it couldn't print was taken
// for an answer read as far as it was wanted.
#[test]
fn a_run_that_failed_a_kind_ends_badly_though_nobody_reads_its_lines() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    std::fs::create_dir_all(home.join("records")).expect("the records' folder");
    std::fs::write(home.join("records/mycelium.json"), "{").expect("half a record");
    let ran = follows(home);
    let said = lines(&ran);
    assert_eq!(
        (ran.status.code(), said.len(), ran.stderr.is_empty()),
        (Some(1), 2, true),
        "half a record fails a run that reaches every kind: {said:?}"
    );

    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let unread = follow(home)
        .stdout(writer)
        .stderr(std::process::Stdio::piped())
        .output()
        .expect("mycelium runs");
    assert_eq!(
        unread.status.code(),
        Some(1),
        "a run that failed ends badly with its lines unread: {}",
        String::from_utf8_lossy(&unread.stderr)
    );
}

// The follower asked which build its own program is. A timer started
// from another path than the node then asked the node to take the
// build it already runs, and a node restarts on any take.
#[test]
fn the_build_its_node_is_started_from_isnt_asked_and_kept_is_where_it_is_told() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home, "mycelium", MYCELIUM);
    names(home, "harness", HARNESS);
    let links = home.join("state/mycelium/links");
    std::fs::create_dir_all(&links).expect("the node's links");
    std::os::unix::fs::symlink(MYCELIUM, links.join("mycelium")).expect("its link");
    let took = json!({"kind": "harness", "path": HARNESS, "ended": "took",
        "at": "2026-12-05T10:00:02Z"});
    let answers = vec![machine(&Value::Null), json!({"Ok": {"Taken": took}})];
    let node = node(&home.join("node.sock"), answers);
    let ran = follow(home)
        .arg("--kept")
        .arg(home.join("elsewhere"))
        .output()
        .expect("mycelium runs");
    let said = lines(&ran);
    assert_eq!(
        (
            ran.status.code(),
            said[0]["did"].clone(),
            said[0]["why"].clone()
        ),
        (
            Some(0),
            json!("nothing"),
            json!("this machine's node is started from it")
        ),
        "{said:?} {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(
        node.join().expect("the node ends"),
        [
            json!("Machine"),
            json!({"Take": {"machine": "kestrel", "kind": "harness", "path": HARNESS}}),
        ]
    );
    assert!(
        home.join("elsewhere/harness.json").exists()
            && !home.join("state/mycelium/followed").exists(),
        "kept in the folder it is told, and nowhere else"
    );
}

// A node that goes before it answers a take of mycelium is one that
// restarts on it, which only the command reads off the socket.
#[test]
fn a_node_that_goes_as_it_takes_mycelium_ends_the_command_well() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home, "mycelium", MYCELIUM);
    names(home, "harness", HARNESS);
    let node = node(
        &home.join("node.sock"),
        vec![machine(&Value::Null), Value::Null],
    );
    let ran = follows(home);
    let said = lines(&ran);
    assert_eq!(
        (ran.status.code(), said.len(), said[0]["ended"].clone()),
        (Some(0), 1, json!("restarting")),
        "{said:?} {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(node.join().expect("the node ends").len(), 2);
}

// Neither ask had a bound, so a node that took a client and never
// answered held the run for good, and a timer starts no second run
// over one still running: the machine stopped following and said
// nothing.
#[test]
fn a_node_that_never_answers_holds_no_run() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home, "harness", HARNESS);
    let listener = UnixListener::bind(home.join("node.sock")).expect("the node listens");
    let mut running = follow(home)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("mycelium runs");
    // Waited for by turns: a command that asks nothing fails the test
    // here, where a wait for it would hold the test for good.
    listener.set_nonblocking(true).expect("it waits by turns");
    let waited = Instant::now();
    let held = loop {
        match listener.accept() {
            Ok((client, _)) => break client,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                let ended = running.try_wait().expect("the system says");
                if ended.is_some() || waited.elapsed() > Duration::from_secs(20) {
                    let _ = running.kill();
                    let _ = running.wait();
                    panic!("no client came, so the node was asked nothing: {ended:?}");
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("a client comes: {error}"),
        }
    };
    let began = Instant::now();
    let ended = loop {
        if let Some(status) = running.try_wait().expect("the system says") {
            break Some(status);
        }
        if began.elapsed() > Duration::from_secs(20) {
            break None;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    if ended.is_none() {
        running.kill().expect("it is stopped");
        let _ = running.wait();
    }
    drop(held);
    assert_eq!(
        ended.and_then(|status| status.code()),
        Some(1),
        "it gives up on a node that says nothing, and says so by how it ends"
    );
}
