//! The messages a node holds as a reader takes them, every one or only
//! those sent after the last it read, with what tells it whether the
//! ones it took before still stand as it read them. Each is taken as
//! the node holds it, without its words.

use std::sync::Arc;

use super::{State, Wordless, sent_first};

/// Messages taken of a node, shared, to read once it is let go.
#[derive(Debug)]
pub struct Taken {
    /// Those taken, in the order they were sent.
    pub messages: Vec<Arc<Wordless>>,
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
    pub fn taken_after(&self, last: &Wordless) -> Taken {
        let held = |held: &Arc<Wordless>| !sent_first(last, held);
        self.taken_from(self.messages.partition_point(held))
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
