//! The first session that named a start's hold, kept on the start.

use serde::{Deserialize, Serialize};

use crate::node::starts::Starts;

/// The first session that named a start's hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstSession {
    /// The session's id.
    pub session: String,
    /// The address it goes by.
    pub address: String,
    /// When the book was told it names the hold, in milliseconds
    /// since the epoch.
    pub at: i64,
}

/// A start whose hold a session named first, as the node tells
/// whoever asked it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) struct Stood {
    /// The machine the hold is on.
    pub machine: String,
    /// The hold's id there.
    pub held: String,
    /// The session that named it.
    pub first: FirstSession,
    /// When the start was asked, in milliseconds since the epoch.
    pub asked_at: i64,
    /// The cell that asked the start, where it began a cell a cell
    /// asked for.
    pub asked_by: Option<String>,
    /// What the start was named.
    pub title: Option<String>,
}

impl Stood {
    /// The whole seconds from the start's asking to the book's
    /// being told of its first session.
    pub(in crate::node) fn after_s(&self) -> i64 {
        todo!("the seconds after {} is asked", self.held)
    }
}

impl Starts {
    /// Keeps each first naming the judgements told since noted on
    /// the newest start of its hold, and answers each kept.
    pub(in crate::node) fn keeps_first<'a>(
        &self,
        goes_by: impl Fn(&str) -> Option<&'a str>,
        now: i64,
    ) -> Vec<Stood> {
        let _ = goes_by("");
        todo!("the first namings kept at {now} in {}", self.file.display())
    }
}
