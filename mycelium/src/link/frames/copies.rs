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
//!
//! A node may be told instead that the machine dials it, and lets
//! it in by a key whose line says so ([`dials_in_as`]). Less still
//! crosses that link ([`Side::DialledIn`]): this end says its
//! hello, what its machine is and a quest's open view it asks of
//! that machine, and takes that machine's hello, what it says of
//! its machine and its answer to such an ask. Nothing is said of
//! a quest either way: what that machine holds is asked of it, a
//! view at a time, and whatever else this machine's node asks of
//! it is answered at this end ([`asked_its_view_alone`]). Where
//! it refuses such an ask, its words are said on to the asker as
//! its own, cut and escaped ([`refusal_said`]).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::link::{Frame, Hello};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// What keeps a refusal of the name of the machine that keeps
/// copies, given the name the far end said, cut and its controls
/// escaped as the refusal says it, and why it was refused.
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
/// ([`Membership::keeps_copies`]), and is refused over every
/// other way; and a far end let in by such a key that says any
/// other name is refused too, so a line of the file of keys that
/// gives the word to another name makes no plain link of it. The
/// name by such a key is let in only where that key is pinned to
/// it, which `keyed_to` says beside `by_its_key`, whether the
/// key's line has the word ([`Membership::keyed_to`]): a
/// key pinned to another name is refused the name here, ahead of
/// the refusal that would keep why under the name, and so is one
/// that names no machine it is pinned to, which no membership
/// says with the word today and which would let any far end in
/// under the name. All else such a key's line holds its
/// far end to is asked after this, and refuses in its own words,
/// a machine held off among them, which reads its hold by them. A
/// node told of no such machine asks nothing here, and a link's
/// started-with word alone changes nothing.
///
/// [`Membership::keeps_copies`]: crate::link::membership::Membership::keeps_copies
/// [`Membership::keyed_to`]: crate::link::membership::Membership::keyed_to
pub(in crate::link) fn its_own_way_alone(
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
             hyphae this machine shares, which is reached by that dial alone: the link \
             is refused, and nothing is kept or moved under that name"
        ),
        (_, Some(told)) if by_its_key && told == said => match (keyed_to, another) {
            (Some(_), None) => return Ok(()),
            (None, _) => format!(
                "{shown} said hello over a link let in by a key whose line says its machine \
                 keeps copies of the hyphae shared with it, and that key is pinned to no \
                 name, so it lets in none: this node is told that {told} is the machine \
                 that keeps copies of the hyphae shared with this machine, so the link is \
                 refused, and nothing is kept or moved under that name"
            ),
            (Some(_), Some(far)) => format!(
                "{shown} said hello over a link let in by a key whose line says its machine \
                 keeps copies of the hyphae shared with it, and that key is pinned to {far}, \
                 which lets in no other name: this node is told that {told} is the machine \
                 that keeps copies of the hyphae shared with this machine, so the link is \
                 refused, and nothing is kept or moved under that name"
            ),
        },
        (_, Some(told)) if by_its_key => format!(
            "{shown} said hello over a link let in by a key whose line says its machine \
             keeps copies of the hyphae shared with it, and this node is told that the \
             machine that keeps copies of the hyphae shared with this machine says {told}, \
             letter for letter: the link is refused, and nothing is kept or moved under \
             either name"
        ),
        (_, Some(told)) if told.eq_ignore_ascii_case(said) => format!(
            "{shown} said hello over a way that is not a link let in by a key whose line \
             says its machine keeps copies, and this node is told that {told} is the \
             machine that keeps copies of the hyphae shared with this machine, which \
             dials this node and is let in by such a key alone: the link is refused, \
             and nothing is kept or moved under that name"
        ),
        _ => return Ok(()),
    };
    let why = crate::declared::controls_escaped(&why);
    if let Some(keep) = REFUSALS.get() {
        // Kept as the refusal says it: the far end chose each
        // letter, and whoever reads the line may print it.
        keep(&crate::declared::controls_escaped(&shown), &why);
    }
    Err(why)
}

