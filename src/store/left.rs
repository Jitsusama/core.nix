//! What a worker's links left to be watched once they ended, handed
//! to the one watch its machine has.
//!
//! A link that ends holding the end of a session, or with messages
//! kept for its next link ([`super::waited`]), leaves work that
//! outlives it: each end is carried out as its time comes, and each
//! message let go as its own does. A watch for each link that ended
//! looked at the same machine once a link each, every look, for as
//! long as links came and went. So what a link leaves is handed here,
//! by machine, and one watch takes it up: the link that hands the
//! first starts the watch, and a watch that holds nothing more, with
//! nothing handed since, is over. Kept in memory alone, the node's
//! word as its workers are, so a node that stops keeps none.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::time::Instant;

/// An end a link held as it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ended {
    /// The session it is of.
    pub session: String,
    /// When it is carried out.
    pub due: Instant,
    /// When its session went out of reach, as the store marked it.
    pub mark: i64,
    /// When the link that held it ended.
    pub left: Instant,
}

/// What a link left to be watched.
#[derive(Debug, Default)]
pub struct Left {
    /// The ends it held.
    pub ended: Vec<Ended>,
    /// When each message it kept for its next link came.
    pub waited: Vec<Instant>,
}

impl Left {
    /// Whether it holds nothing.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.ended.is_empty() && self.waited.is_empty()
    }
}

/// What links handed each machine's watch since it last took, shared
/// by every copy of its store: a machine is here for as long as a
/// watch of it runs.
#[derive(Debug, Clone, Default)]
pub(super) struct Watched(Arc<Mutex<BTreeMap<String, Left>>>);

impl Watched {
    /// Hands `left` to `machine`'s watch, and says whether none runs:
    /// the caller then starts one, which this counts as running.
    pub(super) fn hand(&self, machine: &str, left: Left) -> bool {
        let mut watched = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handed) = watched.get_mut(machine) {
            handed.ended.extend(left.ended);
            handed.waited.extend(left.waited);
            return false;
        }
        watched.insert(machine.to_owned(), left);
        true
    }

    /// What was handed `machine`'s watch since it last took. None once
    /// nothing was and the watch `holds` nothing more: it is then
    /// over, in the same step, so what a link hands after starts
    /// another and nothing handed is left unwatched.
    pub(super) fn take(&self, machine: &str, holds: bool) -> Option<Left> {
        let mut watched = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let handed = watched.get_mut(machine)?;
        if handed.is_empty() && !holds {
            watched.remove(machine);
            return None;
        }
        Some(std::mem::take(handed))
    }
}
