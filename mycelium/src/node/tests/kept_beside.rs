//! Where a test machine's node keeps what it is given beside its
//! socket: its sessions' steer inboxes, the harness's park marks, its
//! held sessions, the stand-in for `/proc` and its runs.

use super::*;

/// The steer inboxes of the test machine whose node's socket is
/// `socket`.
pub(super) fn inboxes(socket: &Path) -> PathBuf {
    socket.with_file_name("steer")
}

/// Where the harness marks the sessions it parks for a node on
/// `socket`, beside it.
pub(super) fn parks_of(socket: &Path) -> PathBuf {
    socket.with_file_name("parked")
}

/// The held sessions' folder of a node on `socket`, beside it.
pub(super) fn held_of(socket: &Path) -> PathBuf {
    socket.with_file_name("work.held")
}

/// Where a node on `socket` is told who its clients are, a stand-in
/// for `/proc` beside it: the tests run as an agent, so the machine's
/// own would refuse every steer they make as the person.
pub(super) fn procs_of(socket: &Path) -> PathBuf {
    socket.with_file_name("proc")
}

/// Where a node on `socket` keeps its runs, beside it, trusting this
/// account and root to say how a fenced run starts. A build's sandbox
/// shows root as nobody, 65534.
pub(in crate::node) fn runs_of(socket: &Path) -> run::Given {
    run::Given {
        journal: socket.with_file_name("runs.jsonl"),
        declarers: vec![0, 65534, rustix::process::getuid().as_raw()],
        trees: Trees {
            root: socket.with_file_name("trees"),
            records: socket.with_file_name("cut"),
            sessions: socket.with_file_name("sessions"),
            told: None,
        },
    }
}
