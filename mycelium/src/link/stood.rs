//! How this machine's take went, asked by the other end of a link.
//!
//! Whoever judges that a build is good for every machine reads each
//! machine's own word of it ([`crate::take::stood`]), and must be able to
//! from any machine: a machine beside this one as readily as the machine
//! that made it. So an end asks its node for whichever machine its link
//! proved, by the key it came in by or by this node's own dial of that
//! machine, and for no other: of two machines only one dials, so the key
//! alone would have the machine that dialled answer the other nothing. And
//! it asks for a machine this node dialled by a provider's program, which
//! proves no name: a machine so made is reached by that program alone, so
//! its maker would answer it nothing ([`End::answers_a_take_to`]).
//!
//! Asking the other way is narrower, so of two rooms only the one
//! the other dialled asks it, and the machine that keeps the rooms
//! asks each: whoever judges a build from a room hears the rooms
//! that dialled it, and asks the rest from the machine that reaches
//! them by its provider's program (council 000164, F24).
//!
//! What an end answers is read at the asking node as its machine's
//! own word, and whoever judges a build rests on it. So an end asks
//! only where something held that machine to its name before it
//! said one ([`End::takes_no_word_because`]). A dial that pins the
//! first name said over it holds a far end to its own first word and
//! no more (council 000158, 7 December 2026), so over a line of the
//! SSH file, over a program's dial of a place that isn't the name
//! said, over this node's own `--ssh` and over a link the other
//! machine dialled that no key proved, the ask never crosses. Nor
//! over a link let in by a key pinned from a way passed on, which
//! holds its far end to the word of whichever machine passed it.
//!
//! Each ask handed on holds a thread and a connection at the node's
//! socket until the node answers, so an end hands on [`AT_ONCE`] and
//! refuses one past them, to be asked again. A refusal is said in
//! the log once a link, since whoever judges a build asks often.

use std::path::PathBuf;
use std::sync::Arc;

use super::membership::Pinned;
use super::{Dialled, End, Housed};
use crate::client::Client;
use crate::store::Store;
use crate::wire::{Reply, Request, TakeStood};

/// How many asks of how this machine's take went an end has with its
/// node at once: whoever judges a build asks one at a time, and a
/// second leaves room for another program on the same machine, or
/// for the node at the far end, which asks one each time its own
/// machine's addresses move ([`super::moved`]). One refused for
/// want of room is answered, which is all that node asks for.
pub(super) const AT_ONCE: usize = 2;

/// Asks this machine's node at `node` how the take of the build
/// `here` runs went, for the other end of a link, and answers as it
/// does.
async fn stood_here(node: PathBuf, here: String) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        Client::connect(&node)?.ask(&Request::Stood(TakeStood { machine: here }))
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!("its node couldn't be asked: {error}")),
        Err(error) => Err(format!("the ask of its node stopped: {error}")),
    }
}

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

/// What `here`'s end of a link says as it opens, where the key that
/// let `other` in was pinned to that name from a way passed on to
/// `here` ([`super::membership::FromAWay`]): that it asks `other`
/// nothing of how its take went, and why.
pub(super) fn pinned_from_a_way(here: &str, other: &str) -> String {
    format!(
        "{other}'s link here came in by a key pinned to that name from a way passed on to \
         {here}, which is the word of whichever machine passed it on: {other} is asked \
         nothing of how its take went over it"
    )
}

