//! A lane a worker this node dialled sprouts on this machine, begun
//! only while fewer than the most go here for that worker.
//!
//! Where a person works, a worker's sprout is taken as every relay
//! of its link and counts toward no cell: its bounds are the asking
//! node's, kept on a machine this one doesn't judge. Placement
//! weighs what this machine can take, and nothing said how much of
//! it one worker may take. So each worker's lanes are held to a
//! number at once ([`AT_ONCE`]), the worker's own and none for all
//! workers together, read of the holds that run, a parked one
//! counted as none, and of the starts still beginning
//! ([`starts::Starts::lanes_beside`]).

use super::super::{Shared, starts};
use crate::hold;
use crate::store::Store;
use crate::wire::{Reply, Start};

/// The most lanes one worker this node dialled has going on this
/// machine at once.
const AT_ONCE: usize = 4;

impl<S: Store> Shared<S> {
    /// Starts `asked`, which `relay` names the machine that relayed
    /// and whether its link's end said it proven, on this machine
    /// alone in `fence`, as the person's relay is
    /// ([`Self::here`]), unless it is a lane a worker this node
    /// dialled sprouts here past the most that go for it at once.
    /// It is one where the book let it go ahead as `booked`, relayed
    /// from a machine the store keeps as a worker, and it is no
    /// carry's arrival.
    ///
    /// # Errors
    ///
    /// When [`AT_ONCE`] of that worker's lanes go here already,
    /// saying so and that it sprouts again once one ends, or on
    /// another machine; and whatever [`Self::here`] refuses.
    pub(in crate::node) async fn here_for(
        &self,
        booked: Option<&Result<starts::Admitted, String>>,
        asked: Start,
        fence: Option<crate::declared::Kind>,
        relay: (&str, bool),
    ) -> Reply {
        let (from, _) = relay;
        if let Some(Ok(admitted)) = booked
            && self.store.is_worker(from)
        {
            // A parked hold runs no program, so it is no lane that goes.
            let running = || {
                (hold::held(&self.held).into_iter())
                    .filter(|one| !one.parked)
                    .map(|one| one.id)
                    .collect()
            };
            if self.starts.lanes_beside(admitted, &self.machine, running) >= AT_ONCE {
                return Err(format!(
                    "{} begins no more lanes for {from}, which it dialled: {AT_ONCE} of them \
                     run there now, the most at once, so sprout again once one ends, or on \
                     another machine",
                    self.machine
                ));
            }
        }
        self.here(asked, fence, false, Some(relay)).await
    }
}
