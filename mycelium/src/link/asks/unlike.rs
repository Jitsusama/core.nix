//! The asks an end answers no because the other end is a worker's,
//! counted on this machine as refusals a machine made for the person
//! wouldn't meet ([`crate::unlike`]): which ask is which kind, and the
//! counting of one as it is refused.
//!
//! Only an ask answered with why is counted here, of an end heard as
//! a worker: what such an end says that is let go unanswered, a
//! message, a presence or a word of its node's, is a session's ask of
//! nothing. Of the asks judged as they are answered, a gate's start
//! is counted here by why it was refused, a run a worker this machine
//! dialled asks where it is refused for what it says, a run a worker
//! machine beside asks where that machine is proved, and a quest
//! where it is judged ([`crate::link::hyphae`]).

use std::path::PathBuf;

use crate::gate;
use crate::link::{End, Frame, Refused, ways};
use crate::store::Store;
use crate::unlike::Kind;
use crate::wire::Run;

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

/// Which kind a worker's start is counted as where this machine
/// answers gates and refused it for `why`: one that is no gate's, or
/// of a worker whose gates it doesn't answer, is a worker's start
/// refused as any is, and a gate of a quest it didn't give the worker
/// is a gate refused. One asked in a shape no gate takes, or while
/// as many run as may, is refused whoever asks it so.
const fn gated(why: gate::Refused) -> Option<Kind> {
    match why {
        gate::Refused::Unlisted | gate::Refused::Program => Some(Kind::LinkStart),
        gate::Refused::NotGiven => Some(Kind::LinkGate),
        _ => None,
    }
}

impl<S: Store> End<S> {
    /// The answer refusing a worker's `ask`: this machine `does` nothing
    /// for it, such as "starts nothing for".
    pub(in crate::link) fn refused(&self, ask: u64, does: &str) -> Refused {
        Refused::Answered(Box::new(Frame::Started {
            ask,
            reply: Err(self.does_nothing(does)),
        }))
    }

    /// What this machine `does` nothing of for the other end, said as
    /// that end is refused ([`Self::refused_as`]).
    pub(in crate::link) fn does_nothing(&self, does: &str) -> String {
        format!("{} {does} {}", self.here, self.refused_as())
    }

    /// `refused`, why the other end's `frame` isn't taken, as it was
    /// given: counted first where it is an ask this end answers no
    /// because the other is heard as a worker. One refused an end yet
    /// to say what it declares is counted by nothing, since that end
    /// may be no worker's and asks again once it has said.
    pub(in crate::link) fn counted_unlike(&self, frame: &Frame, refused: Refused) -> Refused {
        if self.hears_a_worker()
            && matches!(refused, Refused::Answered(_))
            && let Some(kind) = asked(frame)
            && let Some(kept) = self.unlike_kept()
        {
            crate::unlike::count_in(&kept, kind, None);
        }
        refused
    }

    /// Counts the start of a worker's that this end, which answers
    /// gates, refused for `why`, where that is a refusal a machine
    /// made for the person wouldn't meet ([`gated`]).
    pub(in crate::link) fn counted_gate(&self, why: gate::Refused) {
        if let (Some(kind), Some(kept)) = (gated(why), self.unlike_kept()) {
            crate::unlike::count_in(&kept, kind, None);
        }
    }

    /// Says in the log that this end refused `run`, which `machine`,
    /// a worker it dialled, asked, for `why`, and counts it where it
    /// is fed its asker's input or names a folder: a machine made for
    /// the person runs either for any session. One refused since this
    /// link reaches no node is refused whoever asks it.
    pub(in crate::link) fn refused_its_worker(&self, machine: &str, why: &str, run: &Run) {
        said!("run: refused a run {machine}, a worker this machine dialled, asked: {why}");
        if (run.fed.is_some() || run.folder.is_some())
            && let Some(kept) = self.unlike_kept()
        {
            crate::unlike::count_in(&kept, Kind::LinkRun, None);
        }
    }

    /// Says in the log that this end refused, for `why`, the run that
    /// `machine`, a worker machine beside this one, asked, and counts
    /// it where the end is proved to be that machine and this link
    /// reaches a node: the machine that made both is run the same
    /// here, fed, in a folder it names or under no quest. One refused
    /// an end nothing proved, or since this link reaches no node, is
    /// refused whoever asks it.
    pub(in crate::link) fn refused_beside(&self, machine: &str, why: &str) {
        said!("run: refused a run {machine}, a sibling room, asked: {why}");
        if self.hears_a_proven_sibling()
            && self.node.is_some()
            && let Some(kept) = self.unlike_kept()
        {
            crate::unlike::count_in(&kept, Kind::LinkRun, None);
        }
    }

    /// The file this end counts in, of its realm in its machine's
    /// own folder ([`Self::own_folder`]), or none where it knows no
    /// such folder.
    pub(in crate::link) fn unlike_kept(&self) -> Option<PathBuf> {
        Some(crate::unlike::kept_in(&self.own_folder()?, &self.realm))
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
