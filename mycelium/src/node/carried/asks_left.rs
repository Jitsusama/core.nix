//! A session that runs here asks the machine it was carried from to
//! let go the trees its carry left there.
//!
//! The session names that machine and, where it wants one alone, a
//! tree; it names no session. This node asks for the session it
//! reads asking, at its own socket by the process the kernel names
//! ([`Shared::asking_session`]) and at the worker socket by the hold
//! that process runs in ([`super::super::worker`]), so one session's
//! ask lets go no other's trees. The machine asked judges the ask
//! for itself, by its own carries and by where it sees the session
//! run ([`Shared::settle_asked`]), and this node hands its session
//! what that machine answers, held to what a settling says.
//!
//! It is asked once, of the link that reaches that machine now, and
//! waited on two minutes. A settling begun runs to its end there
//! whether or not its answer comes, so an ask that went to the link
//! and wasn't answered is said as one that may run yet, and nothing
//! here asks it again.

use super::super::Shared;
use crate::carry::shown;
use crate::store::Store;
use crate::wire::{Reply, Response, Settle, SettleAsked, Settled};

/// The longest machine an ask to settle names, in bytes: as long as
/// a host's name may be.
pub(super) const MACHINE_MOST: usize = 253;

/// The most characters of what the machine asked, or the link to
/// it, said in refusing that a session is handed.
const MOST_SAID: usize = 480;

/// `why` as a session is handed it: no control character as itself,
/// and cut to [`MOST_SAID`] characters, with a mark where it was
/// cut.
pub(super) fn handed(why: &str) -> String {
    let why = shown(why);
    match why.char_indices().nth(MOST_SAID) {
        Some((at, _)) => format!("{}…", &why[..at]),
        None => why,
    }
}

impl<S: Store> Shared<S> {
    /// Asks the machine `asked` names, for the session this node's
    /// own socket proves its asker to be, to let go the trees that
    /// session's carry left there ([`Self::settle_there`]).
    ///
    /// # Errors
    ///
    /// Where no session is proved to ask, in the proof's own words,
    /// and wherever [`Self::settle_there`] refuses.
    pub(in crate::node) async fn settle_for_asker(&self, asked: Settle) -> Reply {
        let session = self.asking_session().await?;
        let settled = self.settle_there(&session, asked).await?;
        Ok(Response::Settled(settled))
    }

    /// Asks the machine `asked` names, through this node's link with
    /// it, to let go the trees a carry left there of `session`, which
    /// this node read as the asker, or the one tree the ask names,
    /// and answers what that machine says became of each.
    ///
    /// # Errors
    ///
    /// In one line that opens with the machine that speaks: where
    /// the ask names this machine, a machine by no name, or a tree
    /// by no whole path or past its bound, with nothing asked; where
    /// no link reaches that machine, or its end or the link here is
    /// from before this ask, with nothing asked; where that machine
    /// refused, in its words; where it gave no answer in time, or
    /// one that is no settling's or says more than one, with what is
    /// known of the trees.
    pub(in crate::node) async fn settle_there(
        &self,
        session: &str,
        asked: Settle,
    ) -> Result<Settled, String> {
        let here = &self.machine;
        let Settle { machine, tree } = asked;
        let named = !machine.is_empty()
            && machine.len() <= MACHINE_MOST
            && !machine
                .chars()
                .any(|one| one.is_control() || one.is_whitespace());
        if !named || !SettleAsked::named_within(session, tree.as_deref()) {
            return Err(format!(
                "{here} asks no machine to settle a carry by a name that is none or past \
                 {MACHINE_MOST} bytes, or of a tree by no whole path or one past {}; name \
                 the machine you were carried from and a tree as its path there",
                SettleAsked::TREE_MOST
            ));
        }
        if machine == *here {
            return Err(format!(
                "{here} is the machine that session runs on, and its trees there are in \
                 use; name the machine it was carried from"
            ));
        }
        match self.asks.settle(&machine, session, tree.as_deref()).await {
            Ok(Ok(Response::Settled(settled))) if settled.said_within() => Ok(settled),
            Ok(Ok(Response::Settled(_))) => Err(format!(
                "{machine} answered more than a settling says, past {} trees or folders or \
                 a why past {} bytes, so {here} hands none of it on; look at what trees \
                 stand there before asking again",
                Settled::ROWS_MOST,
                Settled::WHY_MOST
            )),
            Ok(Ok(_)) => Err(format!(
                "{machine} answered what is no settling's answer, so {here} can't say what \
                 it let go; look at what trees stand there before asking again"
            )),
            Ok(Err(why)) => Err(handed(&why)),
            Err(unsent) if unsent.sent => Err(format!(
                "{here} heard no answer to its ask: {}; the settling may run there yet, \
                 so look at what trees stand there before asking again",
                handed(&unsent.why)
            )),
            Err(unsent) => Err(format!(
                "{here} asked nothing, so no tree was let go: {}; ask again once a link \
                 reaches that machine",
                handed(&unsent.why)
            )),
        }
    }
}
