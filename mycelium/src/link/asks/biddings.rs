//! A bidding the other end's node keeps, told over a link for this
//! machine's node to keep beside its own: whose is taken, how many
//! wait on the node, and the giving of each to it from the node's
//! own process, which is the one asker its node takes one from
//! ([`crate::wire::Bidden`]).
//!
//! A link this machine's node keeps gives its node what it hears. One
//! the other machine dialled runs apart from the node, which takes a
//! bidding from no process but its own, so such a link lets each go
//! and says so once. No end tells one yet.

use crate::client::Client;
use crate::lend::Hands;
use crate::link::End;
use crate::link::hands::ToNode;
use crate::store::Store;
use crate::wire::{Bidden, Request, Response};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::{mpsc, watch};

/// How many biddings heard wait on this machine's node at once. One
/// heard while as many wait is let go, so an end that tells them
/// faster than the node keeps them grows nothing here.
pub(in crate::link) const WAITING_MOST: usize = 64;

/// How many bytes a bidding told holds at the most, written as JSON,
/// where this end gives it to its node.
pub(in crate::link) const LONGEST: usize = 4096;

/// How many letters of why the node kept none the log shows.
#[cfg(test)]
const WHY_SHOWN: usize = 200;

/// What the other end says that this machine's node takes, as the
/// link's end holds it to give: the lend it handed last, and each
/// bidding it told.
pub(in crate::link) struct ForNode {
    /// What the other end handed this machine last.
    pub(in crate::link) hands: watch::Sender<Option<Hands>>,
    /// Each bidding it told, in the order told.
    biddings: mpsc::Sender<Value>,
    /// Which reasons a bidding was let go for have been said on this
    /// link, a bit each, so each is said once.
    said: AtomicU8,
}

/// What [`ForNode`] gives, as what hands it to the node reads it.
pub(in crate::link) struct FromEnd {
    /// What the other end handed this machine last.
    pub(in crate::link) hands: watch::Receiver<Option<Hands>>,
    /// Each bidding it told, in the order told.
    pub(in crate::link) biddings: mpsc::Receiver<Value>,
}

/// What a link's end gives its machine's node and what reads it,
/// with nothing handed and nothing told.
pub(in crate::link) fn for_node() -> (ForNode, FromEnd) {
    let (hands, handed) = watch::channel(None);
    let (biddings, told) = mpsc::channel(WAITING_MOST);
    let for_node = ForNode {
        hands,
        biddings,
        said: AtomicU8::new(0),
    };
    let from_end = FromEnd {
        hands: handed,
        biddings: told,
    };
    (for_node, from_end)
}

impl ForNode {
    /// Lays `bidding` to wait on this machine's node, behind those
    /// told before it, or says why it can't wait.
    fn bid(&self, bidding: Value) -> Result<(), LetGo> {
        self.biddings
            .try_send(bidding)
            .map_err(|unsent| match unsent {
                TrySendError::Full(_) => LetGo::Crowded,
                TrySendError::Closed(_) => LetGo::Uncarried,
            })
    }

    /// Whether `why` is yet to be said on this link, which marks it
    /// said.
    fn first(&self, why: LetGo) -> bool {
        let bit = 1 << why as u8;
        self.said.fetch_or(bit, Ordering::Relaxed) & bit == 0
    }
}

/// Why a bidding the other end told is let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LetGo {
    /// No key proved the other end to be its machine.
    Unproved,
    /// This end's way in releases the other end's machine, as the end
    /// that made it does. A stand-in: no end says it yet.
    #[cfg(test)]
    MadeHere,
    /// It is longer than [`LONGEST`]. A stand-in: no end says it yet.
    #[cfg(test)]
    Long,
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
    fn said(self, other: &str) -> String {
        match self {
            Self::Unproved => {
                format!("{other} told a bidding over a link its key didn't prove, which is dropped")
            }
            Self::NotItsOwn => format!(
                "{other} told a bidding, which is taken only over a link whose two ends tell \
                 each other their carries or from the machine that made this one, so it is \
                 dropped"
            ),
            Self::Nodeless => format!("{other} told a bidding, which no node here takes"),
            #[cfg(test)]
            Self::MadeHere | Self::Long => todo!("{LONGEST} bytes, and no machine this one made"),
            Self::Uncarried => format!(
                "{other} told a bidding over a link this machine's node doesn't keep, which \
                 hands it none, so it is dropped"
            ),
            Self::Crowded => format!(
                "{other} told a bidding while {WAITING_MOST} wait on this machine's node, so \
                 it is dropped"
            ),
        }
    }
}

