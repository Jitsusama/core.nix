//! What a session's record says of it being stuck: why, since when,
//! and whose word that is. A record says it only of a session that
//! is stuck, and never of one paused, which stands as its person or
//! its orchestrator left it.
//!
//! The words are a closed set, so a reader draws each by name. Those
//! here are a node's, said of a session in that session's record.

use serde::Serialize;

/// The most characters [`Stuck::of`] holds.
pub const OF_MOST: usize = 120;

/// That a session is stuck, as its record says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stuck {
    /// Why it is stuck.
    pub why: Why,
    /// Since when, in milliseconds since the epoch.
    pub since: i64,
    /// Whose word it is.
    pub by: By,
    /// What it is stuck on, in one line of [`OF_MOST`] characters at
    /// most, where whoever says it has more to say than the word.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
}

impl Stuck {
    /// A node's word that a session is stuck for `why` since `since`,
    /// on `of` where it says more: the first line of that alone, cut
    /// to [`OF_MOST`] characters.
    #[must_use]
    pub fn by_node(why: Why, since: i64, of: Option<&str>) -> Self {
        let of = of
            .and_then(|of| of.lines().next())
            .map(|line| line.chars().take(OF_MOST).collect::<String>())
            .filter(|line| !line.is_empty());
        Self {
            why,
            since,
            by: By::Node,
            of,
        }
    }
}

/// Why a session is stuck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Why {
    /// Its process went and it never said it ended.
    Gone,
    /// A carry of it neither arrived nor came back in time.
    CarryStuck,
}

/// Whose word it is that a session is stuck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    /// Its machine's node's, or that of the node that ordered its
    /// carry.
    Node,
}
