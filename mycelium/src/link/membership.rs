//! Membership: which machines a node links with. A link's two ends each
//! say who they are first, and each end's membership admits the other or
//! refuses it before anything else crosses.
//!
//! A machine's identity today is what SSH proved when the link was dialled,
//! so membership checks only what each end says of itself. When links run
//! over keys of their own, membership is where a realm's enrolled keys are
//! checked, behind the same trait.
//!
//! Each wrap of a membership says the whole of it again: one held
//! off, one a key proved, one whose key was pinned from a way and
//! one passed on. Where a machine's hold is kept is
//! `membership/held_off.rs`, the wrap that keeps copies is
//! `membership/keeps_copies.rs`, and its tests are
//! `membership/tests.rs`.

use std::sync::OnceLock;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

mod held_off;
mod keeps_copies;
mod passers;
mod withdrawn;

use held_off::{BY_A_WORD_ON, HELD_OFF_UNTIL};
pub use held_off::{HELD_OFF_MOST, HOLD_OFF, HeldOff, held_off_until};
pub use keeps_copies::{KeepsCopies, said_to_keep_copies};
pub use passers::{PassedOnBy, names_a_passer};
pub(crate) use withdrawn::withdrawn;

/// What this end of a link speaks; an end refuses one that speaks another.
pub const VERSION: u32 = 1;

