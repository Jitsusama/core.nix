//! A room's stops folder, kept by its node at the word of the machine
//! that made it ([`crate::stop_kept`]): a stand-in, which the commit
//! after its tests fills.

use super::Shared;
use crate::stop_kept::Asked;
use crate::store::Store;
use crate::wire::Reply;

impl<S: Store> Shared<S> {
    /// Keeps or drops a stop's record as `asked` asks, and answers
    /// how that ended: nothing yet.
    pub(super) async fn stop_kept(&self, asked: Asked) -> Reply {
        let _ = (asked, &self.stops);
        Err("a stop's record is kept by the commit after its tests".to_owned())
    }
}
