//! An arrangement the other end's node keeps, told over a link for
//! this machine's node to keep beside its own: the bidding's twin
//! (`biddings.rs`), taken from the same machines and given the node
//! the same way, with a bound and a count of its own.
//!
//! An arrangement stands for what the person arranged with an author,
//! and one that stands posts in their name until it is ended, so it
//! is taken from no machine a bidding isn't. What an end tells of its
//! own node's is in `biddings/told.rs`, beside the biddings it tells,
//! and the tests of both are in `biddings/tests/arranged.rs`, on the
//! biddings' link of skiff and tern.

use super::biddings::{Given, Unkepts, WAITING_MOST, giving, once, waits, within};
use crate::link::End;
use crate::link::hands::ToNode;
use crate::store::Store;
use crate::wire::{Arranged, Request, Response};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::atomic::AtomicU8;
use tokio::sync::mpsc;

/// How many bytes an arrangement told holds at the most, written as
/// JSON, where this end gives it to its node: one a node keeps holds
/// 32 paths of 300 letters and its names, under 40,000 bytes, and a
/// longer one is let go. So what waits on the node is
/// [`WAITING_MOST`] times this at the most.
pub(in crate::link) const LONGEST: usize = 49_152;

/// How the log names one.
const ONE: &str = "an arrangement";

/// What a link's end holds of the arrangements the other end told:
/// those that wait on this machine's node, and which reasons one was
/// let go for have been said on this link, a bit each.
pub(super) struct Told {
    waiting: mpsc::Sender<Value>,
    said: AtomicU8,
}

/// What an end holds of the arrangements told it and what reads
/// them, with nothing told.
pub(super) fn told() -> (Told, mpsc::Receiver<Value>) {
    let (waiting, told) = mpsc::channel(WAITING_MOST);
    let said = AtomicU8::new(0);
    (Told { waiting, said }, told)
}

impl<S: Store> End<S> {
    /// Takes an `arrangement` the other end told, for this machine's
    /// node, from the machines a bidding is taken from
    /// ([`Self::takes_a_say`]), only one no longer than [`LONGEST`]
    /// and only while fewer than [`WAITING_MOST`] wait. The log says
    /// why one is let go, each reason once a link. What the
    /// arrangement says is the node's to read and refuse.
    pub(super) fn take_arrangement(&self, arrangement: Value) {
        let told = &self.handed_on.arranged;
        let taken = (self.takes_a_say())
            .and_then(|()| within(&arrangement, LONGEST))
            .and_then(|()| waits(&told.waiting, arrangement));
        let Err(why) = taken else {
            return;
        };
        if once(&told.said, why) {
            said!("mycelium: {}", why.said_of(&self.other, ONE, LONGEST));
        }
    }
}

/// How an arrangement is given.
const ARRANGEMENT: Given = Given {
    asked: |from, arrangement| Request::Arranged(Arranged { from, arrangement }),
    kept: |answer| matches!(answer, Response::Arrangement(_) | Response::Bearing(_)),
    another: "its node answered no arrangement",
    unkept: |unkept: &mut Unkepts, kind, from, why| unkept.heard_of(ONE, kind, from, why),
};

/// Gives each arrangement `from` told, as `told` brings them, to this
/// machine's node at `node`, one at a time and in the order told, as
/// a bidding is given ([`super::biddings::to_node`]): so the node
/// never takes an older word of an author's requests after a newer
/// one. One the node keeps none of is counted by why, apart from the
/// biddings', and said of each why's first, its tenth and each ten
/// times as many.
pub(super) fn to_node(node: PathBuf, from: &str, told: mpsc::Receiver<Value>) -> ToNode {
    giving(node, from, told, &ARRANGEMENT)
}
