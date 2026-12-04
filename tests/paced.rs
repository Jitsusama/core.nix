//! A node given `--pace-shares`: it says the rates its links send quests'
//! files at as it starts, and one whose file isn't there ends at once,
//! naming the file, rather than running unpaced.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::mpsc;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start, and then to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// A home's runtime folder, made as the account's is.
fn runtime_in(home: &Path) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
}

/// How `node` ended, waited on no longer than [`PATIENCE`].
fn ended(mut node: std::process::Child) -> ExitStatus {
    let (ending, ended) = mpsc::channel::<ExitStatus>();
    std::thread::spawn(move || {
        let _ = ending.send(node.wait().expect("it ends"));
    });
    ended.recv_timeout(PATIENCE).expect("the node ends")
}

#[test]
fn a_node_given_a_pace_says_the_rates_its_links_send_files_at() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    runtime_in(home);
    let pace = home.join("pace.json");
    fs::write(
        &pace,
        r#"{"bytesPerMinute": 6000000, "awayBytesPerMinute": 40000000}"#,
    )
    .expect("the pace written");
    let said = home.join("said");
    let node = mycelium(
        home,
        &["node", "--pace-shares", &pace.display().to_string()],
    )
    .stderr(fs::File::create(&said).expect("somewhere to say"))
    .spawn()
    .expect("the node starts");
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);

    // How a node stops is `stopped.rs`'s; this one is only ended.
    let mut node = node;
    node.kill().expect("the node is ended");
    node.wait().expect("it ends");
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(
        said.contains(
            "shares over this node's links go at most 6000000 bytes a minute while the person \
             is at the machine and 40000000 bytes a minute while away"
        ),
        "the node didn't say its pace: {said}"
    );
}

#[test]
fn a_node_whose_pace_file_is_not_there_ends_naming_it() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    runtime_in(home);
    let pace = home.join("no-pace.json");
    let said = home.join("said");
    let node = mycelium(
        home,
        &["node", "--pace-shares", &pace.display().to_string()],
    )
    .stderr(fs::File::create(&said).expect("somewhere to say"))
    .spawn()
    .expect("the node starts");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(
        !status.success(),
        "the node ran with no pace to read: {said}"
    );
    assert!(
        said.contains(&pace.display().to_string()),
        "the node didn't name the file: {said}"
    );
    assert!(
        !home.join("r").join("mycelium").join("work.sock").exists(),
        "the node took its socket before it read its pace"
    );
}
