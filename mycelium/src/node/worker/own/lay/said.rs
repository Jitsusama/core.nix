//! How the lay stands, as a node says it with its machine's facts
//! ([`facts::Lay`]), so whoever follows a harness laid on the
//! machine reads there that its lay stopped, which hold went first
//! and why, and that it lifted.
//!
//! It is read at each measure and nothing is kept or judged by it:
//! what the node keeps beside its holds ([`super::kept_says`]), and
//! the link its sessions start under ([`super::named`]). What is
//! kept is of the harness it names as laid, so a link that names
//! another since is a harness laid anew, on which no hold has gone
//! first, though no hold has asked and nothing is kept of it yet.
//! A lay is said followed only where the node kept that the first
//! came back, as [`super::super::first`] settles it, and never from
//! a session's presence read here.
//!
//! Why a lay stopped is said as one of the node's own words, told
//! from the sentence it keeps by how [`super::super::first`] opens
//! it; a sentence that opens another way is said with no cause.

use super::super::first::{ENDED, NOT_PRESENT, UNSTARTED};
use super::{First, Verdict, kept_says, named};
use crate::facts::lay::{State, Why};
use crate::facts::{self, Lay};
use crate::node::Shared;

/// Says in `here`, this machine as it is measured, what its node
/// says of its holds: how many it holds running, and how they
/// follow the harness laid for its sessions ([`said`]).
pub(in crate::node) fn holds_said<S>(shared: &Shared<S>, here: &mut facts::Machine) {
    here.holds = Some(crate::hold::running(&shared.held));
    here.lay = said(shared).map(Box::new);
}

/// How the lay of `shared`'s machine stands now, as this file opens
/// by saying; none where its sessions don't run apart, so its node
/// keeps nothing of a lay, and where the link names no harness.
fn said<S>(shared: &Shared<S>) -> Option<Lay> {
    let laid = (shared.starts_apart).then(|| named(shared)).flatten()?;
    let kept = kept_says(&shared.held);
    let first = (kept.first).filter(|_| kept.laid.as_ref() == Some(&laid));
    let Some(first) = first else {
        return Some(Lay {
            state: State::Laid,
            hold: None,
            at: None,
            why: None,
        });
    };
    let (state, why) = stands(&first);
    Some(Lay {
        state,
        hold: Some(first.hold),
        at: Some(first.at),
        why,
    })
}

/// How a lay whose `first` hold went stands, and why where it
/// stopped for a cause this build has a word for.
fn stands(first: &First) -> (State, Option<Why>) {
    match &first.verdict {
        None => (State::Waiting, None),
        Some(Verdict::Back) => (State::Followed, None),
        Some(Verdict::Lost { why }) => {
            let cause = if why.starts_with(ENDED) {
                Some(Why::Ended)
            } else if why.starts_with(UNSTARTED) {
                Some(Why::Unstarted)
            } else if why == NOT_PRESENT {
                Some(Why::Absent)
            } else {
                None
            };
            (State::Stopped, cause)
        }
    }
}
