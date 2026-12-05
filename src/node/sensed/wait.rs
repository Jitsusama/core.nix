//! A cell's wait on its tray: an ask held open until a record of the
//! cell's own moves.

use crate::node::Shared;
use crate::store::Store;
use crate::wire::Reply;

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// As [`Self::sensed`], waiting up to `wait` seconds for a record
    /// of the cell's own to move after `after`. Not yet: it answers at
    /// once.
    pub(in crate::node) async fn sensed_within(&self, cell: String, after: u64, wait: u32) -> Reply {
        let _ = wait;
        self.sensed(cell, after).await
    }
}
