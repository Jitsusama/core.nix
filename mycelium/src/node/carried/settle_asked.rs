//! A carry settled now, as the machine its session runs on asks.
//!
//! A session carried from this machine leaves its trees here, and the
//! day's settling lets them go a day on, where this node saw the
//! carry arrive. A node started afresh after the session was carried
//! on again saw nothing, and a session may want a tree gone sooner;
//! neither can reach this machine, since the session runs elsewhere.
//! So the node of the machine it runs on asks this one over their
//! link ([`crate::wire::Request::SettleAsked`]), for the session it
//! reads asking.
//!
//! This node honours the ask by four things of its own, each read
//! here and none taken from the asker's word: the asker is proved
//! the end of this node's link with the machine it names; the newest
//! carry of the session this node keeps is one from this machine;
//! the session isn't seen running here; and this node itself sees
//! it running on the machine that asks. What it gives: a machine
//! has trees let go here only of a session this node sees it run,
//! which that session left here by a carry this node ordered. The
//! line's `to` isn't compared, since a session carried on since
//! runs on a third machine, and no line of an arrival is asked for,
//! since a node started afresh has none.

use super::super::Shared;
use crate::carry::{kept, settle};
use crate::store::Store;
use crate::wire::{Reply, Response, SettleAsked};

impl<S: Store> Shared<S> {
    /// Settles now the carry that left `asked`'s session's trees here,
    /// or its one tree the ask names, and answers what became of each
    /// ([`Response::Settled`]), or says why none is let go.
    ///
    /// It answers only the end of this node's link with the machine
    /// that asks, proved as an asker that relays a start is
    /// ([`Self::relays_as_end_of`]): a session's process can say a
    /// link's words at this socket, and another session's trees are
    /// not its to let go. A client that says no `from` is refused,
    /// as is an ask that names more than its bounds
    /// ([`SettleAsked::named_within`]). Each of those refusals is one
    /// fixed line that names nothing the asker chose, and the log
    /// says nothing of a refusal, since whoever reaches this socket
    /// chooses how often it asks; it says each ask it honours, which
    /// runs one settling of a carry at a time.
    pub(in crate::node) async fn settle_asked(&self, asked: SettleAsked) -> Reply {
        let here = &self.machine;
        let Some(from) = asked.from.as_deref() else {
            return Err(format!(
                "{here} lets a carried session's trees go only as the end of its link with \
                 the machine that session runs on asks it: ask it of the node where that \
                 session runs"
            ));
        };
        let (_, claims) = self.judged().await.map_err(|why| {
            format!(
                "who asks couldn't be judged, so no carry is settled as asked: {why}; ask again"
            )
        })?;
        if !self.relays_as_end_of(from, &claims).await {
            return Err(format!(
                "{here} lets a carried session's trees go only as the end of its link with \
                 the machine that asks, and this asker isn't proved that end: ask it of \
                 the node where that session runs"
            ));
        }
        if !SettleAsked::named_within(&asked.session, asked.tree.as_deref()) {
            return Err(format!(
                "{here} takes no ask to settle that names no session or one past {} bytes, \
                 or a tree by no whole path or one past {}",
                SettleAsked::SESSION_MOST,
                SettleAsked::TREE_MOST
            ));
        }
        let Some(settler) = self.settles.clone() else {
            return Err(format!(
                "{here}'s node settles no carries, so it lets none go as asked"
            ));
        };
        let carry = self.newest_from_here(&asked.session).await?;
        let runs_on = self.runs_on();
        match runs_on.get(&asked.session) {
            Some(on) if on == here => {
                return Err(format!(
                    "{here} sees that session running on {here}, so the trees its carry \
                     left there are in use and stay"
                ));
            }
            Some(on) if on == from => {}
            _ => {
                return Err(format!(
                    "{here} doesn't see that session running on {from} now, so it lets none \
                     of its trees go as {from} asks; ask again once it does"
                ));
            }
        }
        said!(
            "{}'s node asks that {}'s carry be settled now for its session, {}",
            from.escape_debug(),
            carry.said("address").escape_debug(),
            if asked.tree.is_some() {
                "one tree of it"
            } else {
                "every tree it left"
            }
        );
        let settling = tokio::task::spawn_blocking(move || {
            let settled = settler.settle_asked(&carry, asked.tree.as_deref());
            let left_out = settled.left_out(carry.said("address"));
            (settled.answer, left_out)
        });
        match settling.await {
            Ok((settled, left_out)) => {
                if let Some(left_out) = left_out {
                    said!("{left_out}");
                }
                settled.map(Response::Settled)
            }
            Err(error) => Err(format!(
                "{here}'s settling stopped part way ({error}), so some trees may be gone and \
                 others kept; ask again"
            )),
        }
    }

    /// The newest carry of `session` this node keeps, where it is one
    /// from this machine, or why no trees here are such a carry's.
    /// It reads the whole record, however long ago the carry was
    /// ordered: an ask says which session it means, so nothing is
    /// settled that a look further back than the day's would stir.
    pub(super) async fn newest_from_here(&self, session: &str) -> Result<kept::Kept, String> {
        let here = &self.machine;
        let carries = self.carries.clone();
        let read = move || kept::read(&carries, jiff::Timestamp::MIN);
        let carries = match tokio::task::spawn_blocking(read).await {
            Ok(Ok(carries)) => carries,
            Ok(Err(error)) => {
                return Err(format!(
                    "{here} can't read its record of carries ({error}), so it can't say \
                     which carry left that session's trees; ask again"
                ));
            }
            Err(error) => {
                return Err(format!(
                    "{here}'s read of its record of carries stopped ({error}), so it can't \
                     say which carry left that session's trees; ask again"
                ));
            }
        };
        settle::newest_each(carries)
            .into_iter()
            .find(|carry| carry.said("session") == session)
            .filter(|carry| carry.said("from") == here)
            .ok_or_else(|| {
                format!(
                    "{here} keeps no carry of that session from {here} as its newest, so it \
                     holds no trees such a carry left; ask the machine it was last carried \
                     from"
                )
            })
    }
}
