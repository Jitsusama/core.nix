//! A node counts what it itself takes of its machine from the moment
//! it starts, keeps the counts beside its socket, and says with its
//! machine what they come to: since when it runs, how long it has
//! counted, the memory it holds where its kernel says it, and the bar
//! it is held to at rest, with no rate while it has counted under a
//! minute.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::Child;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use process::{made, mycelium};
use serde_json::{Value, json};

mod process;

/// How long the node has to start and to keep its first count.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What the node under `home` says its machine's node takes, as
/// `mycelium machine` prints it; null where it says nothing.
fn said(home: &Path) -> Value {
    let said = mycelium(home, &["machine"])
        .output()
        .expect("mycelium runs");
    let said: Value = serde_json::from_slice(&said.stdout).expect("its machine, as JSON");
    said.pointer("/Ok/Machine/node")
        .or_else(|| said.pointer("/Machine/node"))
        .or_else(|| said.get("node"))
        .cloned()
        .unwrap_or(Value::Null)
}

/// This second, since 1970.
fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.expect("after 1970").as_secs()
}

#[test]
fn a_node_counts_itself_from_its_start_and_says_so_with_its_machine() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let journal = home.join("journal");
    let began = now();
    let node = Running(
        mycelium(home, &["node", "--machine", "kestrel"])
            .stderr(fs::File::create(&journal).expect("its journal is made"))
            .spawn()
            .expect("the node starts"),
    );
    let beside = home.join("r").join("mycelium");
    made(&home.join("r"), &beside.join("work.sock"), PATIENCE);
    let counts = beside.join("work.node.json");
    made(&home.join("r"), &counts, PATIENCE);

    let kept = fs::read(&counts).expect("the counts it keeps");
    let kept: Value = serde_json::from_slice(&kept).expect("its counts, whole, as JSON");
    let first = &kept["counts"][0];
    assert!(
        first["at"].as_u64().is_some_and(|at| at >= began),
        "its first count is of its start: {kept}"
    );
    assert!(
        first["processor"].is_u64(),
        "and counts the processor time it has taken: {kept}"
    );

    let said = said(home);
    let since = said["since"].as_u64();
    assert!(
        since.is_some_and(|since| (began..=now()).contains(&since)),
        "it says since when it runs: {said}"
    );
    assert!(
        said["seconds"].as_u64().is_some_and(|counted| counted < 60),
        "and how long it has counted, under a minute yet: {said}"
    );
    for rate in [
        "processor",
        "read",
        "written",
        "read_calls",
        "read_calls_bytes",
    ] {
        assert_eq!(said.get(rate), None, "so it says no {rate}: {said}");
    }
    assert_eq!(
        said["bar"],
        json!({"processor": 0.05, "read": 10_000_000, "written": 1_000_000}),
        "the bar it is held to rides with what it says: {said}"
    );
    if Path::new("/proc/self/status").exists() {
        assert!(
            said["memory"].as_u64().is_some_and(|held| held > 0),
            "where its kernel says what a process holds, it says its own: {said}"
        );
    }
    drop(node);
}
