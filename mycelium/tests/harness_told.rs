//! A node told where its sessions' harness keeps its state, by
//! `--harness-state` or its unit's `MYCELIUM_HARNESS_STATE`, says in
//! its journal what it finds of the folder as it starts. What its
//! unit says in its environment it starts itself again without, told
//! so by the flag, so nothing it starts inherits it. A node told the
//! link its sessions' harness stands at, by `--harness-link` or its
//! unit's `MYCELIUM_HARNESS_LINK`, says with its machine the commit
//! the build that link names was built from.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::Child;
use std::time::Duration;

use process::{made, mycelium};
use serde_json::Value;

mod process;

/// How long the node has to start.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a node says of a folder it is told and takes.
const TAKEN: &str = "as where its sessions' harness keeps its state";

/// A node stopped once its case is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that can't be told to stop is not waited for, which
        // would have its case wait as long as it runs.
        if self.0.kill().is_ok() {
            let _ = self.0.wait();
        }
    }
}

/// Starts a node under `home`, its runtime folder made there, with
/// `flags`, and `said` in its environment as its unit says where its
/// sessions' harness keeps its state, and waits until it serves; its
/// journal is `home`'s `journal`. One that never serves is stopped as
/// the wait fails.
fn started(home: &Path, flags: &[&str], said: Option<&str>) -> Running {
    let said = said.map(|said| ("MYCELIUM_HARNESS_STATE", said));
    started_with(home, flags, said)
}

/// [`started`], with `said` a variable and what its unit says in it.
fn started_with(home: &Path, flags: &[&str], said: Option<(&str, &str)>) -> Running {
    let runtime = home.join("r");
    let mut private = fs::DirBuilder::new();
    private.mode(0o700).create(&runtime).expect("made");
    let mut words = vec!["node", "--machine", "kestrel"];
    words.extend_from_slice(flags);
    let mut node = mycelium(home, &words);
    if let Some((variable, said)) = said {
        node.env(variable, said);
    }
    let journal = fs::File::create(home.join("journal")).expect("its journal is made");
    let node = Running(node.stderr(journal).spawn().expect("the node starts"));
    let socket = runtime.join("mycelium").join("work.sock");
    made(&runtime, &socket, PATIENCE);
    node
}

/// How many lines of the journal of the node under `home` hold
/// `words`.
fn said(home: &Path, words: &str) -> usize {
    let journal = fs::read_to_string(home.join("journal")).expect("its journal");
    journal.lines().filter(|line| line.contains(words)).count()
}

/// The folder `name` under `home`, made, as a path's words.
fn folder(home: &Path, name: &str) -> String {
    let folder = home.join(name);
    fs::create_dir(&folder).expect("made");
    folder.to_str().expect("a path of plain words").to_owned()
}

// A worker machine's unit starts whichever build its link names, and
// one from before the flag would refuse it, so the unit says the
// folder in the node's environment. The node starts itself again told
// so by the flag: it serves, which one that kept the variable would
// never do, and says once that it takes the folder.
#[test]
fn a_unit_says_where_its_sessions_harness_keeps_its_state_in_the_nodes_environment() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let harness = folder(home, "harness");
    let node = started(home, &[], Some(&harness));
    let taken = format!("kestrel's node is told {harness} {TAKEN}");
    assert_eq!(said(home, &taken), 1, "the folder its unit said, once");
    drop(node);
}

// A node given the flag, whose unit says the variable too, takes the
// folder its flag names and is told the other by nothing.
#[test]
fn a_flag_names_the_harnesss_folder_over_what_the_unit_says() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (flagged, unit) = (folder(home, "flagged"), folder(home, "said"));
    let flag = format!("--harness-state={flagged}");
    let node = started(home, &[&flag], Some(&unit));
    let taken = format!("kestrel's node is told {flagged} {TAKEN}");
    assert_eq!(said(home, &taken), 1, "the folder its flag names, once");
    assert_eq!(said(home, &unit), 0, "and the one its unit said nowhere");
    drop(node);
}

// A name not whole from the root is passed on as it is said: the node
// started again says so of it, once, and reads its own state home.
#[test]
fn a_unit_that_names_a_folder_not_whole_from_the_root_is_said_once() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let node = started(home, &[], Some("state/harness"));
    let unwhole = "state/harness isn't named whole from the root, as --harness-state";
    assert_eq!(said(home, unwhole), 1, "said once, with its name as given");
    drop(node);
}

