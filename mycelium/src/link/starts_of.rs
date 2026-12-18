//! A machine's starts the machine that made it asks stopped, resumed or
//! listed: the other end's ask, handed to this machine's node.
//!
//! The person stops agents starting sessions at the node of the
//! machine they work at, and an agents' machine's node took that word from
//! no one ([`crate::starts_of`]). So that machine asks over its link
//! ([`super::Frame::StartsOf`]), and this end hands the ask to its
//! own node only where the three that hold a stop's record hold too
//! ([`End::stops`]): the link's key proved the other end, a hand
//! pinned that key, and this machine's record names that machine as
//! the one that made it.
//!
//! A worker machine's session has no node of its own account to ask
//! such a thing of, so its node asks the machine that made it over
//! the same frame, naming the machine whose starts they are
//! ([`End::starts_named`]). That end hands it to its node only for a
//! worker this machine dialled, as it hands on a worker's run.

use std::path::PathBuf;

use super::membership::Pinned;
use super::{End, Frame, Refused};
use crate::client::Client;
use crate::starts_of::{Answered, Ended, Of, word};
use crate::store::Store;
use crate::wire::{Reply, Request, Response, StartsAct};

impl<S: Store> End<S> {
    /// Takes `frame`, what only the machine that made this one asks
    /// of it: a stop's record to keep or drop ([`Self::stops`]) or
    /// its starts to stop, resume or list ([`Self::starts_of`]); and
    /// what a worker this machine dialled asks of it, a machine's
    /// starts it names ([`Self::starts_named`]).
    pub(super) fn of_its_maker(&self, frame: Frame) {
        match frame {
            Frame::Stops { ask, act } => self.stops(ask, act),
            Frame::StartsOf {
                ask,
                act,
                machine: None,
            } => self.starts_of(ask, act),
            Frame::StartsOf {
                ask,
                act,
                machine: Some(named),
            } => self.starts_named(ask, act, named),
            _ => {}
        }
    }

    /// Whether `frame`, an ask of starts an end weighed as a worker
    /// made, is refused whole ([`Self::starts_of_refused`]), or goes
    /// on to be handed to this machine's node: only one that names a
    /// machine, from a worker this machine dialled.
    pub(super) fn starts_of_a_workers(&self, frame: &Frame) -> Option<Refused> {
        let Frame::StartsOf { ask, act, machine } = frame else {
            return None;
        };
        if machine.is_some() && self.lent() {
            return None;
        }
        Some(self.starts_of_refused(*ask, *act))
    }

    /// Hands the ask of a worker this machine dialled, that the
    /// starts of `named` be stopped, resumed or listed as `act`
    /// says, to this machine's node, and answers how that ended. The
    /// worker's node asks it for a session it started looser than
    /// strict itself, and this machine's node takes it as an agent's,
    /// judging again who hands it on. From any other end it is
    /// refused in this end's own words, the node asked nothing.
    fn starts_named(&self, ask: u64, act: StartsAct, named: String) {
        let (here, other) = (&self.here, &self.other);
        let word = asks(act);
        let handed = match (self.lent(), self.node.clone()) {
            (true, Some(node)) => Ok(node),
            (true, None) => Err(format!(
                "{here} is asked of a machine's starts over no link"
            )),
            (false, _) => Err(format!(
                "{here} has another machine's starts stopped, resumed or listed only for a \
                 worker it dialled, which {other} isn't to it; ask from a session on a \
                 worker it made"
            )),
        };
        let node = match handed {
            Ok(node) => node,
            Err(why) => {
                said!("{other} asked {here} to {word} on {named:?}, refused: {why}");
                let machine = named;
                let ended = Ended::Refused { why };
                let reply = Ok(Response::StartsOf(Answered { machine, ended }));
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, reply));
                return;
            }
        };
        said!("{other}, a worker this machine dialled, asked {here} to {word} on {named:?}");
        let answering = self.answering.clone();
        let from = other.clone();
        tokio::spawn(async move {
            let reply = starts_of(node, named, from, act).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Refuses the ask of this machine's starts an end weighed as a
    /// worker made as `ask`, a machine beside this one among them, as all
    /// else such an end asks is refused, and says so in this end's log: the
    /// node is asked nothing, so no other log holds that a machine tried to
    /// stop or resume starts here. It is answered as every asker this
    /// machine doesn't take for its maker is ([`Ended::NotItsMaker`]).
    pub(super) fn starts_of_refused(&self, ask: u64, act: StartsAct) -> Refused {
        let why = self.does_nothing("stops, resumes and lists no agents' starts for");
        let (here, other) = (&self.here, &self.other);
        said!("{other} asked {here} to {}, refused: {why}", asks(act));
        Refused::Answered(Box::new(Frame::Started {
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
    /// ([`Self::vouches_for_its_maker`]): a machine beside this one, a key
    /// proved or not, stops and resumes no starts here and is told of none,
    /// nor is an end that only says which machine it is, nor one whose key
    /// a way passed on to this machine pinned. What it gives: a resume
    /// lifts the person's stop, and a list names the folders of the
    /// sessions begun here, and only the machine the person works at,
    /// proved, has either. The node judges again who hands it the word.
    /// Each refusal is said in this end's own words and answered as
    /// [`Ended::NotItsMaker`].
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
            let reply = starts_of(node, here, from, act).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}

/// The frame that asks `of` as `ask`, as it crosses the link.
pub(super) fn framed(ask: u64, of: Of) -> Frame {
    let Of { act, machine } = of;
    Frame::StartsOf { ask, act, machine }
}

/// What `act` asks of this machine's starts, as this end's log says
/// it.
fn asks(act: StartsAct) -> String {
    format!("{} agents' starts", word(act))
}

/// Hands the ask of the machine `from`, proved by its link, that
/// this machine's agents' starts be stopped, resumed or listed, as
/// `act` says, to this machine's node at `node`, which judges for
/// itself who hands it, and answers how that ended. A node that
/// couldn't be reached did nothing, which is said as unreached. One
/// that was asked and went before it answered may have done it, so
/// that is said as unknown and never as starts left as they were.
async fn starts_of(
    node: PathBuf,
    here: String,
    from: String,
    act: StartsAct,
) -> Reply {
    use crate::starts_of::Asked;
    let machine = here.clone();
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node).map_err(|error| (false, error))?;
        let starts = Request::StartsOf(Asked {
            machine: here,
            act,
            from: Some(from),
        });
        client.ask(&starts).map_err(|error| (true, error))
    })
    .await;
    let ended = match asked {
        Ok(Ok(reply)) => return reply,
        Ok(Err((false, error))) => Ended::Unreached {
            why: format!("its node couldn't be asked, so its starts are as they were: {error}"),
        },
        Ok(Err((true, error))) => Ended::Unknown {
            why: format!(
                "its node was asked and went before it answered, so its starts may be \
                 stopped or allowed or as they were: {error}"
            ),
        },
        Err(error) => Ended::Unknown {
            why: format!(
                "the ask of its node stopped, so its starts may be stopped or allowed or as \
                 they were: {error}"
            ),
        },
    };
    Ok(Response::StartsOf(Answered { machine, ended }))
}
