//! The judge's answer for a message, kept by the folders' store
//! ([`crate::store::leaves`]): in memory, by the store as it was
//! opened and each copy of it, and told as a message's own file
//! changing is.

use std::sync::PoisonError;

use super::Folders;
use crate::store::Change;
use crate::store::leaves::{Marked, Marks};

impl Marked for Folders {
    fn marks(&self) -> &Marks {
        &self.leaves
    }

    fn mark_leaves(&self, id: &str, leaves: bool) {
        if !self.leaves.keep(id, leaves) {
            return;
        }
        let change = Change::Message(id.to_owned());
        self.told
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|told| told.send(change.clone()).is_ok());
    }
}
