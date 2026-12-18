//! What a link that comes in reads of its node: the folders the node
//! was started with and what else only its start line says, as it
//! answers an ask for them, which `../wire.rs` keeps apart from itself
//! for its length.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::Shares;

/// The folders a node was started with, as it reads and writes them,
/// each a whole path from the root, and with them the names it is told
/// the machine that keeps copies says and whether it relays. A later
/// node may say more, and an asker passes over what it doesn't know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keeps {
    /// Its machine's sessions' steer inboxes.
    pub steers: PathBuf,
    /// The quests' waiting files.
    pub waiting: PathBuf,
    /// Where the harness marks each session it parks there.
    pub parked: PathBuf,
    /// Its realm's folder of held sessions.
    pub held: PathBuf,
    /// The mesh's own store, where the realm's messages and presences
    /// are kept.
    pub mesh: PathBuf,
    /// Mycelium's own folder, where its realm, its claims and its
    /// ledgers are kept.
    pub state: PathBuf,
    /// Where it keeps the quests it shares; left out by a node sharing
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shares: Option<Shares>,
    /// Where its own links read which machines they hold off
    /// (`mycelium hold-off`); left out by a node that reads none, and
    /// by one that reads them from a build before it said so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds: Option<PathBuf>,
    /// The name it is told the machine that keeps copies of the
    /// quests its machine shares says in its hello, for a link that
    /// comes in: a process of its own, which never hears its node's
    /// start line. Left out by a node told of no such machine, and
    /// by one of a build before it said so, which a link reads
    /// alike, as no name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<String>,
    /// The name it is told the machine that keeps copies of the
    /// quests shared with its machine says in its hello, where that
    /// machine dials this one and is let in by a key whose line
    /// says it keeps copies: a link that comes in lets that name in
    /// by such a key alone and keeps no record of its machine. Left
    /// out by a node told of no such machine, and by one of a build
    /// before it said so, which a link reads alike, as no name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies_in: Option<String>,
    /// Whether it is nobody's worker, so each link of its machine
    /// tells of the sessions its other links reach, a stub of each:
    /// for a link that comes in, a process of its own, which never
    /// hears its node's start line. Left out by a node that is
    /// another's worker, and by one of a build before it said so,
    /// which a link reads alike, as telling none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub relays: bool,
}
