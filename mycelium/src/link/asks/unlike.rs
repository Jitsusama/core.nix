//! The asks an end answers no because the other end is a worker's,
//! counted on this machine as refusals a machine made for the person
//! wouldn't meet ([`crate::unlike`]): which ask is which kind, and the
//! counting of one as it is refused.
//!
//! Only an ask answered with why is counted here, of an end heard as
//! a worker: what such an end says that is let go unanswered, a
//! message, a presence or a word of its node's, is a session's ask of
//! nothing, and the asks judged as they are answered (a gate's start,
//! a quest, the run of a worker beside) are counted by no line yet.

use std::path::PathBuf;

use crate::link::{End, Frame, Refused, ways};
use crate::store::Store;
use crate::unlike::Kind;

/// Which kind the refusal of `frame` is counted as, where `frame` is
/// an ask a worker is refused whole. An ask added after these is
/// counted by none until it is named here.
const fn asked(frame: &Frame) -> Option<Kind> {
    match frame {
        Frame::Start { .. } => Some(Kind::LinkStart),
        Frame::Steer { .. } => Some(Kind::LinkSteer),
        Frame::Update { .. } => Some(Kind::LinkUpdate),
        Frame::Stays { .. } => Some(Kind::LinkBrake),
        Frame::Stops { .. } => Some(Kind::LinkStop),
        Frame::StartsOf { .. } => Some(Kind::LinkStartsOf),
        Frame::Entries { .. } => Some(Kind::LinkEntries),
        Frame::Take { .. } => Some(Kind::LinkTake),
        Frame::Carry { .. } => Some(Kind::LinkCarry),
        Frame::End { .. } => Some(Kind::LinkEnd),
        Frame::Run { .. } => Some(Kind::LinkRun),
        _ => None,
    }
}

impl<S: Store> End<S> {
    /// `refused`, why the other end's `frame` isn't taken, as it was
    /// given: counted first where it is an ask this end answers no
    /// because the other is heard as a worker. One refused an end yet
    /// to say what it declares is counted by nothing, since that end
    /// may be no worker's and asks again once it has said.
    pub(in crate::link) fn counted_unlike(&self, frame: &Frame, refused: Refused) -> Refused {
        if self.hears_a_worker()
            && matches!(refused, Refused::Answered(_))
            && let Some(kind) = asked(frame)
            && let Some(state) = self.own_folder()
        {
            crate::unlike::count_in(&crate::unlike::kept_in(&state, &self.realm), kind, None);
        }
        refused
    }

    /// Mycelium's own folder on this machine, as this end knows it:
    /// where its machine keeps the ledgers of the quests it shares,
    /// or else the folder that holds the ways its process was told to
    /// keep. None for an end told neither, which counts nothing.
    fn own_folder(&self) -> Option<PathBuf> {
        let shares = self.places.as_ref().map(|places| places.state.clone());
        shares.or_else(|| Some(ways::KEPT_IN.get()?.parent()?.to_owned()))
    }
}
