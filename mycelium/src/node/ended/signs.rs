//! The signs that a session left for another machine, each held to
//! when the session last came back here: when the hold it is kept
//! in began, or the last look that didn't find it standing.
//!
//! What says a session left outlives its coming back. Its carry's
//! order counts for an hour, and the done file it wrote and the mark
//! that the other machine started it lie in its hypha's handover
//! until that is cleared away. Read with no bound, they would judge
//! once more, at its end, a session carried away, brought back by a
//! start that names it and ended here inside those times. Nothing
//! it said here is later than one leaving by them could say, so it
//! would be kept as having left for the machine it had come back
//! from, and for good, since one that ended says nothing later.
//!
//! A session brought back arrives in a hold begun for it, which the
//! node keeps as that session's where sessions run as another
//! account than the node's ([`super::sessions_held`]). Nothing dated
//! before that hold began says the session left it: such a sign is
//! of an earlier stand here, which its coming back answered, as a
//! carry ordered before a hold began takes no line of that hold
//! ([`crate::node::comes_back`]). So each sign is made with when
//! that hold began, and one dated earlier is none. Both times are
//! by this machine's clock: the holder's as the hold began, and the
//! node's, the session's own or the file system's as the sign was
//! written. Another machine's word that the session stands there is
//! said now and by another clock, and is held to nothing here.
//!
//! Where sessions run as the node's own account no hold is kept as
//! a session's, and one brought back may run in no hold at all.
//! What the node has there is its own looks. One that read who
//! stands here didn't find the session, which the record of every
//! end kept as having left, and a later one finds it standing
//! here: it came back between the two. So each sign is made with
//! the time of the earlier, in the place of a hold's beginning
//! ([`super::Ran::stood_again`]), and one dated before it is none.
//! That time is kept in memory, with what the node keeps of the
//! session as it saw it running, so a node started again since
//! holds the session's signs to nothing. Nor is a sign written
//! between that look and the session's coming back held back by
//! it, as the mark of a start elsewhere answered in that minute.
//!
//! A session held to nothing has each sign count as it is: one no
//! look found gone and back, and one whose hold's beginning can't
//! be read.

use std::collections::{HashMap, HashSet};

use super::super::Shared;
use super::every::{Left, by};
use crate::hold::{self, outcome::Outcome};
use crate::store::Store;

/// When each hold here began, by its id, as its holder says.
#[derive(Debug, Default)]
pub(in crate::node) struct Began(HashMap<String, jiff::Timestamp>);

/// What a sign of a session's leaving is held to, where anything
/// says: when the hold kept as the session's began, or the look the
/// node keeps for one it found back ([`super::Ran::back`]).
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::node) struct Since(Option<jiff::Timestamp>);

impl Since {
    /// The sign that a session left written `at`, which says so for
    /// `within` after and names `to` as where it started; none
    /// where what the session is held to is later than that.
    pub(in crate::node) fn sign(
        self,
        at: jiff::Timestamp,
        within: jiff::SignedDuration,
        to: Option<String>,
    ) -> Option<Left> {
        let since = self.0.is_none_or(|began| at >= began);
        since.then(|| Left {
            until: by(at, within),
            to,
        })
    }
}

impl<S: Store> Shared<S> {
    /// When each hold here began: those that live, as one listing
    /// of them says, and those `over`, whose end is kept.
    pub(in crate::node) fn holds_began(&self, over: &[Outcome]) -> Began {
        let live = hold::kept::held(&self.held);
        let live = live.iter().map(|one| (&one.id, &one.since));
        let over = over.iter().map(|one| (&one.id, &one.since));
        let began = (live.chain(over))
            .filter_map(|(id, since)| Some((id.clone(), since.parse().ok()?)))
            .collect();
        Began(began)
    }

    /// What the signs of `session` are held to: when the hold it is
    /// kept in began, by `began`, or where none says, the look kept
    /// for one found back ([`Self::stand_again`]).
    pub(in crate::node) fn kept_since(&self, began: &Began, session: &str) -> Since {
        let hold = self.in_holds.hold_of(session);
        let began = hold.and_then(|(hold, _)| began.0.get(&hold).copied());
        Since(began.or_else(|| self.ran.back(session)))
    }

    /// Has what the node keeps of the sessions it saw running take
    /// in the look at `now`, which read who stands here, and each
    /// of `stand`, those it found standing, that the record of
    /// every end keeps as having left ([`super::Ran::stood_again`]).
    /// Nothing where sessions run as another account than the
    /// node's, whose signs are held to their holds.
    pub(in crate::node) fn stand_again(&self, stand: &HashSet<String>, now: jiff::Timestamp) {
        if self.launches_as.is_some() {
            return;
        }
        let back: Vec<&str> = (stand.iter())
            .filter(|one| self.kept_left(one, now))
            .map(String::as_str)
            .collect();
        self.ran.stood_again(back.into_iter(), now);
    }
}