/// Whether a record is kept of what a link's far end says of its
/// machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::link) enum Record {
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
pub(in crate::link) fn dials_in_as(store: &impl Store, by_its_key: bool, said: &str) -> Record {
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
pub(in crate::link) fn record_left_taken_away(store: &impl Store, name: &str) {
    match store.remove_machine(name) {
        Ok(false) => {}
        Ok(true) => said!(
            "the record an earlier link left of {name} is taken away: {name} is let in as \
             the machine that keeps copies of the hyphae shared with this machine, by a \
             key whose line says so, and no record is kept of that machine, so no work is \
             placed on it and no session is carried to it"
        ),
        Err(error) => said!(
            "the record an earlier link left of {name} can't be taken away ({error}), so \
             it reads as that link left it, though {name} is let in as the machine that \
             keeps copies of the hyphae shared with this machine"
        ),
    }
}

/// Lets go of each session an earlier link kept here as `name`'s,
/// the machine that keeps copies at the other end of a link, as
/// that link is let in at this `side` of it, and says how many
/// went and how many could not. That link ended with them marked
/// out of reach, and nothing after settles them: this link takes
/// no word of a session, and the sweep of machines no record is
/// kept of leaves one whose link stands
/// ([`crate::store::let_go_unrecorded`]). They are those kept
/// under the name letter for letter, as a record is: the far end
/// has said that name so, by the dial or the key held to it,
/// before this is asked.
pub(in crate::link) fn sessions_left_let_go(store: &impl Store, name: &str, side: Side) {
    let kept = || {
        (store.presences().iter())
            .filter(|one| one.elsewhere.as_deref() == Some(name))
            .count()
    };
    let before = kept();
    if before == 0 {
        return;
    }
    crate::store::let_go(store, name, |_| false);
    let left = kept();
    if left < before {
        said!(
            "an earlier link kept {} of {name}'s sessions here, which are let go: {name} \
             is linked as {}, and nothing it says of a session is taken over that link",
            before - left,
            side.whose()
        );
    }
    if left > 0 {
        said!(
            "{left} of {name}'s sessions an earlier link kept here can't be let go, and \
             read as out of reach while its link stands: {name} is linked as {}, and \
             nothing it says of a session is taken over that link",
            side.whose()
        );
    }
}

/// What the log says once as such a link is let in
/// ([`dials_in_as`]).
pub(in crate::link) fn kept_out_said(name: &str) -> String {
    format!(
        "{name} is linked as the machine this node is told keeps copies of the hyphae \
         shared with this machine, let in by a key whose line says so: no record of it \
         is kept, so no work is placed on it and no session is carried to it, and \
         nothing crosses its link but each end's hello, what each says of its machine, \
         a hypha's open view asked of it and its answer"
    )
}

/// The other end's hello as taken over the link of the machine
/// this node is told keeps copies and dials it (`record` left
/// out). That link came in by a key a hand pinned to its name, the
/// one pin whose word that its way in releases this machine would
/// stand, and that machine made nobody: so its `releases` reads as
/// unsaid to all that reads the hello after, whatever this
/// machine's record of its maker names, and the log says so. It
/// is the one word of its hello that would change what this end
/// keeps or tells; what else it says it carries opens only asks
/// this end does not send it and frames this end lets go.
pub(in crate::link) fn made_nobody(other: Hello, record: Record) -> Hello {
    if !(record == Record::LeftOut && other.releases) {
        return other;
    }
    said!(
        "{} says its way in releases this machine, over the link that lets it in as the \
         machine this node is told keeps copies of the hyphae shared with this machine: \
         that word is taken as unsaid, so it made nobody here and is told of no handover",
        other.machine
    );
    Hello {
        releases: false,
        ..other
    }
}

/// Why `other`, the machine this node is told keeps copies and
/// dials it, is not asked what this machine's node asks of it,
/// which is anything but a quest's open view: the words are fixed
/// but for its name, and end in `asked_none`, the words by which
/// this machine's node, asking after a quest, knows that machine
/// was asked nothing and counts it as not asked, no failure of it
/// or of this machine. Any other ask comes back to its asker as
/// this refusal.
pub(super) fn asked_its_view_alone(other: &str, asked_none: &str) -> String {
    format!(
        "{other} is the machine this node is told keeps copies of the hyphae shared with \
         this machine, and is asked a hypha's open view and nothing else: its link \
         carries each end's hello, what each says of its machine, that ask and its \
         answer, and no more, {asked_none}"
    )
}

/// Whether `reply` is what an ask for a quest's open view is
/// answered: the quest's record, or why none is given. Which
/// quest and which view it answers, its asker judges.
pub(super) const fn answers_a_view(reply: &Reply) -> bool {
    matches!(reply, Ok(Response::Hypha(_)) | Err(_))
}

/// The most characters of a refusal the machine that keeps copies
/// answered that its asker is told ([`refusal_said`]).
pub(super) const REFUSAL_MOST: usize = 200;

/// What the asker of a quest's open view is told where `other`,
/// the machine this node is told keeps copies and dials it,
/// refused the ask in the words `why`. How long those words are
/// and what is in them are that machine's to choose, so they are
/// said on as its own and no further than [`REFUSAL_MOST`]
/// characters, each control character, separator of lines and
/// format character escaped as it is counted
/// ([`crate::declared::controls_escaped`]), with words of this
/// end's before and after them. So a refusal that machine words
/// to open or to end as one this machine's node reads for more
/// than its words (a promise that nothing started, a machine
/// asked nothing) reads as neither.
pub(in crate::link) fn refusal_said(other: &str, why: &str) -> String {
    let mut said = String::new();
    let mut kept = 0;
    let mut whole = true;
    for letter in why.chars() {
        let shown = crate::declared::controls_escaped(letter.encode_utf8(&mut [0; 4]));
        kept += shown.chars().count();
        if kept > REFUSAL_MOST {
            whole = false;
            break;
        }
        said.push_str(&shown);
    }
    let cut = if whole { "" } else { ", cut short here" };
    format!(
        "{other} refused a hypha's open view asked of it, in its own words{cut} ({said}): \
         it is the machine this node is told keeps copies of the hyphae shared with this \
         machine, and what it answers is said on as its words and no more"
    )
}

/// What the asker of a quest's open view is told where `other`,
/// the machine this node is told keeps copies and dials it,
/// answered its ask with something of another shape, which is let
/// go.
pub(super) fn no_view_answered(other: &str) -> String {
    format!(
        "{other} answered a hypha's open view asked of it as no hypha is answered, which \
         is let go: it is the machine this node is told keeps copies of the hyphae \
         shared with this machine, and nothing it says is taken but its hello, what it \
         says of its machine and its answer to such an ask"
    )
}

/// Which end of a link with the machine that keeps copies this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The end that dialled that machine, by the dial held to a
    /// file of keys: it keeps copies of the quests this machine
    /// shares, so what each end says of a quest crosses.
    Dialled,
    /// The end that machine dialled, let in by a key whose line
    /// says so at a node told its name ([`dials_in_as`]): it keeps
    /// copies of the quests shared with this machine, and is asked
    /// a quest's open view.
    DialledIn,
}

