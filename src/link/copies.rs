//! What crosses a link with the machine that keeps copies of the
//! quests this machine shares.
//!
//! That machine is reached to hold what an open view of each quest
//! reads, so a view elsewhere reads it while this machine sleeps.
//! Nothing else is its to hear or to say, yet until this rule it was
//! told each message and each presence as any worker is, and what it
//! said of sessions was weighed as a worker's. So over that link
//! each end's hello, what each says of its machine and what each
//! says of a quest cross, and no frame of another kind is sent or
//! taken ([`crosses`]). Every kind is named there, so one added
//! later is held back until it is said to cross.
//!
//! A frame of another kind that it says is let go unanswered, so an
//! ask it sends waits out its own time. The first is said in the log
//! with its kind and the rest are counted by kind, and the count is
//! said as the link ends ([`Untaken`]): its node says such frames as
//! any node does, so a line each would be most of a log.

use std::collections::BTreeMap;

use super::Frame;

/// Whether `frame` is of a kind that crosses a link with the machine
/// that keeps copies, either way: a hello, what an end says of its
/// machine, and what it says of a quest. What is said of a quest is
/// held to what an open view reads where it is said
/// ([`crate::share::exchange`]).
pub(super) const fn crosses(frame: &Frame) -> bool {
    match frame {
        Frame::Hello(_) | Frame::Machine(_) | Frame::Share(_) => true,
        Frame::Have { .. }
        | Frame::Message { .. }
        | Frame::Presence { .. }
        | Frame::Patch { .. }
        | Frame::Ended { .. }
        | Frame::Start { .. }
        | Frame::Steer { .. }
        | Frame::Update { .. }
        | Frame::Stood { .. }
        | Frame::Stays { .. }
        | Frame::Take { .. }
        | Frame::Carry { .. }
        | Frame::End { .. }
        | Frame::Follow { .. }
        | Frame::Replies(_)
        | Frame::Run { .. }
        | Frame::Ran { .. }
        | Frame::Taken { .. }
        | Frame::Unrun { .. }
        | Frame::Lend { .. }
        | Frame::Lent { .. }
        | Frame::Unlend { .. }
        | Frame::Hypha { .. }
        | Frame::Senses(_)
        | Frame::Started { .. }
        | Frame::HandedOver
        | Frame::Carries { .. }
        | Frame::Hands(_)
        | Frame::Ways { .. } => false,
    }
}

/// What one link's log said of the frames the machine that keeps
/// copies said that aren't taken.
#[derive(Debug, Default)]
pub(super) struct Untaken {
    /// That machine, as its link names it, once a frame of its was
    /// let go.
    other: String,
    /// How many of each kind were let go and unsaid, past the first
    /// frame of all, which was said.
    counted: BTreeMap<&'static str, u64>,
}

impl Untaken {
    /// Lets go a frame of `kind` that `other` said: the first on its
    /// link is said in the log, and each after it is counted.
    pub(super) fn heard(&mut self, other: &str, kind: &'static str) {
        if self.other.is_empty() {
            other.clone_into(&mut self.other);
            said!(
                "{other}, the machine that keeps copies of the quests this machine shares, \
                 said a frame of the kind {kind}, which is let go unanswered: nothing it says \
                 is taken but its hello, what it says of its machine and what it says of a \
                 quest, and those let go after this one are counted as the link ends"
            );
            return;
        }
        *self.counted.entry(kind).or_default() += 1;
    }
}

impl Drop for Untaken {
    /// A link that ends with such frames counted says how many of
    /// each kind, so none goes untold.
    fn drop(&mut self) {
        if self.counted.is_empty() {
            return;
        }
        let kinds: Vec<String> = (self.counted.iter())
            .map(|(kind, count)| format!("{count} of the kind {kind}"))
            .collect();
        said!(
            "{}'s link, that of the machine that keeps copies of the quests this machine \
             shares, ended with more frames it said let go unanswered after the first: {}",
            self.other,
            kinds.join(", ")
        );
    }
}
