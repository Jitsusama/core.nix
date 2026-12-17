//! The sends a node has in hand: each session's parts it was asked
//! to send a machine, begun once and carried on apart from whoever
//! asked, with how each part fares kept for the asks that follow.
//!
//! A carry asks its machine's node to send a session's parts and
//! then asks, again and again, how they fared: the node, not the
//! carry, holds the ways out and the turn each dial waits. So a send
//! is taken at once and answered with its parts as they stand, each
//! sent nought, and goes on by itself ([`resumed::sent`]). One stream
//! at a time goes to a machine: a second session's send to the same
//! machine waits behind the first, taken all the same, in the order
//! the two were asked. A send asked again while it is in hand, or
//! once every part of it landed, starts nothing and is answered as
//! it stands; one that was given up is begun again, and goes on from
//! what the landing end holds staged.
//!
//! A send is taken only for a session whose carry is marked as going
//! to the machine ([`going::goes_to`]), and is counted among what the
//! node's machine holds from then until it is over
//! ([`crate::hold::in_hand`]), so no link with a machine that still
//! sends is let rest, and none is stopped, for holding nothing.

use std::path::PathBuf;
use std::sync::Arc;

use super::ground::Ground;
use super::resumed::Dials;
use super::sending::Fared;

/// The most sends a node has in hand at once, those that wait behind
/// another among them.
pub const IN_HAND_MOST: usize = 64;

/// How many sends that are over a node still answers for: past it
/// the one that ended first is forgotten, and asked after as one
/// never asked.
pub const OVER_KEPT: usize = 256;

/// A session's parts and the machine they go to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Of {
    /// The quest the session works on, by its id.
    pub quest: String,
    /// The session, by its id.
    pub session: String,
    /// The machine its parts go to.
    pub to: String,
}

/// The sends a node has in hand, and those over it still answers
/// for.
#[derive(Debug, Default)]
pub struct Sends;

impl Sends {
    /// How each part of `of` fares, in its done file's order: none
    /// where no send of it was asked since the node started, or it
    /// ended longer ago than [`OVER_KEPT`] sends.
    #[must_use]
    pub fn fared(&self, of: &Of) -> Option<Vec<Fared>> {
        todo!("how each part of {of:?} fares")
    }

    /// How many sends are in hand.
    #[must_use]
    pub fn in_hand(&self) -> usize {
        todo!("how many sends are in hand, {IN_HAND_MOST} at the most")
    }

    /// Takes the send of `of` from the machine `ground` says this is,
    /// whose holds lie in `held`, over the streams `dials` dials,
    /// and answers its parts as they stand.
    ///
    /// # Errors
    ///
    /// The words nothing is sent in.
    pub async fn take<G, D>(
        self: &Arc<Self>,
        ground: G,
        held: PathBuf,
        of: Of,
        dials: D,
    ) -> Result<Vec<Fared>, String>
    where
        G: Ground + Send + 'static,
        D: Dials + Send + Sync + 'static,
    {
        let _ = (ground, dials);
        todo!("the send of {of:?} taken, counted under {}", held.display())
    }
}
