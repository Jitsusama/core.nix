//! Whether a node still shares each hypha it holds, asked by
//! `mycelium hyphae` as its own process of a node the command itself
//! starts: the hypha's record says it as the node's folder of ledgers
//! stood at its look, listed and shown, as JSON and as text. The
//! shares are the command's own too, so what a share leaves and what
//! the node reads of it can't drift apart unseen.

use std::fs;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

mod one_line;
mod process;

use one_line::line;

/// How long a node has to start, and then to say what is waited for.
const PATIENCE: Duration = Duration::from_secs(60);

/// A hypha the machine shares.
const GANNET: &str = "QEST-20261201-GANNET";

/// One it holds and never shared.
const PETREL: &str = "QEST-20261202-PETREL";

/// The node a case started, ended with the case however it ends.
struct Node(Child);

impl Drop for Node {
    fn drop(&mut self) {
        // One that ended by itself is ended all the same.
        let _ = self.0.kill().and_then(|()| self.0.wait());
    }
}

/// Where the node whose folders are under `home` reads its hyphae.
fn store(home: &Path) -> PathBuf {
    home.join("d/pi/agentic-harness.pi/quest-workflow/quests")
}

/// Writes the README of the hypha `id` under `home`, which says
/// `status` of it.
fn recorded(home: &Path, id: &str, status: &str) {
    let record = store(home).join(id);
    fs::create_dir_all(&record).expect("wanted the hypha's folder made");
    let readme = format!("---\nstatus: {status}\n---\n\n# Seabirds\n");
    fs::write(record.join("README.md"), readme).expect("wanted its README written");
}

/// What `mycelium` and `words` did on kestrel, its folders under
/// `home`, with what it printed.
fn ran(home: &Path, words: &[&str]) -> (Output, String) {
    let ran = process::mycelium(home, words)
        .output()
        .expect("wanted mycelium to run");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// The record of the hypha `id` as the node under `home` lists it,
/// once `settled` holds of it: asked until then, since a node
/// answers an ask that finds a look a second old or under way with
/// what that look found.
fn listed(home: &Path, id: &str, settled: impl Fn(&Value) -> bool) -> Value {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let (asked, printed) = ran(home, &["hyphae", "list", "-o", "json"]);
        let page = if asked.status.success() {
            line(&printed)
        } else {
            Value::Null
        };
        let mut held = page["records"].as_array().into_iter().flatten();
        if let Some(record) = held.find(|record| record["id"] == id)
            && settled(record)
        {
            return record.clone();
        }
        assert!(
            Instant::now() < deadline,
            "wanted the node to list {id} as waited for, and it listed: {printed}"
        );
        std::thread::sleep(Duration::from_millis(250));
    }
}

// A session on a worker machine can't read the folder its node keeps
// its ledgers in, which another account owns, so whether a hypha was
// still shared there was read by hand, as root, before an ended
// record's folder could be renamed. The node says it in the hypha's
// record, true while a ledger of the hypha stands and false where
// none does, whatever the hypha's README says of its status.
#[test]
fn a_node_says_in_a_hyphas_record_whether_it_still_shares_it() {
    let home = tempfile::tempdir().expect("wanted a home");
    let home = home.path();
    let runtime = home.join("r");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&runtime)
        .expect("wanted its runtime folder made");
    recorded(home, GANNET, "active");
    recorded(home, PETREL, "active");
    let (shared, _) = ran(home, &["share", GANNET, "--machine", "kestrel"]);
    assert!(shared.status.success(), "wanted the share made: {shared:?}");
    let ledger = home
        .join("s/mycelium/shared")
        .join(format!("{GANNET}.json"));
    assert!(ledger.exists(), "wanted the share to leave its ledger");
    let _node = Node(
        process::mycelium(home, &["node", "--machine", "kestrel"])
            .stderr(Stdio::null())
            .spawn()
            .expect("wanted the node to start"),
    );
    process::made(&runtime, &runtime.join("mycelium/work.sock"), PATIENCE);

    let gannet = listed(home, GANNET, |_| true);
    let petrel = listed(home, PETREL, |_| true);
    assert_eq!(
        (&gannet["shared"], &petrel["shared"]),
        (&json!(true), &json!(false)),
        "wanted each record to say whether a ledger of it stands: {gannet} {petrel}"
    );

    let (shown, printed) = ran(home, &["hyphae", "show", PETREL, "-o", "json"]);
    assert!(shown.status.success(), "wanted the hypha shown: {shown:?}");
    let answer = line(&printed);
    assert_eq!(
        answer["record"]["shared"],
        json!(false),
        "wanted the record shown to say it as the one listed does: {answer}"
    );
    let (shown, printed) = ran(home, &["hyphae", "show", GANNET]);
    assert!(shown.status.success(), "wanted the hypha shown: {shown:?}");
    let drawn: Vec<&str> = printed.lines().take(2).collect();
    assert_eq!(
        drawn,
        [
            format!("{GANNET}  Seabirds").as_str(),
            "status active  shared yes"
        ],
        "wanted the word drawn after the hypha's status: {printed}"
    );

    // Ended on this machine alone: its ledger stands until every
    // machine sharing it has ended it, so it is shared still.
    recorded(home, GANNET, "concluded");
    let ended = listed(home, GANNET, |record| record["status"] == "concluded");
    assert_eq!(
        ended["shared"],
        json!(true),
        "wanted a hypha ended here, its ledger standing, said as shared: {ended}"
    );

    // And one a person stops sharing is shared no longer.
    let (stopped, _) = ran(home, &["unshare", GANNET, "--machine", "kestrel"]);
    assert!(stopped.status.success(), "wanted it stopped: {stopped:?}");
    assert!(!ledger.exists(), "wanted the stop to take its ledger away");
    let stopped = listed(home, GANNET, |record| record["shared"] != true);
    assert_eq!(
        stopped["shared"],
        json!(false),
        "wanted a hypha whose ledger went said as shared no longer: {stopped}"
    );
}
