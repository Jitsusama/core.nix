//! A to-do's owner told that he cleared it, not done (tells.rs sends
//! the word).

use std::sync::Arc;

use super::Acts;
use crate::tells::Tells;

impl Acts {
    /// Has the owner of a to-do he cleared told so by `tells` from now
    /// on; the first given stays.
    pub fn telling(&self, tells: Arc<Tells>) {
        let _ = self.tells.set(tells);
    }

    /// What the journal is told of how many clears are still owed
    /// their owner; nothing where no owner is told.
    pub fn owed_owners(&self) -> Option<String> {
        None
    }
}
