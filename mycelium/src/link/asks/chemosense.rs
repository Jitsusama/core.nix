//! A chemosense the other end asks of this machine's node: which of
//! its quests say a need's words, for a session of the asking
//! machine ([`crate::wire::Chemosense`]). The ask as it crosses, from
//! a node to the link it hands it and over the link in its frame,
//! and the end's answer, handed on to what answers it
//! ([`crate::link::hyphae::chemosense`]) with how the asking end stands to this
//! one.

use serde::{Deserialize, Serialize};

use crate::link::asks::quests::{Beside, no_quest_beside, stands_beside};
use crate::link::hyphae::Between;
use crate::link::hyphae::chemosense::Stands;
use crate::link::hyphae::reader::Reader;
use crate::link::{End, Here, Lending};
use crate::store::Store;

/// A chemosense as one machine's node asks it of another's
/// ([`Frame::Chemosense`]).
///
/// [`Frame::Chemosense`]: crate::link::Frame::Chemosense
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sought {
    /// The words and the rows, as the socket's own ask says them and
    /// held to its bounds by the end that answers. Its keys are the
    /// socket's, and one this build doesn't know makes the frame one
    /// this end can't read.
    pub asked: crate::wire::Chemosense,
    /// Who asked the asking end's node, in its words, which the
    /// answering end's log says and nothing weighs.
    pub by: String,
    /// Where the session that asked runs on the asking end's
    /// machine, as `held`, `below` and `session`, each left out
    /// where its node says none.
    #[serde(flatten)]
    pub reader: Reader,
}

impl<S: Store> End<S> {
    /// Answers a chemosense the other end asks of this machine's
    /// node, away from the link's own work
    /// ([`Answering::chemosense`]): only where the other end
    /// is a worker of this machine or a machine its node made, as
    /// for a lend, its ask names the hold its asker runs in, and
    /// this end takes that word of it ([`Sensing::untaken`]); or
    /// where it is a worker beside this one whose link proved its
    /// name ([`stands_beside`]) and its ask names a hold, which this
    /// machine's node judges by its own book of starts, no fence
    /// the other said being weighed. Workers of one maker are of
    /// one realm, and one asks the others only while that maker
    /// says nothing. The machine that made this one is answered
    /// none, nor is any other end a link proves alone
    /// ([`Beside::Proved`]): such an end is read a hypha whose README
    /// names this machine's realm, and what a chemosense matches is
    /// bounded by no README.
    ///
    /// [`Answering::chemosense`]: crate::link::hyphae::Answering::chemosense
    /// [`Sensing::untaken`]: crate::link::asks::senses::Sensing::untaken
    pub(in crate::link) fn chemosense_here(&self, ask: u64, sought: Sought) {
        let (here, other) = (&self.here, &self.other);
        let beside = if matches!(self.lender, Lending::NotToIt) {
            let homed = &self.homed;
            stands_beside((homed.here, homed.there), homed.made, self.proved())
        } else {
            Beside::Given
        };
        let unanswered = if matches!(beside, Beside::Neither | Beside::Proved) {
            Some(format!(
                "{here} answers a chemosense only for its workers, the machines it made and \
                 the workers beside it, and {other} is none of them"
            ))
        } else {
            no_quest_beside(beside, matches!(self.homed.here, Here::Held), here, other)
        };
        let untaken = if matches!(beside, Beside::Is) {
            None
        } else {
            self.sensing.untaken().map(str::to_owned)
        };
        let stands = Stands {
            unanswered,
            untaken,
            node: self.node.clone(),
        };
        let between = Between {
            here: self.here.clone(),
            other: self.other.clone(),
        };
        let answering = self.answering.clone();
        // The link outlives this call, so its loop is there to send it.
        let reply = move |reply| {
            let _ = answering.send((ask, reply));
        };
        self.hyphae.chemosense(&stands, between, sought, reply);
    }
}
