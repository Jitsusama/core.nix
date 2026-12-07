//! How this machine's take went, asked by the other end of a link.
//!
//! Whoever judges that a build is good for every room reads each
//! room's own word of it ([`crate::take::stood`]), and must be able
//! to from any machine: a room beside this one as readily as the
//! machine that made it. So an end asks its node for whichever
//! machine its link proved, by the key it came in by or by this
//! node's own dial of that machine, and for no other: of two rooms
//! only one dials, so the key alone would have the room that dialled
//! answer the other nothing.
//!
//! Each ask handed on holds a thread and a connection at the node's
//! socket until the node answers, so an end hands on [`AT_ONCE`] and
//! refuses one past them, to be asked again. A refusal is said in
//! the log once a link, since whoever judges a build asks often.

use std::sync::Arc;

use super::{End, starts};
use crate::store::Store;

/// How many asks of how this machine's take went an end has with its
/// node at once: whoever judges a build asks one at a time, and a
/// second leaves room for another program on the same machine.
pub(super) const AT_ONCE: usize = 2;

/// What an end keeps of the asks of how its machine's take went.
pub(super) struct Turns {
    /// The turns of the asks it has with its node at once.
    at_once: Arc<tokio::sync::Semaphore>,
    /// Whether its log has said that it refused one.
    refused: bool,
}

impl Default for Turns {
    fn default() -> Self {
        Self {
            at_once: Arc::new(tokio::sync::Semaphore::new(AT_ONCE)),
            refused: false,
        }
    }
}

impl<S: Store> End<S> {
    /// Asks this machine's node how the take of the build it runs
    /// went, for the other end, and answers as the node does. It is
    /// asked only where the link proved the other end
    /// ([`End::proved`]), whatever that machine is to this one: the
    /// answer holds no session's id and nothing the other end chose,
    /// and changes nothing here. One past [`AT_ONCE`] that wait on the
    /// node is refused. The first refusal over a link is said in this
    /// end's log, in its own words, and none after it.
    pub(super) fn stood(&mut self, ask: u64) {
        let (here, other) = (&self.here, &self.other);
        let handed = if self.proved() {
            let turn = Arc::clone(&self.stood.at_once).try_acquire_owned();
            match (self.node.clone(), turn) {
                (None, _) => Err(format!("{here} says how its take went over no link")),
                (Some(_), Err(_)) => Err(format!(
                    "{AT_ONCE} asks by {other} of how {here}'s take went wait on its node \
                     already, as many as this end hands on at once: ask again once one is \
                     answered"
                )),
                (Some(node), Ok(turn)) => Ok((node, turn)),
            }
        } else {
            Err(format!(
                "{here} says how its take went only to a machine its link proved, by its key \
                 or by {here}'s own dial of it, which this one didn't"
            ))
        };
        let (node, turn) = match handed {
            Ok(handed) => handed,
            Err(why) => {
                if !std::mem::replace(&mut self.stood.refused, true) {
                    said!(
                        "{other} asked {here} how its take went, refused: {why}; said once a link"
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let (answering, here) = (self.answering.clone(), here.clone());
        tokio::spawn(async move {
            let reply = starts::stood(node, here).await;
            // Its turn is another ask's once the node has answered.
            drop(turn);
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
