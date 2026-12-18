//! What a session says it orchestrates, which a node answers and
//! keeps nothing of.

use serde::{Deserialize, Serialize};

/// Says that the session asking heads the orchestrating quest
/// `heads` and orchestrates `quests`, or with neither that it does
/// no more. No node keeps who orchestrates what: it is answered
/// [`super::Response::Orchestrated`] to whoever asks, changing nothing,
/// for a harness from before this that says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrchestratesAsked {
    /// The orchestrating quest it has loaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heads: Option<String>,
    /// The quests it orchestrates.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quests: Vec<String>,
}
