//! The asking of another machine that it let go the trees a carry
//! left there, through the link reaching it.

use std::time::Duration;

use super::{Asked, Asks, Unsent};
use crate::wire::Reply;

/// How long a settling asked of another machine has to be answered.
/// Its node runs a program that takes each tree's lock and removes
/// the tree, which is seconds for most and may be a minute for a
/// large one, so its asker waits two minutes and is then told that
/// the settling may run there yet.
pub const SETTLED_WITHIN: Duration = Duration::from_secs(120);

impl Asks {
    /// Asks `machine`, through the link reaching it, to let go now
    /// the trees a carry of its own left there of `session`, which
    /// runs on this machine, or the one `tree` alone
    /// ([`Frame::Settle`](crate::link::Frame::Settle)), waiting
    /// [`SETTLED_WITHIN`] for its answer:
    /// [`Response::Settled`](crate::wire::Response::Settled), its
    /// node's own word of what became of each tree, or why none was
    /// let go. Asked once: it is made of no second link where the
    /// first dropped it, since a settling begun may run yet, and its
    /// asker asks again when it chooses.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn settle(
        &self,
        machine: &str,
        session: &str,
        tree: Option<&str>,
    ) -> Result<Reply, Unsent> {
        let asked = Asked::Settle(crate::link::settle::Trees {
            session: session.to_owned(),
            tree: tree.map(str::to_owned),
        });
        self.send(machine, asked, Some(SETTLED_WITHIN)).await
    }
}
