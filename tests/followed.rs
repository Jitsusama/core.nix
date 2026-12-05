//! `mycelium follow` run as the command a timer runs, against a socket
//! that answers as a node's does: only the command reads a node's
//! answers off the socket, names the folder it keeps in and chooses how
//! it ends, so only this shows that a refusal ends it badly, that a
//! machine's `taken` fact is read as its node writes it, and that no
//! node is asked where no record names a build.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output};
use std::thread::JoinHandle;

use serde_json::{Value, json};

const MYCELIUM: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-mycelium-0.1.0";
const HARNESS: &str = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-harness-0.1.0";

/// Serves `socket` as a node would, answering each client that comes
/// with the next of `answers`, and says what each asked.
fn node(socket: &Path, answers: Vec<Value>) -> JoinHandle<Vec<Value>> {
    let listener = UnixListener::bind(socket).expect("the node listens");
    std::thread::spawn(move || {
        let mut asked = Vec::new();
        for answer in answers {
            let (client, _) = listener.accept().expect("a client comes");
            let mut line = String::new();
            let mut reading = BufReader::new(&client);
            reading.read_line(&mut line).expect("it asks");
            asked.push(serde_json::from_str(&line).expect("an ask is JSON"));
            writeln!(&client, "{answer}").expect("it is answered");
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

/// Runs `mycelium follow` over `home`'s records, keeping where it
/// keeps when told nowhere.
fn follows(home: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(home.join("node.sock"))
        .args(["follow", "--records"])
        .arg(home.join("records"))
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home.join("state"))
        .output()
        .expect("mycelium runs")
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
