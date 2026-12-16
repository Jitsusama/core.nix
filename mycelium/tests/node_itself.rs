//! A node counts what it itself takes of its machine from the moment
//! it starts, keeps the counts beside its socket, and says with its
//! machine what they come to: since when it runs, how long it has
//! counted, the memory it holds where its kernel says it, the disk
//! its state takes, what its links have sent and received, and the
//! bar it is held to at rest, with no rate while it has counted under
//! a minute.

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::Child;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use notify::{RecursiveMode, Watcher};
use process::{made, mycelium};
use serde_json::{Value, json};

mod process;

/// How long the node has to start and to keep its first count.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // Waited for only where it was told to stop.
        let _ = self.0.kill().and_then(|()| self.0.wait());
    }
}

/// What the node under `home` says its machine's node takes, as
/// `mycelium machine` prints it; null where it says nothing.
fn said(home: &Path) -> Value {
    let said = mycelium(home, &["machine"])
        .output()
        .expect("mycelium runs");
    let said: Value = serde_json::from_slice(&said.stdout).expect("its machine, as JSON");
    (said.pointer("/Ok/Machine/node").cloned()).unwrap_or(Value::Null)
}

/// What the node keeps at `counts` once it holds `key`, waited for up
/// to `within`, hearing each change under `root`.
fn kept_with(root: &Path, counts: &Path, key: &str, within: Duration) -> Value {
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    watcher
        .watch(root, RecursiveMode::Recursive)
        .expect("the folder is watched");
    let deadline = Instant::now() + within;
    loop {
        let kept = fs::read(counts).ok();
        let kept = kept.and_then(|kept| serde_json::from_slice::<Value>(&kept).ok());
        if let Some(kept) = kept.filter(|kept| kept.get(key).is_some()) {
            return kept;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "the node's counts never held {key}");
        // A watch that fails or times out has the counts read again.
        let _ = told.recv_timeout(left);
    }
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

    // Its state is sized once its first count is kept.
    let kept = kept_with(&home.join("r"), &counts, "disk", PATIENCE);
    let first = &kept["counts"][0];
    assert!(
        first["at"].as_u64().is_some_and(|at| at >= began),
        "its first count is of its start: {kept}"
    );
    assert!(
        first["processor"].is_u64(),
        "and counts the processor time it has taken: {kept}"
    );
    for (link, bytes) in [("sent", &first["sent"]), ("received", &first["received"])] {
        assert_eq!(
            bytes,
            &json!(0),
            "a node that links with none has {link} nothing, and counts so: {kept}"
        );
    }
    if Path::new("/proc/self/io").exists() {
        assert!(
            first["read_calls"].is_u64(),
            "and, where its kernel counts them, its read calls: {kept}"
        );
        assert!(
            first["written"].is_u64(),
            "and what it wrote that reached storage: {kept}"
        );
    } else {
        let aloud = b"a_node_counts_itself_from_its_start_and_says_so_with_its_machine \
                      judged nothing: this kernel keeps no /proc/self/io to count reads by\n";
        std::io::stderr().write_all(aloud).expect("said aloud");
    }
    assert!(
        kept["disk"].as_u64().is_some_and(|taken| taken > 0),
        "its state folder, which it has written to, takes some disk: {kept}"
    );

    let said = said(home);
    let since = said["since"].as_u64();
    assert!(
        since.is_some_and(|since| (began..=now()).contains(&since)),
        "it says since when it runs: {said}"
    );
    let counted = said["seconds"].as_u64();
    let counted = counted.unwrap_or_else(|| panic!("it says how long it has counted: {said}"));
    if counted >= 60 {
        // A machine slow enough for a second count by now says rates.
        let aloud = b"a_node_counts_itself_from_its_start_and_says_so_with_its_machine \
                      judged nothing: a minute was counted by now, so no rate is held absent\n";
        std::io::stderr().write_all(aloud).expect("said aloud");
    } else {
        for rate in [
            "processor",
            "read",
            "written",
            "read_calls",
            "read_calls_bytes",
        ] {
            assert!(
                said.get(rate).is_none(),
                "under a minute counted it says no {rate}: {said}"
            );
        }
    }
    assert_eq!(
        said["disk"], kept["disk"],
        "it says the disk its state takes as its node sized it: {said}"
    );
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
    } else {
        let aloud = b"a_node_counts_itself_from_its_start_and_says_so_with_its_machine \
                      judged nothing: this kernel keeps no /proc/self/status to say memory by\n";
        std::io::stderr().write_all(aloud).expect("said aloud");
    }
    drop(node);
}
