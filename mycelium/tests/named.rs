//! A machine named by its node's `--machine`: the node records the name
//! as it starts, and a command run there with no `--machine`, as the
//! other end of a link starts `mycelium link`, goes by the same name
//! rather than the system's. It records the name before the realm, which
//! is what lets a link in, so a link that finds the realm finds the name.
//! A node given a name it refuses ends on that, before it says or makes
//! where the lines of its holds are kept. A node whose environment sets
//! the folders its account keeps things in to nothing records its name
//! under its home, and makes nothing in the folder it was started from.

use std::fs;
use std::io::Read as _;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use process::{made, mycelium};

mod process;
use serde_json::Value;

/// How long the node has to start.
const PATIENCE: Duration = Duration::from_secs(30);

const QUEST: &str = "QEST-20261115-17G3UY";

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// How a node named kestrel, of the work realm, ended in `home`, whose
/// state folder `stands` readies first: what it said, and the name and
/// the realm its folder records after.
fn ended(home: &Path, stands: impl FnOnce(&Path)) -> (String, Option<String>, Option<String>) {
    ended_as(home, &["node", "--machine", "kestrel"], stands)
}

/// How a node started by `words`, of the work realm, ended in `home`,
/// whose state folder `stands` readies first: what it said, and the
/// name and the realm its folder records after.
fn ended_as(
    home: &Path,
    words: &[&str],
    stands: impl FnOnce(&Path),
) -> (String, Option<String>, Option<String>) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    stands(&state);
    let mut node = Running(
        mycelium(home, words)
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
    // A guard against a hang: a node that got past what stands in its
    // way serves on, and is stopped here, so the test fails with what
    // it said.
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
    assert!(
        !status.success(),
        "a node that can't start ends badly: {said}"
    );
    (
        said,
        fs::read_to_string(state.join("machine")).ok(),
        fs::read_to_string(state.join("realm")).ok(),
    )
}

#[test]
fn a_node_records_its_name_before_its_realm() {
    // The realm is written beside its place and moved there, so a folder
    // standing where it is written leaves the realm unrecorded: what
    // the node had recorded by then is what it records first.
    let home = tempfile::tempdir().expect("a home");
    let (said, name, realm) = ended(home.path(), |state| {
        fs::create_dir(state.join(".realm.staged")).expect("a folder stands in the way");
    });
    assert_eq!(realm, None, "no realm could be recorded: {said}");
    assert_eq!(
        name.as_deref(),
        Some("kestrel\n"),
        "its name was recorded by then: {said}"
    );

    // A node of another realm than the machine's is refused before it
    // records anything, so it renames no machine it can't join.
    let home = tempfile::tempdir().expect("a home");
    let (said, name, realm) = ended(home.path(), |state| {
        fs::write(state.join("realm"), "personal\n").expect("its realm is settled");
        fs::write(state.join("machine"), "osprey\n").expect("its name is recorded");
    });
    assert!(said.contains("belongs to the personal realm"), "{said}");
    assert_eq!(name.as_deref(), Some("osprey\n"), "the name stands");
    assert_eq!(realm.as_deref(), Some("personal\n"), "and the realm");
}

#[test]
fn a_node_whose_name_cant_be_recorded_records_no_realm() {
    // A folder holding something stands where the name is moved to, so
    // the name can't be recorded: the realm, which lets a link in, is
    // then recorded neither, or a link would find it with no name.
    let home = tempfile::tempdir().expect("a home");
    let (said, name, realm) = ended(home.path(), |state| {
        fs::create_dir_all(state.join("machine").join("held")).expect("a folder in the way");
    });
    // It ended over the name, saying so and where, rather than over
    // anything a start checks before it.
    let record = home.path().join("s").join("mycelium").join("machine");
    assert!(
        said.contains("kestrel")
            && said.contains("couldn't be recorded")
            && said.contains(&record.display().to_string()),
        "it says which name couldn't be recorded, and where: {said}"
    );
    assert_eq!(name, None, "no name is recorded: {said}");
    assert_eq!(realm, None, "no realm stands without its name: {said}");
    assert!(
        !record.with_file_name(".machine.staged").exists(),
        "and nothing half written is left beside it"
    );
}

#[test]
fn a_node_given_a_name_it_refuses_ends_on_that_having_made_nothing() {
    // A node says where it keeps the lines of its holds as it starts,
    // and makes that folder: one refused its name ends before either,
    // so nothing it would have kept stands for a node that never ran.
    let home = tempfile::tempdir().expect("a home");
    let kept = home.path().join("kept");
    let folder = kept.display().to_string();
    let words = ["node", "--machine", "a/b", "--holds-kept", &folder];
    let (said, name, realm) = ended_as(home.path(), &words, |_| {});
    assert_eq!(
        said.lines().last(),
        Some("mycelium: --machine \"a/b\" is not a mesh name: use letters, digits, -, _ and @"),
        "it ends on the name it refuses: {said}"
    );
    assert!(
        !said.contains(&folder),
        "it says nothing of where its holds are kept: {said}"
    );
    assert!(
        !kept.exists(),
        "no folder is made for a node that never ran: {said}"
    );
    assert_eq!(name, None, "no name is recorded: {said}");
    assert_eq!(realm, None, "nor a realm: {said}");
}

#[test]
fn a_command_goes_by_the_name_its_node_was_given() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Named\n").expect("its README written");

    let node = Running(
        mycelium(home, &["node", "--machine", "kestrel"])
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    let named = home.join("s").join("mycelium").join("machine");
    assert_eq!(
        fs::read_to_string(&named).ok().as_deref(),
        Some("kestrel\n"),
        "the node records the name it was given"
    );

    let shared = mycelium(home, &["share", QUEST, "--to", "kestrel", "--wait"])
        .output()
        .expect("mycelium runs");
    drop(node);
    let line: Value = serde_json::from_slice(&shared.stdout).unwrap_or_else(|error| {
        panic!(
            "no JSON line ({error}): {}",
            String::from_utf8_lossy(&shared.stdout)
        )
    });
    assert_eq!(line["reason"], "refused", "{line}");
    assert!(
        line["why"]
            .as_str()
            .is_some_and(|why| why.contains("kestrel is this machine")),
        "a share with no --machine goes by the node's name: {line}"
    );
}

// A variable set to nothing names no folder: a node that read it as
// one would keep its name, its realm and its links' claims in whatever
// folder it was started from, where no command run from another folder
// finds them.
#[test]
fn a_node_whose_folders_are_set_to_nothing_keeps_its_name_under_its_home() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let stood = home.join("stood");
    fs::create_dir(&stood).expect("a folder to start it from");

    let _node = Running(
        mycelium(home, &["node", "--machine", "kestrel"])
            .env("XDG_STATE_HOME", "")
            .env("XDG_DATA_HOME", "")
            .env("XDG_CACHE_HOME", "")
            .env("XDG_CONFIG_HOME", "")
            .current_dir(&stood)
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);

    let named = home.join(".local/state/mycelium/machine");
    assert_eq!(
        fs::read_to_string(&named).ok().as_deref(),
        Some("kestrel\n"),
        "wanted its name recorded in the state folder under its home"
    );
    let left: Vec<_> = fs::read_dir(&stood)
        .expect("the folder it was started from is listed")
        .map(|entry| entry.expect("an entry of it").file_name())
        .collect();
    assert!(
        left.is_empty(),
        "wanted nothing made in the folder it was started from: {left:?}"
    );
}
