//! How lines fared on a link, as its end on this machine says to
//! its node.

use serde::{Deserialize, Serialize};

/// How lines fared on a link with `machine`, as its end on this
/// machine says to its node ([`super::Request::Fared`]). An end with nothing
/// to say of any line still says so, naming none, so its node knows
/// the link stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fared {
    /// The link's far end.
    pub machine: String,
    /// Each line's id, and how it fared.
    pub lines: Vec<(String, Fare)>,
    /// When the end made this word, by the wall clock in
    /// milliseconds, which it writes its mark that it stands apart
    /// by too: a word that a line was held back counts as said
    /// then, so one made before a mark and taken after it counts
    /// as from before. An end from before this says none, and its
    /// word counts from when its node takes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<i64>,
}

/// How a line fared on a link, as that link's end judged it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fare {
    /// The end sent it to its far end.
    Sent,
    /// Its far end holds it already, as one that came from there
    /// does, or one that is its by another way.
    There,
    /// The end held it back, as one its far end can't use: it is not
    /// delivered there, and is judged by what else the node knows.
    Held,
}
