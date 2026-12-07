//! How this machine's take went, asked by the other end of a link.
//!
//! Whoever judges that a build is good for every room reads each
//! room's own word of it ([`crate::take::stood`]), and must be able
//! to from any machine: a room beside this one as readily as the
//! machine that made it. So an end asks its node for whichever
//! machine its link's key proved, and for no other.

use super::{End, starts};
use crate::store::Store;

impl<S: Store> End<S> {
    /// Asks this machine's node how the take of the build it runs
    /// went, for the other end, and answers as the node does. It is
    /// asked only where the link's key proved the other end, whatever
    /// that machine is to this one: the answer holds no session's id
    /// and nothing the other end chose, and changes nothing here. A
    /// refusal is said in this end's log, in its own words.
    pub(super) fn stood(&self, ask: u64) {
        let (here, other) = (&self.here, &self.other);
        let refused = if self.proven {
            (self.node.clone()).ok_or_else(|| format!("{here} says how its take went over no link"))
        } else {
            Err(format!(
                "{here} says how its take went only when asked over a link its key proved, \
                 which this one isn't"
            ))
        };
        let node = match refused {
            Ok(node) => node,
            Err(why) => {
                said!("{other} asked {here} how its take went, refused: {why}");
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let (answering, here) = (self.answering.clone(), here.clone());
        tokio::spawn(async move {
            let reply = starts::stood(node, here).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