/// What an end of a link says of itself, first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each says on the wire what an end knows of, apart, so an older end leaves it out"
)]
pub struct Hello {
    /// Its machine's name.
    pub machine: String,
    /// Its realm.
    pub realm: String,
    /// The link's version it speaks.
    pub version: u32,
    /// Whether it says what its machine is, and keeps what the other end
    /// says; an end older than this does neither, and would end a link
    /// that sent it.
    #[serde(default)]
    pub facts: bool,
    /// Whether it carries starts, asked of its machine's node and
    /// answered; an end older than this does neither, and would end a
    /// link that asked.
    #[serde(default)]
    pub starts: bool,
    /// Whether it carries steers, writing them into its sessions' inboxes
    /// and carrying talks' replies back; an end older than this does
    /// neither, and would end a link that sent one.
    #[serde(default)]
    pub steers: bool,
    /// Whether its way to the other end's machine can release that machine
    /// once it hands over, as a provider's program can a machine it lent;
    /// only an end that dialled one says so, and an end older than this
    /// is never handed over to.
    #[serde(default)]
    pub releases: bool,
    /// Whether it carries asks to update its machine, handing one to its
    /// node when its key proved who asked and refusing it otherwise; an
    /// end older than this does neither, and would end a link that asked.
    #[serde(default)]
    pub updates: bool,
    /// Whether it carries runs, handing one to its node when its key
    /// proved who asked and refusing it otherwise, and streaming back what
    /// it says; an end older than this does neither, and would end a link
    /// that asked.
    #[serde(default)]
    pub runs: bool,
    /// Whether it carries the person's carry of a quest's sessions off
    /// its machine, running the carry there when its key proved the
    /// machine and the asking end saw the person ask, and refusing it
    /// otherwise; an end older than this does neither, and would end a
    /// link that asked.
    #[serde(default)]
    pub carries: bool,
    /// Whether its node takes the carry a lane's starter asks of the
    /// machine the lane stands on, judging it by its own book; an end
    /// older than this drops who asks and would carry it as its
    /// maker's program's, so none is asked of it.
    #[serde(default)]
    pub carries_starts: bool,
    /// Whether it tells of the carries its machine's node ordered, and
    /// keeps those the other end tells of so the person sees them from
    /// here; an end older than this does neither, and would end a link
    /// that told it.
    #[serde(default)]
    pub shows: bool,
    /// Whether it carries an end of a session held on its machine, ending
    /// it there when its key proved the machine and the asker may end
    /// it, and refusing it otherwise; an end older than this does
    /// neither, and would end a link that asked.
    #[serde(default)]
    pub ends: bool,
    /// Whether it carries the end a starting cell asks of its own start,
    /// asking its node, which ends it only where it booked that start as
    /// an agent's relayed from the asking end's machine; an end older
    /// than this can't read who asks, and would end a link that asked.
    #[serde(default)]
    pub ends_starts: bool,
    /// Whether its node judges a reopening relayed to it, taking pi's
    /// bare resume of a session only where that session ended there; an
    /// end older than this takes one as any start, so none is asked of it.
    #[serde(default)]
    pub reopens: bool,
    /// Whether it carries lends of model calls, handing a worker's to its
    /// machine's lender and streaming back what it answers, and refusing
    /// every other machine's; an end older than this does neither, and
    /// would end a link that asked.
    #[serde(default)]
    pub lends: bool,
    /// Whether it keeps a session the other end parked as parked, its
    /// process gone and its address still there to send to, so it hears
    /// of one; an end older than this would take one as running.
    #[serde(default)]
    pub parks: bool,
    /// Whether its node runs the person's run sent to it as an agent's
    /// (`asked_by`) through a shell that reads no profile of its home and
    /// finds no tool there; an end older than this drops `asked_by` and
    /// runs it through the login shell, profile and all, so none is asked
    /// of it.
    #[serde(default)]
    pub plain_runs: bool,
    /// Whether it carries a fed run's input, taking each piece of it
    /// the other end says ([`Frame::Feed`](super::Frame::Feed)) for
    /// its node and saying when it takes one more; an end older than
    /// this reads no piece, so a run that is fed is not asked of it.
    #[serde(default)]
    pub feeds: bool,
    /// Whether it hands the lend it is handed on to its node, which lends
    /// its own sessions from it where it came from the machine that node
    /// borrows from; an end older than this would end a link that handed
    /// it one.
    #[serde(default)]
    pub hands: bool,
    /// Whether it takes a presence it was sent as what moved of it since
    /// ([`Frame::Patch`](super::Frame::Patch)), making it whole against
    /// the presence last heard; an end older than this would skip one and
    /// keep the presence it last had, so none is sent it.
    #[serde(default)]
    pub patches: bool,
    /// Whether it carries asks to take a signed build
    /// ([`Frame::Take`](super::Frame::Take)), handing one to its node
    /// when its key proved the machine whose node was asked and refusing
    /// it otherwise; an end older than this does neither, and would end
    /// a link that asked.
    #[serde(default)]
    pub takes: bool,
    /// Whether it carries asks to take pi as it carries other takes; an
    /// end older than this reads one as a take it can't read, which
    /// ends its link, so none is asked of it.
    #[serde(default)]
    pub takes_pi: bool,
    /// Whether it asks its node how the take of the build its
    /// machine runs went ([`Frame::Stood`](super::Frame::Stood)), or
    /// refuses it saying why; an end older than this skips the
    /// frame, as one it can't read, so the asker would wait on an
    /// answer that never comes, and none is asked of it.
    #[serde(default)]
    pub stood: bool,
    /// Whether it hands its node an ask to lay or lift the mark that
    /// keeps its machine on the build it runs
    /// ([`Frame::Stays`](super::Frame::Stays)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub stays: bool,
    /// Whether it hands its node the other end's ask whether an
    /// arrival began no session here
    /// ([`Frame::Unbegun`](super::Frame::Unbegun)), or refuses it
    /// saying why; an end older than this skips the frame, as one it
    /// can't read, so the asker would wait on an answer that never
    /// comes, and none is asked of it.
    #[serde(default)]
    pub unbegun: bool,
    /// Whether it hands its node the other end's ask to regrow a
    /// session its machine keeps the line of
    /// ([`Frame::Regrow`](super::Frame::Regrow)), or refuses it
    /// saying why; an end older than this skips the frame, as one it
    /// can't read, so the asker would wait on an answer that never
    /// comes, and none is asked of it.
    #[serde(default)]
    pub regrows: bool,
    /// Whether it weighs an arrival the other end would ask, as it
    /// would answer one, and starts nothing
    /// ([`Frame::Weigh`](super::Frame::Weigh)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub weighs: bool,
    /// Whether it hands its node the other end's ask how sessions
    /// stand here ([`Frame::Stands`](super::Frame::Stands)), or
    /// refuses it saying why; an end older than this skips the
    /// frame, as one it can't read, so the asker would wait on an
    /// answer that never comes, and none is asked of it.
    #[serde(default)]
    pub stands: bool,
    /// Whether it hands its node the other end's ask what sessions
    /// use here ([`Frame::Uses`](super::Frame::Uses)), or refuses
    /// it saying why; an end older than this skips the frame, as
    /// one it can't read, so none is asked of it.
    #[serde(default)]
    pub uses: bool,
    /// Whether it answers [`Frame::Sessions`](super::Frame::Sessions),
    /// which an end older than this skips, so none is asked of it.
    #[serde(default)]
    pub sessions: bool,
    /// Whether it hands its node a secret's value the other end's
    /// machine sends it ([`Frame::Secret`](super::Frame::Secret)),
    /// or refuses it saying why; an end older than this skips the
    /// frame, as one it can't read, so no value is sent to it.
    #[serde(default)]
    pub secrets: bool,
    /// Whether it hands its node the other end's ask that a stop's
    /// record be kept or dropped
    /// ([`Frame::Stops`](super::Frame::Stops)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub stops: bool,
    /// Whether it hands its node the other end's ask that its
    /// agents' starts be stopped, resumed or listed
    /// ([`Frame::StartsOf`](super::Frame::StartsOf)), or refuses it
    /// saying why; an end older than this skips the frame, as one it
    /// can't read, so the asker would wait on an answer that never
    /// comes, and none is asked of it.
    #[serde(default)]
    pub starts_of: bool,
    /// Whether it hands its node the other end's ask for a session's
    /// entries ([`Frame::Entries`](super::Frame::Entries)), or
    /// refuses it saying why; an end older than this skips the frame,
    /// as one it can't read, so the asker would wait on an answer
    /// that never comes, and none is asked of it.
    #[serde(default)]
    pub entries: bool,
    /// Whether it answers a quest asked of its node
    /// ([`Frame::Hypha`](super::Frame::Hypha)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub hyphae: bool,
    /// Whether it answers what a machine asks to be told of an outside
    /// source its machine reads ([`Frame::Senses`](super::Frame::Senses)),
    /// or refuses it saying why; an end older than this skips the
    /// frame, as one it can't read, so the asker would wait on an
    /// answer that never comes, and none is asked of it.
    #[serde(default)]
    pub senses: bool,
    /// Whether it reads the answer to a view asked of a quest
    /// ([`crate::wire::View`]), of whatever kind: an end older than
    /// this can't read one, and ends its link at the frame it rides
    /// in, so none is asked of it and none is answered it.
    #[serde(default)]
    pub views: bool,
    /// Whether it says the ways its machine holds to machines like its
    /// own and keeps those it is said ([`Frame::Ways`](super::Frame::Ways));
    /// an end older than this skips the frame, as one it can't read, so
    /// none is sent it.
    #[serde(default)]
    pub ways: bool,
    /// Whether it tells a worker, where its own machine is one, up to
    /// [`stubs::MOST`](super::stubs::MOST) of its machine's sessions,
    /// those past the first [`stubs::MOST_FROM`](super::stubs::MOST_FROM)
    /// as who they are alone, and keeps as many of a worker's; an end
    /// older than this keeps the fewer, so no more are told it.
    #[serde(default)]
    pub many: bool,
    /// Whether it admits the arrival of a session that carries itself from
    /// a machine beside its machine, by its maker's word that the machine
    /// was given the quest, and opens its refusal of an arrival with
    /// [`NOTHING_STARTED`](crate::wire::NOTHING_STARTED) to an end that
    /// says this too; an end older than this admits only an arrival its
    /// maker told of and refuses in words of its own, so no session is
    /// parked toward it.
    #[serde(default)]
    pub seats: bool,
    /// Whether it tells its node of every take that names its
    /// machine, or says it is passed on, as one passed on, which its
    /// machine's mark holds, from any end but the machine that made
    /// it and whatever it holds the asker as; an end older than this
    /// may hand one heard ahead of its asker's facts to its node as
    /// a plain take, which no mark holds, so it is asked no build by
    /// name.
    #[serde(default)]
    pub brakes: bool,
    /// Whether its end hands its node the start of a session that a
    /// machine its machine made carries back to it, while a carry it asked
    /// that machine itself for the person stands unanswered, and asks no
    /// carry back of a worker it would start nothing for; an end older than
    /// this refuses that start as each a worker asks, so a machine asked to
    /// carry back to it carries none.
    #[serde(default)]
    pub homes: bool,
    /// Whether it takes a worker's word of a session living on a
    /// machine that worker links itself ([`super::shown`]): kept for
    /// its node's list alone where that node tells stubs, and let go,
    /// said once a session, where not. An end older than this says in
    /// its log each such word it lets go, and a machine says one again as
    /// its session's state moves, so none is told it.
    #[serde(default)]
    pub lists: bool,
    /// Whether its node keeps a start that says nobody attends its
    /// session as one ([`crate::wire::Start::unattended`]): on its
    /// book's line, in what it answers a session that asks who
    /// started its hold, and on every start asked from that hold.
    /// An end older than this, or its node, reads such a start
    /// without the word and starts a session that asks as an
    /// attended one does, so it is asked none that says it
    /// ([`super::asks::older::cannot_carry`]).
    #[serde(default)]
    pub unattended: bool,
    /// Whether it reads the word that a hypha it shares was renamed
    /// ([`Say::Renamed`](crate::share::exchange::Say::Renamed)). An
    /// end older than this can't read what the share then says, so
    /// it is said none, nor either id of a hypha renamed.
    #[serde(default)]
    pub renames: bool,
    /// Whether it takes the sessions a worker's viewers show
    /// ([`Frame::Watched`](super::Frame::Watched)) and tells each
    /// with its `footer` while it is named; an end older than this
    /// skips the frame, as one it can't read, so none is sent it.
    #[serde(default)]
    pub watched: bool,
    /// How many names of a [`Frame::Watched`](super::Frame::Watched)
    /// this end takes. An end that says none takes eight and is never
    /// said a view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watched_most: Option<usize>,
    /// Whether it reads which session asks a session's entries (the
    /// key `asker` of [`Frame::Entries`](super::Frame::Entries)) and
    /// hands such an ask to its node as that session's
    /// ([`crate::wire::Request::EntriesAs`]). An end older than this
    /// passes over the key, and its node answers the ask as the
    /// person's own, so no ask bearing it is sent to an end that
    /// doesn't say this.
    #[serde(default)]
    pub entries_as: bool,
    /// Whether it reads that the other end's node answers that end
    /// no more ([`Frame::Away`](super::Frame::Away)) and that it
    /// answers again ([`Frame::Back`](super::Frame::Back)). An end
    /// older than this skips both, as frames it can't read, so
    /// neither is sent to an end that doesn't say this.
    #[serde(default)]
    pub away: bool,
    /// Whether it takes a bidding the other end's node keeps
    /// ([`Frame::Bidding`](super::Frame::Bidding)) for its own node.
    /// An end older than this skips one, as a frame it can't read,
    /// so none is sent to an end that doesn't say this.
    #[serde(default)]
    pub biddings: bool,
    /// Whether it takes an arrangement the other end's node keeps
    /// ([`Frame::Arrangement`](super::Frame::Arrangement)) for its
    /// own node. An end older than this skips one, as a frame it
    /// can't read, so none is sent to an end that doesn't say this.
    #[serde(default)]
    pub arrangements: bool,
    /// Whether it takes how the holds its machine's relayed starts
    /// began on the other end's machine ended
    /// ([`Frame::EndedHere`](super::Frame::EndedHere)) for its own
    /// node. An end older than this skips one, as a frame it can't
    /// read, so none is sent to an end that doesn't say this.
    #[serde(default)]
    pub ended_here: bool,
    /// Whether it answers a chemosense asked of its node
    /// ([`Frame::Chemosense`](super::Frame::Chemosense)), or refuses
    /// it saying why, and reads the answer to one it asked. An end
    /// older than this skips the frame, as one it can't read, and
    /// would end its link at an answer, so none is asked of it and
    /// none it asks is answered.
    #[serde(default)]
    pub chemosense: bool,
    /// Whether it reads the `surface` a steer's frame says
    /// ([`Frame::Steer`](super::Frame::Steer)) and has its node mark
    /// the steer by it, or refuses the steer where a page asked it
    /// and no mark was laid. An end older than this drops the word
    /// unread and delivers the steer unmarked, which its session
    /// reads as the person's own line, so none is sent a steer a
    /// page asked.
    #[serde(default)]
    pub steers_surface: bool,
    /// Whether it passes on a steer whose frame names another
    /// machine as the one its session lives on
    /// ([`Frame::Steer`](super::Frame::Steer)). An end older than
    /// this drops the word unread and writes the steer into an
    /// inbox of its own machine, where no session reads it, so
    /// none that doesn't say it is sent a steer for another machine.
    #[serde(default)]
    pub steers_on: bool,
    /// Whether it takes a worker's word of the lines it got by
    /// other links ([`Frame::Got`](super::Frame::Got)) and sends no
    /// copy of one so named. An end older than this skips the
    /// frame, as one it can't read, so none is sent it.
    #[serde(default)]
    pub got: bool,
    /// Whether its node writes `from_proved` only into a line whose
    /// sender it proved, and strikes the key from every other line
    /// it hands on; an end from before this sends a file whole, so
    /// no key is taken from it. It holds of an end newer than its
    /// node too: an end sends the key only for what the memory of
    /// its own process keeps as proved, which no file feeds.
    #[serde(default)]
    pub proves_from: bool,
    /// Whether it keeps the key the end that made its machine says
    /// it swears its carries by
    /// ([`Frame::SwearBy`](super::Frame::SwearBy)) and takes the
    /// lines workers swore ([`Frame::Sworn`](super::Frame::Sworn)).
    /// An end older than this skips both, so neither is sent it.
    #[serde(default)]
    pub swears: bool,
    /// Whether it hands its node an ask to let go the trees a carry
    /// left here ([`Frame::Settle`](super::Frame::Settle)); an end
    /// from before the ask skips the frame, so none is asked of it.
    #[serde(default)]
    pub settles: bool,
    /// Whether, where it dialled this link, it hands its node an ask
    /// to join back a window that waits on the other end's machine
    /// ([`Frame::JoinBack`](super::Frame::JoinBack)), or refuses it
    /// saying why; an end from before the ask skips the frame, so
    /// none is asked of it.
    #[serde(default)]
    pub joins_back: bool,
    /// Whether it hands its node an ask to lay a pass ahead of a
    /// session's carry ([`Frame::LayAhead`](super::Frame::LayAhead));
    /// an end from before the ask skips the frame, so none is asked
    /// of it.
    #[serde(default)]
    pub lays_ahead: bool,
}

