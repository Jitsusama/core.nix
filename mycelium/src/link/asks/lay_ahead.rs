//! A pass ahead asked laid over a link, both halves: the asking of
//! the machine a session will land on, and the other end's ask
//! handed to this machine's node.
//!
//! A session's scratch is sent ahead of its carry to the machine it
//! will land on, in passes, while the session runs. The parts
//! of a pass lie there until something lays them, and no session of
//! that id runs there yet, so only that machine's node can run what
//! lays them. The node of the machine the session runs on asks it
//! over their link ([`Frame::LayAhead`]), and this end hands the ask
//! to its own node, which judges for itself who hands it and whether
//! the session has arrived. The same frame, saying `drop`, asks that
//! a landing no carry will follow be taken away; and saying `bind`,
//! that the machine asked come to hold the session's hypha on the
//! asking machine's word, so the ahead file that names a pass's
//! parts crosses to it before the parts do. A hold came after the
//! frame, so an end says in its hello that it reads one
//! ([`CANNOT_BIND`]): one that doesn't would lay.
//!
//! Laying takes seconds to minutes, so the ask is waited on with no
//! bound of its own: it is answered when the run there ends, and a
//! link that falls ends the wait.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::declared::Kind;
use crate::link::starts::{Asked, Asks, Unsent};
use crate::link::{End, Frame};
use crate::store::Store;
use crate::wire::{LayAheadAsked, Reply, Request};

/// What marks, in [`super::older::cannot_carry`], an end that never
/// said it hands the ask on: its asker is told in words of this
/// ask's own ([`from_before`]).
pub(in crate::link) const CANNOT: &str = "lay a pass ahead as asked";

/// What marks there an end that says it lays a pass and never said
/// it reads a hold, which it would take for an ask to lay
/// ([`held_from_before`]).
pub(in crate::link) const CANNOT_BIND: &str = "hold a hypha for a pass ahead as asked";

/// Why an end refuses the other end's ask to lay a pass ahead, each
/// a bit of those it has said in its log while its link stands
/// (`End::said_refused`): nothing proved the other end.
const UNPROVED: u8 = 1;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 2;

/// The ask names no hypha or session, or one past its bound or by no
/// folder's name ([`LayAheadAsked::named_within`]).
const NAMED_LONG: u8 = 4;

/// What a link says to ask that the other end's node lay the pass
/// ahead of `session`'s scratch whose parts lie there, or with
/// `drop` take that landing away ([`Frame::LayAhead`]). It says no
/// machine: the end that hears it names the one its link proved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayAhead {
    /// Which ask, so its answer finds it.
    pub ask: u64,
    /// The hypha whose scratch the pass is of.
    pub quest: String,
    /// The session the pass is sent ahead of.
    pub session: String,
    /// The fence that session runs in where it runs.
    pub fence: Kind,
    /// Whether the landing is dropped, and no pass laid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drop: bool,
    /// Whether the hypha is only held for a pass, and none laid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bind: bool,
}

/// The frame that asks the other end, as its ask numbered `ask`,
/// what `asked` says, whatever machine that names as asking.
pub(in crate::link) fn asks(ask: u64, asked: LayAheadAsked) -> Frame {
    let LayAheadAsked {
        quest,
        session,
        fence,
        drop,
        bind,
        from: _,
    } = asked;
    Frame::LayAhead(LayAhead {
        ask,
        quest,
        session,
        fence,
        drop,
        bind,
    })
}

/// What the asker of a pass laid ahead is told where the end of the
/// link reaching `other` never said it hands one on: its hello is
/// from before the ask, and it was asked nothing.
pub(in crate::link) fn from_before(other: &str) -> String {
    format!(
        "{other} runs a node from before this ask, so it was asked nothing and laid no pass; \
         send nothing ahead and carry without a pass"
    )
}

/// What the asker of a hold for a pass ahead is told where the end
/// of the link reaching `other` lays a pass and never said it reads
/// a hold: it was asked nothing, since it would have laid.
pub(in crate::link) fn held_from_before(other: &str) -> String {
    format!(
        "{other} runs a node from before a hypha could be held for a pass ahead, so it was \
         asked nothing and holds none; carry the session with no pass"
    )
}

/// What that asker is told where the link here that reaches
/// `machine` never said it carries a hold: it would have read the
/// node's line as an ask to lay, and it was handed nothing.
pub(in crate::link) fn link_held_from_before(machine: &str) -> String {
    format!(
        "{machine}'s link here is from before a hypha could be held for a pass ahead, so \
         {machine} was asked nothing and holds none; carry the session with no pass"
    )
}

/// What the asker of a pass laid ahead is told where the link here
/// that reaches `machine` never said it carries one: it was started
/// before the ask, and it was handed nothing.
pub(in crate::link) fn link_from_before(machine: &str) -> String {
    format!(
        "{machine}'s link here is from before this ask, so {machine} was asked nothing and \
         laid no pass; send nothing ahead and carry without a pass"
    )
}

