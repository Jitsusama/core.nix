//! Letting go the presence a node kept for a parked hold, once a
//! carry of the session parked in it went through.
//!
//! A session whose last word was that it parked keeps its presence
//! here while its hold stays parked ([`Present::keeps`]), and a list
//! keeps one presence of a session: while that one stands, the
//! presence the machine the session went to says of it is refused.
//! A carry packed under a claim on the hold starts no program here,
//! so nothing presents to take the kept presence over and no look
//! lets it go: a claimed hold stays parked. The end of the claim
//! ([`Shared::claim_ended`]) asks it let go here, before anything
//! else it does, so the list has the session where it went alone.

use std::sync::PoisonError;

use super::super::Shared;
use super::{Holdings, Present};
use crate::store::Store;

/// What a node let go of a session a carry took from a parked hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum LetGo {
    /// The presence it kept for that hold.
    Kept,
    /// Nothing: it kept none of that session for that hold, or has
    /// let it go.
    Nothing,
    /// Nothing: a connection holds that session here in another way
    /// than kept for that hold, as where a program presents as it.
    Presents,
}

impl Holdings {
    /// Lets go the presence this node kept of `session` for the
    /// parked hold `wake` wakes, and says what it let go. A mark a
    /// node before this one left of that hold is taken up first
    /// ([`Self::take_up_kept`]), so what it kept is this node's to
    /// let go. Only a presence kept for that very hold goes: one a
    /// connection holds in any other way stands.
    ///
    /// It waits on the one look made at a time ([`Self::looking`]),
    /// so it is asked on a thread that may wait, as a carry's own,
    /// and on no thread the node serves its sockets by.
    pub(in crate::node) fn let_go_claimed<S: Store>(
        &self,
        shared: &Shared<S>,
        session: &str,
        wake: &str,
    ) -> LetGo {
        let looking = self.looking();
        let _one = looking.lock().unwrap_or_else(PoisonError::into_inner);
        self.take_up_kept(shared, Some(wake));
        let holds: Vec<(u64, i32, bool)> = (self.lock().connections.iter())
            .filter(|(_, one)| (one.holding.as_ref()).is_some_and(|its| its.session == session))
            .map(|(id, one)| {
                (
                    *id,
                    one.pid,
                    one.stands && one.wake.as_deref() == Some(wake),
                )
            })
            .collect();
        let (id, pid) = match holds[..] {
            [] => return LetGo::Nothing,
            [(id, pid, true)] => (id, pid),
            _ => return LetGo::Presents,
        };
        let kept = Present {
            shared,
            holdings: self,
            id,
            pid,
            started: None,
        };
        let let_go = kept.let_go();
        shared.parks.moved();
        self.settle(shared);
        if let_go.is_some() {
            LetGo::Kept
        } else {
            LetGo::Nothing
        }
    }
}