/// Which machines a node links with.
pub trait Membership: Send + Sync + 'static {
    /// What this end says of itself.
    fn hello(&self) -> Hello;

    /// Admits the other end, or says why not.
    fn admit(&self, other: &Hello) -> Result<(), String>;

    /// Whether the other end is proven to be the machine it says by more
    /// than its hello, as a pinned key proves it, so it may ask this
    /// machine to update. None is, unless the membership says so.
    fn proves(&self) -> bool {
        false
    }

    /// What pinned the key that proves the other end to its name,
    /// where one does: a hand, unless the membership says a way
    /// passed on to this machine did ([`FromAWay`]).
    fn pinned(&self) -> Pinned {
        Pinned::ByAHand
    }

    /// Whether the other end is a machine that keeps copies of the
    /// quests shared with it, for this one to read a quest from
    /// where the quest's home can't be asked. None is, unless the
    /// membership says so ([`KeepsCopies`]). It says nothing of
    /// which machine, nor that it is the only one: whoever reads it
    /// holds it to the machine the link admitted, and to there
    /// being one.
    fn keeps_copies(&self) -> bool {
        false
    }

    /// The name the key that proves the other end is pinned to,
    /// where a key proves it ([`Proven`]): the one name that key
    /// lets in, for what asks a name ahead of [`Self::admit`] to
    /// hold the key to. None is said, unless the membership says so.
    fn keyed_to(&self) -> Option<&str> {
        None
    }

    /// Which machine passed on the way the other end's key was
    /// pinned from, where what started this end named one
    /// ([`PassedOnBy`]): that machine's word is all such a key
    /// holds its far end by, so what reads it holds the name to the
    /// machine it trusts for that. None is named, unless the
    /// membership says so.
    fn passed_on_by(&self) -> Option<&str> {
        None
    }

    /// Why the end this membership admitted is admitted no longer, if
    /// it isn't, for a link that stands to end saying it. None is
    /// turned away once admitted, unless the membership says so.
    fn withdrawn(&self) -> Option<String> {
        None
    }
}

