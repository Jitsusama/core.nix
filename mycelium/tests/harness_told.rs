//! A node told where its sessions' harness keeps its state, by
//! `--harness-state` or its unit's `MYCELIUM_HARNESS_STATE`, says in
//! its journal what it finds of the folder as it starts. What its
//! unit says in its environment it starts itself again without, told
//! so by the flag, so nothing it starts inherits it.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::Child;
use std::time::Duration;

use process::{made, mycelium};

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
    let runtime = home.join("r");
    let mut private = fs::DirBuilder::new();
    private.mode(0o700).create(&runtime).expect("made");
    let mut words = vec!["node", "--machine", "kestrel"];
    words.extend_from_slice(flags);
    let mut node = mycelium(home, &words);
    if let Some(said) = said {
        node.env("MYCELIUM_HARNESS_STATE", said);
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