// A unit that says the variable as nothing says nothing of a folder:
// the node serves, told of none, and its journal holds no line of one.
#[test]
fn a_unit_that_says_the_harnesss_folder_as_nothing_tells_the_node_of_none() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let node = started(home, &[], Some(""));
    let of_a_folder = "its sessions' harness keeps its state";
    assert_eq!(said(home, of_a_folder), 0, "no line of a folder told");
    drop(node);
}

/// A commit, whole, and another.
const COMMIT: &str = "89abcdef0123456789abcdef0123456789abcdef";
const OTHER: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// A link `name` under `home` to a harness laid there in a folder
/// named by `commit`, as a path's words.
fn link_to(home: &Path, name: &str, commit: &str) -> String {
    let (build, link) = (home.join(commit), home.join(name));
    fs::create_dir(&build).expect("a harness laid");
    std::os::unix::fs::symlink(&build, &link).expect("the link pointed");
    link.to_str().expect("a path of plain words").to_owned()
}

/// What the node under `home` says its machine's sessions start
/// under, as `mycelium machine` prints it: null where it says
/// nothing.
fn starts_under(home: &Path) -> Value {
    let said = mycelium(home, &["machine"])
        .output()
        .expect("mycelium runs");
    let said: Value = serde_json::from_slice(&said.stdout).expect("its machine, as JSON");
    said.pointer("/Ok/Machine/starts_under")
        .cloned()
        .unwrap_or(Value::Null)
}

// A unit says the link in the node's environment, as it says the
// folder above, and the node started again reads that link: its
// machine says the commit the harness it leads to is named by, since
// the link's own time.
#[test]
fn a_unit_says_the_link_its_sessions_harness_stands_at_and_the_machine_says_its_commit() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let link = link_to(home, "current", COMMIT);
    let node = started_with(home, &[], Some(("MYCELIUM_HARNESS_LINK", &link)));
    let says = starts_under(home);
    assert_eq!(
        says["commit"], COMMIT,
        "the commit its harness is named by: {says}"
    );
    let pointed = fs::symlink_metadata(&link).and_then(|link| link.modified());
    let pointed = pointed.expect("the link's own time");
    let pointed = pointed.duration_since(std::time::UNIX_EPOCH);
    assert_eq!(
        says["since"].as_u64(),
        Some(pointed.expect("after 1970").as_secs()),
        "since the link's own time: {says}"
    );
    drop(node);
}

// A node given the flag, whose unit says the variable too, reads the
// link its flag names and the other nowhere.
#[test]
fn a_flag_names_the_harnesss_link_over_what_the_unit_says() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (flagged, unit) = (
        link_to(home, "flagged", COMMIT),
        link_to(home, "said", OTHER),
    );
    let flag = format!("--harness-link={flagged}");
    let node = started_with(home, &[&flag], Some(("MYCELIUM_HARNESS_LINK", &unit)));
    let says = starts_under(home);
    assert_eq!(
        says["commit"], COMMIT,
        "the commit of the harness its flag's link leads to: {says}"
    );
    drop(node);
}

// A link not named whole from the root is passed on as it is said:
// the node started again says so of it, once, serves, and reads no
// link by that name, though the name leads to one from where the
// node runs.
#[test]
fn a_unit_that_names_a_link_not_whole_from_the_root_is_said_once_and_no_link_is_read_by_it() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let link = link_to(home, "current", COMMIT);
    let here = std::env::current_dir().expect("where the tests run");
    let up = "../".repeat(here.components().count() - 1);
    let unwhole = format!("{up}{}", link.trim_start_matches('/'));
    assert!(
        fs::symlink_metadata(&unwhole).is_ok_and(|link| link.is_symlink()),
        "{unwhole} leads to the link from where the node runs"
    );
    let node = started_with(home, &[], Some(("MYCELIUM_HARNESS_LINK", &unwhole)));
    let passed = format!(
        "passes over the harness link it was told, {unwhole}: it isn't named whole from the \
         root, as `--harness-link`"
    );
    assert_eq!(said(home, &passed), 1, "said once, with its name as given");
    let says = starts_under(home);
    assert_ne!(
        says["commit"], COMMIT,
        "a link not named whole from the root is read by nothing: {says}"
    );
    drop(node);
}
