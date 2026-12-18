//! The end of a claim: what the node of the machine a session left
//! does of the copy it holds, once a carry of a parked session went
//! through and the machine it went to lists the session.
//!
//! Nothing is let go, sent, named or lifted here: the names stand for
//! the cases that ask for them.

use crate::carry::kept::Kept;
use crate::store::Store;

use super::super::Shared;

pub(in crate::node) mod swept;

impl<S: Store> Shared<S> {
    /// Ends nothing of the claim `carry` was packed under.
    pub(in crate::node) async fn claim_ended(&self, carry: &Kept, parked_at: Option<&str>) {
        let _ = (self, carry, parked_at);
        std::future::ready(()).await;
    }
}
