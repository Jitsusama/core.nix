//! What reaches a node of what is sensed by no cell: what a receptor
//! found its units hold, and what a place that is no cell asks to
//! sense of the node itself.

use serde::{Deserialize, Serialize};

/// What a receptor of `source` found its units hold now, a line a
/// unit as the source says one, taken only from the person's own
/// login and only of a unit some cell here senses. The node keeps
/// what each holds and tells the senses that take what moved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceptorFound {
    /// The source, as a unit opens with it.
    pub source: String,
    /// What each unit holds, a line each.
    #[serde(deserialize_with = "super::words::list")]
    pub lines: Vec<serde_json::Value>,
}

/// What the node reads of itself, cells and machines, sensed by a
/// place that is no cell: how each unit beneath `senses` stands,
/// then a line as one moves, for as long as the place stays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SenseAsked {
    /// Each sense, as a cell says one.
    pub senses: Vec<String>,
    /// The count the place has read up to, or none for all.
    #[serde(default)]
    pub after: u64,
}
