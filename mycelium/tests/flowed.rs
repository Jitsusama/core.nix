//! A node told the realms its text may cross to and from, by its flags
//! `--flow-to` and `--flow-from`: one naming a realm that opens with a
//! dash ends as asked wrongly, with the line that says why, before it
//! serves; a dash further in is a realm's still, and the node serves.

use std::fs;
use std::io::Read as _;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use process::{made, mycelium};

mod process;

/// How long the node has to end, or to serve.
const PATIENCE: Duration = Duration::from_secs(30);

/// A home whose runtime folder is made, for a node to serve in.
fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.path().join("r"))
        .expect("its runtime folder is made");
    home
}

/// Where the node of the work realm under `home` serves.
fn socket(home: &Path) -> PathBuf {
    home.join("r").join("mycelium").join("work.sock")
}

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// How a node named kestrel, given `flow` too, ended under `home`: the
/// code it ended with and what it said.
fn ended(home: &Path, flow: &str) -> (Option<i32>, String) {
    let mut node = Running(
        mycelium(home, &["node", "--machine", "kestrel", flow])
            .stderr(Stdio::piped())
            .spawn()
            .expect("the node starts"),
    );
    // Read as it is said, so a node saying much never waits on a full
    // pipe, and what it said is in hand where the guard below fails.
    let mut errors = node.0.stderr.take().expect("what it said is kept");
    let saying = std::thread::spawn(move || {
        let mut said = String::new();
        let _ = errors.read_to_string(&mut said);
        said
    });
    // A guard against a hang: a node that took the flow serves on, and
    // is stopped here, so the test fails with what it said.
    let deadline = Instant::now() + PATIENCE;
    let status = loop {
        match node.0.try_wait().expect("the node is asked after") {
            Some(status) => break Some(status),
            None if Instant::now() >= deadline => break None,
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    };
    if status.is_none() {
        let _ = node.0.kill();
    }
    let said = saying.join().expect("what it said is read");
    let status = status.unwrap_or_else(|| panic!("the node never ended: {said}"));
    (status.code(), said)
}

// A lead's row of 10 December 2026, on the refusal of a realm that
// opens with a dash: the flows were held by a case of the function
// alone, which a node that never read its flags through it would
// pass. So it is asked of the program, by each flag, and the line is
// held whole: the one for a realm's letters opens with the same words.
#[test]
fn a_node_given_a_flow_of_a_realm_that_opens_with_a_dash_ends_before_it_serves() {
    let line = "mycelium: \"-x\" is not a realm: one can't open with -, since a line that names \
                it after --realm would read it as a flag\n";
    for flow in ["--flow-to=-x", "--flow-from=-x"] {
        let home = home();
        let (code, said) = ended(home.path(), flow);
        assert_eq!(code, Some(64), "{flow}: {said}");
        assert!(
            said.ends_with(line),
            "{flow}: its last line says why: {said}"
        );
        assert_eq!(said.matches("is not a realm").count(), 1, "{flow}: {said}");
        assert!(
            !socket(home.path()).exists(),
            "{flow}: it never served: {said}"
        );
    }
}

// The control beside it: the refusal is of the dash that opens the
// name, so a node given a flow to a realm with one further in serves.
#[test]
fn a_node_given_a_flow_of_a_realm_with_a_dash_further_in_serves() {
    for flow in ["--flow-to=a-b", "--flow-from=a-b"] {
        let home = home();
        let home = home.path();
        let said = fs::File::create(home.join("said")).expect("somewhere to say");
        let _node = Running(
            mycelium(home, &["node", "--machine", "kestrel", flow])
                .stderr(said)
                .spawn()
                .expect("the node starts"),
        );
        made(&home.join("r"), &socket(home), PATIENCE);
        let said = fs::read_to_string(home.join("said")).unwrap_or_default();
        assert!(!said.contains("is not a realm"), "{flow}: {said}");
    }
}
