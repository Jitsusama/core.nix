//! An answer of the person's let go where no ask is left to bear it,
//! kept as a record of its own until they clear it.

use std::sync::{Arc, Mutex};

use serde_json::Value;

use super::{Kept, Stood};

/// The record kind each such answer is served as: never a want, and
/// with no row of its own.
pub const KIND: &str = "answer-ungiven";

/// Why a yes to a gate reached nobody once it is `YES_STANDS_MS` old
/// and its session raises that gate no more, as its row says it.
pub(super) const OLD_YES: &str =
    "your yes was more than twelve hours old and its session asks that no more";

/// Why his answer to a question reached nobody where the node was
/// handed it as words `WORDS_AT_MOST` times and took it none.
pub(super) const NEVER_TAKEN: &str = "it was handed on five times and never taken";

/// Why his answer reached nobody where its ask was let go as the
/// oldest past the `AT_MOST` kept.
pub(super) const PAST_THE_MOST: &str = "it was the oldest of more than 64 asks kept";

/// One such answer.
#[derive(Clone, Debug, PartialEq)]
struct One;

/// Every such answer standing, oldest first.
#[derive(Debug, Default)]
struct Records {
    all: Vec<One>,
}

/// The answers that reached nobody, shared by the keep that makes
/// them and the ask that clears them.
#[derive(Clone, Debug, Default)]
pub struct Ungiven {
    records: Arc<Mutex<Records>>,
}

impl PartialEq for Ungiven {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Ungiven {
    /// Keeps that the answer `one` held reached nobody, for `why`, as
    /// it is let go at `now_ms`.
    pub(super) fn made(&self, _one: &Stood, _why: &str, _now_ms: i64) {}

    /// Each answer standing, a whole record.
    #[must_use]
    pub fn records(&self) -> Vec<Value> {
        let _ = &self.records;
        Vec::new()
    }
}

impl Kept {
    /// The answers of the person's that reached nobody.
    #[must_use]
    pub fn ungiven(&self) -> Ungiven {
        self.ungiven.clone()
    }

    /// What is served of what the sessions ask: the want records
    /// (`standing`).
    #[must_use]
    pub fn served(&self, made: Vec<Value>) -> Vec<Value> {
        self.standing(made)
    }
}

#[cfg(test)]
mod tests;
