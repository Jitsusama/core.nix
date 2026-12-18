//! The words a node lays on what a session is told as its carry is
//! ordered: its own to say, of the machine the session goes to,
//! whatever whoever asked the carry gave.

use super::super::Shared;
use crate::declared::{Declared, takes_bulk};
use crate::steer;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Whether a way this node keeps to the machine `to` carries a
    /// bulk stream now, which [`ordered_as_judged`] is told.
    pub(in crate::node) fn carries_bulk_to(&self, to: &str) -> bool {
        matches!(self.run.ways.bulk_to(to, &self.realm), Some(Ok(_)))
    }

    /// What this node alone says of the carry of `session` to the
    /// machine `to`, which [`ordered_as_judged`] is told: whether a
    /// way it keeps there carries a bulk stream now, and the pass
    /// ahead of the session's scratch that stands whole there, where
    /// this run of the node took one to its end.
    pub(in crate::node) fn order_lays(&self, session: &str, to: &str) -> Lays {
        Lays {
            carried: self.carries_bulk_to(to),
            ahead: self.run.ahead.at(session, to),
        }
    }
}

/// What a node alone says of an order's machine beside what that
/// machine declares ([`Shared::lays`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) struct Lays {
    /// Whether a way this node keeps to the machine carries a bulk
    /// stream now.
    pub(in crate::node) carried: bool,
    /// The pass ahead that stands whole there, where one does.
    pub(in crate::node) ahead: Option<u64>,
}

/// Lays on `body`, what a session is told as its carry is ordered,
/// the words that are this node's own to say whatever whoever asked
/// the carry gave: `by`, who ordered it, as `by` and as who it is
/// from, so it never reads as the person's; and what the machine it
/// goes to says the program laying its work down there takes
/// ([`steer::TAKES`]), only ever as `there`, that machine's own
/// record, declares it, which is kept off the link that is that
/// machine, and [`steer::TAKES_UNSAID`] where it declares none or
/// isn't known. The session's harness judges by that line whether
/// its tree is taken there, before anything leaves. And that this
/// node sends the parts of a scratch there ([`steer::BULK`]), said
/// only where `there` declares that it takes a bulk stream
/// ([`takes_bulk`]) and `lays` says a way this node keeps to that
/// machine carries one now: the harness packs a scratch in parts by
/// that word, and parts no stream takes would lie on the machine
/// left with the one archive unmade. A way dropped since is said by
/// the send that finds none, in its own words. And the pass ahead of
/// the session's scratch that stands whole there ([`steer::AHEAD`]),
/// by its number, only where `lays` holds one: the harness then
/// packs what changed since that pass, and with none it packs the
/// scratch whole.
pub(in crate::node) fn ordered_as_judged(
    body: &mut serde_json::Map<String, serde_json::Value>,
    by: &str,
    there: Option<&Declared>,
    lays: Lays,
) {
    body.insert("by".to_owned(), by.into());
    body.insert("from".to_owned(), by.into());
    let takes = there.and_then(|declared| declared.carry_takes.as_deref());
    let takes = takes.unwrap_or(steer::TAKES_UNSAID);
    body.insert(steer::TAKES.to_owned(), takes.into());
    body.remove(steer::BULK);
    if lays.carried && takes_bulk(there) {
        body.insert(steer::BULK.to_owned(), true.into());
    }
    body.remove(steer::AHEAD);
    if let Some(pass) = lays.ahead {
        body.insert(steer::AHEAD.to_owned(), pass.into());
    }
}
