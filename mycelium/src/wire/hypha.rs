//! A quest as the node that holds it answers an ask for it, and who
//! asked for it over a link.

use serde::{Deserialize, Serialize};

use super::Document;

/// One quest, and one document of it where one was asked for, as the
/// node whose store holds it answers an ask for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hypha {
    /// The quest's record, as the node's index holds it: its hypha.
    pub record: serde_json::Value,
    /// The document asked for, or why it stays where it is; none where
    /// the record alone was asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
}

/// Who asked for a quest over a link, as the end of that link says to
/// its own node: words for the node's log alone, which nothing weighs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedBy {
    /// The machine at the link's other end, whose node asked.
    pub machine: String,
    /// Who asked that machine's node, in its words.
    pub by: String,
}
