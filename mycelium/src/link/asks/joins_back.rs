//! A window joined back: the ask a machine's node makes of the
//! machine that dialled their link, and that ask as the dialler's
//! end hands it to its own node.
//!
//! A machine whose link another machine dialled has no dial of that
//! machine, so a window there joins nothing the dialler holds or
//! reaches: the words its node gives name a way nobody opened. Only
//! the dialler can open a second stream over the link's way, as it
//! does a bulk stream. So the window waits at a socket of its own
//! under a token ([`crate::hold::back`]), its node asks the dialler
//! over the link ([`Frame::JoinBack`]), and the dialler's end hands
//! the ask to its node ([`crate::wire::Request::JoinBack`], with the
//! window's machine said), which starts the stream as a process of
//! its own. No byte of the terminal rides the link: a node's one
//! thread stalls too long for a keystroke's pace.
//!
//! Only an end that dialled this link hands the ask on, and only
//! where more than the name it dialled proved which machine the
//! other end is: the stream
//! it starts runs a command on that machine by its link key, and
//! types into a session what a window there types.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::link::dialled::Dialled;
use crate::link::starts::{ANSWERED_WITHIN, Asked, Asks, Unsent, waited};
use crate::link::{End, Frame};
use crate::store::Store;
use crate::wire::{self, Reply, Request};

/// What one end asks the other, which dialled their link: to join
/// back the window that waits on its machine by `token` to the
/// session held as `held` on `machine`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinBack {
    /// Which ask, so its answer finds it.
    pub ask: u64,
    /// The machine that holds the session, by its name.
    pub machine: String,
    /// The id its holder keeps it by there.
    pub held: String,
    /// The token the window waits by.
    pub token: String,
}

/// Why an end refuses the other end's ask to join a window back, a
/// bit of those it has said in its log while its link stands, kept
/// beside those of an ask what sessions use, whose bits are below
/// it: any of them, since each is of the link and none of the ask.
const REFUSED: u8 = 64;

/// The frame that asks the other end, as its ask numbered `ask`, to
/// join back the window `join` names.
pub(in crate::link) fn asks(ask: u64, join: wire::JoinBack) -> Frame {
    Frame::JoinBack(JoinBack {
        ask,
        machine: join.machine,
        held: join.held,
        token: join.token,
    })
}

/// Hands the other end's ask to join a window back to this
/// machine's node at `node`, and answers what the node says. A node
/// that couldn't be reached, or went before it answered, is said
/// so: neither joins a window.
async fn handed(here: String, node: PathBuf, join: wire::JoinBack) -> Reply {
    let asked =
        tokio::task::spawn_blocking(move || Client::connect(&node)?.ask(&Request::JoinBack(join)))
            .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "{here}'s node couldn't be asked, or went before it answered, so no window is \
             joined back: {error}"
        )),
        Err(error) => Err(format!(
            "{here}'s ask of its node stopped, so no window is joined back: {error}"
        )),
    }
}

impl Asks {
    /// Asks `machine`, through the link that reaches it now, to join
    /// back the window `join` names ([`Frame::JoinBack`]), waiting
    /// [`ANSWERED_WITHIN`] for its answer:
    /// [`crate::wire::Response::JoiningBack`] once its node started
    /// the stream, or why it starts none. It dials no machine and
    /// waits for no link, and is asked once, of no second link: a
    /// window that isn't joined is opened again by its person.
    ///
    /// # Errors
    ///
    /// Where no link reaches `machine` now, or the one that did let
    /// the ask go unanswered.
    pub async fn join_back(&self, machine: &str, join: wire::JoinBack) -> Result<Reply, Unsent> {
        // Said so no way takes a rest of it until this is answered.
        let _asked = self.at_rest().asked_of(machine);
        let (_, answered) = self.put(machine, Asked::JoinBack(join), Some(ANSWERED_WITHIN))?;
        let answered = waited(machine, Some(ANSWERED_WITHIN), answered).await?;
        answered.ok_or_else(|| Unsent {
            why: format!("the link to {machine} dropped before it answered"),
            sent: true,
        })
    }
}

impl<S: Store> End<S> {
    /// Takes `frame`, an ask of what is this machine's own to say or
    /// do: which sessions run here ([`Self::sessions_here`]) or a
    /// window to join back ([`Self::join_back`]).
    pub(in crate::link) fn of_its_own(&mut self, frame: Frame) {
        match frame {
            Frame::Sessions { ask } => self.sessions_here(ask),
            Frame::JoinBack(join) => self.join_back(join),
            _ => {}
        }
    }

    /// Hands the other end's ask to join back a window that waits on
    /// its machine to this machine's node, with that machine said as
    /// the window's, and answers what the node says.
    ///
    /// It is handed on for no worker, which is lent and told what
    /// joins no session but its own. And it is handed on only by an
    /// end that dialled this link, where something proved which
    /// machine the other end is
    /// ([`Self::proved`]): the node starts a stream to that machine
    /// by the way it dials it, so an end the other machine dialled
    /// has none to start, and a name nothing proved may be any
    /// machine's. The name this node dialled is not proof enough
    /// where it is all there is ([`Self::by_the_word_alone`]): it
    /// pins no key, a run over it is a fenced agent's at the least,
    /// and the stream types into a session as the person does. Nor
    /// is one handed on whose words are shaped as
    /// other than a machine's name, a hold's id and a window's token
    /// ([`wire::JoinBack::shaped`]): each is a word of a command the
    /// stream runs. A refusal is said in this end's own words and
    /// names nothing the asker chose but its machine, and the log
    /// says the first while the link stands, since the other end
    /// chooses how often it asks.
    fn join_back(&mut self, join: JoinBack) {
        let JoinBack {
            ask,
            machine,
            held,
            token,
        } = join;
        let join = wire::JoinBack {
            machine,
            held,
            token,
            from: Some(self.other.clone()),
        };
        let here = &self.here;
        let node = if self.hears_a_worker() {
            Err(format!(
                "{here} joins no window back for a worker, which is lent and opens no session's \
                 window: open it from a machine of the person's own"
            ))
        } else if matches!(self.dialled, Dialled::Unpinned) {
            Err(format!(
                "{here} joins a window back only over a link it dialled itself by a way that \
                 keeps the name of the machine it reaches, which this one isn't"
            ))
        } else if !self.proved() {
            Err(self.unproved(format!(
                "{here} joins a window back only over a link whose far end is proved, and \
                 this one's isn't"
            )))
        } else if self.by_the_word_alone() {
            Err(format!(
                "{here} joins a window back only over a link a line of its SSH file proved \
                 the other end of, and the name it dialled is all that proved this one; \
                 join it by the words `mycelium sessions` gives"
            ))
        } else if !join.shaped() {
            Err(format!(
                "{here} joins a window back only by a machine's name, a hold's id and a \
                 window's token, and was given words shaped as none of them"
            ))
        } else {
            (self.node.clone())
                .ok_or_else(|| format!("{here} runs beside no node to join a window back"))
        };
        let node = match node {
            Ok(node) => node,
            Err(why) => {
                if self.said_refused.stands & REFUSED == 0 {
                    self.said_refused.stands |= REFUSED;
                    said!(
                        "{} asked to have a window joined back, refused: {why}; said once \
                         while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let (answering, here) = (self.answering.clone(), self.here.clone());
        tokio::spawn(async move {
            let reply = handed(here, node, join).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
