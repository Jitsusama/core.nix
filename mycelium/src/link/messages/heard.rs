//! What an end takes, of a message the other end sends, as that
//! machine's node's word that the message's sender was proved.
//!
//! A node writes the key as a line is sent
//! ([`crate::store::leaves::FROM_PROVED`]) and hands it on only
//! for a line it keeps as proved, so the key in a frame is the
//! word of the node at the link's other end, never of a file a
//! session wrote. This end keeps that word in its own node's
//! memory as it takes the line, which lets its other links hand
//! the line on still marked. Only a line this machine doesn't
//! hold yet is read so: the frame of one it holds is kept by no
//! store, so what it says of the key says nothing of the file
//! held here.

use serde_json::Value;

use crate::link::End;
use crate::store::Store;

impl<S: Store> End<S> {
    /// The message `id` as the other end sent it in `body`, read
    /// for whether its sender was proved
    /// ([`crate::store::leaves::Marks::taken`]), where this machine
    /// holds no line of that id yet.
    pub(in crate::link) fn proved_as_taken(&self, id: &str, body: Value) -> Value {
        if self.store.message(id).is_some() {
            return body;
        }
        self.store.marks().taken(id, body)
    }
}