/// Whether a bidding is taken from the other end of a link: one a
/// key `proven` to be its machine, where the two ends tell each other
/// their carries (`shows`) or that end made this machine (`maker`),
/// and where a `node` here takes it.
const fn whose(
    proven: bool,
    made_here: bool,
    (shows, maker): (bool, bool),
    node: bool,
) -> Result<(), LetGo> {
    if made_here {
        todo!()
    }
    if !proven {
        Err(LetGo::Unproved)
    } else if !(shows || maker) {
        Err(LetGo::NotItsOwn)
    } else if !node {
        Err(LetGo::Nodeless)
    } else {
        Ok(())
    }
}

impl<S: Store> End<S> {
    /// Takes a `bidding` the other end told, for this machine's node.
    /// A bidding stands for what the person bid, so it is taken only
    /// from a machine its key proved that is either one the two ends
    /// tell each other their carries with or the one that made this
    /// machine: never a worker's, whose frame is passed to here, nor
    /// that of a machine this one made, and only where a node here
    /// takes it. The log says why one is let go, each reason once a
    /// link. What the bidding says is the node's to read and refuse.
    pub(in crate::link) fn take_bidding(&self, bidding: Value) {
        let own = (self.shows, self.made_by_other());
        let taken = whose(self.proven, false, own, self.node.is_some())
            .and_then(|()| self.handed_on.bid(bidding));
        let Err(why) = taken else {
            return;
        };
        if self.handed_on.first(why) {
            said!("mycelium: {}", why.said(&self.other));
        }
    }
}

/// Gives each bidding `from` told, as `told` brings them, to this
/// machine's node at `node`, from the node's own process, for a link
/// the node keeps. One at a time and in the order told, so the node
/// never takes an older word of a change after a newer one; it runs
/// on its own, so the link's loop never waits on the node. What the
/// node refuses is said in the log, once for as long as its reason
/// stays the same.
pub(super) fn to_node(node: PathBuf, from: &str, mut told: mpsc::Receiver<Value>) -> ToNode {
    let from = from.to_owned();
    ToNode(tokio::spawn(async move {
        let mut last = None;
        while let Some(bidding) = told.recv().await {
            let asked = Request::Bidden(Bidden {
                from: from.clone(),
                bidding,
            });
            let node = node.clone();
            let reply =
                tokio::task::spawn_blocking(move || Client::connect(&node)?.ask(&asked)).await;
            let why = match reply {
                Ok(Ok(Ok(Response::Bidding(_)))) => continue,
                Ok(Ok(Ok(other))) => format!("its node answered {other:?}"),
                Ok(Ok(Err(why))) => why,
                Ok(Err(error)) => format!("its node didn't answer: {error}"),
                Err(error) => format!("giving it stopped: {error}"),
            };
            if last.as_ref() != Some(&why) {
                said!("mycelium: a bidding {from} told this machine isn't kept: {why}");
                last = Some(why);
            }
        }
    }))
}

/// Whether `bidding` is short enough to give the node, written as
/// JSON. A stand-in.
#[cfg(test)]
fn short(_bidding: &Value) -> Result<(), LetGo> {
    todo!("no longer than {LONGEST} bytes")
}

/// Why this machine's node kept none of a bidding given it.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unkept {
    /// The node refused it, saying why.
    Refused,
    /// The node answered, and not with a bidding.
    Another,
    /// The node gave no answer.
    Silent,
    /// The asking itself stopped.
    Stopped,
}

/// How many biddings one link gave its node that the node kept none
/// of, by why. A stand-in.
#[cfg(test)]
#[derive(Debug, Default)]
struct Unkepts;

#[cfg(test)]
impl Unkepts {
    /// Counts one the node kept none of, and gives the log's line of
    /// it where one is owed.
    fn heard(&mut self, _kind: Unkept, _from: &str, _why: &str) -> Option<String> {
        todo!("its why's first, its tenth and each ten times as many")
    }
}

#[cfg(test)]
mod tests;
