//! What a pi host says of the spawner it started for a session.

use serde::{Deserialize, Serialize};

/// A pi host's word that its child `pid`, started `started` clock
/// ticks after boot as the host read it before handing it any command,
/// is the pi-spawner it started for `session`, so a command asking
/// below it asks for that session alone. Taken only from the host
/// itself, as the kernel names the process at the other end, and only
/// for a session it proves; see PROTOCOL.md's A Hosted Session's
/// Spawner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spawned {
    /// The spawner's process.
    pub pid: i32,
    /// When it started, in clock ticks since boot.
    pub started: u64,
    /// The session it serves.
    pub session: String,
}
