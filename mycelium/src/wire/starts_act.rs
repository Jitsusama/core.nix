//! What a node's book of starts is asked to do, as the socket is
//! asked it of this machine's node and of a machine it made.

use serde::{Deserialize, Serialize};

/// What is asked of a node's book of starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartsAct {
    /// Refuse every agent's start till the person resumes them.
    Stop,
    /// Let agents start again, within their limits.
    Resume,
    /// Only say how they stand.
    List,
}
