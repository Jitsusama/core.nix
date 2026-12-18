//! A pass ahead of a session that runs here asked laid on the
//! machine it will land on.
//!
//! What sends a session's scratch ahead names the hypha, the session
//! and the machine the pass went to ([`LayAhead`]), and with `drop`
//! asks that the landing be taken away. This node asks that
//! machine's over their link and hands back what it answers
//! ([`LaidAhead`]), held to what such an answer says.
//!
//! It asks only for a session that stands on this machine, as this
//! node's own record says, and says of it the fence this node reads
//! it running in, never one the asker names. Who may ask: what runs
//! as the person or as the node's own account, for any session
//! here, since what sends a scratch ahead is a program the node
//! starts; and a session for itself alone, proved as the node's own
//! socket proves any ([`Shared::asking_session`]). It is served at
//! the node's own socket and nowhere else, and the node asks for
//! itself with no socket between ([`Shared::lay_ahead_as_node`]).
//!
//! A laying takes seconds to minutes, so the answer is waited on
//! with no bound of its own. What ends the wait is the run's end
//! there, or the link's. An ask no link took is answered so at
//! once. One a link took and dropped is asked again as a link takes
//! that machine's asks, which joins the run the first began there
//! and starts none: no clock asks it, and where no link takes them
//! within [`LINKED_STAYS`], or [`ASKS_MOST`] asks each lost their
//! link, the asker is told the lay may be running there.

use tokio::sync::watch;

use super::super::{Shared, link_end};
use super::asks_left::{MACHINE_MOST, handed};
use super::binds_ahead;
use crate::link::starts::LINKED_STAYS;
use crate::store::Store;
use crate::wire::{By, LaidAhead, LayAhead, LayAheadAsked, Reply, Request, Response};

/// The most times one ask is put to a link: the first, and once more
/// for each of two links that took it and dropped. A link that falls
/// under every ask is a way that doesn't hold, and the asker is told
/// rather than kept.
const ASKS_MOST: usize = 3;

/// Whether `of` is an ask [`Shared::left_asked`] answers.
pub(in crate::node) fn is_one(of: &Request) -> bool {
    matches!(
        of,
        Request::Settle(_) | Request::LayAhead(_) | Request::SendAhead(_)
    )
}

impl<S: Store> Shared<S> {
    /// Answers what a process here asks of another machine for a
    /// session that runs here: to let go the trees its carry left
    /// there ([`Self::settle_for_asker`]), to lay a pass ahead of it
    /// there ([`Self::lay_ahead_for_asker`]), or to take one there
    /// ([`Self::send_ahead_for_asker`]).
    pub(in crate::node) async fn left_asked(&self, of: Request) -> Reply {
        match of {
            Request::Settle(asked) => self.settle_for_asker(asked).await,
            Request::LayAhead(asked) => self.lay_ahead_for_asker(asked).await,
            Request::SendAhead(asked) => self.send_ahead_for_asker(asked).await,
            _ => Err(super::ANSWERED_BY.to_owned()),
        }
    }

    /// Asks the machine `asked` names to lay the pass ahead of its
    /// session's scratch whose parts lie there, or to drop that
    /// landing, and answers what that machine says came of it.
    ///
    /// # Errors
    ///
    /// In one line that opens with the machine that speaks: where
    /// the asker is neither the person's or the node's own nor the
    /// session named, with nothing asked; and wherever
    /// [`Self::lay_ahead_as_node`] refuses.
    pub(in crate::node) async fn lay_ahead_for_asker(&self, asked: LayAhead) -> Reply {
        if !self.asks_for_any().await {
            let asking = self.asking_session().await;
            if asking.as_deref() != Ok(asked.session.as_str()) {
                return Err(format!(
                    "{} asks a pass laid ahead for the person, its node's own programs, \
                     or a session of its own scratch, and this asker is none of them; ask \
                     it as the session whose scratch went ahead",
                    self.machine
                ));
            }
        }
        self.lay_ahead_as_node(asked).await
    }

    /// Asks as [`Self::lay_ahead_for_asker`] does, for the node's
    /// own road that sends a pass ahead, which runs in this process
    /// and so is no asker to judge: everything else is held as it is
    /// of any asker.
    ///
    /// # Errors
    ///
    /// In one line that opens with the machine that speaks: where
    /// the ask names this machine, a machine by no name, or a hypha
    /// or session past its bound, with nothing asked; where the
    /// session doesn't stand here, with nothing asked; where no link
    /// reaches that machine, or its end or the link here is from
    /// before this ask, with nothing asked; where that machine
    /// refused, in its words; where it answered what is no lay's or
    /// says more than one; and where its link dropped and none took
    /// its place, with what is known of the lay.
    pub(in crate::node) async fn lay_ahead_as_node(&self, asked: LayAhead) -> Reply {
        let (machine, asked) = self.named_to_lay(asked)?;
        self.laid_there(&machine, asked).await
    }

