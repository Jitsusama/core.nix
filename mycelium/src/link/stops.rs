//! A stop's record the machine that made this one has kept here, or
//! dropped: the other end's ask, handed to this machine's node.
//!
//! A person stops their agents by a word, and each session reads the
//! records of those stops from a folder on its own machine
//! ([`crate::stop_kept`]). A room's folder is its node's account's to
//! write and no session's, and the machine the person works at had no
//! road into it. So that machine asks over its link
//! ([`super::Frame::Stops`]), and this end hands the ask to its own
//! node only where the brake's three hold too ([`End::stays`]): the
//! link's key proved the other end, a hand pinned that key, and this
//! machine's record names that machine as the one that made it.

use super::membership::Pinned;
use super::{End, Refused, starts};
use crate::stop_kept::{Act, Answered, Ended};
use crate::store::Store;
use crate::wire::Response;

impl<S: Store> End<S> {
    /// Refuses the stop's record an end weighed as a worker asked
    /// kept or dropped as `ask`, a room beside this one among them,
    /// as all else such an end asks is refused, and says so in this
    /// end's log: the node is asked nothing, so no other log holds
    /// that a room tried to keep or drop a stop here. The id is said
    /// only where it is one a file is named by. It is answered as
    /// every asker this machine doesn't take for its maker is
    /// ([`Ended::NotItsMaker`]).
    pub(super) fn stop_refused(&self, ask: u64, act: &Act) -> Refused {
        let why = self.does_nothing("keeps and drops no stop's record for");
        let (here, other) = (&self.here, &self.other);
        said!("{other} asked {here} to {}, refused: {why}", word(act));
        Refused::Answered(Box::new(super::Frame::Started {
            ask,
            reply: Ok(self.not_its_maker(why)),
        }))
    }

    /// The answer that this machine doesn't take the other end's word
    /// as that of the machine that made it, for `why`: told apart
    /// from every other refusal, since a machine that keeps no maker
    /// may be the person's own, where their own command keeps a stop,
    /// and whoever asked goes on by that road.
    fn not_its_maker(&self, why: String) -> Response {
        Response::Stops(Answered {
            machine: self.here.clone(),
            ended: Ended::NotItsMaker { why },
        })
    }

    /// Hands the other end's ask that a stop's record be kept in this
    /// machine's stops folder, or dropped from it, as `act` says, to
    /// this machine's node, and answers how that ended. It is handed
    /// on only where the link's key proved the other end and this
    /// machine's record names that machine as the one that made it
    /// ([`Self::vouches_for_its_maker`]): a room beside this one, a
    /// key proved or not, keeps no stop here and drops none, nor does
    /// an end that only says which machine it is, nor one whose key a
    /// way passed on to this machine pinned, whatever name it is
    /// under. What it gives: a stop holds a room's sessions and a
    /// drop frees them, and only the machine the person works at,
    /// proved, has either done. The node judges again who hands it
    /// the word. Each refusal is said in this end's own words, names
    /// nothing the asker chose but its machine, and is answered as
    /// [`Ended::NotItsMaker`].
    pub(super) fn stops(&self, ask: u64, act: Act) {
        let word = word(&act);
        let (here, other) = (&self.here, &self.other);
        let unvouched = if !self.proven {
            Some(format!(
                "{here} keeps and drops a stop's record only when asked over a link its key \
                 proved, which this one isn't"
            ))
        } else if self.pinned == Pinned::FromAWay {
            Some(format!(
                "{here} keeps and drops a stop's record only at the word of the machine \
                 that made it, over a key a hand pinned to that machine's name: the key \
                 that let {other}'s link in was pinned from a way passed on to {here}, \
                 which is the word of whichever machine passed it on"
            ))
        } else if !self.vouches_for_its_maker() {
            Some(format!(
                "{here} keeps and drops a stop's record only at the word of the machine \
                 that made it, which its record doesn't name {other} as"
            ))
        } else {
            None
        };
        let handed = match (unvouched, self.node.clone()) {
            (None, Some(node)) => Ok(node),
            (Some(why), _) => Err((why.clone(), Ok(self.not_its_maker(why)))),
            (None, None) => {
                let why = format!("{here} is asked of a stop's record over no link");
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
            let reply = starts::stops(node, here, from, act).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}

/// What `act` asks of a record, as this end's log says it: its id
/// only where it is one a file is named by, since it is the other
/// end's word.
fn word(act: &Act) -> String {
    let does = match act {
        Act::Keep(_) => "keep a stop's record",
        Act::Drop(_) => "drop a stop's record",
    };
    if crate::stop_kept::is_an_id(act.id()) {
        format!("{does}, {}", act.id())
    } else {
        format!("{does}, of an id that names no file")
    }
}
