//! A node started on a build of mycelium a take pointed its link at: it
//! proves itself by its own health and says it took, or, started a
//! second time before that, points its link back and ends badly, so its
//! service manager starts the build it ran before. Each in the state
//! folder the node was given.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, symlink};
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::mpsc;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start and prove itself, and then to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// A build under `home` whose mycelium is the one under test, with the
/// links of a node whose state is `state` pointed at it by a take, from
/// the build before: the build, and the build before.
fn taken_under(home: &Path, state: &Path) -> (PathBuf, PathBuf) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let (build, before) = (home.join("build"), home.join("before"));
    fs::create_dir_all(build.join("bin")).expect("the build is made");
    symlink(env!("CARGO_BIN_EXE_mycelium"), build.join("bin/mycelium")).expect("its mycelium");
    let links = state.join("links");
    fs::create_dir_all(&links).expect("its links");
    symlink(&build, links.join("mycelium")).expect("the link names the build");
    symlink(&before, links.join("mycelium.was")).expect("what it named before");
    (build, before)
}

/// The `taken` fact a node whose state is `state` keeps.
fn fact(state: &Path) -> serde_json::Value {
    let kept = fs::read_to_string(state.join("taken.json")).expect("its fact is kept");
    serde_json::from_str(&kept).expect("its fact reads")
}

/// How `node` ended, waited on for [`PATIENCE`].
fn ended(mut node: std::process::Child) -> ExitStatus {
    let (ending, ended) = mpsc::channel::<ExitStatus>();
    std::thread::spawn(move || {
        let _ = ending.send(node.wait().expect("it ends"));
    });
    ended.recv_timeout(PATIENCE).expect("the node ends")
}

#[test]
fn a_node_started_on_a_build_it_took_proves_itself_and_says_it_took() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let state = home.join("s").join("mycelium");
    let (build, _) = taken_under(home, &state);
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .env_remove("MYCELIUM_START_COUNTED")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    made(home, &state.join("taken.json"), PATIENCE);

    let fact = fact(&state);
    assert_eq!(
        (&fact["kind"], &fact["path"], &fact["ended"]),
        (
            &serde_json::json!("mycelium"),
            &serde_json::json!(build),
            &serde_json::json!("took")
        ),
        "its own health passed, so the take stands: {fact}"
    );
    let links = state.join("links");
    assert!(
        fs::symlink_metadata(links.join("mycelium.was")).is_err(),
        "nothing says a take waits to be proved"
    );
    assert_eq!(fs::read_link(links.join("mycelium")).ok(), Some(build));

    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
}

#[test]
fn a_node_started_twice_on_a_build_it_took_points_back_and_ends_badly() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    // A state folder the node is given, not its account's own.
    let state = home.join("given");
    let (build, before) = taken_under(home, &state);
    fs::write(state.join("links").join("mycelium.started"), "").expect("a start counted");
    let said = home.join("said");
    let state_given = state.display().to_string();
    let node = mycelium(home, &["node", "--state", &state_given])
        .env_remove("MYCELIUM_START_COUNTED")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let status = ended(node);

    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(
        !status.success(),
        "it ends badly, so whatever starts it starts the build before: {said}"
    );
    assert!(
        said.contains("pointed back from"),
        "it says why it ended: {said}"
    );
    assert_eq!(
        fs::read_link(state.join("links").join("mycelium")).ok(),
        Some(before),
        "its link names the build before"
    );
    let fact = fact(&state);
    assert_eq!(
        (&fact["path"], &fact["ended"]),
        (
            &serde_json::json!(build),
            &serde_json::json!("pointed back")
        ),
        "its `taken` fact says so: {fact}"
    );
}