/// Hands the ask of the machine `asked` names as asking, that a pass
/// ahead be laid on `here` or a landing dropped, to this machine's
/// node at `node`, which judges for itself who hands it and answers
/// what came of it once its run ends. A node that couldn't be
/// reached, or went before it answered, is said so: whether a pass
/// was laid by then isn't known, and it may be asked again, since a
/// pass that stands is answered as standing. Each ask holds one
/// thread of the runtime's blocking pool until its node answers,
/// which is the run's whole length and outlasts a link that fell:
/// as many asks wait at once as that pool has threads, tokio's 512
/// where the runtime sets none, and one past them waits its turn
/// for a thread.
async fn handed(node: PathBuf, here: String, asked: LayAheadAsked) -> Reply {
    let asking = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node)?;
        client.ask(&Request::LayAheadAsked(asked))
    })
    .await;
    match asking {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "{here}'s node couldn't be asked, or went before it answered, so whether a pass \
             was laid isn't known: {error}; ask again"
        )),
        Err(error) => Err(format!(
            "{here}'s ask of its node stopped, so whether a pass was laid isn't known: \
             {error}; ask again"
        )),
    }
}

impl<S: Store> End<S> {
    /// Hands the other end's ask of this machine's node on: one to
    /// settle a carry ([`Self::settle`]) or one to lay a pass ahead
    /// ([`Self::lay_ahead`]). Any other frame is none of these, and
    /// is passed over.
    pub(in crate::link) fn settle_or_lay(&mut self, asked: Frame) {
        match asked {
            Frame::Settle { ask, session, tree } => self.settle(ask, session, tree),
            Frame::LayAhead(asked) => self.lay_ahead(asked),
            _ => {}
        }
    }

    /// Hands the other end's ask, that the pass ahead of a session's
    /// scratch whose parts lie here be laid, or its landing here
    /// dropped, to this machine's node, and answers what the node
    /// says once its run ends.
    ///
    /// It is handed on only where something proved which machine the
    /// other end is ([`Self::proved`]): the key its link came in by,
    /// or this node's own dial of a line of its SSH file. What it
    /// gives: a program is run here only for a machine that is the
    /// one it says, never for an end that only says a name. The node
    /// judges again who hands it the ask, and that the session
    /// hasn't arrived. Nor is one handed on that names no hypha or
    /// session, or one past its bound or by no folder's name
    /// ([`LayAheadAsked::named_within`]): the other end chooses both,
    /// and the node hands a program what it is handed. A refusal is
    /// said in this end's own words and names nothing the asker
    /// chose but its machine, and the log says each reason once
    /// while the link stands, since the other end chooses how often
    /// it asks.
    fn lay_ahead(&mut self, asked: LayAhead) {
        let here = &self.here;
        let node = if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} lays a pass ahead as asked only over a link something proved the \
                     other end of, which this one isn't"
                )),
            ))
        } else if !LayAheadAsked::named_within(&asked.quest, &asked.session) {
            Err((
                NAMED_LONG,
                format!(
                    "{here} takes no ask to lay a pass ahead that names no hypha or session, \
                     or one past {} bytes or by a word a folder can't be named by: name both, \
                     each a folder's name of {} bytes at most",
                    LayAheadAsked::SESSION_MOST,
                    LayAheadAsked::SESSION_MOST
                ),
            ))
        } else {
            (self.node.clone()).ok_or_else(|| {
                (
                    NO_NODE,
                    format!("{here} runs beside no node to lay a pass ahead as asked"),
                )
            })
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.said_refused.lay_ahead & reason == 0 {
                    self.said_refused.lay_ahead |= reason;
                    said!(
                        "{} asked that a pass ahead be laid here, refused: {why}; said once a \
                         reason while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((asked.ask, Err(why)));
                return;
            }
        };
        let answering = self.answering.clone();
        let LayAhead {
            ask,
            quest,
            session,
            fence,
            drop,
            bind,
        } = asked;
        let asked = LayAheadAsked {
            quest,
            session,
            fence,
            drop,
            bind,
            from: Some(self.other.clone()),
        };
        let here = self.here.clone();
        tokio::spawn(async move {
            let reply = handed(node, here, asked).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}

impl Asks {
    /// Asks `machine`, through the link reaching it, what `asked`
    /// says: to lay the pass ahead of a session's scratch whose parts
    /// lie there, or to drop that landing ([`Frame::LayAhead`]). Its
    /// answer is waited on with no bound of its own, since a laying
    /// takes seconds to minutes: it comes when the run there ends,
    /// [`Response::LaidAhead`](crate::wire::Response::LaidAhead) or
    /// why nothing ran, and the link's fall ends the wait. An ask its
    /// link dropped is asked once more of a link that took that
    /// machine's asks over, which joins the run under way there, and
    /// failed at once where none did: its asker asks again once a
    /// link reaches that machine.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn lay_ahead(&self, machine: &str, asked: LayAheadAsked) -> Result<Reply, Unsent> {
        self.send(machine, Asked::LayAhead(asked), None).await
    }
}
