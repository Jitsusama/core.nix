//! A brake the machine that made this one lays: the other end's ask
//! that this machine stay on the build it runs, or stop staying.
//!
//! A room takes a build a room beside it passes on unless a mark
//! beside its link says it stays ([`crate::take::passed::STAYS`]).
//! That mark was laid by the room's own account alone, by hand. On 7
//! December 2026 a build went onward to rooms whose seats had said no
//! to a restart, and nothing short of a login to each could have held
//! them. So the machine that made a room lays the mark over its link,
//! and lifts it the same way.

use super::membership::Pinned;
use super::{End, Frame, Refused, starts};
use crate::store::Store;

impl<S: Store> End<S> {
    /// Answers what the other end asks in `frame` of the build this
    /// machine runs: how its take went ([`Self::stood`]), or that it
    /// stay on it or stop staying ([`Self::stays`]). Any other frame
    /// asks neither.
    pub(super) fn of_its_build(&mut self, frame: &Frame) {
        match *frame {
            Frame::Stood { ask } => self.stood(ask),
            Frame::Stays { ask, lift } => self.stays(ask, lift),
            _ => {}
        }
    }

    /// Refuses the brake an end weighed as a worker asked as `ask`,
    /// a machine beside this one among them, as all else such an end asks
    /// is refused, and says so in this end's log as each brake refused is:
    /// the node is asked nothing, so no other log holds that a machine
    /// tried to lay or lift this one's mark.
    pub(super) fn brake_refused(&self, ask: u64, lift: bool) -> Refused {
        let why = self.does_nothing("lays and lifts no mark for");
        let (here, other) = (&self.here, &self.other);
        said!("{other} asked {here} to {}, refused: {why}", word(lift));
        Refused::Answered(Box::new(Frame::Started {
            ask,
            reply: Err(why),
        }))
    }

    /// Hands the other end's ask that this machine's mark be laid, or
    /// lifted where `lift` says so, to this machine's node, and
    /// answers what stands after. It is handed on only where the
    /// link's key proved the other end and this machine's record
    /// names that machine as the one that made it
    /// ([`Self::vouches_for_its_maker`]): a machine beside this one, a key
    /// proved or not, lays no mark here, nor does an end that only says
    /// which machine it is, nor one whose key a way passed on to this
    /// machine pinned, whatever name it is under. The node judges again who
    /// hands it the word. Each refusal is said in this end's own words and
    /// names nothing the asker chose but its machine.
    pub(super) fn stays(&self, ask: u64, lift: bool) {
        let word = word(lift);
        let (here, other) = (&self.here, &self.other);
        let refused = if !self.proven {
            Err(format!(
                "{here} lays and lifts its mark only when asked over a link its key proved, \
                 which this one isn't"
            ))
        } else if self.pinned == Pinned::FromAWay {
            Err(format!(
                "{here} lays and lifts its mark only at the word of the machine that made \
                 it, over a key a hand pinned to that machine's name: the key that let \
                 {other}'s link in was pinned from a way passed on to {here}, which is the \
                 word of whichever machine passed it on"
            ))
        } else if !self.vouches_for_its_maker() {
            Err(format!(
                "{here} lays and lifts its mark only at the word of the machine that made \
                 it, which its record doesn't name {other} as"
            ))
        } else {
            (self.node.clone()).ok_or_else(|| format!("{here} is asked of its mark over no link"))
        };
        let node = match refused {
            Ok(node) => node,
            Err(why) => {
                said!("{other} asked {here} to {word}, refused: {why}");
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        said!("{other} asked {here} to {word}");
        let answering = self.answering.clone();
        let (here, from) = (here.clone(), other.clone());
        tokio::spawn(async move {
            let reply = starts::stays(node, here, from, lift).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}

/// What a brake asks of a mark, as this end's log says it.
const fn word(lift: bool) -> &'static str {
    if lift {
        "lift its mark"
    } else {
        "lay its mark"
    }
}
