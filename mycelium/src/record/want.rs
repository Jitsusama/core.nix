//! What a session waits on its person for, as its presence says it.

use serde::{Deserialize, Serialize};

/// What a session waits on its person for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Want {
    /// What kind of wait, in the mesh's words: a question, an approval,
    /// blocked or an action.
    pub kind: String,
    /// Since when, as an RFC 3339 instant.
    pub since: String,
    /// What it asked or said, in one short line.
    pub said: String,
    /// The whole text it asked in, where it says more than `said`: its
    /// paragraphs and lines as written, for a reader that shows the
    /// question whole. A harness too old to say it leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<String>,
}
