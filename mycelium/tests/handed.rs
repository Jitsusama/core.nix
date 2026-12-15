//! A node started over what the node before it was handed and kept in
//! its login's runtime folder: holding it again only where no person
//! works on its machine and its sessions run as another account, so
//! nothing but the node could have written the file or can read its
//! key; and removing it unread anywhere else, where a process of the
//! node's own account could have put its own budget and upstream there.
#![cfg(all(target_os = "linux", target_pointer_width = "64"))]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use process::{made, mycelium};

mod process;

/// How long the node has to start, and then to stop.
const PATIENCE: Duration = Duration::from_secs(30);

/// The key what was kept came with, which no log may say.
const KEY: &str = "Bearer handed-key";

/// Writes, as the node before did, what it was handed a minute ago
/// where a node whose home is `home` keeps it, and says where.
fn kept_by_the_node_before(home: &Path) -> std::path::PathBuf {
    let folder = home.join("r").join("mycelium");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the folder its sockets are served in is made");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock past the epoch")
        .as_secs();
    let kept = serde_json::json!({
        "lend": {
            "vms": [{"prefix": "skiff-", "budget": "agents", "requests_a_day": 3,
                     "usd_a_day": 10.0}],
            "budgets": {"agents": {
                "upstream": home.join("r").join("relay.sock"),
                "host": "models.example",
                "paths": ["/v1/messages"],
                "auth_header": "authorization",
                "prices": {"a-model": {"input": 3.0, "output": 15.0, "most_output": 1000}},
            }},
        },
        "key": KEY,
        "handed": now - 60,
    });
    let file = folder.join("handed.json");
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&file)
        .and_then(|mut opened| opened.write_all(kept.to_string().as_bytes()))
        .expect("what was handed is kept");
    file
}

/// Starts a node told `words` over what the node before it kept, waits
/// until it answers, stops it, and says whether the file still stands
/// and what its log said.
fn started_over_what_was_kept(words: &[&str]) -> (bool, String) {
    // In memory, as a worker's runtime folder is: only there is one kept.
    let home = tempfile::tempdir_in("/dev/shm").expect("a home kept in memory");
    let home = home.path();
    let file = kept_by_the_node_before(home);
    let said = home.join("said");
    let mut node = mycelium(home, &[&["node"], words].concat())
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);

    // A node that answers has made its lender, which reads what is kept
    // as it is made.
    let mut watching = UnixStream::connect(&socket).expect("the node answers");
    watching
        .write_all(b"{\"Watch\":{\"groups\":\">\",\"recent\":0}}\n")
        .expect("a watch asked");
    let mut first = String::new();
    BufReader::new(&watching)
        .read_line(&mut first)
        .expect("the watch answered");
    assert!(!first.is_empty(), "the node answered nothing");
    let stands = fs::symlink_metadata(&file).is_ok();

    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let (ending, ended) = mpsc::channel::<ExitStatus>();
    std::thread::spawn(move || {
        let _ = ending.send(node.wait().expect("it ends"));
    });
    ended
        .recv_timeout(PATIENCE)
        .expect("the node ends once told to stop");
    (stands, fs::read_to_string(&said).unwrap_or_default())
}

#[test]
fn a_node_holds_again_what_was_kept_only_where_nothing_but_a_node_could_have_kept_it() {
    const HELD: &str = "holds again what it was handed";
    const REMOVED: &str = "is removed unread: ";

    let (stands, said) = started_over_what_was_kept(&[]);
    assert!(
        !said.contains(HELD),
        "a node where a person works held what any process of theirs could have kept: {said}"
    );
    assert!(!stands, "and left it standing, its key with it");
    assert!(
        said.contains(&format!("{REMOVED}a person works on this machine")),
        "its log doesn't say why it was removed: {said}"
    );
    assert!(!said.contains("handed-key"), "its log says the key: {said}");

    let (stands, said) = started_over_what_was_kept(&["--unattended"]);
    assert!(
        !said.contains(HELD),
        "a node whose sessions run as its own account held what one could have kept: {said}"
    );
    assert!(!stands, "and left it standing, its key with it");
    assert!(
        said.contains(&format!("{REMOVED}its sessions run as its own account")),
        "its log doesn't say why it was removed: {said}"
    );

    let home = tempfile::tempdir().expect("a folder for the worker socket");
    let worker = home.path().join("worker.sock").display().to_string();
    let another = (rustix::process::geteuid().as_raw() + 1).to_string();
    let (stands, said) = started_over_what_was_kept(&[
        "--unattended",
        "--worker-socket",
        &worker,
        "--worker-uid",
        &another,
    ]);
    assert!(
        said.contains(HELD),
        "a node no person works beside, its sessions another account's, held nothing: {said}"
    );
    assert!(stands, "and what it holds isn't kept still");
    assert!(
        !said.contains(REMOVED),
        "though its log says it was removed: {said}"
    );
    assert!(!said.contains("handed-key"), "its log says the key: {said}");
}
