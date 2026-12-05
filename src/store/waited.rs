//! A worker's messages that waited for their sender's presence as its
//! link ended, kept for its next link.
//!
//! A link holds such a message itself while it stands, and the store
//! holds none of it until it is taken. As the link ends they are kept
//! here, by the worker's machine, so the next link judges them by the
//! time each first came rather than losing them. They are kept in
//! memory alone, the node's word as its workers are, so a node that
//! stops keeps none. A link bounds what it lets wait by count and by
//! size, and a machine's next link takes all that is kept as it
//! begins, holding the machine's claim, which the last gave up only
//! once it had kept what it left; so one machine's are what one link
//! let wait. Should a link ever end with some still kept, it adds
//! to them, since losing one unsaid is worse than holding one link's
//! more, and the link that takes them up says which it holds no
//! room for.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

/// A message that waited: when it came, by this node's clock, its id
/// and what it says.
pub type Waited = (Instant, String, Value);

/// What waited as each machine's links ended and none has taken up
/// since, shared by every copy of its store.
#[derive(Debug, Clone, Default)]
pub(super) struct Kept(Arc<Mutex<BTreeMap<String, Vec<Waited>>>>);

impl Kept {
    /// Keeps `waited` for `machine`'s next link, beside any kept for
    /// it already. One link at a time holds a machine's claim and
    /// takes up what is kept as it begins, so none is kept as a link
    /// ends today; this guards the order links end in, since what an
    /// earlier link left isn't a later one's to write over unsaid. A
    /// message kept already is kept once, by the earlier time it
    /// came, and all are kept oldest first.
    pub(super) fn keep(&self, machine: &str, waited: Vec<Waited>) {
        if waited.is_empty() {
            return;
        }
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let held = kept.entry(machine.to_owned()).or_default();
        for (came, id, body) in waited {
            match held.iter_mut().find(|(_, kept, _)| *kept == id) {
                Some(already) => already.0 = already.0.min(came),
                None => held.push((came, id, body)),
            }
        }
        held.sort_by_key(|(came, _, _)| *came);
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // KP0L6A's review of #830: what a later link kept for a machine
    // took the place of what an earlier one had, and a link that left
    // nothing waiting cleared it.
    #[test]
    fn what_is_kept_for_a_machine_is_added_to_never_written_over() {
        let kept = Kept::default();
        let first = Instant::now();
        let (next, later) = (
            first + Duration::from_secs(1),
            first + Duration::from_secs(5),
        );
        let waited = |came: Instant, id: &str| (came, id.to_owned(), json!({"id": id}));
        kept.keep("tern", vec![waited(later, "b")]);
        kept.keep("tern", vec![waited(first, "a"), waited(next, "b")]);
        // Our round on the fold (F36): kept again by a later time, it
        // keeps the earlier.
        kept.keep("tern", vec![waited(later, "a")]);
        kept.keep("tern", vec![waited(later, "c")]);
        kept.keep("tern", Vec::new());
        kept.keep("osprey", vec![waited(first, "d")]);
        let taken: Vec<(Instant, String)> = (kept.take("tern", None).into_iter())
            .map(|(came, id, _)| (came, id))
            .collect();
        let whole =
            [(first, "a"), (next, "b"), (later, "c")].map(|(came, id)| (came, id.to_owned()));
        assert_eq!(
            taken, whole,
            "each kept once, by the earliest it came, the oldest first"
        );
        assert!(
            kept.take("tern", None).is_empty(),
            "taken, it is kept no more"
        );
    }
}
