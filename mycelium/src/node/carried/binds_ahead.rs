//! The bind of a pass ahead, both halves: the machine a session
//! will land on comes to hold the hypha on the word of the machine
//! the session runs on, and that machine then binds the session's
//! ahead file to it.
//!
//! A pass's parts cross by the bulk road, and the landing takes a
//! part only where it holds the session's ahead file, which names
//! it. That file crosses the link the two machines share only once
//! the landing takes the other's writing of the hypha, and only
//! while a mark this node wrote binds it to the landing
//! ([`bind_ahead`]). So the landing holds first: the node of
//! the machine the session runs on asks it, as a lay is asked and
//! saying `bind` ([`LayAheadAsked`]), and binds the file only on its
//! yes. Each pass is bound anew, once the harness has written its
//! file whole. A bind gives the landing nothing: this machine
//! writes its mark and no gift, and the landing takes only this
//! machine's writing of the hypha.
//!
//! The landing judges the asker as it judges one that asks a lay,
//! and then runs no program: it comes to hold the hypha by its own
//! reading of what it keeps ([`hold_for_a_pass`]). Why it
//! doesn't is said in its log alone, since told to the machine that
//! asks it would say what this one holds, and the asker hears one
//! sentence.
//!
//! No process asks either half at the node's socket: the bind is a
//! step of the node's own road that takes a pass ahead
//! ([`Shared::takes_ahead`]).
//!
//! [`bind_ahead`]: crate::share::exchange::Places::bind_ahead
//! [`hold_for_a_pass`]: crate::share::exchange::Places::hold_for_a_pass

use super::super::Shared;
use crate::ahead::{Asked, refusals};
use crate::store::Store;
use crate::wire::{BoundAhead, LaidAhead, LayAhead, LayAheadAsked, Reply, Response};

/// What ends each refusal of a bind: what its asker does.
const WAY: &str = "carry the session with no pass";

/// What the node `here` says of an answer of `to`'s that is no
/// answer to an ask to hold a hypha: another reply than a lay's,
/// one past a lay's bounds, or a lay's that says nothing bound.
pub(super) fn misanswered(to: &str, here: &str) -> String {
    format!(
        "{to} answered an ask to hold a hypha for a pass ahead with what is no answer to \
         one, so {here} binds no pass to it; {WAY}"
    )
}

/// What the node `here` says where its ask to hold a hypha went to
/// no link, `why` being the link's own word of it.
pub(super) fn unasked(here: &str, why: &str) -> String {
    format!(
        "{here} asked nothing, so no hypha is held for a pass ahead; ask again once a link \
         reaches the landing machine: {why}"
    )
}

/// What the log says as an ask to hold a hypha, which the link to
/// `machine` took and dropped, is asked again.
pub(super) fn asked_again(machine: &str) -> String {
    format!(
        "an ask to hold a hypha for a pass ahead lost its link to {} unanswered and a link \
         reaches it again, so it is asked again, which holds nothing twice",
        machine.escape_debug()
    )
}

/// What the node `here` says where each link that took its ask to
/// hold a hypha dropped it, `lost` being the last link's word, and
/// none holds to `machine` for it: that machine may have come to
/// hold the hypha, and asked again it holds nothing twice.
pub(super) fn unheard(here: &str, machine: &str, lost: &str) -> String {
    format!(
        "{here}'s ask to hold a hypha for a pass ahead went unanswered, so {machine} may \
         hold it; ask again once a link reaches {machine}, which holds nothing twice: {lost}"
    )
}

impl<S: Store> Shared<S> {
    /// Binds the pass `of` names, whose ahead file the harness wrote
    /// whole, to its landing: asks that machine to hold the hypha
    /// for it, and on its yes writes the mark that binds the file
    /// there.
    ///
    /// # Errors
    ///
    /// In one line, with nothing bound: wherever an ask to lay a
    /// pass is refused before it is asked or goes unanswered
    /// ([`Self::lay_ahead_as_node`]); where the landing refused, in
    /// its words, or answered what is no bind's; where this machine
    /// shares no hypha; and where the file isn't bound, with the
    /// words it is refused in cut to a refusal's length
    /// ([`refusals::unbound`]).
    pub(in crate::node) async fn bind_ahead_as_node(&self, of: &Asked) -> Result<(), String> {
        let (here, of) = (self.machine.clone(), of.clone());
        let to = &of.to;
        let lay = LayAhead {
            quest: of.quest.clone(),
            session: of.session.clone(),
            to: to.clone(),
            drop: false,
        };
        let (machine, asked) = self.named_to_lay(lay)?;
        let asked = LayAheadAsked {
            bind: true,
            ..asked
        };
        match self.laid_there(&machine, asked).await? {
            Response::LaidAhead(laid) if laid.bound == BoundAhead::Yes => {}
            _ => return Err(misanswered(to, &here)),
        }
        let Some(places) = self.shares.clone() else {
            return Err(format!(
                "{here} shares no hypha, so it binds no pass ahead to {to}; {WAY}"
            ));
        };
        // The thread only writes a mark, and ends with it written or
        // not: one that stopped wrote none this node can say.
        let stopped = format!("{here} stopped as it bound a pass ahead, so none is bound; {WAY}");
        let bound = tokio::task::spawn_blocking(move || {
            let bound = places.bind_ahead(&here, &of.quest, &of.session, &of.to);
            bound.map_err(|why| refusals::unbound(&here, &of, &why.to_string()))
        });
        bound.await.map_err(|_| stopped)?
    }

    /// Comes to hold the hypha `quest` on the word of `from`, the
    /// machine a session of it runs on, so that session's ahead
    /// file crosses here, and answers that it does
    /// ([`LaidAhead::bound`]). The asker is one
    /// [`Self::lay_ahead_asked`] judged already.
    ///
    /// # Errors
    ///
    /// In one fixed sentence that names nothing the asker chose,
    /// where this machine shares no hypha or doesn't come to hold
    /// this one: why is said in the log alone.
    pub(super) async fn held_for_a_pass(&self, from: &str, quest: &str) -> Reply {
        let here = &self.machine;
        let refused = |why: &str| {
            said!(
                "{}'s node asks that a hypha be held here for a pass ahead of its session, \
                 refused: {why}",
                from.escape_debug()
            );
            Err(format!(
                "{here} doesn't come to hold that hypha on the word of the machine that asks, \
                 so no pass ahead crosses to it; {WAY}"
            ))
        };
        let Some(places) = self.shares.clone() else {
            return refused("this machine shares no hypha");
        };
        let (of, id) = (from.to_owned(), quest.to_owned());
        // The mark is made holding this machine's gifts, which may
        // wait on another that holds them.
        let held = tokio::task::spawn_blocking(move || places.hold_for_a_pass(&of, &id));
        match held.await {
            Ok(Ok(())) => Ok(Response::LaidAhead(LaidAhead {
                bound: BoundAhead::Yes,
                ..LaidAhead::default()
            })),
            Ok(Err(why)) => refused(&why),
            Err(stopped) => refused(&format!("its reading stopped: {stopped}")),
        }
    }
}
