//! A bidding the other end's node keeps, told over a link for this
//! machine's node to keep beside its own. A stand-in: its cases come
//! first, and what they ask for is laid after them.

use crate::lend::Hands;
use crate::link::hands::ToNode;
use serde_json::Value;
use std::path::PathBuf;
use tokio::sync::{mpsc, watch};

/// How many biddings heard wait on this machine's node at once.
pub(in crate::link) const WAITING_MOST: usize = 64;

/// What the other end says that this machine's node takes, as the
/// link's end holds it to give.
pub(in crate::link) struct ForNode {
    /// What the other end handed this machine last.
    pub(in crate::link) hands: watch::Sender<Option<Hands>>,
    /// Each bidding it told, in the order told.
    biddings: mpsc::Sender<Value>,
}

/// What [`ForNode`] gives, as what hands it to the node reads it.
pub(in crate::link) struct FromEnd {
    /// What the other end handed this machine last.
    pub(in crate::link) hands: watch::Receiver<Option<Hands>>,
    /// Each bidding it told, in the order told.
    pub(in crate::link) biddings: mpsc::Receiver<Value>,
}

/// What a link's end gives its machine's node and what reads it.
pub(in crate::link) fn for_node() -> (ForNode, FromEnd) {
    todo!("nothing handed and nothing told")
}

impl ForNode {
    /// Lays `bidding` to wait on this machine's node.
    fn bid(&self, _bidding: Value) -> Result<(), LetGo> {
        todo!("behind those told before it, 64 at the most")
    }

    /// Whether `why` is yet to be said on this link.
    fn first(&self, _why: LetGo) -> bool {
        todo!("each reason said once a link")
    }
}

/// Why a bidding the other end told is let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LetGo {
    /// No key proved the other end to be its machine.
    Unproved,
    /// The other end is neither a machine this one tells its carries
    /// with nor the one that made it.
    NotItsOwn,
    /// No node here takes one.
    Nodeless,
    /// This link gives its machine's node none.
    Uncarried,
    /// As many as may wait on the node do.
    Crowded,
}

impl LetGo {
    /// What the log says of `other` telling one let go for this.
    fn said(self, _other: &str) -> String {
        todo!("the machine that told it and why")
    }
}

/// Whether a bidding is taken from the other end of a link.
fn whose(_proven: bool, _own: (bool, bool), _node: bool) -> Result<(), LetGo> {
    todo!("a proven machine that shows carries or made this one")
}

/// Gives each bidding `from` told to this machine's node at `node`.
pub(super) fn to_node(_node: PathBuf, _from: &str, _told: mpsc::Receiver<Value>) -> ToNode {
    todo!("one at a time and in the order told")
}

#[cfg(test)]
mod tests;