impl<S: Store> End<S> {
    /// Why this end asks the other nothing of how its take went,
    /// where it doesn't: what that end answers is read as its
    /// machine's own word, under the name it says. So it is asked
    /// only where something held it to that name before it said one:
    ///
    /// - the key its link came in by, pinned to that name by a hand
    ///   ([`End::proven`]), never from a way passed on to this
    ///   machine ([`End::pinned`]): a way is the word of
    ///   whichever machine passed it on, so a sibling could pin a key
    ///   of its own to a name no machine holds and answer under it
    ///   (council 000164);
    /// - the place this node's own dial by a provider's program
    ///   went to, where that place is the name ([`Dialled::Placed`]):
    ///   whoever told this node of the place wrote the name, and the
    ///   provider carried the link to it;
    /// - the name this node's file of SSH links gives the machine a
    ///   line of it reaches, where the far end of its dial of that
    ///   line said that name ([`Dialled::Named`]): whoever wrote the
    ///   line wrote the name, and SSH carried the link to the host
    ///   key told beside it.
    ///
    /// A line its file names nothing for and a program pin the first
    /// name said over them and nothing before it, a line afresh at
    /// each start of its node, so neither holds a far end to more
    /// than its own hello. Nor does a way kept under the name at the
    /// address a line dialled: it may be the far end's own word,
    /// kept before anything held that end to the name (council
    /// 000162, 7 December 2026).
    pub(super) fn takes_no_word_because(&self) -> Option<String> {
        let (here, other) = (&self.here, &self.other);
        let from_a_way = self.pinned == Pinned::FromAWay;
        if self.proven && !from_a_way {
            return None;
        }
        let lacking = if from_a_way {
            format!(
                "the key that let {other}'s link in was pinned to that name from a way passed \
                 on to {here}, which is the word of whichever machine passed it on"
            )
        } else if self.housed == Housed::ApartFromItsNode {
            format!("{other} dialled {here}, and no key pinned to that name let its link in")
        } else {
            match self.dialled {
                Dialled::Placed | Dialled::Named => return None,
                Dialled::Program => format!(
                    "{here}'s node dials it by a provider's program, at a place that isn't \
                     named {other}"
                ),
                Dialled::Line => format!(
                    "{here}'s node dials it by a line of its SSH file, which pins the first \
                     name said over it and nothing before it"
                ),
                Dialled::Unpinned if self.unheld.is_some() => format!(
                    "{here}'s node dials it by a line of its SSH file, and the ways it keeps \
                     speak against that name at the address dialled"
                ),
                Dialled::Unpinned | Dialled::Word => {
                    format!("{here}'s node dials it by a way that pins no name")
                }
            }
        };
        Some(format!(
            "{here} takes {other}'s word of how its take went only where something held its \
             link to {other}'s name before {other} said it: {lacking}"
        ))
    }

    /// Whether the other end is answered how this machine's take
    /// went: its link proved it ([`End::proved`]), or this node
    /// dialled it by a provider's program ([`Dialled::Program`],
    /// [`Dialled::Placed`]). That dial proves no name, and is this
    /// node's own, at a place this node was told: what is answered
    /// names no session, so the most a wrong machine there learns
    /// is how this one's take went. A line's far end that the ways
    /// kept speak against is neither ([`Dialled::Unpinned`]), and an
    /// end that dialled this machine is answered only by its key.
    const fn answers_a_take_to(&self) -> bool {
        self.proved() || matches!(self.dialled, Dialled::Program | Dialled::Placed)
    }

    /// Asks this machine's node how the take of the build it runs
    /// went, for the other end, and answers as the node does. It is
    /// asked only where the link proved the other end or this node's
    /// program dialled it ([`End::answers_a_take_to`]), whatever that
    /// machine is to this one: the answer holds no session's id and
    /// nothing the other end chose, and changes nothing here. One
    /// past [`AT_ONCE`] that wait on the node is refused. The first
    /// refusal over a link is said in this end's log, in its own
    /// words, and none after it.
    pub(super) fn stood(&mut self, ask: u64) {
        let (here, other) = (&self.here, &self.other);
        let handed = if self.answers_a_take_to() {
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
            Err(self.unproved(format!(
                "{here} says how its take went only to a machine its link proved, by its key \
                 or by {here}'s own dial of it, which this one didn't"
            )))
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
            let reply = stood_here(node, here).await;
            // Its turn is another ask's once the node has answered.
            drop(turn);
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
