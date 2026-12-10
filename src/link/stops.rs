//! A stop's record the machine that made this one has kept here, or
//! dropped ([`crate::stop_kept`]): a stand-in, which the commit after
//! its tests fills.

use super::{End, Refused};
use crate::stop_kept::Act;
use crate::store::Store;

/// What each ask is answered until then.
const LATER: &str = "a stop's record is kept by the commit after its tests";

impl<S: Store> End<S> {
    /// Refuses the stop's record an end weighed as a worker asked
    /// kept or dropped as `ask`: nothing of it yet.
    pub(super) fn stop_refused(&self, ask: u64, act: &Act) -> Refused {
        let _ = (self, act);
        Refused::Answered(Box::new(super::Frame::Started {
            ask,
            reply: Err(LATER.to_owned()),
        }))
    }

    /// Hands the other end's ask that a stop's record be kept or
    /// dropped, as `act` says, to this machine's node: nothing of it
    /// yet.
    pub(super) fn stops(&self, ask: u64, act: Act) {
        let _ = act;
        let _ = self.answering.send((ask, Err(LATER.to_owned())));
    }
}
