//! A node started with `--mesh`, `--state`, `--steer` and `--waiting`
//! saying those folders when asked where it keeps them, each from the
//! root though it was told them from where it stood, and the rest as
//! its own environment places them: what a process standing elsewhere,
//! in another login's environment, asks it for.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::process::{Child, Stdio};
use std::time::Duration;

use process::{made, mycelium};

mod process;
use serde_json::{Value, json};

/// How long the node has to start, and then to answer.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_node_says_the_folders_its_flags_named() {
    let home = tempfile::tempdir().expect("a home");
    // As the node itself reads where it stands.
    let home = fs::canonicalize(home.path()).expect("the home, with no link in it");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");

    let _node = Running(
        mycelium(
            &home,
            &[
                "node",
                "--machine",
                "kestrel",
                "--mesh",
                "told/mesh",
                "--state",
                "told/state",
                "--steer",
                "told/steer",
                "--waiting",
                "told/waiting",
            ],
        )
        .current_dir(&home)
        .stderr(Stdio::null())
        .spawn()
        .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);

    let mut asking = UnixStream::connect(&socket).expect("the node is reached");
    asking
        .set_read_timeout(Some(PATIENCE))
        .expect("its answer is waited for");
    asking
        .write_all(b"{\"Keeps\":{}}\n")
        .expect("the node is asked");
    let mut line = String::new();
    BufReader::new(asking)
        .read_line(&mut line)
        .expect("the node answers");
    let said: Value = serde_json::from_str(&line)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {line}"));
    let keeps = &said["Ok"]["Keeps"];

    for (folder, told) in [
        ("mesh", "told/mesh"),
        ("state", "told/state"),
        ("steers", "told/steer"),
        ("waiting", "told/waiting"),
    ] {
        assert_eq!(
            keeps[folder],
            json!(home.join(told)),
            "its {folder} is the folder its flag named, from the root: {said}"
        );
    }
    for (folder, placed) in [
        ("parked", "s/pi/agentic-harness.pi/park-workflow/parked"),
        ("held", "r/mycelium/work.held"),
    ] {
        assert_eq!(
            keeps[folder],
            json!(home.join(placed)),
            "its {folder} is where its own environment places it: {said}"
        );
    }
    assert_eq!(
        keeps["shares"],
        json!({
            "quests": home.join("d/pi/agentic-harness.pi/quest-workflow/quests"),
            "scratch": home.join("k/pi/agentic-harness.pi/quest-workspace"),
            "home": home,
        }),
        "and it shares its account's quests: {said}"
    );

    // What it says is where it keeps: its name and realm are in the
    // state it said, and its store in the mesh it said.
    let kept = |folder: &str, within: &str| {
        std::path::Path::new(keeps[folder].as_str().expect("a folder said")).join(within)
    };
    assert_eq!(
        fs::read_to_string(kept("state", "machine")).ok().as_deref(),
        Some("kestrel\n"),
        "its name is recorded in the state it said"
    );
    assert_eq!(
        fs::read_to_string(kept("state", "realm"))
            .ok()
            .as_deref()
            .map(str::trim),
        Some("work"),
        "its realm is kept in the state it said"
    );
    assert!(
        kept("mesh", "messages").is_dir(),
        "its store is opened in the mesh it said"
    );
}
