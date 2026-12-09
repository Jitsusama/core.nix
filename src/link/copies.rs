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
use std::io;
use std::sync::OnceLock;

use super::Frame;
use crate::store::Store;

/// The name this process's node was started with for the machine
/// that keeps copies, none where it was started without the word:
/// set once, by the node as it starts ([`node_started`]), and never
/// in a process that is only a link that came in.
static STARTED_WITH: OnceLock<Option<String>> = OnceLock::new();

/// Holds for this process that its node was started told `name` is
/// the machine that keeps copies, or told of none. The node says it
/// once, as it starts, so its own links go by its start word and
/// read no store for it ([`told_to`]).
pub fn node_started(name: Option<&str>) {
    let _ = STARTED_WITH.set(name.map(str::to_owned));
}

/// The name a link goes by as that of the machine that keeps copies:
/// what its process's node was started with (`here`), or, in a
/// process that is no node's, what the node kept in `store`
/// ([`Store::copies_named`]), which a link that comes in reads since
/// it never hears its node's start line.
pub(super) fn told_to(
    here: Option<&Option<String>>,
    store: &impl Store,
) -> io::Result<Option<String>> {
    match here {
        Some(started) => Ok(started.clone()),
        None => store.copies_named(),
    }
}

/// Whether a far end that said hello as `said`, over any way but
/// the dial held to the machine that keeps copies, may be let in:
/// it is refused that machine's name, with why. That machine is
/// reached by its own dial alone, of which no record is kept, so
/// a link let in under its name by another way would take its claim
/// and write a record of it that placement and carries then read.
/// The names are held alike whatever the case of their letters, as
/// a disk that folds case keeps one record for both. Nothing is
/// kept or moved in `store` by the refusal: every mark under that
/// name is the copies machine's own. Where the name can't be read
/// the link is let in and the log says so, since refusing there
/// would refuse every link of the machine on one bad read; the
/// node's own links never read it, so only a link that comes in
/// can be let in so.
pub(super) fn its_own_dial_alone(store: &impl Store, said: &str) -> Result<(), String> {
    match told_to(STARTED_WITH.get(), store) {
        Ok(Some(told)) if told.eq_ignore_ascii_case(said) => {
            Err(crate::declared::controls_escaped(&format!(
                "{said} said hello over a way that is not the dial held to a file of keys, \
                 and this node is told that {told} is the machine that keeps copies of the \
                 quests this machine shares, which is reached by that dial alone: the link \
                 is refused, and nothing is kept or moved under that name"
            )))
        }
        Ok(_) => Ok(()),
        Err(error) => {
            said!(
                "{}",
                crate::declared::controls_escaped(&format!(
                    "the name this node is told the machine that keeps copies of the \
                     quests this machine shares says can't be read ({error}), so {said} is \
                     let in unasked whether that name is its own"
                ))
            );
            Ok(())
        }
    }
}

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
