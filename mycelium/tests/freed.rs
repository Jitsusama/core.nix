//! A node built for `x86_64` Linux with glibc gives the memory it frees back to
//! its machine while it rests: it runs the thread of its allocator
//! that does so. Glibc's own allocator has no such thread, and keeps
//! what each of a node's threads freed for that thread to use again.
#![cfg(all(target_os = "linux", target_env = "gnu", target_arch = "x86_64"))]

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::process::Child;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start.
const PATIENCE: Duration = Duration::from_secs(30);

/// What jemalloc names its thread that gives freed memory back.
const GIVES_BACK: &str = "jemalloc_bg_thd";

/// A node started here and where it says what it says: stopped when
/// let go, however the test ends, and what it said shown where the
/// test fails, since a node that never served says why there alone.
struct Started(Child, PathBuf);

impl Drop for Started {
    fn drop(&mut self) {
        // One that ended by itself has nothing left to stop.
        let _ = self.0.kill().and_then(|()| self.0.wait());
        if std::thread::panicking() {
            let said = fs::read_to_string(&self.1).unwrap_or_default();
            eprintln!("the node said:\n{said}");
        }
    }
}

/// The names of the threads of the process `pid`, as its kernel says
/// them.
fn threads_of(pid: u32) -> Vec<String> {
    let tasks = fs::read_dir(format!("/proc/{pid}/task")).expect("its threads are listed");
    // A thread that ended since it was listed has no name left to read.
    tasks
        .filter_map(|task| fs::read_to_string(task.ok()?.path().join("comm")).ok())
        .map(|name| name.trim_end().to_owned())
        .collect()
}

#[test]
fn a_node_runs_the_thread_that_gives_freed_memory_back() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let node = Started(node, said);
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);

    let threads = threads_of(node.0.id());
    assert!(
        threads.iter().any(|name| name == GIVES_BACK),
        "a node that serves runs no thread named {GIVES_BACK}, so what it frees \
         stays its own: {threads:?}"
    );
}
