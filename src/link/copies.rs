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
/// name of the machine that keeps copies ([`its_own_way_alone`]),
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
/// own dial, which names none ([`its_own_way_alone`]).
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
///
/// A node may be told instead that the machine dials it
/// ([`Store::copies_dials_in`]). Then a far end that says that
/// name, letter for letter, is let in by the one link `by_its_key`
/// says came in by a key whose line says its machine keeps copies,
/// a hand's line and never a way's
/// ([`super::Membership::keeps_copies`]), and is refused over every
/// other way; and a far end let in by such a key that says any
/// other name is refused too, so a line of the file of keys that
/// gives the word to another name makes no plain link of it. The
/// name by such a key is let in only where that key is pinned to
/// it, which `keyed` says beside whether the key's line has the
/// word ([`super::Membership::keyed_to`]): a key pinned to another
/// name is refused the name here, ahead of the refusal that would
/// keep why under the name. All else such a key's line holds its
/// far end to is asked after this, and refuses in its own words,
/// a machine held off among them, which reads its hold by them. A
/// node told of no such machine asks nothing here, and a link's
/// started-with word alone changes nothing.
pub(super) fn its_own_way_alone(
    store: &impl Store,
    said: &str,
    (by_its_key, keyed_to): (bool, Option<&str>),
) -> Result<(), String> {
    // The name a key is pinned to is its line's, a name a machine's
    // record is kept under; cut all the same, as the name said is.
    let another: Option<String> = (keyed_to.filter(|far| *far != said)).map(|far| {
        far.chars()
            .take(crate::store::folders::COPIES_NAME_MOST)
            .collect()
    });
    // Said no longer than a name a node may be told: a far end
    // chooses its own, and what is kept of a refusal is paced by
    // lines that stay short.
    let shown: String = (said.chars())
        .take(crate::store::folders::COPIES_NAME_MOST)
        .collect();
    let why = match (store.copies_named(), store.copies_dials_in()) {
        (Some(told), _) if told.eq_ignore_ascii_case(said) => format!(
            "{shown} said hello over a way that is not the dial held to a file of keys, \
             and this node is told that {told} is the machine that keeps copies of the \
             quests this machine shares, which is reached by that dial alone: the link \
             is refused, and nothing is kept or moved under that name"
        ),
        (_, Some(told)) if by_its_key && told == said => match another {
            None => return Ok(()),
            Some(far) => format!(
                "{shown} said hello over a link let in by a key whose line says its machine \
                 keeps copies of the quests shared with it, and that key is pinned to {far}, \
                 which lets in no other name: this node is told that {told} is the machine \
                 that keeps copies of the quests shared with this machine, so the link is \
                 refused, and nothing is kept or moved under that name"
            ),
        },
        (_, Some(told)) if by_its_key => format!(
            "{shown} said hello over a link let in by a key whose line says its machine \
             keeps copies of the quests shared with it, and this node is told that the \
             machine that keeps copies of the quests shared with this machine says {told}, \
             letter for letter: the link is refused, and nothing is kept or moved under \
             either name"
        ),
        (_, Some(told)) if told.eq_ignore_ascii_case(said) => format!(
            "{shown} said hello over a way that is not a link let in by a key whose line \
             says its machine keeps copies, and this node is told that {told} is the \
             machine that keeps copies of the quests shared with this machine, which \
             dials this node and is let in by such a key alone: the link is refused, \
             and nothing is kept or moved under that name"
        ),
        _ => return Ok(()),
    };
    let why = crate::declared::controls_escaped(&why);
    if let Some(keep) = REFUSALS.get() {
        keep(&shown, &why);
    }
    Err(why)
}

/// Whether a record is kept of what a link's far end says of its
/// machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Record {
    /// As of any machine that links.
    Kept,
    /// None: it is the machine this node is told keeps copies and
    /// dials it ([`dials_in_as`]).
    LeftOut,
}

/// Whether a record is kept of the machine that said hello as
/// `said`, which none is where both hold: this node is told that
/// name is what the machine that
/// keeps copies of the quests shared with this machine says where
/// it dials this one ([`Store::copies_dials_in`]), and `by_its_key`
/// says the link came in by a key whose line says its machine keeps
/// copies. Both, and never the link's word alone: that is the word
/// of whoever starts that end, and the name is the node's own start
/// line's. The node hands every machine its store holds to
/// placement and to carries, so a record kept as ready would have
/// work placed on a machine that takes none.
pub(super) fn dials_in_as(store: &impl Store, by_its_key: bool, said: &str) -> Record {
    if by_its_key && store.copies_dials_in().is_some_and(|told| told == said) {
        Record::LeftOut
    } else {
        Record::Kept
    }
}

/// Takes away the record an earlier link left of `name`, the
/// machine this node is told keeps copies and dials it
/// ([`dials_in_as`]), as its link is let in: one left by a link
/// from before the node was told, or by an older build. Removed by
/// the name the node was told, which the far end has just said
/// letter for letter. One that can't be taken away is said and
/// left, and this link writes it back as ready no more: the link
/// is worth more than the record.
pub(super) fn record_left_taken_away(store: &impl Store, name: &str) {
    match store.remove_machine(name) {
        Ok(false) => {}
        Ok(true) => said!(
            "the record an earlier link left of {name} is taken away: {name} is let in as \
             the machine that keeps copies of the quests shared with this machine, by a \
             key whose line says so, and no record is kept of that machine, so no work is \
             placed on it and no session is carried to it"
        ),
        Err(error) => said!(
            "the record an earlier link left of {name} can't be taken away ({error}), so \
             it reads as that link left it, though {name} is let in as the machine that \
             keeps copies of the quests shared with this machine"
        ),
    }
}

/// What the log says once as such a link is let in
/// ([`dials_in_as`]).
pub(super) fn kept_out_said(name: &str) -> String {
    format!(
        "{name} is linked as the machine this node is told keeps copies of the quests \
         shared with this machine, let in by a key whose line says so: no record of it \
         is kept, so no work is placed on it and no session is carried to it, and \
         all else crosses its link as any machine's"
    )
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
        | Frame::Stops { .. }
        | Frame::Unbegun { .. }
        | Frame::Secret { .. }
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
