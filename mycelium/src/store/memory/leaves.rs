//! The judge's answer for a message, kept by the store in memory
//! as the folders keep it ([`crate::store::leaves`]): by the store
//! as it was opened and each clone of it, and told as a message
//! put is.

use super::Memory;
use crate::store::Change;
use crate::store::leaves::{Marked, Marks};

impl Marked for Memory {
    fn marks(&self) -> &Marks {
        &self.1.leaves
    }

    fn mark_leaves(&self, id: &str, leaves: bool) {
        if self.1.leaves.keep(id, leaves) {
            self.held().tell(&Change::Message(id.to_owned()));
        }
    }
}
