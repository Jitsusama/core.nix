//! A session that runs here asks the machine its carry is bound
//! for whether that carry would land there, before it quits.
//!
//! The session names that machine, its quest and each tree it
//! would bring; it names no session and no fence. This node asks
//! for the session it reads asking, at its own socket by
//! the process the kernel names ([`Shared::asking_session`]) and at
//! the worker socket by the hold that process runs in
//! ([`crate::node::worker`]), so one session asks of no other's
//! carry. The fence it asks of is its own word as well, never one
//! the session filled: the fence it would have that session's
//! arrival declare, no looser than the one it said it started the
//! session's hold in ([`Shared::lands_in`]), and strict where it
//! can't say. The program that answers runs in that fence where it
//! is asked, so no session has one run outside its own. The
//! machine asked judges the ask for itself
//! ([`Shared::lands_asked`]), and this node hands its session what
//! that machine answers, held to what such an answer says.
//!
//! It is asked once, of the link that reaches that machine now, and
//! waited on fifteen seconds. Nothing here asks it again: the carry
//! waits on nothing else, and goes on as it would have where no
//! answer came. So whatever is no answer is one line that opens the
//! same way, which its asker reads as that and never as a refusal.

use super::super::super::Shared;
use super::super::asks_left::handed;
use crate::declared::Kind;
use crate::placement::FenceKind;
use crate::store::Store;
use crate::wire::{Lands, LandsAsked, Reply, Response, WouldLand};

/// What a line that is no answer says of `machine`, `why` last.
fn unsaid(machine: &str, why: &str) -> String {
    WouldLand::unsaid(machine, why)
}

/// The fence `kind` as an ask or a program is told it, and none for
/// no fence, which is left out.
pub(super) const fn fence_said(kind: Kind) -> Option<FenceKind> {
    match kind {
        Kind::None => None,
        Kind::Fence => Some(FenceKind::Fence),
        Kind::Strict => Some(FenceKind::Strict),
    }
}

impl<S: Store> Shared<S> {
    /// Asks the machine `asked` names, for the session this node's
    /// own socket proves its asker to be, whether that session's
    /// carry would land there ([`Self::lands_there`]).
    ///
    /// # Errors
    ///
    /// As no answer, in one line: where no session is proved to
    /// ask, with the proof's own words last, and wherever
    /// [`Self::lands_there`] says none came.
    pub(in crate::node) async fn lands_for_asker(&self, asked: Lands) -> Reply {
        let asking = self.asking_session().await;
        let session = asking.map_err(|why| unsaid(&self.machine, &why))?;
        let would = self.lands_there((&session, Kind::None), asked).await?;
        Ok(Response::WouldLand(would))
    }

    /// The fence the machine a carry of `session` is bound for is
    /// told that session runs in: the fence this node would have its
    /// arrival declare were the carry told now
    /// ([`Self::arrives_in`]), which is strict where what the
    /// session runs in here can't be read, and no looser than
    /// `started`, the fence this node said it started the session's
    /// hold in. Nothing the session says is read for it.
    fn lands_in(&self, session: &str, started: Kind) -> Option<FenceKind> {
        fence_said(started.max(self.arrives_in(session, true)))
    }

    /// Asks the machine `asked` names, through this node's link with
    /// it, whether the carry of `session`, which this node read as
    /// the asker and whose hold it said it `started` in that fence,
    /// would land there with the trees the ask says, in the fence
    /// this node reads it to run in ([`Self::lands_in`]), and
    /// answers each thing that machine says would refuse it and how
    /// many trees it could tell nothing of.
    ///
    /// # Errors
    ///
    /// As no answer, in one line that opens `MACHINE can't say
    /// whether this carry would land: `: where the ask names this
    /// machine or more than its bounds ([`Lands::within`]), with
    /// nothing asked; where no link reaches that machine, or its
    /// end or the link here is from before this ask, with nothing
    /// asked; where that machine says it can't, in its words; and
    /// where it gave no answer in time, or one that is no such
    /// answer or says more than one.
    pub(in crate::node) async fn lands_there(
        &self,
        (session, started): (&str, Kind),
        asked: Lands,
    ) -> Result<WouldLand, String> {
        let here = &self.machine;
        if !asked.within() {
            return Err(unsaid(
                here,
                &format!(
                    "the ask names no machine or hypha, more than {} trees, a tree past its \
                     bounds, or trees past {} bytes between them, so no machine was asked",
                    Lands::TREES_MOST,
                    Lands::SAID_MOST
                ),
            ));
        }
        let Lands {
            machine,
            quest,
            trees,
        } = asked;
        if machine == *here {
            let why = "it is the machine that session runs on, and a carry is bound elsewhere";
            return Err(unsaid(here, why));
        }
        let asked = LandsAsked {
            session: session.to_owned(),
            quest,
            fence: self.lands_in(session, started),
            trees,
            from: None,
        };
        match self.asks.lands(&machine, asked).await {
            Ok(Ok(Response::WouldLand(would))) if would.said_within() => Ok(would),
            Ok(Ok(Response::WouldLand(_))) => Err(unsaid(
                here,
                &format!(
                    "{machine} answered more than such an answer says, past {} refusals, \
                     one of {} bytes or more, or more than {} trees unjudged",
                    WouldLand::REFUSALS_MOST,
                    WouldLand::REFUSAL_UNDER,
                    Lands::TREES_MOST
                ),
            )),
            Ok(Ok(_)) => Err(unsaid(
                here,
                &format!("{machine} answered what is no answer to this ask"),
            )),
            // Its own line, or one the link said for it in other words.
            Ok(Err(why)) if WouldLand::is_unsaid(&why) => Err(handed(&why)),
            Ok(Err(why)) => Err(unsaid(&machine, &handed(&why))),
            Err(unsent) if unsent.sent => Err(unsaid(
                here,
                &format!("it heard no answer to its ask: {}", handed(&unsent.why)),
            )),
            Err(unsent) => Err(unsaid(
                here,
                &format!("it asked nothing: {}", handed(&unsent.why)),
            )),
        }
    }
}
