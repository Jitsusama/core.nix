//! What the tests that run `mycelium` as a process of their own share:
//! the command with its folders under a home of the test's own, and a
//! wait for a path the process makes.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};

/// Waits up to `within` for `path` to be there, hearing each change under
/// `root`.
pub fn made(root: &Path, path: &Path, within: Duration) {
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    watcher
        .watch(root, RecursiveMode::Recursive)
        .expect("the folder is watched");
    let deadline = Instant::now() + within;
    while !path.exists() {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "{} was never made", path.display());
        // A watch that fails or times out has the path looked at again.
        let _ = told.recv_timeout(left);
    }
}

/// `mycelium` run with `args`, its folders under `home`.
pub fn mycelium(home: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_CONFIG_HOME", home.join("c"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("XDG_DATA_HOME", home.join("d"))
        .env("XDG_CACHE_HOME", home.join("k"))
        .env_remove("INVOCATION_ID")
        // Read before `XDG_RUNTIME_DIR`, so one set where the tests run
        // would have a node serve outside `home`.
        .env_remove("AGENTS_RUNTIME_DIR")
        // Nor a key to take builds by that the session running the
        // tests was left, which a node started here would take them
        // by or say it read none of (council 000175, F13).
        .env_remove("MYCELIUM_TAKE_KEY")
        .env_remove("MYCELIUM_TAKE_KEY_ALSO")
        // No worker socket of the session running the tests, as one on a
        // worker is told: a cell read before the node here stands would
        // be read from the node the tests run under, and a machine too
        // where that session's realm is the one asked.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        // Nor the queue's record a worker's node is told of, which a node
        // started here would say in its log it can't read.
        .env_remove("MYCELIUM_QUEUE_RECORD")
        // Nor the folder a worker's node keeps the person's stops in,
        // which a node started here would then keep them in too.
        .env_remove("MYCELIUM_STOPS")
        // Nor its word that a key came from a way, which set at all
        // makes every link a test lets in a way's (council 000172).
        .env_remove("MYCELIUM_FROM_A_WAY")
        // Nor where a worker machine's node is told its sessions'
        // harness keeps its state, which a node started here would
        // then judge runs by and say so in its log.
        .env_remove("MYCELIUM_HARNESS_STATE")
        // Nor the link that harness stands at, which a node started
        // here would read its machine's `starts_under` by.
        .env_remove("MYCELIUM_HARNESS_LINK")
        .stdin(Stdio::null());
    command
}
