//! The messages a reader of words is handed, each whole. A node holds
//! the newest of its messages whole and every other without its words
//! ([`crate::state::Wordless`]), so what a reader asks for is found
//! while the node is locked and made whole once it is let go: one the
//! node holds whole is its own, and any other is read of its file in
//! the store, as it was read when the node first held it. One whose
//! file the store has let go is left out, as a worker's watch leaves
//! it.

use std::collections::HashMap;

use super::{Shared, abreast};
use crate::group::Pattern;
use crate::mesh;
use crate::record::Message;
use crate::state::Found;
use crate::store::Store;
use crate::wire::Response;

impl<S: Store> Shared<S> {
    /// Each of `ids` as the store holds it and this node hands it on,
    /// by its id, read by several where they are many
    /// ([`abreast::made`]): none of one the store can't read.
    fn stored(&self, ids: &[String]) -> HashMap<String, Message> {
        if ids.is_empty() {
            return HashMap::new();
        }
        let marks = self.store.marks();
        let read = abreast::made(&self.store, ids, |id, said| {
            let whole = mesh::message(&marks.as_proved(id, said))?;
            Some((id.to_owned(), whole))
        });
        read.into_iter().collect()
    }

    /// Each of `found` whole, in their order, sent when the node
    /// holds it was: its own where the node holds it whole, and else
    /// as the store holds it. One the store can't read is left out.
    /// This reads a file for each the node holds without its words,
    /// so it is asked once the node is let go.
    pub(super) fn whole(&self, found: Vec<Found>) -> Vec<Message> {
        let wordless = found.iter().filter(|found| found.whole.is_none());
        let ids: Vec<String> = wordless.map(|found| found.sent.id.clone()).collect();
        let mut stored = self.stored(&ids);
        let whole = |found: Found| match found.whole {
            Some(whole) => Some(Message::clone(&whole)),
            None => stored.remove(&found.sent.id).map(|whole| Message {
                at: found.sent.at.clone(),
                ..whole
            }),
        };
        found.into_iter().filter_map(whole).collect()
    }

    /// Each of `found` whole ([`Self::whole`]), made off the node's
    /// thread where any is read of the store, and nothing where that
    /// making ended in a panic.
    pub(super) async fn whole_apart(&self, found: Vec<Found>) -> Option<Vec<Message>> {
        if found.iter().all(|found| found.whole.is_some()) {
            return Some(self.whole(found));
        }
        let shared = self.clone();
        let made = tokio::task::spawn_blocking(move || shared.whole(found));
        made.await.ok()
    }

    /// The latest `limit` messages to the groups `groups` hears, each
    /// whole, oldest first ([`crate::wire::Request::Messages`]).
    pub(super) fn messages_told(&self, groups: &Pattern, limit: usize) -> Response {
        let found = self.lock().state.recent(groups, limit);
        Response::Messages(self.whole(found))
    }
}
