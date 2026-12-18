//! A node built for `x86_64` Linux, with glibc or linked whole against
//! musl, gives the memory it frees back to
//! its machine while it rests: it runs the thread of its allocator
//! that does so. Glibc's own allocator has no such thread, and keeps
//! what each of a node's threads freed for that thread to use again;
//! musl's own has none either, and one lock that every thread takes
//! at every ask, which a node's one thread waits on while its others
//! allocate.
//! A node that never rests holds what it freed since that thread last
//! gave it back, in every arena a thread of it freed in, so the command
//! is built to keep it a second, in two arenas.
#![cfg(all(
    target_os = "linux",
    target_arch = "x86_64",
    any(target_env = "gnu", target_env = "musl")
))]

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

/// The word in its environment that jemalloc built into the command
/// reads, told here to say how it is set as the command ends: what it
/// was built to do first, and nothing of any arena.
const SAYS_ITS_SETTINGS: (&str, &str) = (
    "_RJEM_MALLOC_CONF",
    "stats_print:true,stats_print_opts:mdablxe",
);

/// How jemalloc says the words the command's allocator was built
/// with: the thread that gives freed memory back, which the crate
/// that builds it adds, then what `.cargo/config.toml` tells cargo.
const BUILT: &str = "config.malloc_conf: \"background_thread:true,narenas:2,dirty_decay_ms:1000\"";

/// How jemalloc starts the line that says the number of arenas the
/// command frees into.
const SAYS_ARENAS: &str = "opt.narenas:";

/// That line where the arenas are two.
const ARENAS: &str = "opt.narenas: 2";

/// How jemalloc starts the line that says how many milliseconds it
/// keeps what was freed before its thread gives it back.
const KEPT: &str = "opt.dirty_decay_ms: 1000 ";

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

#[test]
fn the_command_keeps_what_it_frees_a_second_in_two_arenas() {
    let home = tempfile::tempdir().expect("a home");
    let ended = mycelium(home.path(), &["ssh", "--acts"])
        .env(SAYS_ITS_SETTINGS.0, SAYS_ITS_SETTINGS.1)
        .output()
        .expect("the command runs");
    let said = String::from_utf8_lossy(&ended.stderr);
    let settings: Vec<&str> = said.lines().map(str::trim_start).collect();

    assert!(
        settings.iter().any(|line| line.starts_with(SAYS_ARENAS)),
        "the command's allocator said nothing of how it is set as the command ended, \
         so this case read nothing of it: {said:?}"
    );
    assert!(
        settings.contains(&BUILT),
        "the command's allocator wasn't built with the words `.cargo/config.toml` \
         tells cargo, which a build reads where cargo is run from the crate's folder \
         with no `JEMALLOC_SYS_WITH_MALLOC_CONF` in its environment; it doesn't say \
         `{BUILT}`:\n{said}"
    );
    assert!(
        settings.contains(&ARENAS) && settings.iter().any(|line| line.starts_with(KEPT)),
        "the command's allocator was built as told and runs set otherwise, with no \
         `{ARENAS}` or no line starting `{KEPT}`, so something on this machine tells \
         it more:\n{said}"
    );
}
