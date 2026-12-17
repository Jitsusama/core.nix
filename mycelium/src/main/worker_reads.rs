//! Which socket a read of the realm goes through where a session has
//! no node socket of its own.

use std::path::{Path, PathBuf};

/// The worker socket a read of the realm goes through in place of the
/// node's socket `node`: the one the node named to this process, as it
/// names it to a session it holds on a worker machine, where that session runs as
/// an account of its own with no node socket, and only where none is
/// `named` and no node's socket is there.
pub(super) fn worker_socket_for_reads(
    named: bool,
    node: &Path,
    worker: Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    if named || node.exists() {
        return None;
    }
    worker.map(PathBuf::from)
}
