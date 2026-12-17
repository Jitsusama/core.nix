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
    /// says nothing. Any other end a link proves
    /// ([`Beside::Proved`]), the machine that made this one among
    /// them, is answered for a session its ask names too, by its
    /// hold or, where it runs in none, by its id alone, by the same
    /// book: this machine gave it nothing, so its node is asked of
    /// the hyphae whose README names this machine's realm alone
    /// ([`Stands::of_realm`]), as such an end is read a hypha by its
    /// id. An end nothing proves is answered none.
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
        let unanswered = if matches!(beside, Beside::Neither) {
            Some(format!(
                "{here} answers {other} a chemosense only over a link it proves, for a \
                 session the ask names: ask from a session its node holds"
            ))
        } else {
            no_quest_beside(beside, matches!(self.homed.here, Here::Held), here, other)
        };
        // A proved name is the stronger proof, as for a hypha asked.
        let untaken = if matches!(beside, Beside::Is | Beside::Proved) {
            None
        } else {
            self.sensing.untaken().map(str::to_owned)
        };
        let stands = Stands {
            unanswered,
            untaken,
            of_realm: matches!(beside, Beside::Proved),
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