/// A membership that admits what `by` admits but for a machine held
/// off ([`HeldOff`]), which it refuses in words saying until when, and
/// which withdraws the machine it admitted once that is held off.
/// Each is one link's: a clone has heard none yet.
#[derive(Debug)]
pub struct Holding<M> {
    by: M,
    holds: HeldOff,
    /// The link's other end, once `by` admitted it: held off as it
    /// said hello or not.
    other: OnceLock<String>,
}

impl<M> Holding<M> {
    /// What `by` admits, less each machine `holds` holds off.
    pub const fn new(by: M, holds: HeldOff) -> Self {
        Self {
            by,
            holds,
            other: OnceLock::new(),
        }
    }
}

impl<M: Clone> Clone for Holding<M> {
    fn clone(&self) -> Self {
        Self::new(self.by.clone(), self.holds.clone())
    }
}

impl<M: Membership> Holding<M> {
    /// Why `machine` is refused as of now, if it is held off.
    fn held_off(&self, machine: &str) -> Option<String> {
        let until = self.holds.until(machine, Timestamp::now())?;
        Some(format!(
            "{machine}{HELD_OFF_UNTIL}{until}{BY_A_WORD_ON}{} {HOLD_OFF}",
            self.by.hello().machine
        ))
    }
}

impl<M: Membership> Membership for Holding<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)?;
        // The first `by` admits is the link's other end, kept though it
        // is held off now, so the link's end can be read as a hold's.
        let _ = self.other.set(other.machine.clone());
        self.held_off(&other.machine).map_or(Ok(()), Err)
    }

    fn proves(&self) -> bool {
        self.by.proves()
    }

    fn pinned(&self) -> Pinned {
        self.by.pinned()
    }

    fn keeps_copies(&self) -> bool {
        self.by.keeps_copies()
    }

    fn keyed_to(&self) -> Option<&str> {
        self.by.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.by.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        (self.other.get())
            .and_then(|other| self.held_off(other))
            .or_else(|| self.by.withdrawn())
    }
}

