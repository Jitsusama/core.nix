//! A running node lists the row of a stub it was told: a session of a
//! machine it links only through another's node, which asks its
//! person and offers answers to pick. The cases beside the listing's
//! code build their node in the crate, where the listing was always
//! on, so only the node the command starts says whether a desk of
//! this machine is given the row.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::panic::{catch_unwind, resume_unwind};
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use process::{made, mycelium};
use serde_json::{Value, json};

mod process;

/// How long the node has to start, and then to list what its mesh
/// holds.
const PATIENCE: Duration = Duration::from_secs(30);

/// What the store of skiff's node keeps of a session of heron's that
/// kestrel's node told it as a stub: the stub's own words, `machine`
/// naming the node that told it, and no process of its own. The
/// session asks its person a question and offers two answers.
fn stub() -> Value {
    json!({
        "session": "heron-001", "addresses": ["HERON1"], "groups": [],
        "relayedFrom": "heron", "machine": "kestrel", "state": "idle",
        "title": "Sounding the bar", "fence": "none",
        "wants": {
            "id": "question@2026-12-17T09:30:00.000Z", "kind": "question",
            "since": "2026-12-17T09:30:00.000Z", "said": "Which tide?",
            "ask": {"choices": [{"value": "ebb"}, {"value": "flood"}]},
        },
    })
}

/// The sessions the node at `socket` lists over the daemon interface,
/// as its desks read them, each by its key.
fn listed(socket: &Path) -> Value {
    let mut node = UnixStream::connect(socket).expect("the node is reached");
    node.set_read_timeout(Some(PATIENCE))
        .expect("a wait is set");
    writeln!(node, "{}", json!({"id": 1, "ask": "hello"})).expect("the hello is written");
    writeln!(
        node,
        "{}",
        json!({"id": 2, "ask": "list", "kind": "session"})
    )
    .expect("the ask is written");
    let answers = BufReader::new(node).lines().map_while(Result::ok);
    let mut answers = answers.filter_map(|line| serde_json::from_str::<Value>(&line).ok());
    let list = answers.find(|answer| answer["id"] == json!(2));
    list.expect("the list is answered")["records"].take()
}

/// The row the node at `socket` lists of heron's session, once its
/// socket is made under `home`. The node serves before it has judged
/// what its mesh holds, so it is asked again until it lists the row.
fn row_listed(home: &Path, socket: &Path) -> Value {
    made(&home.join("r"), socket, PATIENCE);
    let deadline = Instant::now() + PATIENCE;
    loop {
        let sessions = listed(socket);
        let rows = sessions.as_array().into_iter().flatten();
        let mut asking = rows.filter(|row| row["key"] == json!("session:heron-001"));
        if let Some(row) = asking.next() {
            return row.clone();
        }
        assert!(
            Instant::now() < deadline,
            "the node never listed the stub that asks: {sessions}"
        );
        std::thread::sleep(Duration::from_millis(250));
    }
}

// A node as built lists a stub's row, as the node each case beside
// the listing's code builds in the crate does: a switch that was on
// in the crate's own tests alone once held it off here, and each of
// those cases passed all the same.
#[test]
fn a_node_the_command_starts_lists_the_row_of_a_stub_that_asks() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let presences = home.join("s/pi/agentic-harness.pi/mesh-workflow/presence");
    fs::create_dir_all(&presences).expect("the folder of presences is made");
    fs::write(presences.join("heron-001.json"), stub().to_string()).expect("the stub is kept");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let mut node = mycelium(home, &["node", "--machine", "skiff"])
        .stderr(Stdio::null())
        .spawn()
        .expect("the node starts");
    let socket = home.join("r").join("mycelium").join("work.sock");
    // The node is stopped however the asking ends, so a case that
    // fails leaves none running, and then fails as it would have.
    let asked = catch_unwind(|| row_listed(home, &socket));
    let _ = node.kill();
    let _ = node.wait();
    let row = match asked {
        Ok(row) => row,
        Err(failed) => resume_unwind(failed),
    };
    assert_eq!(
        (&row["machine"], &row["address"], &row["here"]),
        (&json!("heron"), &json!("HERON1"), &json!(false)),
        "as a session of the machine it names, never of the one that told it: {row}"
    );
    assert_eq!(
        row["wants"]["said"],
        json!("Which tide?"),
        "saying what its session asks its person: {row}"
    );
}
