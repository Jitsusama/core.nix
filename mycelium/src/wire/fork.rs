//! A session to fork and the session forked, as a socket is asked for
//! one and answers it.

use serde::{Deserialize, Serialize};

use super::Started;

/// A session to fork, for [`super::Request::Fork`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fork {
    /// The session forked, by its address or its id.
    pub session: String,
    /// What the new session is told first, as a prompt, where anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// A session forked, as [`super::Response::Forked`] says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forked {
    /// The new session's id.
    pub session: String,
    /// The new session's address, as its presence says it.
    pub address: String,
    /// The session it was forked from, by its id.
    pub from: String,
    /// Its start, held.
    pub started: Started,
}
