//! What a worker given a session on a quest is sent of the quest's
//! attachments: each whole, as one given them whole is.
//!
//! A session writes its quest's record, its attachments among it,
//! and one moved to another machine lands with what the machine
//! that made both sends there. Sent what a reader is, it would land
//! without each attachment past [`super::READER_LARGEST`], its own
//! notes among them. Its scratch stays home as a reader's does: a
//! carry brings what a session needs of it.
//!
//! What that costs is a start that waits on every attachment of the
//! session's quest, whatever they weigh. A wait says how many past
//! the reader's size it counted and their bytes
//! ([`super::super::reached::Reached`]).

use super::Places;

impl Places {
    /// Whether worker `worker` is sent quest `id`'s attachments
    /// whole: given them so ([`Self::given_attachments`]), or given a
    /// session on the quest ([`Self::given_a_session`]).
    #[must_use]
    pub fn sent_attachments(&self, worker: &str, id: &str) -> bool {
        self.given_attachments(worker, id) || self.given_a_session(worker, id)
    }
}
