//! The signs that a session left for another machine, each held to
//! when the hold the session is kept in here began.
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
//! a session's, so none is read and each sign counts as it is. So
//! does each sign of a session whose hold's beginning can't be read.

use std::collections::HashMap;

use super::super::Shared;
use super::every::{Left, by};
use crate::hold::{self, outcome::Outcome};
use crate::store::Store;

/// When each hold here began, by its id, as its holder says.
#[derive(Debug, Default)]
pub(in crate::node) struct Began(HashMap<String, jiff::Timestamp>);

/// When the hold a session is kept in began, where one is kept for
/// it and says when: what a sign of its leaving is held to.
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::node) struct Since(Option<jiff::Timestamp>);

impl Since {
    /// The sign that a session left written `at`, which says so for
    /// `within` after and names `to` as where it started; none
    /// where the hold the session is kept in began later than that.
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

    /// When the hold `session` is kept in began, by `began`.
    pub(in crate::node) fn kept_since(&self, began: &Began, session: &str) -> Since {
        let hold = self.in_holds.hold_of(session);
        Since(hold.and_then(|(hold, _)| began.0.get(&hold).copied()))
    }
}
