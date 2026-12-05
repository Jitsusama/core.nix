//! A worker's messages that waited for their sender's presence as its
//! link ended, kept for its next link.
//!
//! A link holds such a message itself while it stands, and the store
//! holds none of it until it is taken. As the link ends they are kept
//! here, by the worker's machine, so the next link judges them by the
//! time each first came rather than losing them. They are kept in
//! memory alone, the node's word as its workers are, so a node that
//! stops keeps none; and one machine's are only ever what one link let
//! wait, which that link bounds by count and by size.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

/// A message that waited: when it came, by this node's clock, its id
/// and what it says.
pub type Waited = (Instant, String, Value);

/// What waited as each machine's last link ended, shared by every copy
/// of its store.
#[derive(Debug, Clone, Default)]
pub(super) struct Kept(Arc<Mutex<BTreeMap<String, Vec<Waited>>>>);

impl Kept {
    /// Keeps `waited` for `machine`'s next link, in place of any kept
    /// for it before: one link at a time holds a machine's claim, and
    /// it took up what was kept as it began.
    pub(super) fn keep(&self, machine: &str, waited: Vec<Waited>) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if waited.is_empty() {
            kept.remove(machine);
        } else {
            kept.insert(machine.to_owned(), waited);
        }
    }

    /// Takes what is kept for `machine` that has waited `at_least` so
    /// long since it came, or all of it where none is given. What is
    /// taken is kept no more.
    pub(super) fn take(&self, machine: &str, at_least: Option<Duration>) -> Vec<Waited> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(waited) = kept.remove(machine) else {
            return Vec::new();
        };
        let Some(at_least) = at_least else {
            return waited;
        };
        let now = Instant::now();
        let (taken, left): (Vec<Waited>, Vec<Waited>) = waited
            .into_iter()
            .partition(|(came, _, _)| now.saturating_duration_since(*came) >= at_least);
        if !left.is_empty() {
            kept.insert(machine.to_owned(), left);
        }
        taken
    }
}
