//! The asking of another machine that it let go the trees a carry
//! left there, and whether a carry would land there, each through
//! the link reaching it.

use std::time::Duration;

use super::{Asked, Asks, Unsent};
use crate::wire::{LandsAsked, Reply};

/// How long a settling asked of another machine has to be answered.
/// Its node runs a program that takes each tree's lock and removes
/// the tree, which is seconds for most and may be a minute for a
/// large one, so its asker waits two minutes and is then told that
/// the settling may run there yet.
pub const SETTLED_WITHIN: Duration = Duration::from_secs(120);

/// How long a taking of the scratch a carry left, asked of another
/// machine, has to be answered. Its node runs a program that lists
/// and removes what may be tens of gigabytes in a great many
/// files, so its asker, which is this machine's node and waits on
/// no person, waits half an hour and then reads the taking as one
/// that may run there yet.
pub const LANDED_WITHIN: Duration = Duration::from_secs(30 * 60);

/// How long an ask whether a carry would land has to be answered.
/// The node asked ends its program at ten seconds, so its asker
/// waits fifteen, for the link there and back, and then carries on
/// as it would have with no ask.
pub const LANDS_WITHIN: Duration = Duration::from_secs(15);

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

    /// Asks `machine`, through the link reaching it, to take the
    /// scratch a carry of its own left there of `session`, which
    /// runs on this machine, handing `arrival`, the file this
    /// machine wrote once that session's carry was laid whole
    /// ([`Frame::SettleLanded`](crate::link::Frame::SettleLanded)),
    /// and waiting [`LANDED_WITHIN`] for its answer:
    /// [`Response::Settled`](crate::wire::Response::Settled), its
    /// node's own word of what became of each entry of that
    /// scratch, or why none was taken. Asked once, as a settling is
    /// ([`Self::settle`]).
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn settle_landed(
        &self,
        machine: &str,
        session: &str,
        arrival: serde_json::Map<String, serde_json::Value>,
    ) -> Result<Reply, Unsent> {
        let asked = Asked::SettleLanded(crate::link::settle::landed::Arrival {
            session: session.to_owned(),
            arrival: serde_json::Value::Object(arrival),
        });
        self.send(machine, asked, Some(LANDED_WITHIN)).await
    }

    /// Whether `why`, what such an ask was refused with, says the
    /// machine asked, its end or the link here that reaches it is
    /// from before the ask, so it is asked again only over a link
    /// made anew.
    #[must_use]
    pub fn landed_from_before(why: &str) -> bool {
        crate::link::settle::landed::from_before_said(why)
    }

    /// Asks `machine`, through the link reaching it, whether the
    /// carry `asked` says, of a session that runs on this machine,
    /// would land there ([`Frame::Lands`](crate::link::Frame::Lands)),
    /// waiting [`LANDS_WITHIN`] for its answer:
    /// [`Response::WouldLand`](crate::wire::Response::WouldLand), its
    /// node's own word of what would refuse the carry, or why it
    /// can't say. Asked once, and of no second link where the first
    /// dropped it: nothing waits on it but a carry that goes on
    /// without it.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn lands(&self, machine: &str, asked: LandsAsked) -> Result<Reply, Unsent> {
        self.send(machine, Asked::Lands(Box::new(asked)), Some(LANDS_WITHIN))
            .await
    }
}
