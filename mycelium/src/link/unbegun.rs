//! Whether an arrival began no session: the other end's ask, handed
//! to this machine's node.
//!
//! On 9 December 2026 a seat carried itself to a room beside, was
//! answered that its arrival had started there, held, and ended where
//! it left. The arrival's program refused the work it was handed and
//! started no session, so the seat ran nowhere, and the room it left
//! could not know: a start answered as begun may run a session, so
//! its node starts none again on a guess. Only the node of the
//! machine the arrival was asked of can say that no hold there names
//! the session, none of it waits and none was ever present, so the
//! machine it left asks that node over its link
//! ([`super::Frame::Unbegun`]), and this end hands the ask to its own
//! node, which answers from what it holds.

use super::{End, Frame, starts};
use crate::store::Store;
use crate::wire::Unbegun;

/// Why an end refuses the other end's ask after an arrival, each a
/// bit of those it has said in its log while its link stands
/// (`End::unbegun_refused`): nothing proved the other end.
const UNPROVED: u8 = 1;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 2;

/// The ask names a session or a hold past its bound
/// ([`Unbegun::named_within`]).
const NAMED_LONG: u8 = 4;

/// The frame that asks the other end, as its ask numbered `ask`,
/// whether the arrival of `session`, held there as `held` where this
/// machine kept that, began no session there.
pub(super) fn asks(ask: u64, session: String, held: Option<String>) -> Frame {
    Frame::Unbegun { ask, session, held }
}

impl<S: Store> End<S> {
    /// Hands the other end's ask, numbered `ask`, whether the arrival
    /// of `session`, held here as `held` where it says so, began no
    /// session here, to this machine's node, and answers what the
    /// node says.
    ///
    /// It is handed on only where something proved which machine the
    /// other end is ([`Self::proved`]): the key its link came in by,
    /// or this node's own dial of a line of its SSH file. What it
    /// gives: what stands here of a session is said only to a machine
    /// that is the one it says, never to an end that only says a
    /// name. The node judges again who hands it the ask. Nor is one
    /// handed on that names a session or a hold past its bound
    /// ([`Unbegun::named_within`]): the other end chooses both, and
    /// the node says and keeps what it is handed. A refusal is said
    /// in this end's own words and names nothing the asker chose but
    /// its machine, and the log says each reason once while the link
    /// stands, since the other end chooses how often it asks.
    pub(super) fn unbegun(&mut self, ask: u64, session: String, held: Option<String>) {
        let here = &self.here;
        let node = if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} says whether an arrival began no session only over a link \
                     something proved the other end of, which this one isn't"
                )),
            ))
        } else if !Unbegun::named_within(&session, held.as_deref()) {
            Err((
                NAMED_LONG,
                format!(
                    "{here} takes no ask after an arrival that names a session past {} \
                     bytes or a hold past {}",
                    Unbegun::SESSION_MOST,
                    Unbegun::HELD_MOST
                ),
            ))
        } else {
            (self.node.clone()).ok_or_else(|| {
                (
                    NO_NODE,
                    format!("{here} is asked of an arrival over no link"),
                )
            })
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.unbegun_refused & reason == 0 {
                    self.unbegun_refused |= reason;
                    said!(
                        "{} asked whether an arrival began no session here, refused: {why}; \
                         said once a reason while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let answering = self.answering.clone();
        let from = self.other.clone();
        tokio::spawn(async move {
            let reply = starts::unbegun(node, from, session, held).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
