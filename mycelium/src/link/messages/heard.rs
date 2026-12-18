//! What an end takes, of a message the other end sends, as that
//! machine's node's word that the message's sender was proved.
//!
//! A node writes the key as a line is sent
//! ([`crate::store::leaves::FROM_PROVED`]) and hands it on only
//! for a line it keeps as proved, so the key in a frame is the
//! word of the node at the link's other end, never of a file a
//! session wrote. This end keeps that word in its own node's
//! memory as it takes the line, which lets its other links hand
//! the line on still marked. An end that runs apart from its node
//! holds none of that memory, so it says the word to its node
//! before it keeps the line, and strikes the key where that node
//! takes no such word ([`End::its_node_takes`]): its node reads
//! the file it keeps, and would strike a key it held no word of.
//! An end from before the key sends a
//! file whole, whoever wrote the key into it, so the word is
//! taken only from an end that says as the link opens that its
//! node strikes a key it never wrote
//! ([`crate::link::Hello::proves_from`]), and struck from every
//! other end's. Only a line this machine doesn't
//! hold yet is read so: the frame of one it holds is kept by no
//! store, so what it says of the key says nothing of the file
//! held here.

use serde_json::Value;

use crate::link::End;
use crate::store::Store;

impl<S: Store> End<S> {
    /// Hears the message `id` the other end sent, in the `body` this
    /// machine keeps it in, what the link itself wrote into it and
    /// all, so the words kept as proved are the file's
    /// ([`End::proved_as_taken`]).
    pub(in crate::link) async fn hear_as_taken(
        &mut self,
        id: &str,
        body: Value,
        path: Vec<String>,
    ) {
        let body = self.proved_as_taken(id, body).await;
        self.hear_message(id, &body, path).await;
    }

    /// The message `id` as the other end sent it in `body`, read
    /// for whether its sender was proved
    /// ([`crate::store::leaves::Marks::taken`]), where this machine
    /// holds no line of that id yet: the other end's word is taken
    /// where it says its node strikes a key it never wrote, and
    /// this machine's node keeps the word with this end
    /// ([`End::its_node_takes`]).
    async fn proved_as_taken(&mut self, id: &str, body: Value) -> Value {
        if self.store.message(id).is_some() {
            return body;
        }
        let proves = self.said.proves_from && self.its_node_takes(id, &body).await;
        self.store.marks().taken(id, body, proves)
    }
}
