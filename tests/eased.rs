//! A node given `--eases-carries-a-day`: it says, once it eases, how
//! many sessions it carries away in a day at most, and one told a
//! number that is none ends at once, naming the flag, rather than
//! running on a day's count it wasn't told.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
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

/// A node that is stopped when the test is done with it, pass or fail.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended already has nothing to stop.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// How long a wait goes before `node` is asked after once more: nothing
/// tells a test that a process ended, so a wait on what it writes looks
/// again this often, lest it wait out [`PATIENCE`] on one that is gone.
const ASKED_AFTER: Duration = Duration::from_millis(250);

/// How `node`, told `args` and saying what it says in the file `said`,
/// ended, waited on no longer than [`PATIENCE`], which is a guard
/// against a hang: one still running then is stopped as the test fails,
/// with what it was told and what it said.
fn ended(node: &mut Running, args: &[&str], said: &Path) -> ExitStatus {
    let deadline = Instant::now() + PATIENCE;
    loop {
        if let Some(status) = node.0.try_wait().expect("the node is asked after") {
            return status;
        }
        assert!(
            Instant::now() < deadline,
            "the node told {args:?} never ended: {}",
            fs::read_to_string(said).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Waits until `node` has said `saying` in the file `said`, hearing each
/// change in the file's folder, no longer than [`PATIENCE`]; one that
/// ended, or never said it, fails with what it did say.
fn says(node: &mut Running, said: &Path, saying: &str) {
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    let home = said.parent().expect("the file is in a folder");
    watcher
        .watch(home, RecursiveMode::NonRecursive)
        .expect("the folder is watched");
    let deadline = Instant::now() + PATIENCE;
    loop {
        let ended = node.0.try_wait().expect("the node is asked after");
        let so_far = fs::read_to_string(said).unwrap_or_default();
        if so_far.contains(saying) {
            return;
        }
        assert!(
            ended.is_none(),
            "the node ended ({ended:?}) and never said {saying:?}: {so_far}"
        );
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "the node never said {saying:?}: {so_far}");
        // A watch that fails or times out has the log read again.
        let _ = told.recv_timeout(left.min(ASKED_AFTER));
    }
}

/// A node in `home` run with `args`, saying what it says in the file
/// answered with it.
fn node_told(home: &Path, args: &[&str]) -> (Running, std::path::PathBuf) {
    runtime_in(home);
    let said = home.join("said");
    let node = Running(
        mycelium(home, &[&["node"], args].concat())
            .stderr(fs::File::create(&said).expect("somewhere to say"))
            .spawn()
            .expect("the node starts"),
    );
    (node, said)
}

#[test]
fn a_node_told_its_carries_a_day_says_how_many_it_makes_at_most() {
    for (args, saying) in [
        (
            &["--eases", "--eases-carry", "--eases-carries-a-day", "12"][..],
            "to ease its machine this node carries at most 12 sessions away in a day",
        ),
        (
            &["--eases", "--eases-carries-a-day", "0"][..],
            "to ease its machine this node would carry at most 0 sessions away in a day, and \
             only says which",
        ),
        (
            &["--eases", "--eases-carry"][..],
            "to ease its machine this node carries at most 48 sessions away in a day",
        ),
        (
            &["--eases"][..],
            "to ease its machine this node would carry at most 48 sessions away in a day, and \
             only says which",
        ),
    ] {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path();
        let (mut node, said) = node_told(home, args);
        // It says so from where it chooses, once it eases, so one that
        // says it serves. The line is the witness that the count it was
        // told reached what it eases by: no look here is over long
        // enough to carry, so nothing else shows which count they hold.
        // How a node stops is `stopped.rs`'s, and this one is only
        // ended.
        says(&mut node, &said, saying);
        let socket = home.join("r").join("mycelium").join("work.sock");
        made(&home.join("r"), &socket, PATIENCE);
    }
}

#[test]
fn a_node_told_carries_a_day_that_are_no_count_ends_naming_the_flag() {
    for (args, names) in [
        (
            &["--eases", "--eases-carries-a-day", "many"][..],
            "--eases-carries-a-day",
        ),
        // It counts only what a node that eases would carry, so one
        // told it alone is told which flag it lacks.
        (&["--eases-carries-a-day", "12"][..], "--eases"),
    ] {
        // The flag it lacks, not the start of the one it was told.
        let lacks = names == "--eases";
        let home = tempfile::tempdir().expect("a home");
        let home = home.path();
        let (mut node, said) = node_told(home, args);
        let status = ended(&mut node, args, &said);
        let said = fs::read_to_string(&said).unwrap_or_default();
        assert_eq!(
            status.code(),
            Some(64),
            "the node told {args:?} ran, or ended as no wrong ask does: {said}"
        );
        let naming = if lacks {
            said.replace("--eases-carries-a-day", "")
        } else {
            said.clone()
        };
        assert!(
            naming.contains(names) && !said.contains("unexpected argument"),
            "the node told {args:?} didn't name {names} as a flag it knows: {said}"
        );
        // A node takes its socket down as it ends, but the folder it
        // makes for the socket stays, so that is what shows it got so far.
        assert!(
            !home.join("r").join("mycelium").exists(),
            "the node made its socket's folder before it read what it was told"
        );
    }
}
