//! Who was given what, read: the marks under this machine's `given`
//! folder, one folder a machine and one mark a quest in it, each
//! read here and nowhere else.
//!
//! Every look of every link asks which machines hold gifts, which
//! quests each was given and what each mark says, a second apart,
//! and each ask lists its folder or opens its mark afresh.

use std::fs;
use std::io;
use std::sync::Arc;

use super::Places;
use crate::store::folders::plain::{Named, listed};

impl Places {
    /// What the mark that gives worker `worker` quest `id` holds.
    pub(super) fn mark_of(&self, worker: &str, id: &str) -> io::Result<Vec<u8>> {
        #[cfg(test)]
        crate::store::folders::plain::OPENED.with(|opened| opened.set(opened.get() + 1));
        fs::read(self.given_to(worker).join(id))
    }

    /// The names of the machines that have a folder of marks, in
    /// their order: those that are words, and none where the gifts'
    /// folder can't be listed.
    pub(super) fn given_machines(&self) -> Vec<String> {
        let Ok(named) = listed(&self.state.join("given")) else {
            return Vec::new();
        };
        named.said().map(str::to_owned).collect()
    }

    /// The names in worker `worker`'s folder of marks.
    pub(super) fn marks_named(&self, worker: &str) -> io::Result<Arc<Named>> {
        listed(&self.given_to(worker)).map(Arc::new)
    }
}
