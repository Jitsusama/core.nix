//! A program started held, as a node answers the start that began it.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A program started held. What builds one names what it knows and
/// leaves the rest as its default has it: each such field as a node
/// from before that field leaves it out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    /// The machine it runs on.
    pub machine: String,
    /// Its held id there.
    pub held: String,
    /// The folder it began in there, which is its home when the one
    /// asked for isn't a folder there; or, of a sprout asked for no
    /// repository where the machine's launcher makes its own folder,
    /// that folder, answered before the launcher has made it.
    #[serde(default)]
    pub folder: PathBuf,
    /// The words that join it, run from a terminal on this machine.
    pub attach: Vec<String>,
    /// The address a session of it was present as when the node that
    /// answers proved one present, as a sprout's answer does; left
    /// out where none was proved, as a node from before it leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}
