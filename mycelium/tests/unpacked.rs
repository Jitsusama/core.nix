//! What a line that names the pack loop meets, now that the loop, its
//! verb and the node's flag for its file are out of mycelium: the
//! parser's refusal, before anything runs.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long a line may take to be refused: its parser's work, given a
/// minute on a loaded machine. A line still running then is stopped
/// and the case fails with what it said. Only the line's own process
/// is stopped, and what it said is read to the end of its pipes, which
/// a process it started could hold open past the bound.
const WITHIN: Duration = Duration::from_secs(60);

// Our councils on the loop's leaving (000310 and 000311, 11 and 12
// December 2026): what the change promises a unit still naming
// either was held by no case. Each line here was refused at the
// parser before the loop left too, for what follows the name, so
// nothing runs where this is tried on that code: the words alone
// tell the two apart.
#[test]
fn a_line_naming_the_pack_loop_ends_at_the_parser() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for (line, says) in [
        (
            &["node", "--cordon"][..],
            "unexpected argument '--cordon' found",
        ),
        (
            &["pack", "--no-such-flag"][..],
            "unrecognized subcommand 'pack'",
        ),
    ] {
        // The line is to end before it reads a folder or asks a
        // socket. A parser that takes either name again as it was
        // refuses the line still, for what follows the name, so the
        // bound is for a spelling that takes one bare. It names no
        // realm and is left none, so a `node` taken so is asked
        // wrongly for that and starts nothing, whoever runs the
        // tests. For a spelling that runs on all the same, its
        // folders are under the one made here and what the session
        // running the tests was left is taken from it as the other
        // process tests take it (`tests/process/mod.rs`).
        let mut child = Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .args(line)
            .env("HOME", dir.path())
            .env("XDG_RUNTIME_DIR", dir.path().join("r"))
            .env("XDG_CONFIG_HOME", dir.path().join("c"))
            .env("XDG_STATE_HOME", dir.path().join("s"))
            .env("XDG_DATA_HOME", dir.path().join("d"))
            .env("XDG_CACHE_HOME", dir.path().join("k"))
            .env_remove("MYCELIUM_REALM")
            .env_remove("INVOCATION_ID")
            .env_remove("AGENTS_RUNTIME_DIR")
            .env_remove("MYCELIUM_TAKE_KEY")
            .env_remove("MYCELIUM_TAKE_KEY_ALSO")
            .env_remove("MYCELIUM_WORKER_SOCKET")
            .env_remove("MYCELIUM_QUEUE_RECORD")
            .env_remove("MYCELIUM_STOPS")
            .env_remove("MYCELIUM_FROM_A_WAY")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("mycelium runs");
        let since = Instant::now();
        let mut ended = true;
        while child.try_wait().expect("it is waited on").is_none() {
            if since.elapsed() > WITHIN {
                child.kill().expect("it is stopped");
                ended = false;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let ran = child.wait_with_output().expect("what it said is read");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(ended, "{line:?} was taken and ran on: {said}");
        assert_eq!(
            ran.status.code(),
            Some(64),
            "{line:?} ends as a line asked wrongly: {said}"
        );
        assert!(
            said.contains(says),
            "{line:?} is refused for the name itself: {said}"
        );
    }
}