impl Side {
    /// The end `dialled` by the held dial, the end whose `record`
    /// is left out, or neither: a link of any other machine.
    pub(in crate::link) const fn of(dialled: bool, record: Record) -> Option<Self> {
        match (dialled, record) {
            (true, _) => Some(Self::Dialled),
            (false, Record::LeftOut) => Some(Self::DialledIn),
            (false, Record::Kept) => None,
        }
    }

    /// What the log calls the machine at the other end.
    const fn whose(self) -> &'static str {
        match self {
            Self::Dialled => "the machine that keeps copies of the hyphae this machine shares",
            Self::DialledIn => {
                "the machine this node is told keeps copies of the hyphae shared with this \
                 machine"
            }
        }
    }

    /// What the log says is taken of what that machine says.
    const fn taken(self) -> &'static str {
        match self {
            Self::Dialled => "its hello, what it says of its machine and what it says of a hypha",
            Self::DialledIn => {
                "its hello, what it says of its machine and its answer to a hypha's open \
                 view this end asked of it"
            }
        }
    }
}

/// Which way a frame goes over a link, as an end sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// This end says it.
    Said,
    /// The other end said it.
    Heard,
}

/// Whether `frame` is of a kind that crosses a link with the machine
/// that keeps copies, at the end `side` of it and going `way`. The
/// arms that answer anything but no are the whole of what crosses,
/// and every kind is named, so one added later crosses nowhere
/// until it is laid in an arm here. Either way and at either end:
/// a hello and what an end says of its machine. At the end that
/// dialled that machine, either way: what is said of a quest,
/// held to what an open view reads where it is said
/// ([`crate::share::exchange`]). At the end that machine dialled:
/// this end says a quest asked of it, which is held to an open
/// view where it is asked, and takes its answer, which is held
/// to an ask this end sent and to a quest's record or a refusal
/// where it is heard.
pub(in crate::link) const fn crosses(frame: &Frame, side: Side, way: Way) -> bool {
    match frame {
        Frame::Hello(_) | Frame::Machine(_) => true,
        Frame::Share(_) => matches!(side, Side::Dialled),
        Frame::Hypha { .. } => matches!((side, way), (Side::DialledIn, Way::Said)),
        Frame::Started { .. } => matches!((side, way), (Side::DialledIn, Way::Heard)),
        Frame::Have { .. }
        | Frame::Message { .. }
        | Frame::Presence { .. }
        | Frame::Patch { .. }
        | Frame::Ended { .. }
        | Frame::Away { .. }
        | Frame::Back { .. }
        | Frame::Bidding { .. }
        | Frame::Arrangement { .. }
        | Frame::EndedHere { .. }
        | Frame::Start { .. }
        | Frame::Steer { .. }
        | Frame::Update { .. }
        | Frame::Stood { .. }
        | Frame::Stays { .. }
        | Frame::Stops { .. }
        | Frame::StartsOf { .. }
        | Frame::Unbegun { .. }
        | Frame::Regrow { .. }
        | Frame::Weigh { .. }
        | Frame::Stands { .. }
        | Frame::Uses { .. }
        | Frame::Sessions { .. }
        | Frame::Settle { .. }
        | Frame::LayAhead(_)
        | Frame::SettleLanded(_)
        | Frame::Moves { .. }
        | Frame::Lands(_)
        | Frame::Secret { .. }
        | Frame::Take { .. }
        | Frame::Carry { .. }
        | Frame::End { .. }
        | Frame::Follow { .. }
        | Frame::Replies(_)
        | Frame::JoinBack(_)
        | Frame::Run { .. }
        | Frame::Ran { .. }
        | Frame::Taken { .. }
        | Frame::Unrun { .. }
        | Frame::Feed { .. }
        | Frame::FeedTaken { .. }
        | Frame::Entries { .. }
        | Frame::Entered { .. }
        | Frame::Unentries { .. }
        | Frame::Lend { .. }
        | Frame::Lent { .. }
        | Frame::Unlend { .. }
        | Frame::Senses(_)
        | Frame::Chemosense { .. }
        | Frame::HandedOver
        | Frame::Carries { .. }
        | Frame::Hands(_)
        | Frame::Ways { .. }
        | Frame::Watched { .. }
        | Frame::Got { .. }
        | Frame::SwearBy { .. }
        | Frame::Sworn { .. } => false,
    }
}

/// What one link's log said of the frames the machine that keeps
/// copies said that aren't taken.
#[derive(Debug, Default)]
pub(in crate::link) struct Untaken {
    /// That machine, as its link names it, once a frame of its was
    /// let go.
    other: String,
    /// What the log calls that machine, by the end this is
    /// ([`Side`]).
    whose: &'static str,
    /// How many of each kind were let go and unsaid, past the first
    /// frame of all, which was said.
    counted: BTreeMap<&'static str, u64>,
}

impl Untaken {
    /// Lets go a frame of `kind` that `other` said: the first on its
    /// link is said in the log, and each after it is counted.
    pub(super) fn heard(&mut self, other: &str, side: Side, kind: &'static str) {
        if self.other.is_empty() {
            other.clone_into(&mut self.other);
            self.whose = side.whose();
            said!(
                "{other}, {}, said a frame of the kind {kind}, which is let go unanswered: \
                 nothing it says is taken but {}, and those let go after this one are \
                 counted as the link ends",
                self.whose,
                side.taken()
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
            "{}'s link, that of {}, ended with more frames it said let go unanswered after \
             the first: {}",
            self.other,
            self.whose,
            kinds.join(", ")
        );
    }
}