/// A realm: every machine of the same realm, speaking the same version,
/// is admitted, and a machine never links with itself.
#[derive(Debug, Clone)]
pub struct Realm {
    /// The realm's name.
    pub name: String,
    /// This machine's name.
    pub machine: String,
}

impl Membership for Realm {
    fn hello(&self) -> Hello {
        Hello {
            machine: self.machine.clone(),
            realm: self.name.clone(),
            version: VERSION,
            facts: true,
            starts: true,
            steers: true,
            releases: false,
            updates: true,
            runs: true,
            carries: true,
            carries_starts: true,
            shows: true,
            ends: true,
            ends_starts: true,
            reopens: true,
            lends: true,
            parks: true,
            plain_runs: true,
            feeds: true,
            hands: true,
            patches: true,
            takes: true,
            takes_pi: true,
            stood: true,
            stays: true,
            unbegun: true,
            regrows: true,
            weighs: true,
            stands: true,
            uses: true,
            sessions: true,
            secrets: true,
            stops: true,
            starts_of: true,
            entries: true,
            hyphae: true,
            senses: true,
            views: true,
            ways: true,
            many: true,
            seats: true,
            brakes: true,
            homes: true,
            lists: true,
            unattended: true,
            renames: true,
            watched: true,
            watched_most: Some(super::presence::told::watched::WATCHED_MOST),
            entries_as: true,
            proves_from: true,
            away: true,
            biddings: true,
            arrangements: true,
            ended_here: true,
            chemosense: true,
            steers_surface: true,
            // An end of this build hands such a steer to its node,
            // which passes a pick on, and writes none of it itself.
            steers_on: true,
            got: true,
            swears: true,
            settles: true,
            joins_back: true,
            lays_ahead: true,
        }
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        if other.version != VERSION {
            // Said so whoever reads it knows which machine to update, as
            // neither can link to update the other.
            let (older, newer) = if other.version < VERSION {
                (&other.machine, &self.machine)
            } else {
                (&self.machine, &other.machine)
            };
            return Err(format!(
                "{} speaks link version {} and {} {VERSION}, so they link again once {older}'s \
                 mycelium is as new as {newer}'s",
                other.machine, other.version, self.machine
            ));
        }
        if other.realm != self.name {
            return Err(format!(
                "{} is in realm {}, not {}",
                other.machine, other.realm, self.name
            ));
        }
        if other.machine == self.machine {
            return Err(format!(
                "{} is this machine, which never links with itself",
                other.machine
            ));
        }
        Ok(())
    }
}

