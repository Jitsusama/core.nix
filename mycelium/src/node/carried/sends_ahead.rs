//! A pass ahead of a session that runs here, taken to the machine it
//! will land on by this node itself.

use super::super::Shared;
use crate::ahead::Asked;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Holds the pass a session asks of its own scratch to what its
    /// own carry is held to at this socket.
    ///
    /// # Errors
    ///
    /// Why that carry isn't made, in its words.
    pub(in crate::node) fn held_as_its_carry(&self, of: &Asked) -> Result<(), String> {
        // No pass is held to anything yet.
        let _ = (&self.machine, of);
        Ok(())
    }

    /// Binds the pass `of` names to its landing.
    ///
    /// # Errors
    ///
    /// In one line, with nothing bound.
    pub(in crate::node) async fn bind_ahead_as_node(&self, of: &Asked) -> Result<(), String> {
        // No pass is bound yet.
        let _ = (&self.machine, of);
        Ok(())
    }
}
