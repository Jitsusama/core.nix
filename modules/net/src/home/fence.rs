//! Whether the process that asked the daemon stands where the daemon
//! does, outside any sandbox, which an unlock asked on the socket needs.
//!
//! The names a session's command carries (`who_asked`) keep it from the
//! door by manners alone: a process that left its starter behind passes
//! them. A fenced command can't leave its fence, though: the agent fence
//! runs it in a mount namespace of its own, which a process without
//! privilege can't swap for another. So an unlock is taken only from a
//! process the kernel says shares the daemon's own mount namespace, as
//! the person's launcher and shell do, and every other act stays open to
//! a fenced session. A process whose namespace can't be read, as one
//! that ended or that the kernel didn't name, isn't taken as beside it.

use std::fs;
use std::path::Path;

/// Whether `process` shares the mount namespace of the process reading
/// `processes` (the kernel's `/proc`, or a case's stand-in for it).
#[must_use]
pub fn beside(processes: &Path, process: u32) -> bool {
    let namespace = |of: &str| fs::read_link(processes.join(of).join("ns/mnt")).ok();
    match (namespace("self"), namespace(&process.to_string())) {
        (Some(ours), Some(theirs)) => ours == theirs,
        _ => false,
    }
}

#[cfg(test)]
#[path = "fence_tests.rs"]
pub(in crate::home) mod tests;
