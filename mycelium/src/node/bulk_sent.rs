//! A carried session's scratch parts sent by the bulk road, as a
//! carry asks this machine's node at its socket: the send taken and
//! begun ([`crate::wire::Request::BulkSend`]), how each part fared
//! ([`crate::wire::Request::BulkFared`]), and what dials each stream
//! ([`Dialling`]).
//!
//! The carry's own process holds no way out and no turn among the
//! node's dials, and its send must be counted among what this
//! machine holds: all three are the node's, so the node sends. What
//! is sent is never the asker's to say. The parts are those the done
//! file this machine holds of the session names, and they go only
//! where the carry of that done file is marked as going, the word
//! the share sends a worker its files on, so an ask here reaches no
//! machine the handover was not bound for already
//! ([`crate::bulk::sends`]).
//!
//! A stream to a machine is asked over a way this node keeps whose
//! machine said that name over it this run ([`given::Ways::bulk_to`]).
//! Each dial waits its turn among the node's dials, as a link's does,
//! and gives it on as the landing end first answers: from then it is
//! a login that stood, counted against its machine and among the
//! dials out unheard no longer, and it is one in flight no more once
//! its stream ends.

use std::io;
use std::sync::Arc;

use super::{Shared, given};
use crate::bulk::dialled::Stream;
use crate::bulk::resumed::{Dialled, Dials, Undialled};
use crate::link::dial::bulk::Asked;
use crate::link::refused;
use crate::store::Store;
use crate::wire::{Request, Response};

/// What the node's plain answer says of the two bulk asks, each
/// answered where a request that waits is.
pub(super) const ANSWERED_BY: &str = "a bulk ask is answered by `bulk_asked`";

/// What dials a send's streams to one machine for this node.
pub(super) struct Dialling {
    /// The ways in the node keeps.
    pub(super) ways: Arc<given::Ways>,
    /// The turns its dials take.
    pub(super) bringing: refused::Bringing,
    /// The realm the stream is asked into.
    pub(super) realm: String,
    /// The machine sent to, by the name its link said.
    pub(super) to: String,
    /// What runs the words a way gives for a stream: SSH, or what a
    /// case names in its place.
    pub(super) through: fn(&Asked) -> io::Result<Stream>,
}

impl Dials for Dialling {
    async fn dial(&self) -> Result<Dialled, Undialled> {
        todo!(
            "a stream to {} into {}, at its turn among the node's dials",
            self.to,
            self.realm
        )
    }
}

impl<S: Store> Shared<S> {
    /// Answers a bulk ask at this node's socket: a send taken, or
    /// how the parts of one fared.
    ///
    /// # Errors
    ///
    /// The words a send isn't taken in, or that this node holds no
    /// send asked after.
    pub(super) async fn bulk_asked(&self, asked: Request) -> Result<Response, String> {
        todo!("{asked:?} answered by {}'s node", self.machine)
    }
}
