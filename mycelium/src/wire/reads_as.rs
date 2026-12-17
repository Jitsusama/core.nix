//! Whether a session on another machine reads a quest here as it would
//! here, as an end of a link asks its own node and is answered.

use serde::{Deserialize, Serialize};

/// The hold a link's end asks its node of, and the session the other
/// end's node says runs in it: the pair to judge by, which is the
/// asking session's own or that of the hold it grew below, and the
/// node is never told which. Of a session that machine's node
/// proved asks and that runs in no hold, as a conversation a pi
/// host runs, the session alone is said and no hold. A word here
/// that a node doesn't know refuses the ask whole, so none it
/// can't weigh is passed by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadsAsHere {
    /// The machine the hold is on, as the link proved its other end.
    pub machine: String,
    /// The hold's id there, as that machine's node said it; blank,
    /// and left out of the line, where it said a session that runs
    /// in none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub held: String,
    /// The session that machine's node holds as running in the hold,
    /// or proved asks where it said no hold, by its id; none where
    /// it said none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

/// What a node answers [`ReadsAsHere`], by its own book of starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReadsAs {
    /// A session there reads a quest here as it would here: no start
    /// the book holds, that began that hold on that machine or
    /// brought that session in or back, was strict.
    Yes,
    /// It doesn't, and why, in words a refusal says as they stand.
    No(String),
}
