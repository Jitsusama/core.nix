//! The messages a node holds as a reader takes them, whole or only
//! those sent after the last it read, with what tells it whether the
//! ones it took before still stand as it read them, and one alone
//! by its id.

use std::sync::Arc;

use super::{State, sent_first};
use crate::record::Message;

/// Messages taken of a node, shared, to read once it is let go.
#[derive(Debug)]
pub struct Taken {
    /// Those taken, in the order they were sent.
    pub messages: Vec<Arc<Message>>,
    /// How many messages the node had kept in all by then, those it
    /// let go of since among them.
    pub came: u64,
    /// How many it held then.
    pub held: usize,
}

impl State {
    /// Every message held.
    #[must_use]
    pub fn taken(&self) -> Taken {
        self.taken_from(0)
    }

    /// Every message held that was sent after `last`, held still or
    /// not. A reader that took the others before knows by the counts
    /// whether these are all that came since: as many more were kept
    /// in all as are taken here, where none came sent before `last`.
    #[must_use]
    pub fn taken_after(&self, last: &Message) -> Taken {
        let held = |held: &Arc<Message>| !sent_first(last, held);
        self.taken_from(self.messages.partition_point(held))
    }

    /// The message held under `id`, shared, or none where none is.
    /// Most are asked for soon after they come, so it is looked for
    /// from the newest back, and one not held is looked for nowhere.
    #[must_use]
    pub fn message(&self, id: &str) -> Option<Arc<Message>> {
        if !self.message_ids.contains(id) {
            return None;
        }
        let held = self.messages.iter().rev().find(|held| held.id == id);
        held.cloned()
    }

    /// The messages held from the one numbered `first` on.
    fn taken_from(&self, first: usize) -> Taken {
        Taken {
            messages: self.messages.iter().skip(first).cloned().collect(),
            came: self.came,
            held: self.messages.len(),
        }
    }
}
