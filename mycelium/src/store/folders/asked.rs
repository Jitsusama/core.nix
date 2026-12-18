//! A message asked for by its id, and the ask the listing kept of
//! the messages answers with no folder opened.
//!
//! Each ask opened the mesh's folder anew, judged as every opening
//! of it is, to read one file. A link's keep asks so each minute for
//! the question of each answer it holds back until that question
//! comes, on the one thread a node's links share, and nearly every
//! such ask finds nothing: a node of 46 links at rest spent a
//! fiftieth of its own time there, three fifths of it in the
//! opening.
//!
//! So an ask the listing kept ([`super::listed`]) vouches for is
//! answered as not here from it: one for a message it names
//! nowhere, sent no earlier than it was listed from, while the
//! store's watch stands and the listing does. That listing names a
//! message the store writes as it is written and one the watch
//! tells of before any link is told, so a message asked for on
//! either's word is named by then. One that neither told of, as a
//! file another process lays in a day's folder, reads as not here
//! until the listing is dropped or has stood half a minute, the
//! longest a listing names it late by too.
//!
//! Only a folder last opened as this account's alone is answered
//! so, and only once no copy kept while it was closed stands: such
//! a copy is read ahead of any file and no listing of that folder
//! names it. A closed folder's asks open it at each, as does every
//! ask for a message the listing names, which is read from its
//! file.

use serde_json::Value;

use super::{Folders, read_in, safe};

impl Folders {
    /// The message `id` as it was put, or none where none is here:
    /// answered as none with no folder opened where what the store
    /// keeps vouches for that ([`Self::vouched_none`]), and else
    /// read from the folder as it opens now.
    pub(super) fn message_asked(&self, id: &str) -> Option<Value> {
        let file = format!("{}.json", safe(id).ok()?);
        if self.vouched_none(id) {
            return None;
        }
        let messages = self.folder("messages").ok()?;
        if messages.closed() {
            return self.taken(&messages, id, &file);
        }
        // A copy kept while the folder was closed goes before a file
        // that may have been laid over its message then.
        (self.lingering(&file))
            .or_else(|| read_in(&messages, &file))
            .or_else(|| read_in(&super::moved(&messages, id)?, &file))
    }

    /// Whether what the store keeps says, with nothing read, that no
    /// message `id` is here: its watch stands, the messages' folder
    /// was this account's alone when last opened with no copy kept
    /// while it was closed standing, and the listing kept names `id`
    /// nowhere though it was listed from no later than `id` was
    /// sent.
    fn vouched_none(&self, id: &str) -> bool {
        self.is_watched()
            && self.alone_and_uncopied()
            && (self.listing).lacks(id, tokio::time::Instant::now())
    }
}
