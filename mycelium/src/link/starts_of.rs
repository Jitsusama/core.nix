//! A room's starts the machine that made it asks stopped, resumed or
//! listed: the other end's ask, handed to this machine's node.
//!
//! The person stops agents starting sessions at the node of the
//! machine they work at, and a room's node took that word from no
//! one ([`crate::starts_of`]). So that machine asks over its link
//! ([`super::Frame::StartsOf`]), and this end hands the ask to its
//! own node only where the three that hold a stop's record hold too
//! ([`End::stops`]): the link's key proved the other end, a hand
//! pinned that key, and this machine's record names that machine as
//! the one that made it.

use super::membership::Pinned;
use super::{End, Refused, starts};
use crate::starts_of::{Answered, Ended, word};
use crate::store::Store;
use crate::wire::{Response, StartsAct};

impl<S: Store> End<S> {
    /// Takes `frame`, what only the machine that made this one asks
    /// of it: a stop's record to keep or drop ([`Self::stops`]) or
    /// its starts to stop, resume or list ([`Self::starts_of`]).
    pub(super) fn of_its_maker(&self, frame: super::Frame) {
        match frame {
            super::Frame::Stops { ask, act } => self.stops(ask, act),
            super::Frame::StartsOf { ask, act } => self.starts_of(ask, act),
            _ => {}
        }
    }

    /// Refuses the ask of this machine's starts an end weighed as a
    /// worker made as `ask`, a room beside this one among them, as
    /// all else such an end asks is refused, and says so in this
    /// end's log: the node is asked nothing, so no other log holds
    /// that a room tried to stop or resume starts here. It is
    /// answered as every asker this machine doesn't take for its
    /// maker is ([`Ended::NotItsMaker`]).
    pub(super) fn starts_of_refused(&self, ask: u64, act: StartsAct) -> Refused {
        let why = self.does_nothing("stops, resumes and lists no agents' starts for");
        let (here, other) = (&self.here, &self.other);
        said!("{other} asked {here} to {}, refused: {why}", asks(act));
        Refused::Answered(Box::new(super::Frame::Started {
            ask,
            reply: Ok(self.starts_not_its_makers(why)),
        }))
    }

    /// The answer that this machine doesn't take the other end's
    /// word as that of the machine that made it, for `why`.
    fn starts_not_its_makers(&self, why: String) -> Response {
        Response::StartsOf(Answered {
            machine: self.here.clone(),
            ended: Ended::NotItsMaker { why },
        })
    }

    /// Hands the other end's ask that this machine's starts be
    /// stopped, resumed or listed, as `act` says, to this machine's
    /// node, and answers how that ended. It is handed on only where
    /// the link's key proved the other end and this machine's record
    /// names that machine as the one that made it
    /// ([`Self::vouches_for_its_maker`]): a room beside this one, a
    /// key proved or not, stops and resumes no starts here and is
    /// told of none, nor is an end that only says which machine it
    /// is, nor one whose key a way passed on to this machine pinned.
    /// What it gives: a resume lifts the person's stop, and a list
    /// names the folders of the sessions begun here, and only the
    /// machine the person works at, proved, has either. The node
    /// judges again who hands it the word. Each refusal is said in
    /// this end's own words and answered as [`Ended::NotItsMaker`].
    pub(super) fn starts_of(&self, ask: u64, act: StartsAct) {
        let word = asks(act);
        let (here, other) = (&self.here, &self.other);
        let does = format!("{here} stops, resumes and lists agents' starts for another machine");
        let unvouched = if !self.proven {
            Some(format!(
                "{does} only when asked over a link its key proved, which this one isn't"
            ))
        } else if self.pinned == Pinned::FromAWay {
            Some(format!(
                "{does} only at the word of the machine that made it, over a key a hand \
                 pinned to that machine's name: the key that let {other}'s link in was \
                 pinned from a way passed on to {here}, which is the word of whichever \
                 machine passed it on"
            ))
        } else if !self.vouches_for_its_maker() {
            Some(format!(
                "{does} only at the word of the machine that made it, which its record \
                 doesn't name {other} as"
            ))
        } else {
            None
        };
        let handed = match (unvouched, self.node.clone()) {
            (None, Some(node)) => Ok(node),
            (Some(why), _) => Err((why.clone(), Ok(self.starts_not_its_makers(why)))),
            (None, None) => {
                let why = format!("{here} is asked of its starts over no link");
                Err((why.clone(), Err(why)))
            }
        };
        let node = match handed {
            Ok(node) => node,
            Err((why, reply)) => {
                said!("{other} asked {here} to {word}, refused: {why}");
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, reply));
                return;
            }
        };
        said!("{other} asked {here} to {word}");
        let answering = self.answering.clone();
        let (here, from) = (here.clone(), other.clone());
        tokio::spawn(async move {
            let reply = starts::starts_of(node, here, from, act).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}

/// What `act` asks of this machine's starts, as this end's log says
/// it.
fn asks(act: StartsAct) -> String {
    format!("{} agents' starts", word(act))
}
