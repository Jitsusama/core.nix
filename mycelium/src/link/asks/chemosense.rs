//! A chemosense the other end asks of this machine's node: which of
//! its quests say a need's words, for a session of the asking
//! machine ([`crate::wire::Chemosense`]). The ask as it crosses, from
//! a node to the link it hands it and over the link in its frame,
//! and the end's answer, handed on to what answers it
//! ([`crate::link::hyphae::chemosense`]) with how the asking end stands to this
//! one.

use serde::{Deserialize, Serialize};

use crate::link::hyphae::Between;
use crate::link::hyphae::chemosense::Stands;
use crate::link::hyphae::reader::Reader;
use crate::link::{End, Lending};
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
    /// this end takes that word of it ([`Sensing::untaken`]). A
    /// machine beside this one, and the machine that made it, are
    /// answered none.
    ///
    /// [`Answering::chemosense`]: crate::link::hyphae::Answering::chemosense
    /// [`Sensing::untaken`]: crate::link::asks::senses::Sensing::untaken
    pub(in crate::link) fn chemosense_here(&self, ask: u64, sought: Sought) {
        let stands = Stands {
            given: !matches!(self.lender, Lending::NotToIt),
            untaken: self.sensing.untaken().map(str::to_owned),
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