/// A membership whose far end is proven to be one machine, as the key a
/// link was let in by is that machine's: what `by` admits, and only if it
/// says it is `far`.
#[derive(Debug, Clone)]
pub struct Proven<M> {
    /// What it otherwise admits by.
    pub by: M,
    /// The machine the far end is proven to be.
    pub far: String,
}

impl<M: Membership> Membership for Proven<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)?;
        if other.machine == self.far {
            Ok(())
        } else {
            Err(format!(
                "this link came in by {}'s key, so it can't be {}",
                self.far, other.machine
            ))
        }
    }

    fn proves(&self) -> bool {
        true
    }

    fn pinned(&self) -> Pinned {
        self.by.pinned()
    }

    fn keyed_to(&self) -> Option<&str> {
        Some(&self.far)
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.by.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        self.by.withdrawn()
    }
}

/// What pinned a key to the name of the machine it proves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pinned {
    /// A hand, as the machine that made this one writes its own key.
    ByAHand,
    /// A way another machine passed on, so that machine's word.
    FromAWay,
}

/// A membership whose far end a key proves ([`Proven`]), where that
/// key was pinned to its machine's name from a way passed on to this
/// one. Whatever lets keys in by the ways a machine keeps lets in the
/// key each way says under the name it says, and a way is the word of
/// whichever machine passed it on: a sibling may be the first to say
/// one under a name no machine holds. Such a key holds its far end to
/// that machine's word and no more, so what is rested on as one
/// machine's own word is asked over none ([`Membership::pinned`]);
/// all else it admits and proves as `by` does.
#[derive(Debug, Clone)]
pub struct FromAWay<M>(pub M);

impl<M: Membership> Membership for FromAWay<M> {
    fn hello(&self) -> Hello {
        self.0.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.0.admit(other)
    }

    fn proves(&self) -> bool {
        self.0.proves()
    }

    fn pinned(&self) -> Pinned {
        Pinned::FromAWay
    }

    fn keyed_to(&self) -> Option<&str> {
        self.0.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.0.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        self.0.withdrawn()
    }
}

#[cfg(test)]
mod tests;
