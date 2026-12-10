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
use std::sync::OnceLock;

use super::Frame;
use crate::store::Store;

/// What keeps a refusal of the name of the machine that keeps
/// copies, given the name the far end said and why it was refused.
type Keeping = Box<dyn Fn(&str, &str) + Send + Sync>;

/// What each link of this process does as it refuses a far end the
/// name of the machine that keeps copies ([`its_own_dial_alone`]),
/// where the process said ([`keep_refusals_by`]). A link that comes
/// in is a process of its own: why it ended is said to its far end
/// alone, and only once that end has gone or said more, so it keeps
/// the refusal where its machine reads it, as it refuses. A node
/// says none: its log says what its own links refuse.
static REFUSALS: OnceLock<Keeping> = OnceLock::new();

/// Has each link of this process hand `keep` the name a far end
/// said, and why, as it is refused the name of the machine that
/// keeps copies. Said once a process; a later word is not heard.
pub fn keep_refusals_by(keep: impl Fn(&str, &str) + Send + Sync + 'static) {
    let _ = REFUSALS.set(Box::new(keep));
}

/// Whether `name` is the one this node is told the machine that
/// keeps copies says, whatever the case of its letters: nothing is
/// kept or moved under such a name by any way but that machine's
/// own dial, which names none ([`its_own_dial_alone`]).
#[must_use]
pub fn says_its_name(store: &impl Store, name: &str) -> bool {
    (store.copies_named()).is_some_and(|told| told.eq_ignore_ascii_case(name))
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
/// name is the copies machine's own. The name is the one `store`
/// says its node is told ([`Store::copies_named`]), which it holds
/// for its process and reads from no file: there is no read to
/// fail, so no link is let in unasked.
pub(super) fn its_own_dial_alone(store: &impl Store, said: &str) -> Result<(), String> {
    match store.copies_named() {
        Some(told) if told.eq_ignore_ascii_case(said) => {
            let why = crate::declared::controls_escaped(&format!(
                "{said} said hello over a way that is not the dial held to a file of keys, \
                 and this node is told that {told} is the machine that keeps copies of the \
                 quests this machine shares, which is reached by that dial alone: the link \
                 is refused, and nothing is kept or moved under that name"
            ));
            if let Some(keep) = REFUSALS.get() {
                keep(said, &why);
            }
            Err(why)
        }
        _ => Ok(()),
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
        | Frame::Unbegun { .. }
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