    /// The machine `asked` names and what this node asks of it,
    /// saying the fence it reads the session running in; the bind of
    /// a pass asks by it too ([`Self::bind_ahead_as_node`]).
    ///
    /// # Errors
    ///
    /// As [`Self::lay_ahead_as_node`] says of an ask that names what
    /// it may not, and of a session that doesn't stand here.
    pub(super) fn named_to_lay(&self, asked: LayAhead) -> Result<(String, LayAheadAsked), String> {
        let here = &self.machine;
        let LayAhead {
            quest,
            session,
            to: machine,
            drop,
        } = asked;
        let named = !machine.is_empty()
            && machine.len() <= MACHINE_MOST
            && !machine
                .chars()
                .any(|one| one.is_control() || one.is_whitespace());
        if !named || !LayAheadAsked::named_within(&quest, &session) {
            return Err(format!(
                "{here} asks no machine to lay a pass ahead by a name that is none or past \
                 {MACHINE_MOST} bytes, or of a hypha or session past {} or by no folder's \
                 name; name the machine the pass went to, its hypha and its session",
                LayAheadAsked::SESSION_MOST
            ));
        }
        if machine == *here {
            return Err(format!(
                "{here} is the machine that session runs on, so no pass lies here ahead of \
                 it; name the machine the pass went to"
            ));
        }
        if self.runs_on().get(&session) != Some(here) {
            return Err(format!(
                "{here} doesn't hold that session as standing here, so it asks no pass laid \
                 ahead of it; ask it of the node where that session runs"
            ));
        }
        let fence = self.arrives_in(&session, true);
        let asked = LayAheadAsked {
            quest,
            session,
            fence,
            drop,
            bind: false,
            from: None,
        };
        Ok((machine, asked))
    }

    /// Whether who asks may ask for any session that stands here:
    /// one judged the person's, as the end of a link their login
    /// runs is, and, where no person works here and sessions run as
    /// an account of their own, a process of the node's account that
    /// nothing marks as a session's, as an end of a link is read
    /// ([`link_end::speaks_for_a_link`]). The node's own process
    /// asks at no socket ([`Self::lay_ahead_as_node`]).
    pub(in crate::node) async fn asks_for_any(&self) -> bool {
        match self.judged().await {
            Err(_) => false,
            Ok((_, claims)) if self.processes.is_unattended() => {
                let (client, began) = (self.client, self.client_started);
                self.starts_apart
                    && link_end::speaks_for_a_link(client, began, &claims, &self.processes)
            }
            Ok((by, _)) => by == By::Person,
        }
    }

    /// Puts `asked` to `machine` over the link that reaches it and
    /// answers what it says, asking again, [`ASKS_MOST`] times at
    /// the most, each time a link took the ask and dropped it and a
    /// link takes that machine's asks again within [`LINKED_STAYS`].
    /// An ask that says `bind` lays nothing, so what went amiss with
    /// one is said of a hold ([`binds_ahead`]) and never of a lay.
    pub(super) async fn laid_there(&self, machine: &str, asked: LayAheadAsked) -> Reply {
        let here = &self.machine;
        let bind = asked.bind;
        let mut lost = String::new();
        for nth in 1..=ASKS_MOST {
            // Read before the ask, so a link that takes that
            // machine's asks while this one waits is seen after it.
            let mut taken = self.asks.taken_moved();
            taken.borrow_and_update();
            let answered = self.asks.lay_ahead(machine, asked.clone()).await;
            let unsent = match answered {
                Ok(Ok(Response::LaidAhead(laid))) if laid.said_within() => {
                    return Ok(Response::LaidAhead(laid));
                }
                Ok(Ok(_)) if bind => return Err(binds_ahead::misanswered(machine, here)),
                Ok(Ok(Response::LaidAhead(_))) => {
                    return Err(format!(
                        "{machine} answered more than a lay says, a why past {} bytes or \
                         trees past {}, so {here} hands none of it on; ask again, which lays \
                         nothing twice",
                        LaidAhead::WHY_MOST,
                        LaidAhead::TREES_MOST
                    ));
                }
                Ok(Ok(_)) => {
                    return Err(format!(
                        "{machine} answered what is no lay's answer, so {here} can't say \
                         what it laid; ask again, which lays nothing twice"
                    ));
                }
                Ok(Err(why)) => return Err(handed(&why)),
                Err(unsent) => unsent,
            };
            // Only the first ask says nothing went: once one went,
            // an ask after it that reached no link is one more lost.
            if !unsent.sent && nth == 1 {
                let why = handed(&unsent.why);
                if bind {
                    return Err(binds_ahead::unasked(here, &why));
                }
                return Err(format!(
                    "{here} asked nothing, so no pass was laid; ask again once a link \
                     reaches that machine: {why}"
                ));
            }
            lost = handed(&unsent.why);
            if nth == ASKS_MOST || !self.reached_again(machine, &mut taken).await {
                break;
            }
            let again = if bind {
                binds_ahead::asked_again(machine)
            } else {
                format!(
                    "an ask to lay a pass ahead lost its link to {} unanswered and a link \
                     reaches it again, so it is asked again, which joins what runs there",
                    machine.escape_debug()
                )
            };
            said!("{again}");
        }
        if bind {
            return Err(binds_ahead::unheard(here, machine, &lost));
        }
        Err(format!(
            "{here} heard no answer to its ask and no link held to {machine} for it, so the \
             lay may be running there; ask again once a link reaches it, which lays nothing \
             twice: {lost}"
        ))
    }

    /// Waits until a link here has taken `machine`'s asks since
    /// `taken` was last read, which says each link that takes any,
    /// and answers whether one did within [`LINKED_STAYS`], the time
    /// a machine whose link went is still counted as linked. It goes
    /// by a link taken since, never by a link that reaches the
    /// machine alone: the one that just dropped may still be named
    /// as reaching it.
    async fn reached_again(&self, machine: &str, taken: &mut watch::Receiver<u64>) -> bool {
        let reaches =
            || (self.asks.reached_by().iter()).any(|(reached, _)| reached.as_str() == machine);
        let waited = tokio::time::timeout(LINKED_STAYS, async {
            loop {
                if taken.changed().await.is_err() {
                    return false;
                }
                if reaches() {
                    return true;
                }
            }
        });
        waited.await.unwrap_or(false)
    }
}
