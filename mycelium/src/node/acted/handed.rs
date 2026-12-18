//! An act that hands its asker a file ([`crate::acts::handed`]),
//! as the node that runs it takes it: where the file goes is settled
//! before the act runs, and the file is sent once it has.

use super::super::Shared;
use crate::store::Store;

/// The file an act is to hand, settled before it runs: where it
/// goes, and the folder its run leaves it in.
pub(in crate::node) struct Handing;

impl<S: Store> Shared<S> {
    /// Settles where the file of the act `name`, whose row says it
    /// hands one, goes: to `from`, the machine whose link brought
    /// the ask, into the scratch of the hypha this node holds of the
    /// session at `cell` there; `started` is this node's record of
    /// the ask.
    ///
    /// # Errors
    ///
    /// Where the file could reach nobody, in the words that say why.
    pub(in crate::node) fn hands(
        &self,
        name: &str,
        (from, cell): (Option<&str>, Option<&str>),
        started: &serde_json::Value,
    ) -> Result<Handing, String> {
        todo!(
            "where the file of {name} goes, asked from {from:?} by {cell:?} on {}: {started}",
            self.machine
        )
    }
}
