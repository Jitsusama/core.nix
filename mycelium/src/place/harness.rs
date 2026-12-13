//! Where the sessions' harness keeps its own things on this machine:
//! its mesh's folders, the sessions' steer inboxes, its work trees
//! with their records, pi's hosts' records and the sessions it parks.

use std::path::PathBuf;

use super::state_home;

/// The harness mesh's folders on this machine, where the harness keeps
/// them.
pub fn mesh() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("mesh-workflow")
}

/// The sessions' steer inboxes on this machine, a folder an address, where
/// the harness reads them.
pub fn steer() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("steer")
}

/// Where the harness's work broker on this machine cuts its work trees,
/// a folder a tree, and records the sessions holding each, and where pi
/// records the quest each session works.
pub fn trees() -> crate::node::Trees {
    let harness = state_home().join("pi").join("agentic-harness.pi");
    let work = harness.join("work");
    crate::node::Trees {
        root: work.join("trees"),
        records: work.join("cut"),
        sessions: harness.join("quest-workflow").join("sessions"),
    }
}

/// Where pi's hosts on this machine each keep their record of the
/// sessions they hold, a file named by the host's process and its start.
pub fn hosts() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("hosts")
}

/// Where the harness marks each session it parks on this machine, a file
/// named by the session's id.
pub fn parked() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("park-workflow")
        .join("parked")
}
