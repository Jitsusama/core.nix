//! The node's local socket, in niri's shape, through which pi, Quickshell
//! and a terminal reach it: a client writes one request as a JSON line and
//! reads one reply as a JSON line. A `Watch` reply is followed by events,
//! one per line, for as long as the client stays: first the whole state,
//! then each change. A `Present` connection is held open by its process
//! for as long as it runs.
//!
//! Long because it is the socket's whole vocabulary: every request a
//! client may send and every reply and event it may read, each said once
//! here so the node, its clients and PROTOCOL.md hold to one shape.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::declared::Kind;
use crate::facts::Machine;
use crate::flow::{Crossing, Refusal};
use crate::group::{Group, Pattern};
use crate::offer::Offer;
use crate::placement::{Need, Placement, Work};
use crate::record::{Begins, Cause, Intent, Message, Returning, Session, Window};

/// How a session stands on the machine asked, as its node can say
/// it of an id: exactly one of these. Whoever reads it purges what
/// was held in a session's name, so everything the node can't know
/// reads [`Stands::Unknown`], which keeps a claim, and
/// [`Stands::Ended`] is said only of a session the node's record of
/// every end tells as it is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "lowercase")]
pub enum Stands {
    /// Its process runs here.
    Runs,
    /// It is parked here where its holder can wake it, or is coming
    /// back through a turn.
    Parked,
    /// It left for the machine `to`, which said it started it: how it
    /// stands is that machine's to say from then on.
    Carried {
        /// The machine that started it.
        to: String,
    },
    /// It ended here for good, as this node has seen `since` then.
    Ended {
        /// When this node first saw it ended.
        since: String,
        /// The rules the node that noted that end judged it by,
        /// each by its word, as its record keeps them: `seat` and
        /// `spoke` where sessions run as another account than the
        /// node; where they run as its own, `own`, `seen` and
        /// `leaving` of a session the node watched leave, `own`
        /// then `seen` of one it didn't or as a node older than
        /// `leaving` noted it, and `own` alone as a node older
        /// than `seen` noted it. None of an end a node older than
        /// they are noted. Whoever
        /// purges on an end takes one that lacks a word it needs
        /// as no end.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        by: Vec<String>,
    },
    /// Nothing this node knows says which: no session of its own by
    /// that id, one that left with no word that it started elsewhere,
    /// one that ended before the node's record began or is yet to
    /// settle, or a node that can't read all it needs just now.
    Unknown,
}

impl Stands {
    /// The most ids one ask names.
    pub const MOST: usize = 256;

    /// The longest id an ask over a link may name, in bytes; a
    /// session's id is 36.
    pub const ID_MOST: usize = 128;

    /// Whether an ask that names `sessions` names no more than those
    /// bounds: what an end of a link holds the other end's ask to
    /// before its node is handed it, since the other end chooses
    /// what it names and a node says what it is handed.
    #[must_use]
    pub fn named_within(sessions: &[String]) -> bool {
        sessions.len() <= Self::MOST && sessions.iter().all(|id| id.len() <= Self::ID_MOST)
    }
}

/// How it is said in a terminal, after its session's id; what the
/// node named is escaped, so nothing it holds steers a terminal.
impl std::fmt::Display for Stands {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Runs => f.write_str("runs here"),
            Self::Parked => f.write_str("is parked here, to be woken"),
            Self::Carried { to } => {
                write!(f, "was carried to {}, which started it", to.escape_debug())
            }
            Self::Ended { since, by } => {
                write!(
                    f,
                    "ended here for good, as this node has seen since {}",
                    since.escape_debug()
                )?;
                if by.is_empty() {
                    return f.write_str(", noted by a node that says no rule it judged by");
                }
                let rules: Vec<String> = by
                    .iter()
                    .map(|rule| rule.escape_debug().to_string())
                    .collect();
                write!(f, ", judged by {}", rules.join(", "))
            }
            Self::Unknown => {
                f.write_str("isn't known to have ended: nothing here says how it stands")
            }
        }
    }
}

/// What a client asks of the node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Request {
    /// Every session the node knows of, on this machine and others.
    Sessions,
    /// Each session a worker of the node tells it of, living on a
    /// machine that worker links itself and the node doesn't: rows for
    /// a list a person reads beside the node's sessions, which it
    /// holds none of them as, so no ask that judges a session reads
    /// them.
    Shown,
    /// What the node has on each machine it links itself, by which its
    /// link is kept, and the whole in one line ([`Business`]): read
    /// before any link is ended for having nothing on it. It ends,
    /// rests and dials nothing.
    Business,
    /// Which of the machines the node links itself it would let its
    /// link with rest, and what keeps each other linked ([`Rests`]):
    /// the judgement, read before any link rests by it. It ends,
    /// rests and dials nothing.
    Rests,
    /// Each session the node keeps a line of, so that it comes back
    /// after a boot, and how it stands now ([`KeptHold`]). It begins,
    /// keeps and takes away nothing.
    HoldsKept,
    /// What this machine is, as its node measures it now.
    Machine,
    /// Whether the person is at the machine that made this one, as
    /// that machine last said it ([`crate::facts::HereMark`]): what
    /// a seat on a room reads to tell here from away. It changes
    /// nothing and asks no other machine.
    HereMark,
    /// What every machine of the realm is: this one measured now, then
    /// each other one as its links last carried it.
    Machines,
    /// The builders this machine sends Nix builds to, which are no
    /// machines of the realm, each as it was last heard.
    Builders,
    /// The cell this node's book says started each session held on this
    /// machine under the ids given, for an end of a link to say beside
    /// their presences, as one SSH started runs apart from the node.
    StartedBy(Vec<String>),
    /// What this machine's node says of the return after a boot of
    /// each of its sessions named by its id, and of the holds each
    /// stood in before ([`Returned`]): [`Returned::MOST`] ids at
    /// most. An end of a link asks it, to say both beside a
    /// session's presence, as it asks [`Request::StartedBy`]. It
    /// changes nothing.
    Returns(Vec<String>),
    /// How each session named by its id stands on this machine, as
    /// its node can say it: [`Stands::MOST`] ids at most, each
    /// answered one of five ways ([`Stands`]). Whoever holds
    /// something in a session's name asks it, to learn whether that
    /// session is over; a worker socket takes the same line.
    Stands(Vec<String>),
    /// How each line the end of a link judged fared there, said by an
    /// end that runs apart from this node, as one another machine
    /// dialled does, whose notes of its far end the node can't read.
    /// The node takes it only from the process that holds the claim
    /// on the machine it names, and answers [`Response::Noted`].
    Fared(Fared),
    /// The shapes of machine this node's providers' programs could make,
    /// each asked now.
    Offers,
    /// Which machine of the realm `work` should go to.
    Place(Work),
    /// Which machine of the realm `work` should go to, for an asker that
    /// starts it itself where the answer is this machine, and otherwise
    /// through [`Request::Start`]: an answer naming this machine counts
    /// as a start placed here, so a burst of such asks spreads.
    PlaceToStart(Work),
    /// Start a program held where placement chooses.
    Start(Start),
    /// Where [`Request::Start`] would place each of a carry's starts,
    /// starting and counting nothing, or the refusal one would answer:
    /// asked before a carry tells any session to end here. A variant of
    /// its own, since a node too old to know it refuses it, where one
    /// would start a start whose field it didn't know.
    Takes(Taking),
    /// Start a program here that the node of the linked machine `from`
    /// was asked to start, has judged, counted and booked, and placed
    /// here, so it starts here alone, where this machine's facts as they
    /// are now still take it. Only this node's own process, or one judged
    /// the person's, as a link's end is, relays it, and neither does
    /// where no person works and it is marked `proven`. From any other
    /// asker, and so marked there, it is taken as an agent's start:
    /// counted and limited here, started here or nowhere, and never read
    /// for a carry. Where a person works, one marked as the person's
    /// carry is refused instead.
    Relayed {
        /// The machine whose node was asked.
        from: String,
        /// What it was asked to start.
        start: Start,
        /// Whether the link's key proved `from` the machine asking, or,
        /// of a sibling room's start, this node's own dial of a line of
        /// its SSH file reached it, said by the link's end. Only a room's
        /// node takes it: one where no person works, or a worker's that
        /// keeps which machine made it, of a relay its end doesn't say
        /// that maker sent. It takes it only of an asker that speaks for a
        /// link, where its sessions run as an account of their own,
        /// so only its own account, as the link's end runs, opens its
        /// socket. Left out when not, so an older node still reads the
        /// start.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        proven: bool,
        /// Whether the link's end says `from` is the machine that made
        /// this one: its link's key proved `from`, and this machine's
        /// record of its maker names it. What that machine relays, its
        /// node has judged, counted and booked, its person's and its
        /// agents' alike, so by this word a node that takes no asker
        /// for the person may tell it from any other machine's relay.
        /// Left out when not, so an older node still reads the start.
        /// Only a link's end says it. A worker's node that keeps which
        /// machine made it believes it, and takes such a start as the
        /// person's; it takes every other relay as an agent's. It
        /// believes it only of an asker that may say it: where a
        /// person works, the node's own process or one judged the
        /// person's, as a link's end is; where none does, one that
        /// speaks for a link, and only where its sessions run as an
        /// account of their own. A node that keeps no such record, or
        /// is no worker's, reads nothing in it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        made: bool,
    },
    /// Start a session of new work, held in no window, as `mycelium
    /// sprout` says: the node finds its folder as the asker would see it,
    /// and starts it there as a [`Start`] would.
    Sprout(Sprout),
    /// Start a session anew from another's past, as `mycelium fork` says:
    /// the node on the machine the session runs on copies its log cut at
    /// its last finished turn ([`crate::fork`]), and starts pi forking
    /// that copy in its folder and fence, held, counted as new work.
    /// Answered once the new session is present, with
    /// [`Response::Forked`].
    Fork(Fork),
    /// The places work can begin in on this machine, as the asker sees
    /// its disk: answered with [`Response::Places`].
    Places {},
    /// The folders this node was started with, for a process that runs
    /// apart from it, as the end of a link another machine dialled does,
    /// to read and write where its node does whatever its own login's
    /// environment says: answered with [`Response::Keeps`].
    Keeps {},
    /// The networks this node guards, for a process that judges apart
    /// from it ([`crate::guarded`]): answered with
    /// [`Response::Guarded`].
    Guarded {},
    /// One quest this node's store holds, and one document of it by the
    /// name the quest's hypha lists it under, if one is named: answered
    /// with [`Response::Hypha`], the quest's record and the document
    /// whole or kept and why, and refused for a quest this node doesn't
    /// hold or a document its hypha doesn't name.
    Hypha {
        /// The quest's id.
        quest: String,
        /// The document's name, as the hypha's `documents` name it;
        /// none asks for the quest's record alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        document: Option<String>,
        /// Who asked, as the link's end handing the other machine's ask
        /// to this node says; absent where a client asks for itself.
        /// It is logged with the ask where the node takes its asker
        /// for a link's end, and decides nothing: said once, as JSON
        /// of any shape but its own, it is read as absent, never as
        /// an ask that can't be read.
        #[serde(
            default,
            deserialize_with = "asked_by",
            skip_serializing_if = "Option::is_none"
        )]
        asked_by: Option<AskedBy>,
    },
    /// Run a command where placement chooses, as the node's own: answered
    /// with [`Response::Running`], then a [`Ran`] a line for as long as it
    /// runs, ending with its exit or why it couldn't run. A client that
    /// hangs up stops it.
    Run(Run),
    /// Run the act the machine it names declares by that name: a fixed
    /// command that machine's own configuration lists, holding no word
    /// of the asker's. Answered as a run is, with [`Response::Running`],
    /// then a [`Ran`] a line until it ends or why it couldn't run. A
    /// client that hangs up stops the words it runs.
    Act(Act),
    /// Borrow a model call from the machine this one lends from, through
    /// the link reaching it: answered with a [`crate::lend::Lent`] a line,
    /// with no reply first, until it ends. A client that hangs up lets it
    /// go.
    Lend(crate::lend::Lend),
    /// Lend a model call to `from`, a room beside this one, from what
    /// this machine was handed to lend itself, as the end of a link
    /// `from` dialled asks for it: answered as a `Lend` is, a
    /// [`crate::lend::Lent`] a line with no reply first, until it ends.
    /// Only a link's end is to say it, and a node takes it only from an
    /// asker that speaks for a link; any other is refused in its first
    /// line. A node built before it answers one line that is no `Lent`,
    /// which the end tells the other machine as a refusal.
    LendBeside {
        /// The machine the link's key or line proved the other end to
        /// be, which borrows it.
        from: String,
        /// What it asks.
        lend: crate::lend::Lend,
    },
    /// Lend from now on as `hands` says, as the link reaching `from`, the
    /// machine this one lends from, carried it: answered
    /// [`Response::Handed`], or refused where `from` is any other machine.
    Hands {
        /// The machine that handed it.
        from: String,
        /// What it handed.
        hands: crate::lend::Hands,
    },
    /// Put what the person says into a session's steer inbox, on the one
    /// machine running the session that goes by `address`, in the
    /// harness's own shape: text, act, at, from and id.
    Steer {
        /// The session's address.
        address: String,
        /// What is said, as the launcher writes it.
        steer: serde_json::Value,
        /// Whether the end of a link says it for the person, as the
        /// tell of a carry that end runs: the link's key proved the
        /// other end the machine that made this one, and that
        /// machine's node said it checked the person asked. Only a
        /// link's end is to say it, and a node believes it only of
        /// an asker that speaks for a link, reading it here and
        /// never in what `steer` holds: a node where no person
        /// works, whose sessions run as an account of their own,
        /// of a bare carry bound for the machine that made it. Left
        /// out when not, so a node built before it reads the steer as
        /// before, and one that says it as one that doesn't.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        proven: bool,
    },
    /// End the session held as `held` for good, on the machine holding
    /// it: here, or through the link reaching that machine. Only the
    /// person's own login ends one, or, on the machine where both run,
    /// the session the node's record proves orchestrates it. Where its
    /// starter has ended, the starter's orchestrator ends it, saying how
    /// its tree stands.
    End {
        /// Its held id, as `holds` lists it.
        held: String,
        /// What the ender says of the tree it worked in, which an end
        /// passed from a starter that has ended needs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tree: Option<crate::hold::end::Tree>,
    },
    /// End the session held here as `held` for good, as the node of the
    /// linked machine `from` asks for `cell`, whose start it is by that
    /// node's book: only where this node's own book let that start go
    /// ahead as an agent's relayed from `from`, and landed here. Only
    /// this node's own process, or one judged the person's, as a link's
    /// end is, asks it.
    EndStart {
        /// Its held id, as `holds` lists it.
        held: String,
        /// The machine whose node asks it.
        from: String,
        /// The cell whose start it is, as that node proved it asks.
        cell: String,
    },
    /// End the session held here as `held` for good, as [`Request::EndStart`]
    /// does for its starter, where that starter has ended and the node of
    /// `from` proved its orchestrator asks in its place. A variant of its
    /// own, since a node too old to know it refuses it, where one would
    /// drop a field it didn't know and end the hold as the starter's own
    /// end, past every bar on an orphan's.
    EndOrphan {
        /// Its held id, as `holds` lists it.
        held: String,
        /// The machine whose node asks it.
        from: String,
        /// The ended starter, the orchestrator that node proved asks in
        /// its place, the quest the work returns to and what the
        /// orchestrator says of its tree.
        orphaned: crate::hold::end::Orphaned,
    },
    /// The latest messages to the groups `groups` hears, oldest first.
    Messages {
        /// Which groups.
        groups: Pattern,
        /// At most this many.
        limit: usize,
    },
    /// Send a message on the mesh, as a session would, or into another
    /// realm by a flow, when it names one. A crossing is answered in
    /// [`Answer`]'s shape, since it may be refused.
    Send(Draft),
    /// The realms this realm's messages may go to, by its flows.
    Flows,
    /// Take a message another realm's node on this machine hands across
    /// by a flow, answered in [`Answer`]'s shape.
    Cross(Crossing),
    /// Update `machine` to its configuration's main, through its updater,
    /// and say how that ended. Nothing in it says what to build: the
    /// machine's configuration does. Another machine is asked only
    /// through a link that reaches it directly, and takes it only over a
    /// link whose key proved which machine asked.
    Update {
        /// The machine to update.
        machine: String,
    },
    /// How the take of the build `machine` runs went, as the machine
    /// itself kept it ([`crate::take::stood`]): the build and the
    /// commit it says it is of, when it was taken and proved, how
    /// often its node started on it since, how many sessions it held
    /// before and holds now, and the build it went back from, if it
    /// did. It changes nothing. A node answers it of its own machine
    /// to whoever asks at its socket, and asks another machine over
    /// the link reaching it, whose end hands it to that machine's
    /// node where the link proved who asks.
    Stood {
        /// The machine asked.
        machine: String,
    },
    /// A turn to dial `machine`, asked by what dials it otherwise than
    /// as the node's own link: a window's join, after its connection
    /// dropped and before it dials again. The node answers how long
    /// from now the dial starts ([`DialTurn::In`]), counted against
    /// its one budget of dials (RETRIES.md); or
    /// [`DialTurn::NotYet`], where it keeps a way to the machine and
    /// its own link there is down, or where the machine's count of
    /// dials not known to have reached their login is spent: seven
    /// in fifteen seconds, five of them at the most turns asked so.
    /// With `within` over nothing the ask is held while either
    /// stands, for that many seconds at the most and no more than a
    /// minute: answered as the link stands and the count clears, its
    /// turn after the link's, so the asker waits on the node's word
    /// and not on a tick. An asker that hangs up leaves the wait. It
    /// changes nothing but the budget's count and that the machine
    /// is one a window watches, whose link goes ahead of others as
    /// the network returns; a machine the node keeps no way to is
    /// watched nowhere, and counted with every other such as one.
    /// The session's own turn to resume is [`Self::Turn`], which
    /// this is no kin of.
    DialTurn {
        /// The machine to dial.
        machine: String,
        /// How long to hold the ask while the node's link to the
        /// machine is down, in seconds; left out or nothing for an
        /// answer at once.
        #[serde(default)]
        within: u32,
    },
    /// Lay the mark that keeps `machine` on the build it runs,
    /// whatever the rooms beside it pass on, or `lift` it, and say
    /// what stands there after ([`crate::take::passed::STAYS`]). A
    /// machine takes this only from the machine that made it, over a
    /// link its key proved: the end of that link hands it to the
    /// machine's node, saying which machine asked as `from`, and the
    /// node believes that word as it believes a start or a run said
    /// to be its maker's. Asked of a node for its own machine with no
    /// `from`, it is refused: a room's own account lays the mark by
    /// hand, and a session there has no say in it.
    Stays(Stay),
    /// Keep the record of a stop the person said in the stops folder
    /// of `machine`, a room this machine made, or drop one there
    /// ([`crate::stop_kept::Asked`]), answered by how that ended
    /// ([`Response::Stops`]). The node asked of another machine takes
    /// it only from an asker it judges the person, and puts it to the
    /// link that reaches that machine now, dialling none. A room
    /// takes it only from the machine that made it, over a link its
    /// key proved: the end of that link hands it to the room's node,
    /// saying which machine asked as `from`, and the node believes
    /// that word as it believes a mark asked laid or lifted
    /// ([`Self::Stays`]). The folder is the one the room's node was
    /// told of as it started, never one the ask names. A request of
    /// its own, so a node too old to know it refuses it.
    Stops(crate::stop_kept::Asked),
    /// Stop, resume or list agents' starts on `machine`, a room this
    /// machine made ([`crate::starts_of::Asked`]), answered by how
    /// that ended ([`Response::StartsOf`]). The node asked of another
    /// machine takes it only from an asker it judges the person, a
    /// list too, and puts it to the link that reaches that machine
    /// now, dialling none. A room takes it only from the machine
    /// that made it, over a link its key proved, as it takes a
    /// stop's record ([`Self::Stops`]). A request of its own and no
    /// field on [`Self::Starts`]: a node too old to know a field
    /// would stop its own starts for an ask that named another's.
    StartsOf(crate::starts_of::Asked),
    /// Carry the one seat of a quest that stands on this machine to a
    /// room beside it, as a program on the machine that made this
    /// one asks ([`CarryAsked`]). A machine takes this only from the
    /// machine that made it, over a link its key proved: the end of
    /// that link hands it to the machine's node, saying which
    /// machine asked as `from`, and the node believes that word as
    /// it believes a mark asked laid or lifted ([`Self::Stays`]). The
    /// node tells the seat, keeps the carry as ordered by its own
    /// name and carries it on, or refuses it with the seat told
    /// nothing.
    CarryAsked(CarryAsked),
    /// Whether the arrival of a carried session that another
    /// machine's carry asked of this one began no session here
    /// ([`Unbegun`]), answered [`Response::Noted`] where none did:
    /// no hold here names the session, none of it waits to start,
    /// and none was ever present here. Anything else is refused
    /// saying which, and is no yes. A node answers it only to the
    /// end of its link with the machine that asks, which says that
    /// machine as `from`; a client that says no `from` is refused:
    /// a session has no say in where another runs.
    Unbegun(Unbegun),
    /// A secret's value the person released at the machine that
    /// made this one, with the one command he approved for it
    /// ([`Secret`]). A node takes it only from the end of its link
    /// with the machine that made it, which says that machine as
    /// `from`, and only where it has a place to run that command
    /// where no session reads the value; anything else is refused in
    /// fixed words and the value let go, overwritten. A client that
    /// says no `from` is refused: no session hands one in.
    Secret(Secret),
    /// Have `machine` take the signed build of `kind` at the store path
    /// `path`, and say how that ended ([`crate::take`]). Nothing in it
    /// names a key or a cache: the machine's own nix fetches the path and
    /// says whether a key it trusts signed it. Another machine is asked
    /// only through a link that reaches it directly, whichever end
    /// dialled it, and takes it only where something proved which
    /// machine asked: the key its link came in by, or between two
    /// rooms this node's own dial of a line of its SSH file.
    Take {
        /// The machine to take it.
        machine: String,
        /// Which build it is.
        kind: crate::take::Kind,
        /// Its store path.
        path: PathBuf,
        /// The machine whose node asked, as the link's end handing its
        /// take to this node says; absent where a client asks for
        /// itself. It is logged with the take, and decides nothing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<String>,
        /// Whether the take is one passed on, as the link's end
        /// handing it heard of any end but the machine that made
        /// this one: the node of `from` proved the build by its own
        /// health and passes it on, or the take names this machine
        /// among the rooms the build goes onward to. A
        /// build of the revision this node runs is then
        /// left, and the mark that keeps this machine on the build
        /// it runs holds it, so it only ever has less taken.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        passed: bool,
        /// Whether a room beside this machine vouched for the
        /// build, as the link's end handing the take knows: `true`
        /// where it held its asker as a room beside this one and
        /// heard it say its node proved the build and passes it on;
        /// `false` where the take said no such thing and only names
        /// this machine; left out where the end can't tell, the
        /// asker having said so while the end held it as no such
        /// room, and by an end older than the word. Read only
        /// beside `passed`, and kept, never judged by: every take
        /// told as `passed` is held alike
        /// ([`crate::take::Passed`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        vouched: Option<bool>,
        /// Whether the build is to go onward, and to which rooms: once
        /// `machine` proves it, its node asks those of them beside it
        /// to take it too, each asked the same
        /// ([`crate::take::Onward`]). Rooms are named as `to`, every
        /// room as `onward` with `to_all`, and a bare `onward` is
        /// refused. Absent, the take is of `machine` alone.
        #[serde(flatten)]
        onward: crate::take::Onward,
    },
    /// Records that the session asking, as the kernel and pi's records
    /// prove it, heads the orchestrating quest `heads` and orchestrates
    /// `quests`, in place of what it said before; with neither, forgets
    /// what it said. Only that session hands a quest it holds on, so
    /// another claiming it is refused.
    Orchestrates {
        /// The orchestrating quest it has loaded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        heads: Option<String>,
        /// The quests it orchestrates.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        quests: Vec<String>,
    },
    /// The sessions this node started lately, and whether agents may
    /// start more: stopping, resuming and listing are each taken only
    /// from the person's own login, since a list names their folders.
    Starts {
        /// What to do.
        act: StartsAct,
    },
    /// The machines named rooms for agents to share, after naming
    /// `machine` one or taking it out, as `act` asks: the node writes
    /// `agent-rooms` so, and names only a machine its own book holds as
    /// made for an agent, though placement trusts a line put by hand.
    Rooms {
        /// What to do.
        act: RoomsAct,
        /// The machine named or taken out, which a list needs none of.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
    },
    /// What the session asking, as the kernel and pi's records prove it,
    /// orchestrates by the node's record, changing nothing. Its own
    /// request, so a node too old to know it refuses it rather than
    /// reading it as an `Orchestrates` naming nothing, which forgets.
    Orchestrating,
    /// Frees `quest` from the session holding it by the node's record of
    /// orchestrations, taken only from the person's own login.
    Free {
        /// The quest to free.
        quest: String,
    },
    /// Counts the connection's own process present for as long as it keeps
    /// the connection open, so a session it owns is judged ended the moment
    /// the connection closes, as the kernel closes it however the process
    /// ends. The process is the one the kernel says is at the other end, so
    /// no process can speak for another. It says nothing more.
    Present,
    /// A join from this machine's word that the session it joins on `on`,
    /// held there as `held` or hosted there by `host` as `conversation`,
    /// runs in `window` here, kept while the connection stays open: the
    /// node lists a session elsewhere in that window unless a later
    /// join's stands in it, and counts the joins of one hosted here.
    /// Taken only from the person's own login, and said nothing more.
    Joined {
        /// The machine the joined session runs on.
        on: String,
        /// Its held id there, for a held session.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<String>,
        /// The key of the pi host there, for a hosted conversation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        host: Option<String>,
        /// The conversation's id, with `host`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        conversation: Option<String>,
        /// The window here the join runs in.
        window: Window,
    },
    /// A pi host's word that its child `pid`, started `started` clock
    /// ticks after boot as the host read it before handing it any command,
    /// is the pi-spawner it started for `session`, so a command asking
    /// below it asks for that session alone. Taken only from the host
    /// itself, as the kernel names the process at the other end, and only
    /// for a session it proves; see PROTOCOL.md's A Hosted Session's
    /// Spawner.
    Spawned {
        /// The spawner's process.
        pid: i32,
        /// When it started, in clock ticks since boot.
        started: u64,
        /// The session it serves.
        session: String,
    },
    /// What this node asks of `machine`, handed to the connection one ask
    /// a line for as long as it stays, each answered on a line of its own:
    /// a link `machine` dialled, which runs outside the node, carries them.
    Carry {
        /// The machine the link reaches.
        machine: String,
        /// Whether the link carries a reopening, which one older than
        /// reopenings can't read; a link that doesn't say carries none.
        #[serde(default)]
        reopens: bool,
        /// Whether the link carries a quest's ask, which one older than
        /// those can't read; a link that doesn't say is handed none.
        #[serde(default)]
        hyphae: bool,
        /// Whether the link carries an ask of what a room senses,
        /// which one older than those can't read; a link that doesn't
        /// say is handed none.
        #[serde(default)]
        senses: bool,
        /// Whether the link carries a run, which one older than that
        /// can't read; a link that doesn't say is handed none.
        #[serde(default)]
        runs: bool,
        /// Whether the link carries a take of a build, which one older
        /// than that can't read; a link that doesn't say is handed
        /// none.
        #[serde(default)]
        takes: bool,
        /// Whether the link carries an ask of how a machine's take
        /// went, which one older than that can't read; a link that
        /// doesn't say is handed none.
        #[serde(default)]
        stood: bool,
        /// Whether the link carries an ask to lay or lift the mark
        /// that keeps a machine on its build, which one older than
        /// that can't read; a link that doesn't say is handed none.
        #[serde(default)]
        stays: bool,
        /// Whether the link sends an ask of how a machine's take went
        /// on only to an end something held to its name before it
        /// said one, which a link from before that hold sent to any;
        /// a link that doesn't say is handed none.
        #[serde(default)]
        held: bool,
        /// Whether the link's end holds a take of mycelium that
        /// names its machine to a room beside this one, which one
        /// older than that hold sends on whatever the machine is; a
        /// link that doesn't say is handed none.
        #[serde(default)]
        beside: bool,
        /// Whether the link's end asks such a take only of an end
        /// that says it holds one (`brakes`), which one older than
        /// that asks of any room beside; a link that doesn't say is
        /// handed none.
        #[serde(default)]
        braked: bool,
        /// Whether the link's end was started with the word that
        /// `machine` keeps copies of the quests shared with it, as
        /// the line that let its key in says ([`crate::link`]); a
        /// link that doesn't say was started without it. It is that
        /// link's word alone, for as long as it carries.
        #[serde(default)]
        copies: bool,
        /// Whether the link carries a node's ask whether an arrival
        /// began no session ([`Request::Unbegun`]), which one older
        /// than that can't read; a link that doesn't say is handed
        /// none.
        #[serde(default)]
        unbegun: bool,
        /// Whether the link carries a node's ask whether the machine
        /// it reaches would let an arrival, before the carry tells
        /// its session anything ([`Response::Weighed`]), which one
        /// older than that can't read; a link that doesn't say is
        /// handed none.
        #[serde(default)]
        weighs: bool,
        /// Whether the link carries a node's ask how sessions stand
        /// on the machine it reaches ([`Request::Stands`]), which
        /// one older than that can't read; a link that doesn't say
        /// is handed none.
        #[serde(default)]
        stands: bool,
        /// Whether the link carries a node's ask that a stop's record
        /// be kept or dropped ([`Request::Stops`]), which one older
        /// than that can't read; a link that doesn't say is handed
        /// none.
        #[serde(default)]
        stops: bool,
        /// Whether the link carries a node's ask of a room's starts
        /// ([`Request::StartsOf`]), which one older than that can't
        /// read; a link that doesn't say is handed none.
        #[serde(default)]
        starts_of: bool,
        /// Whether the link carries a node's ask for a session's
        /// entries ([`Request::Entries`]), which one older than that
        /// can't read; a link that doesn't say is handed none.
        #[serde(default)]
        entries: bool,
    },
    /// This machine's own health as its health daemon says it, now and
    /// then each time a word moves, for as long as the connection stays:
    /// a link another machine dialled, which runs outside the node,
    /// carries it in this machine's facts.
    Health,
    /// A turn for the holder about to resume `session`, answered once it
    /// may start it: at once for a session no record names, else once
    /// fewer than a few resumed sessions are on their first turn. A
    /// holder that hangs up leaves the queue.
    Turn {
        /// The session its program resumes, by id.
        session: String,
    },
    /// A turn as [`Self::Turn`] asks one, for a holder that is told
    /// while it waits: where the turn isn't given at once, the node
    /// says [`Response::Waits`] at once and again each second or so
    /// until it answers the turn, so a holder that then hears nothing
    /// for ten such seconds knows its node won't answer and starts its
    /// program.
    TurnTold {
        /// The session its program resumes, by id.
        session: String,
    },
    /// What a receptor of `source` found its units hold now, a line a
    /// unit as the source says one, taken only from the person's own
    /// login and only of a unit some cell here senses. The node keeps
    /// what each holds and tells the senses that take what moved.
    Found {
        /// The source, as a unit opens with it.
        source: String,
        /// What each unit holds, a line each.
        lines: Vec<serde_json::Value>,
    },
    /// What the cell at `cell` is told of what it senses: each of its
    /// senses' records that moved after the count `after`. Answered
    /// only to the session that is that cell, and to the person's own
    /// login, which reads any cell's that senses here.
    Sensed {
        /// The cell's address.
        cell: String,
        /// The count the asker has read up to, or none for all.
        #[serde(default)]
        after: u64,
    },
    /// Search what this machine's sessions wrote, as the node of the
    /// linked machine `from` asks for the person, answered
    /// [`Response::Recalled`] by this machine's reader alone: a node
    /// asks no other machine on. Only the end of the link to `from`
    /// is to ask it. The request proves nothing of who asks, so a
    /// node answers it only where it keeps which machine made it and
    /// would take a start the same asker relayed in these words as
    /// that maker's ([`Request::Relayed`]). A machine that keeps no
    /// maker answers none, so no room is answered what the sessions
    /// of the person's own machine wrote. A variant of its own: a
    /// node too old to know it refuses it whole.
    Recall(RecallFor),
    /// Say the entries of the log a session writes, as the reader
    /// of the machine that runs it says them: this machine's, or
    /// that of another machine, asked over the link that reaches
    /// it. Answered [`Response::Entering`], which names
    /// that machine, and then an [`Entered`] a line until one ends
    /// it. Only the person's own login is answered. An asker that
    /// hangs up, or says anything more, ends the reader.
    /// A variant of its own: a node too old to know it refuses it
    /// whole.
    Entries(Entries),
    /// Say the entries of the log a session on this machine writes,
    /// as the node of the linked machine `from` asks for the person,
    /// answered as [`Request::Entries`] is, by this machine's reader
    /// alone: a node asks no other machine on. Only the end of the
    /// link to `from` is to ask it. The request proves nothing of
    /// who asks, so a node answers it only where it would answer a
    /// recall asked in these words ([`Request::Recall`]): the
    /// machine it reads as its maker, and no other. A variant of its
    /// own: a node too old to know it refuses it whole.
    EntriesFor(EntriesFor),
    /// What the room `room`, a machine this node made or holds as a
    /// worker, wants told of `source`: the units its own cells sense
    /// there, said whole in place of all it said of that source
    /// before, answered [`Response::RoomSensed`] with what moved of
    /// them after the count `after`, at once or once something does.
    /// Only the end of the link to that room is to ask it, naming
    /// `room` as its way in pinned it: the request proves nothing of
    /// who asks, so a node is to take it only from a process it reads
    /// as a link's end. `ask` and `opened` tell a later ask of one
    /// room and source from an earlier one, whichever reaches the
    /// node first: the later came over the link that opened later,
    /// or over one link bears the greater number. That holds of the
    /// asks a node holds at once and no further, so a node is to
    /// keep neither word past the ask that said it: a clock set back
    /// makes a later link read as the earlier, and two links that
    /// opened within a millisecond, as an end built before the
    /// words, say nothing that tells their asks apart.
    RoomSenses {
        /// The room, as its link's way in names it.
        room: String,
        /// The source, as a unit opens with it.
        source: String,
        /// The units its cells sense of that source.
        units: Vec<String>,
        /// The count the room has read up to, or none for all.
        #[serde(default)]
        after: u64,
        /// The number the room's end gave the ask, which an end that
        /// asks is to count upward over one link; nought from an end
        /// built before the word.
        #[serde(default)]
        ask: u64,
        /// When the link the ask came over opened, in milliseconds of
        /// the wall clock of the machine whose node is asked: a
        /// link's numbers start over as it opens again, so this
        /// tells one link's asks from the next's, unless that clock
        /// was set back between the two or both opened within a
        /// millisecond. It is the asked node's own machine's clock,
        /// so one ahead of that clock is no link's. Nought from an
        /// end built before the word.
        #[serde(default)]
        opened: i64,
        /// The fence the cell that senses each unit runs in on the
        /// room, by the unit as `units` says it: handed on only by
        /// the end of a link this node dialled by its own program
        /// to a machine a make of its booked under that very name.
        /// A unit none is said of, and every unit of an ask from any
        /// other end or one built before the word, is judged at the
        /// strictest.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        fences: BTreeMap<String, Kind>,
    },
    /// As `Sensed`, held open: answered once a record of the cell's
    /// own has moved after `after`, or with none once `within` seconds
    /// pass; an asker that hangs up leaves the wait. An ask of its own
    /// rather than a word more on `Sensed`, which a node that can't
    /// wait would pass over and answer at once, as though it had
    /// waited and nothing moved.
    SensedWithin {
        /// The cell's address.
        cell: String,
        /// The count the asker has read up to, or none for all.
        #[serde(default)]
        after: u64,
        /// How long to wait for a record to move, in seconds.
        within: u32,
    },
    /// The whole state, then each change, for as long as the client stays.
    Watch {
        /// Which groups' messages to send, or none when not given; sessions
        /// are always sent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        groups: Option<Pattern>,
        /// How many of the latest messages the first state holds, none when
        /// not given.
        #[serde(default)]
        recent: usize,
    },
}

/// What a [`Start`] says of the terminals that ever joined the
/// session it brings in (`none_joined`): on the wire `true` where it
/// says none did, and left out where it says nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(into = "bool")]
pub enum NoneJoined {
    /// Nothing is said of them, so the session is read as one a
    /// terminal may have joined.
    #[default]
    Unsaid,
    /// None ever joined it.
    Said,
}

impl NoneJoined {
    /// Whether it says none ever joined.
    #[must_use]
    pub fn said(&self) -> bool {
        matches!(self, Self::Said)
    }

    /// Whether it says nothing, so is left off the wire.
    fn unsaid(&self) -> bool {
        !self.said()
    }
}

impl From<bool> for NoneJoined {
    fn from(said: bool) -> Self {
        if said { Self::Said } else { Self::Unsaid }
    }
}

impl<'de> Deserialize<'de> for NoneJoined {
    /// Reads `true` as said and anything else as unsaid, so a word
    /// of a shape this build doesn't know costs the start that word
    /// alone, as what it says of who asked it does.
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let said = serde_json::Value::deserialize(said)?;
        Ok(matches!(said, serde_json::Value::Bool(true)).into())
    }
}

impl From<NoneJoined> for bool {
    fn from(word: NoneJoined) -> Self {
        word.said()
    }
}

/// A program to start held, and where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    /// What the machine it starts on must be.
    pub work: Work,
    /// The folder it starts in on that machine: a full path, or a path
    /// within its home, since only that machine knows where its home is.
    /// It starts in its home when this names none. Naming a folder that
    /// machine hasn't, it is refused where `strict`, and where it came
    /// in a fence to a machine that begins it under another account's
    /// home; any other still starts in that machine's home, until the
    /// callers that lean on that name none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// Whether a `folder` named that the machine hasn't refuses the start
    /// rather than beginning it at home, as a sprout's must, its folder
    /// being the work's. Left out when not, so an older node still reads
    /// the start, and begins it at home.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub strict: bool,
    /// The program and its arguments, run through the login shell there.
    pub command: Vec<String>,
    /// Whether a machine may be made for it from a provider's offer, which
    /// may cost money, where no machine of the realm takes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub may_cost: bool,
    /// Whether it brings in a session the person carried: set by the node
    /// first asked, which judged who asked, only for the person's start
    /// of a carry's command, and passed on as it relays it. What an asker
    /// says of it is never taken, so no agent's start is taken for a carry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carries: bool,
    /// Whether no terminal ever joined the session it brings in, where
    /// it is a carry's arrival: set by the node first asked, of a
    /// session that leaves its own machine for another, where the
    /// hold that session is seen in there says none ever joined it,
    /// and passed on as it relays it. What an asker says of it is
    /// never taken, and the node it is relayed to keeps it only of a
    /// carry's arrival from the machine that relayed it, asked by the
    /// end of a link whose key proved that machine, where no hold it
    /// kept of that session says otherwise; so kept, the arrival's
    /// holder is told none ever joined, and the session isn't listed
    /// as having lost a terminal it never had. Left out when not, so an older
    /// node still reads the start; one that drops the word starts the
    /// arrival as it did before it, its session listed from its
    /// arrival on, never hidden.
    #[serde(default, skip_serializing_if = "NoneJoined::unsaid")]
    pub none_joined: NoneJoined,
    /// The asker's own name for this one start, which it asks again
    /// under when no answer came: an ask under a name the same asker
    /// already asked joins that start, landing or landed, rather than
    /// starting and counting another. A node that knows no such name
    /// passes over it and starts each ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once: Option<String>,
    /// What its cell is called on the map in place of its window's name,
    /// kept in the book with the start and carried with it as it is
    /// relayed. A node that knows no title passes over it, and its cell
    /// goes by its window's name as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The cell that owns the work, by its address, as the asker names it:
    /// kept in the book with the start and carried with it as it is
    /// relayed, so a map says whose work a session does. Its word alone,
    /// so it proves nothing, unlike the starter the node finds itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The zone its work is in, within the checkout it was asked from,
    /// as `home/someone/harbour`, where a rule moved it out of that
    /// checkout ([`crate::sprout::Sprouted::cut`]): a machine declaring
    /// how to cut a tree ([`crate::declared::Trees`]) cuts one with that
    /// zone and begins it there. A node that knows no zone passes over
    /// it, and begins it where it would have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<PathBuf>,
    /// Who asked for its cell, as the asker says: kept in the book with
    /// the start for as long as the book holds its line, so a map says
    /// which cell made which. The starter the node finds itself is the
    /// hand the start came by, which for a cell started through another
    /// is that other, whoever asked it. This is the asker's word alone,
    /// so it proves nothing and nothing weighs it: it is drawn, never
    /// judged by. One left out names none, an end that knows no maker
    /// passes over it, and one this build can't read, or whose cell
    /// could be no address, is read as none: a start that didn't read
    /// would end the link it came over, for a word nothing rests on.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Maker::or_none"
    )]
    pub made_by: Option<Maker>,
    /// Who asked it and when, with a hash of its seed's words, as the
    /// node that counted it at its own socket says to the machine it
    /// relays it to ([`Asked`]). Never the asker's word: a node drops
    /// whatever a client or a worker's session hands it here and says
    /// its own, and a node it is relayed to keeps it only from the
    /// machine that made it, over a link whose key proved that one. One
    /// left out says nothing, as a node from before it says nothing,
    /// and one this build can't read is read as none, costing the start
    /// this word alone.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Asked::or_none"
    )]
    pub asked: Option<Asked>,
    /// The cell the book of the machine it left names the starter of
    /// the session this start carries in, where it is a carry's
    /// arrival: `{"cell": ADDRESS}`, as the node that carries the
    /// session read its own book of starts of the hold the session
    /// left, which of a session a carry brought to it is the word it
    /// kept of the node before. Never the asker's word: a node drops
    /// whatever a client or a worker's session hands it here and
    /// says its own, or none, and a node it is relayed to keeps it
    /// only of a carry's arrival from the machine that relayed it,
    /// asked by the end holding its claim on that machine over a
    /// link whose key proved that one, or where its own carry of
    /// that session there kept the same cell. One left out says
    /// nothing, as
    /// a node from before it says nothing, and anything but a cell
    /// that could be an address is read as none, costing the start
    /// this word alone.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Maker::a_cell_or_none"
    )]
    pub starter: Option<Maker>,
}

/// Who asked a [`Start`], as the node that counted it at its own socket
/// read its asker there: `{"by": "person" | {"cell": ADDRESS}, "at":
/// MILLISECONDS, "words": HASH}`. `by` is the person, or the cell whose
/// session claims the asking process; `at` is when that node counted
/// it; `words` is the SHA-256, in 64 lowercase hex digits, of the words
/// and the link its seed carried as that node received it
/// ([`crate::sprout::seed_hash`]), so a session told who asked can tell
/// whether the seed it was handed is the one that was asked. Where a
/// cell's session asked it as a sprout through its worker socket, it
/// says beside them how that session's hold stood ([`Asker`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Asked {
    /// Who asked, as the counting node read the asking process.
    pub by: Maker,
    /// When that node counted it, in milliseconds since the epoch.
    pub at: i64,
    /// The hash of its seed's words and link.
    pub words: String,
    /// How the asking session's hold stood as that node counted it,
    /// written among the words above, where that node read it.
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub asker: Option<Box<Asker>>,
}

/// How the hold a start's asker ran in stood as its node counted the
/// start: `"joined": COUNT`, how many terminals were joined to it;
/// `"unjoined_since": TIME`, since when none was, as that hold's
/// record says both ([`crate::hold::Held`]); and `"typed"`, what the
/// asking session said the person typed there ([`Typed`]). The first
/// two are the node's own reading of a hold it keeps, so a session
/// started by the ask can tell whether a terminal was on its asker
/// when the line it is said to come of was typed. The third is the
/// asker's word alone and proves nothing by itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Asker {
    /// How many terminals were joined to the asking hold.
    pub joined: u32,
    /// Since when none was, as an RFC 3339 time, where it says one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unjoined_since: Option<String>,
    /// What the asking session said the person typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typed: Option<Typed>,
}

impl Asker {
    /// It where it could be so: a time that reads as one where it
    /// says one, and what was typed only where that could be so
    /// ([`Typed::fit`]), which costs it that word alone.
    #[must_use]
    pub fn fit(self) -> Option<Self> {
        let timed = |since: &String| since.parse::<jiff::Timestamp>().is_ok();
        let Self {
            joined,
            unjoined_since,
            typed,
        } = self;
        unjoined_since.as_ref().is_none_or(timed).then(|| Self {
            joined,
            unjoined_since,
            typed: typed.and_then(Typed::fit),
        })
    }
}

/// What a session asking a start says the person typed to it, which
/// the start comes of: `{"line": HASH, "at": MILLISECONDS, "changes":
/// [CHANGE, ...]}`. `line` is the SHA-256 of the typed line, in 64
/// lowercase hex digits; `at` is when it was typed; `changes` are the
/// changes its harness read out of that line, each as it names one,
/// which no node reads. It is that session's word alone: a node
/// carries it beside its own reading of the asking hold ([`Asker`])
/// and judges nothing by it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Typed {
    /// The hash of the line typed.
    pub line: String,
    /// When it was typed, in milliseconds since the epoch.
    pub at: i64,
    /// The changes read out of it.
    pub changes: Vec<String>,
}

impl Typed {
    /// The most changes one names.
    pub const CHANGES_MOST: usize = 8;
    /// The most bytes one change is named in.
    pub const CHANGE_MOST: usize = 512;

    /// It where it could be so: a line hashed to 64 lowercase hex
    /// digits, typed at no time before the epoch, naming one change
    /// to [`Self::CHANGES_MOST`], each in one byte to
    /// [`Self::CHANGE_MOST`].
    #[must_use]
    pub fn fit(self) -> Option<Self> {
        let named = |change: &String| (1..=Self::CHANGE_MOST).contains(&change.len());
        let bounded = (1..=Self::CHANGES_MOST).contains(&self.changes.len());
        (is_a_hash(&self.line) && self.at >= 0 && bounded && self.changes.iter().all(named))
            .then_some(self)
    }

    /// What an ask says was typed: none where it says nothing, and
    /// none too where what it says isn't one as this build writes it
    /// ([`Self::fit`]) or says a word of its own twice, so that costs
    /// the ask this word alone and never the start. A key this build
    /// doesn't know is passed over.
    ///
    /// # Errors
    ///
    /// Only where what is said is held by no read at all, as
    /// [`Maker::or_none`] says.
    pub fn or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        Ok(said
            .deserialize_any(OrNone::<TypedSaid>::default())?
            .and_then(Self::fit))
    }
}

/// Whether `said` is a SHA-256 as these words write one: 64 lowercase
/// hex digits.
fn is_a_hash(said: &str) -> bool {
    said.len() == HASH_DIGITS
        && said
            .bytes()
            .all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
}

/// How many hex digits a SHA-256 is written in.
const HASH_DIGITS: usize = 64;

impl Asked {
    /// It where it could be so: asked by a cell whose address could be
    /// one or by the person ([`Maker::fit`]), at no time before the
    /// epoch, of words hashed to 64 lowercase hex digits.
    #[must_use]
    pub fn fit(self) -> Option<Self> {
        let hashed = is_a_hash(&self.words);
        let Self {
            by,
            at,
            words,
            asker,
        } = self;
        let by = by.fit()?;
        // How a hold stood is said only of a cell's ask.
        let asker = asker.filter(|_| matches!(by, Maker::Cell(_)));
        let asker = asker.and_then(|asker| asker.fit()).map(Box::new);
        (hashed && at >= 0).then_some(Self {
            by,
            at,
            words,
            asker,
        })
    }

    /// What a start or its line says of who asked it: none where it
    /// says nothing, and none too where what it says isn't one as this
    /// build writes it ([`Self::fit`]), as a later build may write
    /// another, so that costs the start or the line this word alone. A
    /// key this build doesn't know is passed over, and one of its own
    /// said twice makes it none, since two readers would keep either.
    /// How its asker's hold stood ([`Asker`]) is read only where
    /// `joined` is a count said once, and otherwise costs it that
    /// alone.
    ///
    /// # Errors
    ///
    /// Only where what is said is held by no read at all, as
    /// [`Maker::or_none`] says.
    pub fn or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        Ok(said
            .deserialize_any(OrNone::<AskedSaid>::default())?
            .and_then(Self::fit))
    }
}

/// Who a start's `asked` says asked it, read as [`Maker::or_none`]
/// reads one.
struct SaidBy(Option<Maker>);

impl<'de> Deserialize<'de> for SaidBy {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        Maker::or_none(said).map(Self)
    }
}

/// What is said typed, read as [`Typed::or_none`] reads it.
struct SaidTyped(Option<Typed>);

impl<'de> Deserialize<'de> for SaidTyped {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        Typed::or_none(said).map(Self)
    }
}

/// The words of one thing said key by key, each kept as often as it
/// was said, and what they make once all are read ([`OrNone`]).
trait Keys: Default {
    /// What the words make.
    type Made;
    /// What it is, for a reader told it was looked for.
    const WHAT: &'static str;

    /// Keeps the value said under `key`, or reads past one it doesn't
    /// know.
    fn key<'de, A: serde::de::MapAccess<'de>>(
        &mut self,
        key: &str,
        said: &mut A,
    ) -> Result<(), A::Error>;

    /// What was said, where each word it needs was said once and as
    /// what it is.
    fn made(self) -> Option<Self::Made>;
}

/// Reads what is said of one thing, whatever its shape: a map key by
/// key ([`Keys`]), and anything else as none.
struct OrNone<S>(std::marker::PhantomData<S>);

impl<S> Default for OrNone<S> {
    fn default() -> Self {
        Self(std::marker::PhantomData)
    }
}

impl<'de, S: Keys> serde::de::Visitor<'de> for OrNone<S> {
    type Value = Option<S::Made>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(S::WHAT)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
        Ok(None)
    }

    /// A list says none, and is read to its end as a value is.
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut said: A) -> Result<Self::Value, A::Error> {
        while said.next_element::<serde_json::Value>()?.is_some() {}
        Ok(None)
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut said: A) -> Result<Self::Value, A::Error> {
        let mut words = S::default();
        while let Some(key) = said.next_key::<String>()? {
            words.key(&key, &mut said)?;
        }
        Ok(words.made())
    }
}

/// One word, where it was said once and as what it is.
fn once<T>(said: Vec<Option<T>>) -> Option<T> {
    let mut said = said.into_iter();
    match (said.next(), said.next()) {
        (Some(one), None) => one,
        _ => None,
    }
}

/// What is said of who asked a start ([`Asked::or_none`]): one where
/// `by`, `at` and `words` are each said once, as who asks, a whole
/// number and text, and with them how the asker's hold stood where
/// `joined` is said once, as a count.
#[derive(Default)]
struct AskedSaid {
    by: Vec<Option<Maker>>,
    at: Vec<Option<i64>>,
    words: Vec<Option<String>>,
    joined: Vec<Option<u32>>,
    unjoined_since: Vec<Option<String>>,
    typed: Vec<Option<Typed>>,
}

/// Text, where a value is text.
fn text(said: serde_json::Value) -> Option<String> {
    match said {
        serde_json::Value::String(text) => Some(text),
        _ => None,
    }
}

impl Keys for AskedSaid {
    type Made = Asked;
    const WHAT: &'static str = "who asked a start";

    fn key<'de, A: serde::de::MapAccess<'de>>(
        &mut self,
        key: &str,
        said: &mut A,
    ) -> Result<(), A::Error> {
        let value = |said: &mut A| said.next_value::<serde_json::Value>();
        match key {
            "by" => self.by.push(said.next_value::<SaidBy>()?.0),
            "at" => self.at.push(value(said)?.as_i64()),
            "words" => self.words.push(text(value(said)?)),
            "joined" => {
                let count = value(said)?.as_u64();
                self.joined
                    .push(count.and_then(|count| u32::try_from(count).ok()));
            }
            "unjoined_since" => self.unjoined_since.push(text(value(said)?)),
            "typed" => self.typed.push(said.next_value::<SaidTyped>()?.0),
            _ => drop(value(said)?),
        }
        Ok(())
    }

    fn made(self) -> Option<Asked> {
        let asker = || {
            // Since when none was joined may go unsaid, and costs the
            // hold's standing where it is said twice or as no text.
            let since = self.unjoined_since;
            let unjoined_since = if since.is_empty() {
                None
            } else {
                Some(once(since)?)
            };
            Some(Box::new(Asker {
                joined: once(self.joined)?,
                unjoined_since,
                // Said twice or unfit, it is none and the rest stands.
                typed: once(self.typed),
            }))
        };
        Some(Asked {
            by: once(self.by)?,
            at: once(self.at)?,
            words: once(self.words)?,
            asker: asker(),
        })
    }
}

/// What is said typed ([`Typed::or_none`]): one where `line`, `at` and
/// `changes` are each said once, as text, a whole number and a list
/// of text.
#[derive(Default)]
struct TypedSaid {
    line: Vec<Option<String>>,
    at: Vec<Option<i64>>,
    changes: Vec<Option<Vec<String>>>,
}

impl Keys for TypedSaid {
    type Made = Typed;
    const WHAT: &'static str = "what was typed";

    fn key<'de, A: serde::de::MapAccess<'de>>(
        &mut self,
        key: &str,
        said: &mut A,
    ) -> Result<(), A::Error> {
        let value = said.next_value::<serde_json::Value>()?;
        match key {
            "line" => self.line.push(text(value)),
            "at" => self.at.push(value.as_i64()),
            "changes" => self.changes.push(match value {
                serde_json::Value::Array(changes) => changes.into_iter().map(text).collect(),
                _ => None,
            }),
            _ => {}
        }
        Ok(())
    }

    fn made(self) -> Option<Typed> {
        Some(Typed {
            line: once(self.line)?,
            at: once(self.at)?,
            changes: once(self.changes)?,
        })
    }
}

/// Who asked for a cell, as a [`Start`] says it: `{"cell": ADDRESS}` or
/// `"person"`. Apart from the person rather than an address left out,
/// so a start that says the person asked is told from one that says
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Maker {
    /// A cell, by its address.
    Cell(String),
    /// The person, by their own hand or through a cell they told to.
    Person,
}

impl Maker {
    /// It where it could be so: a cell whose address could be none
    /// ([`crate::forage::is_address`]) is no maker.
    #[must_use]
    pub fn fit(self) -> Option<Self> {
        match &self {
            Self::Cell(address) => crate::forage::is_address(address).then_some(self),
            Self::Person => Some(self),
        }
    }

    /// What a start or its line says of who made it: none where it
    /// says nothing, and none too where what it says isn't a maker as
    /// this build writes one, as a later build may write another, or
    /// names a cell that could be no address ([`Self::fit`]), so that
    /// costs the start or the line this word alone. It is read as it
    /// was said, key by key, not out of a value already made of it: a
    /// value keeps the last of a key said twice, where another reader
    /// keeps the first, and each reader of a line has to make the same
    /// of it.
    ///
    /// # Errors
    ///
    /// Only where what is said is held by no read at all: nested
    /// deeper than a line is read to, a number past any kept, a string
    /// that is no text. One said twice is no start either, as any word
    /// a start knows is that is said twice.
    pub fn or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        Ok(said.deserialize_any(Said)?.and_then(Self::fit))
    }

    /// What a start says of the cell that started the session it
    /// carries in ([`Start::starter`]): read as [`Self::or_none`]
    /// reads a maker, and none where that says the person, since a
    /// starter is a cell.
    ///
    /// # Errors
    ///
    /// As [`Self::or_none`] says.
    pub fn a_cell_or_none<'de, D: serde::Deserializer<'de>>(
        said: D,
    ) -> Result<Option<Self>, D::Error> {
        Ok(Self::or_none(said)?.filter(|said| matches!(said, Self::Cell(_))))
    }
}

/// Reads what is said of a maker, whatever its shape
/// ([`Maker::or_none`]).
struct Said;

impl<'de> serde::de::Visitor<'de> for Said {
    type Value = Option<Maker>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("who asked for a cell")
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_str<E>(self, said: &str) -> Result<Self::Value, E> {
        Ok((said == "person").then_some(Maker::Person))
    }

    /// A list names none, and is read to its end as a value is, so
    /// one no read holds is no start here either.
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut said: A) -> Result<Self::Value, A::Error> {
        while said.next_element::<serde_json::Value>()?.is_some() {}
        Ok(None)
    }

    /// A cell where `cell` is the one key said, once, and names text.
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut said: A) -> Result<Self::Value, A::Error> {
        let mut keys = 0_usize;
        let mut cell = None;
        while let Some((key, value)) = said.next_entry::<String, serde_json::Value>()? {
            keys += 1;
            if let ("cell", serde_json::Value::String(address)) = (key.as_str(), value) {
                cell = Some(address);
            }
        }
        Ok(cell.filter(|_| keys == 1).map(Maker::Cell))
    }
}

/// The longest title a start may name, in characters, so a cell's name
/// fits a line of the map.
pub const TITLE_LONGEST: usize = 120;

/// Why `title` can't name a start's cell, if it can't: it is empty, longer
/// than [`TITLE_LONGEST`] characters, or holds a control character, a line
/// break among them, which would break the map's one line per cell.
#[must_use]
pub fn title_refused(title: &str) -> Option<String> {
    if title.trim().is_empty() {
        Some("a title says something".to_owned())
    } else if title.chars().count() > TITLE_LONGEST {
        Some(format!("a title is at most {TITLE_LONGEST} characters"))
    } else if title.chars().any(char::is_control) {
        Some("a title is one line, with no control characters".to_owned())
    } else {
        None
    }
}

/// A recall the end of a link asks its node for the machine at the
/// link's other end, for [`Request::Recall`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallFor {
    /// The machine whose node asks.
    pub from: String,
    /// The recall, as the daemon interface's `recall` names its
    /// `sessions`, `most` and `within`. The node that answers holds
    /// it to a recall's bounds itself, whatever the node that asked
    /// read of it.
    pub asked: serde_json::Value,
    /// Whether the link's key proved `from` the machine asking, said
    /// by the link's end. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether `from` is the machine kept as having made this one,
    /// said by the link's end. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
}

/// The entries the end of a link asks its node for the machine at
/// the link's other end, for [`Request::EntriesFor`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntriesFor {
    /// The machine whose node asks.
    pub from: String,
    /// The entries asked, as [`Request::Entries`] names them. The
    /// node that answers holds them to an ask's shape itself,
    /// whatever the node that asked read of them.
    pub asked: Entries,
    /// Whether the link's key proved `from` the machine asking, said
    /// by the link's end. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether `from` is the machine kept as having made this one,
    /// said by the link's end. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
}

/// The entries asked of a session's log, for [`Request::Entries`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entries {
    /// The session, by its id.
    pub session: String,
    /// The entry its asker holds the log up to, by its id, so only
    /// what was written after it is said. Left out for the whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Whether its asker stays for each entry written after those
    /// the log holds, for as long as one ask is answered. The
    /// reader is handed the word and is what stays. Left out when
    /// not, so a node from before the word reads an ask that
    /// follows nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub follow: bool,
    /// How many of the last entries its asker wants of those the
    /// ask would be said, so a long log is read from its end back, a
    /// page at a time. The reader is handed the word and is what
    /// counts. Left out for all of them, so a node from before the
    /// word reads an ask for the whole. Any whole number is read
    /// ([`Self::count`]).
    #[serde(
        default,
        deserialize_with = "Entries::count",
        skip_serializing_if = "Option::is_none"
    )]
    pub last: Option<u32>,
    /// The entry its asker wants only what was written before, by
    /// its id: the page before the one that began with it. Left out
    /// for what the log holds to its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Whether its asker wants each entry in the reader's lighter
    /// form, which the reader alone knows. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lean: bool,
}

impl Entries {
    /// How many `said` says, any whole number of it held to what the
    /// field holds: one below nought as nought and one past its most
    /// as its most. Neither is a count a node takes, so a count out
    /// of range is refused in the range's own words whatever its
    /// size, and never as a line that couldn't be read.
    ///
    /// # Errors
    ///
    /// Where what is said is no number, or one written with a
    /// fraction, an exponent or a sign that is neither below
    /// nought nor past the field's most.
    fn count<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<u32>, D::Error> {
        let Some(said) = Option::<serde_json::Number>::deserialize(said)? else {
            return Ok(None);
        };
        if let Some(count) = said.as_u64() {
            return Ok(Some(u32::try_from(count).unwrap_or(u32::MAX)));
        }
        if said.as_i64().is_some() {
            return Ok(Some(0));
        }
        // What is left is written with a fraction or an exponent,
        // or is past what a whole number's own reading holds.
        let most = f64::from(u32::MAX);
        match said.as_f64() {
            Some(count) if count < 0.0 => Ok(Some(0)),
            Some(count) if count > most => Ok(Some(u32::MAX)),
            _ => Err(serde::de::Error::custom("a count is a whole number")),
        }
    }
}

/// What a node says of a session's entries as its reader says them,
/// and then how that ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Entered {
    /// Bytes the reader wrote, in base64: a line it wrote goes over
    /// as many of these as hold it. Before a [`Self::Cut`] or a
    /// [`Self::Failed`], what was sent after the last line break is
    /// no line.
    Out(String),
    /// Nothing was sent for a while to an ask that follows
    /// ([`Entries::follow`]), said by the node that runs the
    /// reader, and nothing ended: more may follow. An ask that
    /// follows nothing is never said it.
    Quiet,
    /// The reader ended well, having said all it had to. To an ask
    /// that follows, it says the entries were not followed: a
    /// reader that follows doesn't end of itself, and a node or
    /// a reader from before the word reads none of it.
    Ended,
    /// The node ended the reader at a bound of its own, and why:
    /// `after` is the id of the entry to ask again after, the last
    /// it sent whole or, of an ask that follows to which it sent
    /// none, the one that ask named.
    Cut {
        /// The entry to ask again after, by its id. Left out of an
        /// ask that follows which named none and was sent none:
        /// the whole is asked again.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<String>,
        /// Which bound, in a line that says to ask again.
        why: String,
    },
    /// The reader couldn't be run, said a line past what the node
    /// holds, ended badly or, of an ask that follows nothing, was
    /// ended at a bound before the node had sent an entry whole,
    /// and why.
    Failed(String),
}

impl Entered {
    /// Whether nothing follows it.
    #[must_use]
    pub fn ends(&self) -> bool {
        !matches!(self, Self::Out(_) | Self::Quiet)
    }
}

/// The starts a carry would ask, for [`Request::Takes`]: each session's
/// arrival and its quest's own, as it would ask them were nobody to
/// order it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taking {
    /// Each arrival, in the order the carry would start them.
    pub starts: Vec<Start>,
    /// Whether an orchestrator orders the carry, so an agent's arrival is
    /// weighed as starting uncounted, as the carry line its order keeps
    /// would free it. Only words: the start itself is held to that line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ordered: bool,
    /// Whether the end of a link asks it for the person, of a carry
    /// that end runs, as [`Request::Steer`]'s `proven` says of its
    /// tell. Left out when not, as there. A node where no person
    /// works takes the arrival of a carry home as the person's on
    /// it, by the clauses that tell is held to, and never of a
    /// carry said `ordered`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
}

/// New work to start a session on: the session's first words come from
/// `words`, a link or what the work is, and its folder is the one named,
/// the checkout a link's repository has under home, or where the asker
/// is, judged as the asker could reach it and never home itself. It
/// starts on `on`; else where `needs` say, wherever its folder is; else
/// where placement chooses, where its folder is a repository's own
/// checkout under `~/src` fetching from a remote, or a bare repository's
/// trunk, beginning here instead where the machine chosen hasn't it; here
/// otherwise. It goes to one that costs money only where it names one or
/// needs the cloud, or, the person's, where every machine heard is past
/// its room and a cloud machine linked has room. A field it doesn't know
/// is refused, so work needing what this node can't read, as `needs` was
/// to nodes before it, never starts here unsaid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sprout {
    /// The work: a link alone, or words.
    pub words: Vec<String>,
    /// The repository's folder it works in, as the asker names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// The cell it comes from, by its address or its quest's id, which
    /// its quest is tied to ([`crate::sprout::origin_cell`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The machine it starts on, by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// What the machine it starts on must be, such as `cloud`, where no
    /// machine is named; placement chooses among those that are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Need>,
    /// Where the asker says it is, which counts only for the person and
    /// only where the node can't see where the asker is itself, as on a
    /// Mac.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<PathBuf>,
    /// The model its session runs on, where it names one; the machine
    /// it starts on chooses where it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<Model>,
    /// What its asker says the person typed to it, which the work
    /// comes of ([`Typed`]): a session's word alone, which the node
    /// keeps with the start only of a cell's sprout, beside its own
    /// reading of the hold that session runs in, and only from a
    /// process that session's pi started itself. One that couldn't be
    /// so is read as none and the sprout starts all the same.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Typed::or_none"
    )]
    pub typed: Option<Typed>,
    /// The quest its session works, by that quest's id, where it
    /// names one ([`crate::sprout::a_quests_id`]): its session is told
    /// to load that quest and make none
    /// ([`crate::sprout::works_in`]), and its seed says so. It is told
    /// to the session and nothing more: no node shares a quest or
    /// judges whose it is. Left out where it names none. A node from
    /// before it refuses a sprout that says it, as any field it
    /// doesn't know, so none begins making a quest of its own where
    /// one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
}

/// The model a sprout's session runs on, as pi names one: a provider's
/// and its own name, of letters, digits, `-`, `_`, `.`, `/` and `:`,
/// never a flag or a path, as a reopened session's is judged. So no word
/// a sprout says in a model's place reopens a session, loads a file or
/// reads as another word of the command it ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Model(String);

impl Model {
    /// Whether `name` names a model.
    #[must_use]
    pub fn names(name: &str) -> bool {
        let plain = name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | ':'));
        !name.is_empty() && plain && !name.starts_with(['-', '/', '.']) && !name.contains("..")
    }

    /// Its name, as pi is told it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Model {
    type Error = String;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        if Self::names(&name) {
            Ok(Self(name))
        } else {
            Err(format!(
                "{name:?} names no model: say a provider's and its own name, such as \
                 anthropic/claude-fable-5-2"
            ))
        }
    }
}

impl From<Model> for String {
    fn from(model: Model) -> Self {
        model.0
    }
}

/// A mark asked laid or lifted ([`Request::Stays`]): whose it is, which
/// of the two, and who asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stay {
    /// The machine whose mark it is.
    pub machine: String,
    /// Whether the mark is lifted, where it is laid otherwise.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lift: bool,
    /// The machine that asked, as the end of its link with this
    /// one says; absent where a client asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// Who asks a carry the person didn't: a program on the machine that
/// made a room, by the unit it runs in, and why it asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByAProgram {
    /// The unit the program runs in, as its machine's node told it.
    pub unit: String,
    /// Why it asks, in its own words.
    pub why: String,
}

/// A carry of a room's one seat that a program on the machine that
/// made the room asks ([`Request::CarryAsked`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarryAsked {
    /// The quest whose seat is carried.
    pub quest: String,
    /// The room beside this one it goes to.
    pub to: String,
    /// The machine whose program asks, as the end of its link with
    /// this one says.
    pub from: String,
    /// The unit that program runs in.
    pub unit: String,
    /// Why it asks.
    pub why: String,
}

/// An arrival asked after ([`Request::Unbegun`]): whose it was, the
/// hold its start was answered with where the asker kept that, and
/// which machine asks. What is answered is the asked node's own
/// reading of its own holds and sessions, never the arrival's words
/// nor a session's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unbegun {
    /// The session the arrival would have run.
    pub session: String,
    /// The hold the asked machine answered the arrival's start with,
    /// where the node that asked the start kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    /// The machine that asks, as the end of its link with this one
    /// says; absent where a client asks, which is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl Unbegun {
    /// The longest session an ask after an arrival may name, in
    /// bytes; a session's id is 36. What it gives: what a link's end
    /// and a node say and keep of an ask is bounded, whoever asks.
    pub const SESSION_MOST: usize = 128;

    /// The longest hold an ask after an arrival may name, in bytes;
    /// a hold's id is 8.
    pub const HELD_MOST: usize = 64;

    /// Whether an ask that names `session` and `held` names no more
    /// than those bounds.
    #[must_use]
    pub fn named_within(session: &str, held: Option<&str>) -> bool {
        session.len() <= Self::SESSION_MOST && held.is_none_or(|held| held.len() <= Self::HELD_MOST)
    }
}

/// A secret's value on its way to the one command the person
/// approved for it ([`Request::Secret`]): the session that asked,
/// its want, the command and the variable the value goes in as the
/// machine that showed them to the person says them, how long the
/// command may run, and the value. Nothing of it is the asking
/// session's to say here: what runs is what the person saw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secret {
    /// The session that asked for it.
    pub session: String,
    /// Its want's id, as its harness named it.
    pub want: String,
    /// The variable of the command's environment the value goes in.
    pub given: String,
    /// The command and its arguments.
    pub argv: Vec<String>,
    /// The most minutes the command may run.
    pub minutes: u32,
    /// The value.
    pub value: crate::hidden::Hidden,
    /// The machine that sends it, as the end of its link with this
    /// one says; absent where a client asks, which is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl Secret {
    /// The longest session one may name, in bytes; an id is 36.
    pub const SESSION_MOST: usize = 128;

    /// The longest want one may name, in bytes; a want's id is its
    /// kind and a time, some forty.
    pub const WANT_MOST: usize = 128;

    /// The longest name of a variable, in bytes.
    pub const GIVEN_MOST: usize = 128;

    /// The most bytes of a command, its words joined by spaces, as
    /// a run's are measured.
    pub const ARGV_MOST: usize = 8192;

    /// The most minutes a command may be given: the hour a secret
    /// ask is waited on at the most.
    pub const MINUTES_MOST: u32 = 60;

    /// The most bytes of a value: as much as an ask or its answer
    /// may hold.
    pub const VALUE_MOST: usize = 64 * 1024;

    /// What of this is past a bound or can't be what it says, in
    /// fixed words that say nothing of the value, or nothing where
    /// it is within them all: a session and a want that are named
    /// and no longer than their bounds; a variable's name of
    /// letters, digits and `_` that opens with no digit; a command
    /// of at least one word, the first not empty, no longer than
    /// its bound; minutes from one to the most; and a value of at
    /// least one byte and no more than its bound that holds no NUL,
    /// which no variable can. What it gives: what a link's end and
    /// a node keep and run of one is bounded and well formed,
    /// whoever sends it, and nothing is ever cut to fit.
    #[must_use]
    pub fn amiss(&self) -> Option<&'static str> {
        let named = |word: &str, most: usize| !word.is_empty() && word.len() <= most;
        let variable = |name: &str| {
            let mut letters = name.bytes();
            letters
                .next()
                .is_some_and(|first| first == b'_' || first.is_ascii_alphabetic())
                && letters.all(|letter| letter == b'_' || letter.is_ascii_alphanumeric())
        };
        let command = self.argv.iter().map(String::len).sum::<usize>() + self.argv.len();
        if !named(&self.session, Self::SESSION_MOST) || !named(&self.want, Self::WANT_MOST) {
            Some("it names no session or want, or one past 128 bytes")
        } else if !named(&self.given, Self::GIVEN_MOST) || !variable(&self.given) {
            Some("the variable it names is none a command's environment takes")
        } else if self.argv.first().is_none_or(String::is_empty) || command > Self::ARGV_MOST {
            Some("it names no command, or one past 8192 bytes")
        } else if self.minutes == 0 || self.minutes > Self::MINUTES_MOST {
            Some("its minutes are none from 1 to 60")
        } else if self.value.is_empty() || self.value.len() > Self::VALUE_MOST {
            Some("its value is empty or past 64 KiB")
        } else if self.value.reveal().contains(&0) {
            Some("its value holds a byte no variable can")
        } else {
            None
        }
    }
}

/// A command to run, and where. It never makes a machine, since a run
/// is over long before one would link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    /// What the machine it runs on must be.
    pub work: Work,
    /// The folder it runs in there, as for [`Start`]. An agent's run
    /// that machine's launcher runs as another account is refused one
    /// that machine hasn't; any other begins in its home then, until
    /// its caller names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// The command and its arguments, run through the login shell there,
    /// or the plain one where `asked_by` says so, with nothing on its
    /// standard input.
    pub command: Vec<String>,
    /// Who asks it, as the machine it was asked of judged them. A node
    /// takes what is said here only as stricter than what it judges, and
    /// a run from another machine that says nothing as a strictly fenced
    /// agent's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<By>,
    /// The machine it was asked of, for the record of runs, and so that a
    /// run asked elsewhere is told no session here (`PI_SESSION_ID`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The person, where they asked it and their node sent it to a room
    /// made for agents as an agent's (`by`). It runs there through a
    /// shell that reads no profile, since the home it runs in is the
    /// agent's to write, and the record of runs there keeps who asked.
    /// Only a node says it: one asking here has it cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_by: Option<By>,
    /// The quest of the session the node it was asked of proved asks it,
    /// so an agent's run is told that quest's scratch there as its
    /// temporary folder, which is how pi-fence knows the one quest whose
    /// scratch it may write. Only a node says it: one asking here has it
    /// cleared, and set from the session it proves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// Whether a link's end, handing this run to its own node, let it
    /// as one a room beside this machine asked: a pinned key proved
    /// that room, and the machine that made this one said the room
    /// was given the run's quest. Left out where false, so a node
    /// from before it reads a run as it did. Only a link's end says
    /// it: what a far end says of it is dropped as the run is heard.
    /// A node that keeps which machine made it believes it only of
    /// a link's end, and runs what is so marked strictly fenced in
    /// the scratch of its quest, counted apart and bounded.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether a link's end, handing this run to its own node, says
    /// the machine that made this one asked it: the link's key proved
    /// that machine, and this machine's record of its maker names it,
    /// as for a start it relays ([`Request::Relayed`]). Left out where
    /// false, so a node from before it reads a run as it did. Only a
    /// link's end says it: what a far end says of it is dropped as the
    /// run is heard. A worker's node that keeps which machine made it
    /// believes it, of the askers it believes a relayed start's word of, and
    /// runs it as that machine's node judged it; a run any other
    /// machine asks it runs strictly fenced where a person works,
    /// and where none does only one its end marked a room beside's
    /// ([`Self::proven`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
    /// Whether a link's end, handing this run to its own node, let it
    /// as one a room beside this machine asked on no word of the
    /// quest it names: that room was proved as a sibling is, by a
    /// pinned key or by this node's dial of its line, the machine
    /// that made this one gave the room no part in that quest, or
    /// one in a quest this machine doesn't share itself, and the
    /// room said on that link that the same machine made it too.
    /// Never said with [`Self::proven`]: a node from before it reads
    /// a run so marked as one no end marked, and where no person
    /// works refuses it, where one it read as `proven` would begin in
    /// the scratch of the quest named, which the asking room was
    /// given no part in. Left out where false. Only a link's end says
    /// it: what a far end says of it is dropped as the run is heard.
    /// A node believes it as it believes [`Self::proven`], and only
    /// where it reads for itself which machine made it; what is so
    /// marked runs strictly fenced in a scratch kept for the asking
    /// room alone, for no quest, counted apart and bounded.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made_alike: bool,
    /// The act this run is, where it is one ([`Act`]): it names no
    /// command then, and the machine it names runs the words it
    /// declares for the act, as its node's own account, through no
    /// launcher and no shell. Left out where none, so a run is read as
    /// it was. A node or a link's end from before the word reads past
    /// it and is left a run that names no command, which every node
    /// refuses before anything runs: an act asked of an older machine
    /// runs nothing. A node that knows the word refuses a run saying
    /// it beside any command, whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<Acting>,
}

/// A named act asked of a machine: one of the fixed commands its own
/// configuration declares, which only root writes, run there by the
/// name alone. Nothing else is said: any other field is refused, so no
/// word of the asker's reaches what runs. An act is never placed: it
/// runs on the machine named or nowhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Act {
    /// The act's name, as the machine declares it
    /// ([`crate::acts::named`]).
    pub name: String,
    /// The machine that runs it, by its name.
    pub on: String,
}

impl Act {
    /// The run this act is between nodes ([`Run::act`]): one needing
    /// the machine it names and nothing else, naming no command, no
    /// folder and nobody, since the node asked judges who asks.
    #[must_use]
    pub fn run(self) -> Run {
        Run {
            work: Work {
                needs: vec![Need::Machine(self.on)],
                prefers: Vec::new(),
                tolerates: Vec::new(),
                may_wait: false,
                lasts: None,
                fence: None,
            },
            folder: None,
            command: Vec::new(),
            by: None,
            from: None,
            asked_by: None,
            quest: None,
            proven: false,
            made: false,
            made_alike: false,
            act: Some(Acting {
                name: self.name,
                asker: None,
            }),
        }
    }
}

/// The act a run is ([`Run::act`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acting {
    /// The act's name, as the machine that runs it declares it.
    pub name: String,
    /// The address of the cell that asks it, as the node it was asked
    /// of proved the session asking; none where the person asks. For
    /// the record of runs on each machine it crosses, and for whoever
    /// asks the same act while this one runs. Only a node says it:
    /// one asking at a socket has it cleared, and set from the session
    /// that node proves. It changes nothing that runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
}

/// What is asked of a node's book of starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartsAct {
    /// Refuse every agent's start till the person resumes them.
    Stop,
    /// Let agents start again, within their limits.
    Resume,
    /// Only say how they stand.
    List,
}

/// What is asked of the rooms made for agents to share.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomsAct {
    /// Name a machine a room.
    Add,
    /// Take a machine out of the rooms.
    Remove,
    /// Only say which machines are rooms.
    List,
}

/// Who asks a run: the person, or an agent and the fence it runs in.
/// Ordered from loosest to strictest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum By {
    /// The person's own login.
    Person,
    /// An agent, in this fence.
    Agent(Kind),
}

impl std::fmt::Display for By {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            By::Person => f.write_str("the person"),
            By::Agent(kind) => write!(f, "a {kind} agent"),
        }
    }
}

/// What a run says as it goes: its output as it comes, then how it ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ran {
    /// Bytes it wrote to its standard output, in base64.
    Out(String),
    /// Bytes it wrote to its standard error, in base64.
    Err(String),
    /// It ended with this exit code, or 128 and the signal that ended it.
    Exited(i32),
    /// It couldn't run, or its machine stopped answering, and why.
    Failed(String),
}

impl Ran {
    /// Whether nothing follows it.
    #[must_use]
    pub fn ends(&self) -> bool {
        matches!(self, Self::Exited(_) | Self::Failed(_))
    }
}

/// A session to fork, for [`Request::Fork`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fork {
    /// The session forked, by its address or its id.
    pub session: String,
    /// What the new session is told first, as a prompt, where anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// A session forked, as [`Response::Forked`] says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forked {
    /// The new session's id.
    pub session: String,
    /// The new session's address, as its presence says it.
    pub address: String,
    /// The session it was forked from, by its id.
    pub from: String,
    /// Its start, held.
    pub started: Started,
}

/// A program started held.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    /// The machine it runs on.
    pub machine: String,
    /// Its held id there.
    pub held: String,
    /// The folder it began in there, which is its home when the one
    /// asked for isn't a folder there; or, of a sprout asked for no
    /// repository where the machine's launcher makes its own folder,
    /// that folder, answered before the launcher has made it.
    #[serde(default)]
    pub folder: PathBuf,
    /// The words that join it, run from a terminal on this machine.
    pub attach: Vec<String>,
    /// The address a session of it was present as when the node that
    /// answers proved one present, as a sprout's answer does; left
    /// out where none was proved, as a node from before it leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

/// One quest, and one document of it where one was asked for, as the
/// node whose store holds it answers an ask for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hypha {
    /// The quest's record, as the node's index holds it: its hypha.
    pub record: serde_json::Value,
    /// The document asked for, or why it stays where it is; none where
    /// the record alone was asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
}

/// Who asked for a quest over a link, as the end of that link says to
/// its own node: words for the node's log alone, which nothing weighs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedBy {
    /// The machine at the link's other end, whose node asked.
    pub machine: String,
    /// Who asked that machine's node, in its words.
    pub by: String,
}

/// Reads who asked ([`AskedBy`]), or nobody where it is said as JSON
/// of a shape this build doesn't read: it is for the log alone, so an
/// ask is never refused for its shape.
fn asked_by<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<AskedBy>, D::Error> {
    let said = serde_json::Value::deserialize(said)?;
    Ok(serde_json::from_value(said).ok())
}

/// A document asked of the node that holds it, or a view asked for by
/// its word where a document's name would stand ([`View`]). A later
/// build may answer a kind this one doesn't know, a view of its own
/// say, which this one reads as [`Document::Otherwise`] rather than
/// failing to read the answer: a link's end that can't read a frame
/// ends its link there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Document {
    /// What it says, whole and never cut.
    Said(String),
    /// It isn't sent, and why.
    Kept(Kept),
    /// The quest's open view ([`OPEN`]).
    Open(Box<Open>),
    /// The open view of a cell, or of a machine's ([`CELL`], [`CELLS`]).
    Cells(Box<Cells>),
    /// Of a kind this reader doesn't know, and nothing of what it said.
    Otherwise,
}

impl<'de> Deserialize<'de> for Document {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        /// The kinds this build reads, as they are written.
        #[derive(Deserialize)]
        enum Known {
            Said(String),
            Kept(Kept),
            Open(Box<Open>),
            Cells(Box<Cells>),
        }
        let said = serde_json::Value::deserialize(said)?;
        // A kind is written as its name alone, or as its name over
        // what it holds.
        let kind = match &said {
            serde_json::Value::String(kind) => Some(kind.as_str()),
            serde_json::Value::Object(held) if held.len() == 1 => {
                held.keys().next().map(String::as_str)
            }
            _ => None,
        };
        if kind.is_some_and(|kind| !matches!(kind, "Said" | "Kept" | "Open" | "Cells")) {
            return Ok(Self::Otherwise);
        }
        // One it knows whose body it can't read fails, as it did.
        Ok(
            match serde_json::from_value(said).map_err(serde::de::Error::custom)? {
                Known::Said(text) => Self::Said(text),
                Known::Kept(why) => Self::Kept(why),
                Known::Open(view) => Self::Open(view),
                Known::Cells(view) => Self::Cells(view),
            },
        )
    }
}

/// The word that asks for a quest's open view ([`Open`]), standing
/// where a document's name would.
pub const OPEN: &str = "open";

/// The word that asks for the open view of one cell ([`Cells`]),
/// standing where a document's name would, with the cell's id or an
/// address of its where a quest's id would.
pub const CELL: &str = "cell";

/// The word that asks for the open view of each cell of one machine
/// ([`Cells`]), standing where a document's name would, with the
/// machine's name where a quest's id would.
pub const CELLS: &str = "cells";

/// What an ask names with a word of the wire's own where a document's
/// name would stand: something the answering node says of the subject
/// in its own bounded words, which is no document of it. Each word is
/// one no document is ever named, having no `.md` and no folder, and
/// every view's word stands here, so none is taken twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// What a quest leaves open ([`Open`]), asked by [`OPEN`].
    Open,
    /// How one cell stands ([`Cells`]), asked by [`CELL`].
    Cell,
    /// How each cell of one machine stands ([`Cells`]), asked by
    /// [`CELLS`].
    Cells,
}

impl View {
    /// The view `name` asks for, where it is a view's word whole and
    /// as written: any other name, one that differs by a letter's case
    /// or holds the word in a path among them, names a document and is
    /// held to every rule a document is.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            OPEN => Some(Self::Open),
            CELL => Some(Self::Cell),
            CELLS => Some(Self::Cells),
            _ => None,
        }
    }

    /// The word that asks for this view.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Open => OPEN,
            Self::Cell => CELL,
            Self::Cells => CELLS,
        }
    }

    /// Whether `answer` is this view's own and nothing else: a quest's
    /// open view beside its record, or a cell's view beside no record
    /// at all, since it is of no quest. Nothing else crosses a link
    /// for a view's word, nor is taken for one.
    #[must_use]
    pub fn answers(self, answer: &Hypha) -> bool {
        match (self, &answer.document) {
            (Self::Open, Some(Document::Open(_))) => true,
            (Self::Cell | Self::Cells, Some(Document::Cells(_))) => answer.record.is_null(),
            _ => false,
        }
    }
}

/// What a quest leaves open, as the node whose store holds it says to
/// a cell that has none of its files: of each document its record
/// names but its journey, the stage and the first line of each item
/// left unticked; its README's Summary; and the sessions working on
/// it. Each is cut short and none shaped like a token is said, and a
/// quest that keeps its documents home says only that it does.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Open {
    /// The first paragraph of its README's Summary, cut; none where it
    /// has none, or it holds something shaped like a token.
    #[serde(default)]
    pub summary: Option<String>,
    /// Each document its record names, but its journey.
    #[serde(default)]
    pub documents: Vec<Opened>,
    /// The sessions the answering node knows work on it.
    #[serde(default)]
    pub holders: Vec<Holder>,
    /// Whether it keeps its documents home, so that none is said.
    #[serde(default)]
    pub home: bool,
    /// Whether more stood open than one answer says.
    #[serde(default)]
    pub more: bool,
}

impl Open {
    /// Cuts this view, where it says its quest keeps its documents
    /// home, and `record`, the record beside it, to what is said of
    /// such a quest to an end it wasn't given: that it is kept home,
    /// and which quest it is, by its id and the key and kind that
    /// say no more than the id does. No title, status, priority or
    /// parent, each a word its README says and the title maybe the
    /// matter itself; no document's name; and nobody who works on
    /// it, since a session's own row says its quest's title. The
    /// node that answers cuts it so, and so does each link's end it
    /// crosses, whatever its node said.
    pub fn keeps_home(&mut self, record: &mut serde_json::Value) {
        if !self.home {
            return;
        }
        *self = Self {
            home: true,
            ..Self::default()
        };
        let mut alone = serde_json::Map::new();
        for field in ["id", "key", "kind"] {
            if let Some(said) = record.get_mut(field) {
                alone.insert(field.to_owned(), said.take());
            }
        }
        alone.insert("documents".to_owned(), serde_json::Value::Array(Vec::new()));
        *record = serde_json::Value::Object(alone);
    }
}

/// What one document of a quest leaves open.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opened {
    /// The name its quest's record lists it under.
    pub name: String,
    /// The stage its front matter says, where that is one plain word.
    #[serde(default)]
    pub stage: Option<String>,
    /// Each item it leaves unticked, in the order it holds them.
    #[serde(default)]
    pub items: Vec<OpenItem>,
    /// Why nothing of it is said, where nothing is.
    #[serde(default)]
    pub kept: Option<Kept>,
    /// How many unticked items it holds that aren't said: each shaped
    /// like a token, and each past what one answer says.
    #[serde(default)]
    pub dropped: u64,
}

/// One item a document leaves unticked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenItem {
    /// The line of the document it stands on, counted from one.
    pub line: u64,
    /// The heading it stands under, cut; none where it stands under
    /// none that is said.
    #[serde(default)]
    pub heading: Option<String>,
    /// Its first line, cut.
    pub text: String,
    /// Whether its first line was longer than is said.
    #[serde(default)]
    pub cut: bool,
}

/// A session that works on a quest, as the answering node knows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holder {
    /// Its address.
    pub address: String,
    /// The machine it runs on.
    pub machine: String,
    /// How it stands: busy, idle, ended or unreachable.
    pub state: String,
    /// Since when it has stood so, where it says a time.
    #[serde(default)]
    pub since: Option<String>,
    /// When its last turn ended, where the answering node holds that;
    /// never when it was last heard.
    #[serde(default)]
    pub last_turn: Option<String>,
}

/// How cells stand, as the node that holds a whole presence of each
/// says to a cell that can't read them: the open view of one cell or
/// of each of one machine's. It names no quest and says nothing a
/// cell's own files hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cells {
    /// The machine whose node answered.
    pub machine: String,
    /// Each cell asked for that the answering node holds.
    #[serde(default)]
    pub cells: Vec<Cell>,
    /// Whether it holds more of them than one answer says.
    #[serde(default)]
    pub more: bool,
}

/// One cell, as the answering node knows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    /// Its session's id.
    pub id: String,
    /// The addresses it goes by.
    #[serde(default)]
    pub addresses: Vec<String>,
    /// The machine it runs on.
    pub machine: String,
    /// How it stands: busy, idle, ended or unreachable.
    pub state: String,
    /// Since when it has stood so, where it says a time.
    #[serde(default)]
    pub since: Option<String>,
    /// When its last turn ended, where the answering node holds that;
    /// never when it was last heard.
    #[serde(default)]
    pub last_turn: Option<String>,
    /// Its title on one line, cut as a stub's is; none where it has
    /// none, or it holds something shaped like a token.
    #[serde(default)]
    pub title: Option<String>,
    /// Whether its hold still runs a program, said only by the node of
    /// the machine it runs on, of a hold that node keeps.
    #[serde(default)]
    pub process: Option<bool>,
    /// The memory that program and all below it hold resident, in
    /// bytes, where that node could add it up.
    #[serde(default)]
    pub memory: Option<u64>,
}

/// Why a document stays on the node that holds it. A later node may
/// give a reason this one doesn't know, which it reads as
/// [`Kept::Otherwise`] rather than failing to read the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kept {
    /// Its quest is marked to keep its documents home.
    Home,
    /// It holds something shaped like a token, by its name or its text.
    Token,
    /// It is longer than an answer may be.
    Long,
    /// For a reason this reader doesn't know.
    #[serde(other)]
    Otherwise,
}

/// The folders a node was started with, as it reads and writes them,
/// each a whole path from the root, and with them the name it is told
/// the machine that keeps copies says. A later node may say more, and
/// an asker passes over what it doesn't know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keeps {
    /// Its machine's sessions' steer inboxes.
    pub steers: PathBuf,
    /// The quests' waiting files.
    pub waiting: PathBuf,
    /// Where the harness marks each session it parks there.
    pub parked: PathBuf,
    /// Its realm's folder of held sessions.
    pub held: PathBuf,
    /// The mesh's own store, where the realm's messages and presences
    /// are kept.
    pub mesh: PathBuf,
    /// Mycelium's own folder, where its realm, its claims and its
    /// ledgers are kept.
    pub state: PathBuf,
    /// Where it keeps the quests it shares; left out by a node sharing
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shares: Option<Shares>,
    /// Where its own links read which machines they hold off
    /// (`mycelium hold-off`); left out by a node that reads none, and
    /// by one that reads them from a build before it said so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds: Option<PathBuf>,
    /// The name it is told the machine that keeps copies of the
    /// quests its machine shares says in its hello, for a link that
    /// comes in: a process of its own, which never hears its node's
    /// start line. Left out by a node told of no such machine, and
    /// by one of a build before it said so, which a link reads
    /// alike, as no name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<String>,
    /// The name it is told the machine that keeps copies of the
    /// quests shared with its machine says in its hello, where that
    /// machine dials this one and is let in by a key whose line
    /// says it keeps copies: a link that comes in lets that name in
    /// by such a key alone and keeps no record of its machine. Left
    /// out by a node told of no such machine, and by one of a build
    /// before it said so, which a link reads alike, as no name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies_in: Option<String>,
}

/// Where a node keeps the quests it shares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shares {
    /// The quest store: a folder a quest.
    pub quests: PathBuf,
    /// The quests' scratch folders: one a quest, by its id.
    pub scratch: PathBuf,
    /// The account's home folder.
    pub home: PathBuf,
}

/// A message as a client writes it; the node gives it its id and time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    /// Who sends it: an address, or a person's name.
    pub from: String,
    /// The groups it goes to.
    pub groups: Vec<Group>,
    /// What it asks of those who hear it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<Intent>,
    /// What is said.
    pub text: String,
    /// The message it answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub re: Option<String>,
    /// The realm it is for, by a flow, if not this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    /// That it only proposes an answer to what `re` names, for the
    /// person behind those asked to confirm, so it answers no question
    /// itself, as the unanswered index reads it. A crossing doesn't carry
    /// it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proposes: bool,
}

/// How lines fared on a link with `machine`, as its end on this
/// machine says to its node ([`Request::Fared`]). An end with nothing
/// to say of any line still says so, naming none, so its node knows
/// the link stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fared {
    /// The link's far end.
    pub machine: String,
    /// Each line's id, and how it fared.
    pub lines: Vec<(String, Fare)>,
    /// When the end made this word, by the wall clock in
    /// milliseconds, which it writes its mark that it stands apart
    /// by too: a word that a line was held back counts as said
    /// then, so one made before a mark and taken after it counts
    /// as from before. An end from before this says none, and its
    /// word counts from when its node takes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<i64>,
}

/// How a line fared on a link, as that link's end judged it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fare {
    /// The end sent it to its far end.
    Sent,
    /// Its far end holds it already, as one that came from there
    /// does, or one that is its by another way.
    There,
    /// The end held it back, as one its far end can't use: it is not
    /// delivered there, and is judged by what else the node knows.
    Held,
}

/// The node's answer to one request.
pub type Reply = Result<Response, String>;

/// What a worker socket's refusal opens with where its node doesn't
/// take the ask: one it can't read as any it knows, as a node started
/// before an ask was added reads it. What the node made of the line
/// follows, after `: `. An asker of a later build knows an older node
/// by these words, so they stay as they are.
pub const NO_SUCH_ASK: &str = "not an ask of the worker socket";

/// What a link's end opens its refusal of a carried session's arrival
/// with, to an end that said it reads this (`seats` in its hello):
/// that ask started nothing and never will, since the end refused it
/// before it handed anything to its machine's node. Why follows. No
/// other failure of an end that says `seats` opens so: what its node
/// answers of a start handed on is never worded this way by the end
/// that sends it back, to any end, and an end older than these words
/// refuses in others and sends its node's words back as they came.
/// The words speak for the one ask they answer: a start asked before
/// under the same name, with no answer heard, may have been handed
/// on then. So the asker may start its session again where it was
/// only where every ask it made of that start was answered in these
/// words by an end that said `seats`, and on no other failure, after
/// which the session may have started there.
pub const NOTHING_STARTED: &str = "nothing started: ";

/// Whether `why`, a start's failure as another machine's end of a
/// link answered it, says that the ask started nothing there
/// ([`NOTHING_STARTED`]). It reads the words alone: that the end
/// which answered said `seats`, and that no earlier ask of that start
/// went unanswered, are the caller's to hold before it goes by them.
#[must_use]
pub fn nothing_started(why: &str) -> bool {
    why.starts_with(NOTHING_STARTED)
}

/// The node's answer to a request that may be refused by a flow: a
/// [`Reply`]'s `Ok` or `Err`, or `Refused`, with a code a sender tells
/// apart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Answer {
    /// Done, as a reply's `Ok` says it.
    Ok(Response),
    /// Failed, as a reply's `Err` says it.
    Err(String),
    /// Refused by a flow, and why.
    Refused(Refusal),
}

impl From<Reply> for Answer {
    fn from(reply: Reply) -> Self {
        match reply {
            Ok(response) => Self::Ok(response),
            Err(why) => Self::Err(why),
        }
    }
}

impl From<Refusal> for Answer {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

/// What a request is answered with when it succeeds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Response {
    /// The sessions asked for.
    Sessions(Vec<Session>),
    /// The sessions shown beside those the node holds.
    Shown(Vec<Session>),
    /// What the node has on each machine it links itself
    /// ([`Request::Business`]).
    Business(Business),
    /// Which links the node would let rest ([`Request::Rests`]).
    Rests(Rests),
    /// The sessions the node keeps a line of ([`Request::HoldsKept`]).
    HoldsKept(Vec<KeptHold>),
    /// This machine, boxed since it is far larger than any other answer.
    Machine(Box<Machine>),
    /// Every machine, this one first.
    Machines(Vec<Machine>),
    /// The builders this machine sends Nix builds to.
    Builders(Vec<crate::builders::Builder>),
    /// The starter of each held id asked about that the book names one
    /// for, by held id; an id it names none for is left out.
    StartedBy(BTreeMap<String, String>),
    /// What the node's row says of each session asked about, by its
    /// id; one whose row says neither word, and one it holds no row
    /// of on its machine, is left out ([`Request::Returns`]).
    Returns(BTreeMap<String, Returned>),
    /// How each session asked of stands here, by its id
    /// ([`Request::Stands`]).
    Stands(BTreeMap<String, Stands>),
    /// What the node's providers offer.
    Offers(Offers),
    /// The places work can begin in ([`crate::places::on`]).
    Places(Vec<crate::places::Place>),
    /// The folders the node was started with, boxed since they are larger
    /// than any answer but a machine.
    Keeps(Box<Keeps>),
    /// The networks the node was started to guard, in the order given;
    /// none where it was started with none ([`Request::Guarded`]).
    Guarded(Vec<String>),
    /// The quest's record asked for, with the document asked for of it
    /// if one was, boxed since a document is larger than any other
    /// answer.
    Hypha(Box<Hypha>),
    /// Where the work asked about goes.
    Placement(Placement),
    /// The program asked for, started.
    Started(Started),
    /// The session asked for, forked, and present.
    Forked(Box<Forked>),
    /// The command asked for is running on `machine`; [`Ran`] lines follow.
    Running {
        /// The machine it runs on.
        machine: String,
    },
    /// The steer asked for, in its session's inbox on `machine`. A talk's
    /// replies follow in its replies file on this machine, as they would
    /// for a session here.
    Steered {
        /// The machine the session runs on.
        machine: String,
        /// Who the node proved ordered it, for an `ordered-carry`: the
        /// orchestrator's address, which the carried session arrives as
        /// carried by.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<String>,
        /// Whether the node carries the rest of this `ordered-carry` on
        /// itself, once the session has carried and ended, so the command
        /// that asked may end without leaving it half done. A node too
        /// old to say leaves the rest to the command, as before.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        carries_on: bool,
        /// Whether it carries on, with this one, every session the steer
        /// named `with`, told the same carry before it, so the command
        /// that told them all has none left to carry. A node too old to
        /// say carries on this one alone, as `carries_on` says.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        carries_with: bool,
    },
    /// The held session asked for, ended on `machine`.
    Ended {
        /// The machine it was held on.
        machine: String,
        /// Its held id.
        held: String,
        /// Whether it went within its grace or was killed.
        ending: crate::hold::end::Ending,
    },
    /// The messages asked for.
    Messages(Vec<Message>),
    /// The message as sent, boxed since a message is far larger than any
    /// other answer.
    Sent(Box<Message>),
    /// The realms this realm's messages may go to.
    Flows {
        /// Each realm, by name.
        to: Vec<String>,
    },
    /// How the update asked for ended, as the machine's updater said it:
    /// one JSON object naming its `step`, such as `done` or `refused`, and
    /// the commit the machine runs after it.
    Updated(serde_json::Value),
    /// How the take of the build a machine runs went, as it kept it
    /// ([`Request::Stood`]). Every field it can't vouch for is null.
    Stood(Box<crate::take::stood::Stood>),
    /// What stands as the mark that keeps `machine` on the build it
    /// runs, once it was laid or lifted as asked
    /// ([`Request::Stays`]): why it holds, in the words a build
    /// passed on is refused by, or nothing where none stands.
    Stays {
        /// The machine whose mark it is.
        machine: String,
        /// What the mark says where it stands.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stands: Option<String>,
    },
    /// How a stop's record asked kept or dropped on a room ended
    /// ([`Request::Stops`]): done, or which of the ways it wasn't.
    Stops(crate::stop_kept::Answered),
    /// How an ask of a room's starts ended ([`Request::StartsOf`]):
    /// how they stand there after it, or which of the ways it wasn't
    /// answered.
    StartsOf(crate::starts_of::Answered),
    /// How the take asked for ended, as the machine's `taken` fact says
    /// it ([`crate::take::Taken`]): its `kind`, its `path`, and `ended`
    /// as `took`, or `pointed back` or `unproved` with `why`; or
    /// `restarting`, from a machine asked of its own node to take
    /// mycelium, whose fact says the rest once it has started again.
    Taken(serde_json::Value),
    /// How the person's carry asked for ended: the carry's last line,
    /// naming the machine it went to and each session started there.
    Carried(serde_json::Value),
    /// The orchestrations asked for, recorded.
    Orchestrated,
    /// What the session asking orchestrates by the node's record: the
    /// quest it heads and those below it, or none where it claims none.
    Orchestrating {
        /// The orchestrating quest it heads.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        heads: Option<String>,
        /// The quests it orchestrates.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        quests: Vec<String>,
    },
    /// Whether agents' starts are stopped, after the act asked, and the
    /// newest starts the node keeps, newest last, as its book writes them.
    Starts {
        /// Whether the person has stopped agents starting sessions.
        stopped: bool,
        /// The newest starts.
        newest: Vec<serde_json::Value>,
        /// How that stop, or its resume, stands with each machine a
        /// link there reaches, each room a word is kept of and,
        /// while the stop stands, each machine the node made that
        /// its book holds standing, in the order of their names
        /// ([`crate::starts_of::Reached`]). Left out where there is
        /// none, so a node told no stop answers as one from before
        /// 10 December 2026 does, which names none; a reader from
        /// before then drops it unread.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        rooms: Vec<crate::starts_of::Reached>,
        /// Why `rooms` may name fewer machines than the node made
        /// ([`crate::starts_of::Short`]). Left out where the book of
        /// its makes read whole, and always where no stop stands,
        /// since the book isn't read then; a reader from before it
        /// drops it unread.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rooms_short: Option<crate::starts_of::Short>,
    },
    /// The machines named rooms for agents to share, after the act asked.
    Rooms {
        /// Each, by name, in order.
        rooms: Vec<String>,
    },
    /// Events follow, one per line.
    Watching,
    /// The process is counted present until it hangs up.
    Present,
    /// The join's window is said until it hangs up.
    Joined,
    /// The spawner said, registered for its session.
    Spawned,
    /// Asks follow, one per line, each to be answered on a line back.
    Carrying,
    /// How the lines of a link fared is noted ([`Request::Fared`]),
    /// or an arrival asked after began no session
    /// ([`Request::Unbegun`]).
    Noted,
    /// Whether the person is at the machine that made this one, with
    /// when its file was written there and when this node heard it,
    /// or none where its maker said none ([`Request::HereMark`]).
    HereMark(Option<crate::facts::HereMark>),
    /// What was handed is lent from now on.
    Handed,
    /// This machine's own health, or none while it is unknown: one at
    /// first, and another each time it moves.
    Health(Option<crate::own_health::Health>),
    /// The session asked about may start now.
    Turn,
    /// When what asked may dial the machine it asked a turn at
    /// ([`Request::DialTurn`]).
    DialTurn(DialTurn),
    /// The turn asked for waits in the node's queue: said to a holder
    /// that asked to be told, and again for as long as it waits.
    Waits,
    /// What became of the lines a receptor found.
    Found {
        /// Units that moved, or were first read.
        moved: usize,
        /// Units that hold what they held.
        same: usize,
        /// Lines of a unit no cell here senses, which are dropped.
        unwanted: usize,
        /// Lines refused, as none of their source's.
        refused: usize,
        /// Why, for the first few refused, each reason once.
        why: Vec<String>,
    },
    /// What a cell is told of what it senses, a record a sense.
    Sensed(Vec<serde_json::Value>),
    /// What a room is told of the units it said its cells sense.
    RoomSensed {
        /// What each unit that moved holds, a line each.
        lines: Vec<serde_json::Value>,
        /// The count to ask after next.
        count: u64,
        /// The units this machine opens to no room.
        #[serde(default)]
        shut: Vec<String>,
    },
    /// What this machine's reader found of a recall asked for another
    /// machine ([`Request::Recall`]): `recalled`, `unread` and
    /// `unread_why`, as the daemon interface's answer carries them.
    Recalled(serde_json::Map<String, serde_json::Value>),
    /// A session's entries are being read on `machine`, and an
    /// [`Entered`] a line follows ([`Request::Entries`]).
    Entering {
        /// The machine whose reader reads them.
        machine: String,
    },
    /// The asker isn't the session that holds what it asked to read,
    /// and why it can't be told to be.
    Unheld(String),
    /// The arrival another machine asked to have weighed would be
    /// let as it was asked, by all its end reads: nothing was
    /// marked, handed on or started for it.
    Weighed,
}

/// What a node has on the machines it links itself
/// ([`Request::Business`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Business {
    /// The whole in a line a person reads.
    pub says: String,
    /// What the node weighed of each machine, by the names [`Linked`]
    /// says them under. What a node doesn't name here it never asked
    /// of any machine, so a machine said with nothing is one with
    /// none of these, and unknown in all else.
    #[serde(default)]
    pub weighs: Vec<String>,
    /// Each machine whose claim the node's own process holds now, in
    /// the order of their names: a link holds its machine's claim
    /// while it runs, so these are the machines the node links
    /// itself, and never one whose link another machine dialled,
    /// which a process apart serves. What puts a machine away as its
    /// link ends holds the claim for that moment too, so a row is no
    /// proof a link stands.
    pub linked: Vec<Linked>,
}

/// A machine a node links itself, and what the node has there. Each
/// is left out where there is none, and a reader built before a word
/// said here passes that word over.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Linked {
    /// Its name.
    pub machine: String,
    /// How many sessions the node holds under it that haven't ended:
    /// each busy or idle by that machine's word, and each held out of
    /// reach. A stub another machine tells counts under its teller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions: Option<usize>,
    /// How many the node holds under it that read as ended and stand
    /// still, as a parked one does for its address: a line to that
    /// address wakes it, so a machine with these alone isn't empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parked: Option<usize>,
    /// Whether it is no worker of the node's, as a person's other
    /// machine: a link never ended for having nothing on it. Read
    /// from the mark a link sets as it is let in, so a machine whose
    /// first link of this run is yet to be let in reads as one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lasting: bool,
}

impl Linked {
    /// What this build weighs of a machine and reads of one, by the
    /// names it is said under ([`Business::weighs`]). A reader that
    /// reads an answer into this passes over a word said under any
    /// other name, so one that prints it again checks the node
    /// weighed none but these first.
    pub const WEIGHS: [&'static str; 3] = ["sessions", "parked", "lasting"];
}

/// A node's answer to what asks its turn to dial a machine
/// ([`Request::DialTurn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DialTurn {
    /// Dial once this long has passed.
    In {
        /// How long from the answer, in milliseconds.
        millis: u64,
    },
    /// No dial yet. Either the node's own link to the machine is
    /// down, so a dial now would reach nothing the node could carry;
    /// or as many dials of the machine as may are not known to have
    /// reached their login, seven in fifteen seconds and five of
    /// them turns asked, so one more could shut its sshd to the
    /// address they come from. Ask again, held (`within`), to be
    /// told as the link stands and the count clears.
    NotYet,
}

/// What a session's own machine's node says of it for a link to
/// carry beside its presence ([`Request::Returns`]): the two words of
/// its row that only that node can say. Either in a shape this build
/// can't read, as a later node may say it, is read as none said: it
/// costs that word and no other, of its session or of another the
/// answer names. So is all a node says of a session, where that is
/// no map of words. What was so read is noted by its key (`unread`)
/// for the asker to say, never by what it said.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Returned {
    /// The holds it stood in before the one it stands in now, newest
    /// first, as its row says them ([`Session::held_before`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub held_before: Vec<String>,
    /// How its return after a boot stands, as its row says it
    /// ([`Session::returning`]), without the node's own sentence
    /// (`said`): that is for a hand on its machine, and crosses no
    /// link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returning: Option<Returning>,
    /// What of it this build couldn't read, where it read an answer:
    /// a reader's own note, which no node says and nothing sends.
    #[serde(skip)]
    pub unread: Vec<Unread>,
}

/// A word of what a node says of a session's return that this build
/// couldn't read ([`Returned::unread`]), named as a line says it: by
/// the key it was said under, and never by what it said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// All it said of the session, which was no map of words.
    Entry,
    /// The holds it stood in before, or one among them.
    HeldBefore,
    /// How its return stands.
    Returning,
}

impl std::fmt::Display for Unread {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Entry => "every word",
            Self::HeldBefore => "`held_before`",
            Self::Returning => "`returning`",
        })
    }
}

impl<'de> Deserialize<'de> for Returned {
    /// Reads what a node says of a session so that a shape this build
    /// can't read costs its word and not the answer ([`Self::read`]).
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(Self::read(serde_json::Value::deserialize(from)?))
    }
}

impl Returned {
    /// The most sessions one ask names.
    pub const MOST: usize = 1024;

    /// What `said`, a node's word of one session, holds that this
    /// build reads. A word left out or said as null is none said.
    /// Holds that are no list are none, and anything among them but
    /// a string is left out; a return that doesn't read is none; and
    /// anything but a map of words, null among it, says neither. Each
    /// of those is noted by its key.
    fn read(said: serde_json::Value) -> Self {
        use serde_json::Value;
        let Value::Object(mut words) = said else {
            return Self {
                unread: vec![Unread::Entry],
                ..Self::default()
            };
        };
        let mut unread = Vec::new();
        let held_before = match words.remove("held_before") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(ids)) => {
                let read: Vec<String> = (ids.iter().filter_map(Value::as_str))
                    .map(str::to_owned)
                    .collect();
                if read.len() < ids.len() {
                    unread.push(Unread::HeldBefore);
                }
                read
            }
            Some(_) => {
                unread.push(Unread::HeldBefore);
                Vec::new()
            }
        };
        let returning = match words.remove("returning") {
            None | Some(Value::Null) => None,
            Some(said) => {
                let read = serde_json::from_value(said).ok();
                if read.is_none() {
                    unread.push(Unread::Returning);
                }
                read
            }
        };
        Self {
            held_before,
            returning,
            unread,
        }
    }
}

/// A session a node keeps a line of, so that it comes back after a
/// boot, and how it stands now ([`Request::HoldsKept`]): what a hand
/// or a shell reads to know what a boot would bring back, and what
/// the boot before this one ended that is not back yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptHold {
    /// The session, by its own id.
    pub session: String,
    /// The address it goes by. Left out where it is `unkept` and
    /// stands in no hold, so none is known.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub address: String,
    /// The quest it said it is on, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// The hold it is in now, by the id `holds ID attach` takes: its
    /// line's own where it `stands`, the hold that holds it where it
    /// is `unkept`, and of one a boot ended the one hold here that
    /// names it and is no view, asked by its node or begun by
    /// another. Left out where none lies here, or more than one
    /// names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<String>,
    /// The hold a boot before this one ended it in. Left out where
    /// it `stands`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    /// The folder its hold's program started in.
    pub folder: PathBuf,
    /// Whether its hold was parked. Left out where it wasn't.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub parked: bool,
    /// The boot its line was kept in. Left out where it is `unkept`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boot: Option<String>,
    /// What its line keeps of the node's last ask to begin it again,
    /// whole and as the line says it, with why it began nothing where
    /// it didn't. Left out where it was never asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again: Option<serde_json::Value>,
    /// How it stands, in one of five words: [`Self::STANDS`],
    /// [`Self::ASKED`], [`Self::WAITS`], [`Self::FAILED`] or
    /// [`Self::UNKEPT`]. A reader leaves alone one that says any
    /// other word, as a later build may.
    pub state: String,
    /// Who begins it again, of one a boot ended, as its row says
    /// it ([`Returning::begins`]). Left out of any other.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::record::word_or_none"
    )]
    pub begins: Option<Begins>,
    /// Why no look of its node begins it, where a hand does.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::record::word_or_none"
    )]
    pub cause: Option<Cause>,
    /// The fence it ran in, said wherever `begins` is
    /// ([`Returning::ran`]).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::record::word_or_none"
    )]
    pub ran: Option<Kind>,
}

impl KeptHold {
    /// It stands in its hold, in this boot.
    pub const STANDS: &'static str = "stands";
    /// A boot ended it and the node began it again in this one.
    pub const ASKED: &'static str = "asked";
    /// A boot ended it and the node has yet to begin it again: it
    /// isn't asked yet, or was refused for a cause that may pass and
    /// is asked again while this boot lasts.
    pub const WAITS: &'static str = "waits";
    /// A boot ended it and its start was refused for good in this
    /// boot, so nothing begins it again before the machine next
    /// boots.
    pub const FAILED: &'static str = "failed";
    /// A hold here holds it and the node keeps no line of that hold,
    /// so a boot would end it and nothing would begin it again.
    pub const UNKEPT: &'static str = "unkept";
}

/// Which of the machines a node links itself it would let its link
/// with rest, as it judges now ([`Request::Rests`]). Nothing rests by
/// it: it is the judgement, said so it is read before anything acts
/// on it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rests {
    /// The whole in a line a person reads.
    pub says: String,
    /// What the node weighed of each machine, by the names
    /// [`Rest::keeps`] says them under. What a node doesn't name here
    /// it never asked of any machine, so a machine nothing keeps is
    /// one none of these keeps, and unknown in all else.
    #[serde(default)]
    pub weighs: Vec<String>,
    /// Each machine whose claim the node's own process holds now, in
    /// the order of their names, as [`Business::linked`] names them.
    pub machines: Vec<Rest>,
}

/// A machine a node links itself, and what keeps the node's link
/// with it from resting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rest {
    /// Its name.
    pub machine: String,
    /// What keeps its link, each by a name of [`Rest::WEIGHS`], in
    /// that order; left out where nothing weighed does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keeps: Vec<String>,
    /// Whether its link would rest by all that was weighed: said, and
    /// never read from `keeps` being left out, so a reader that loses
    /// a word of `keeps` reads no machine as one to rest. Left out
    /// where it wouldn't.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rests: bool,
    /// How many rooms beside it name it as one their own link stands
    /// with ([`crate::facts::Machine::stands`]), counting only a
    /// worker of the node's that the node links itself and hears,
    /// and whose own link the node keeps for what is on it or as
    /// ground; left out where none does, and of a machine that is no
    /// worker of the node's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named_by: Option<usize>,
}

impl Rest {
    /// What this build weighs of a machine before its link would
    /// rest, by the names [`Rest::keeps`] says them under, in the
    /// order they are said: `lasting`, it is no worker of the node's;
    /// `sessions`, the node holds a session there that hasn't ended;
    /// `parked`, it holds one that ended and stands still; `unheard`,
    /// the machine's own word of itself isn't fresh; `holds`, its
    /// node holds a program running or hasn't said; `runs`, its
    /// harness has a heavy run running or waiting; `untold`, it says
    /// none of its harness's runs; `leaving`, it declares a leaving
    /// it means; `tells`, it tells the node of a session on a
    /// machine the node links none of; `starting`, a start the node
    /// placed is on its way there; `handed`, a run the node handed
    /// on runs there; `carries`, a carry the node asked has it in
    /// hand; `unnamed`, no room beside it names it; `ground`, it is
    /// one of the few rooms kept linked so that work has somewhere
    /// to land.
    pub const WEIGHS: [&'static str; 14] = [
        "lasting", "sessions", "parked", "unheard", "holds", "runs", "untold", "leaving", "tells",
        "starting", "handed", "carries", "unnamed", "ground",
    ];
}

/// What a node's providers' programs offer, and why any couldn't say.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offers {
    /// Every shape offered, by each program in the order it was given.
    pub offers: Vec<Offer>,
    /// Why a program couldn't say what it offers, by the program, so
    /// none of them is taken as offering nothing.
    pub unanswered: BTreeMap<String, String>,
    /// The needs without a value a sprout may name that this node places
    /// by, such as [`Need::Cloud`], so a client offers work needing one
    /// only where it is placed by it. A node from before says none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Need>,
}

/// A change, as a watch sends it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// Every session, replacing what the client held.
    SessionsChanged {
        /// All of them.
        sessions: Vec<Session>,
    },
    /// One session, new or changed.
    SessionChanged {
        /// As it now stands, boxed since a session is far larger than
        /// any other event.
        session: Box<Session>,
    },
    /// A session is gone from the mesh.
    SessionForgotten {
        /// Its id.
        id: String,
    },
    /// The latest messages, replacing what the client held.
    MessagesChanged {
        /// Oldest first.
        messages: Vec<Message>,
    },
    /// A message went to a group the watch hears.
    Message {
        /// The message, boxed so each event a watcher's backlog holds is
        /// no larger than a session's.
        message: Box<Message>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    // Our council 000102: a document's kinds had no catch-all, so an
    // end that met one from a later build couldn't read the frame it
    // rode in and ended its link there. One it doesn't know is read
    // as a kind of its own, and is written on as that.
    #[test]
    fn a_document_of_a_kind_this_build_doesnt_know_is_read_and_said_as_otherwise() {
        let answered = |document: serde_json::Value| {
            let said = serde_json::json!({"Hypha": {"record": {"id": "QEST-20261116-KESTRL"}, "document": document}});
            serde_json::from_value::<Response>(said).map(|read| {
                serde_json::to_value(read).expect("an answer is written")["Hypha"]["document"]
                    .clone()
            })
        };
        for later in [
            serde_json::json!({"Later": {"cells": [], "more": false}}),
            serde_json::json!({"Later": null}),
            serde_json::json!("Later"),
            serde_json::json!("Otherwise"),
        ] {
            let read = answered(later.clone()).map_err(|error| error.to_string());
            assert_eq!(
                read,
                Ok(serde_json::json!("Otherwise")),
                "a kind from a later build is read, as none it knows: {later}"
            );
        }
        // The kinds it knows are read as they were.
        for known in [
            serde_json::json!({"Said": "what it says"}),
            serde_json::json!({"Kept": "Home"}),
            serde_json::json!({"Kept": "a later reason"}),
            serde_json::json!({"Open": {
                "summary": null, "documents": [], "holders": [], "home": false, "more": false,
            }}),
        ] {
            let read = answered(known.clone()).map_err(|error| error.to_string());
            let kind = known.as_object().and_then(|kind| kind.keys().next());
            assert!(
                read.as_ref()
                    .is_ok_and(|read| read.get(kind.expect("a kind")).is_some()),
                "a kind it knows is read as that kind: {known} read as {read:?}"
            );
        }
        // And one it knows whose body it can't read still fails, as
        // does what is no kind at all.
        for unread in [
            serde_json::json!({"Said": 7}),
            serde_json::json!({"Open": "no view"}),
            serde_json::json!({"Said": "one", "Kept": "Home"}),
            serde_json::json!(7),
        ] {
            assert!(answered(unread.clone()).is_err(), "unread: {unread}");
        }
    }

    #[test]
    fn a_watch_naming_no_groups_hears_only_sessions() {
        let sessions_only = Request::Watch {
            groups: None,
            recent: 0,
        };
        for said in [
            r#"{"Watch":{}}"#,
            r#"{"Watch":{"groups":null}}"#,
            r#"{"Watch":{"recent":0}}"#,
        ] {
            assert_eq!(
                serde_json::from_str::<Request>(said).expect("a watch reads"),
                sessions_only,
                "{said}"
            );
        }
        assert_eq!(
            serde_json::to_string(&sessions_only).expect("a watch writes"),
            r#"{"Watch":{"recent":0}}"#,
            "a watch naming no groups says none"
        );
        assert!(
            serde_json::from_str::<Request>(r#"{"Watch":{"groups":[]}}"#).is_err(),
            "a pattern is one string, never a list"
        );
    }

    // Followup 507(b): a run a node recast, saying who asked it, is read
    // and written as PROTOCOL.md says, so a node clearing it has it to
    // clear, and a run that says nothing of it is written as before it was
    // said.
    #[test]
    fn a_run_saying_who_asked_it_reads_and_writes_as_said() {
        let said = r#"{"Run":{"work":{},"command":["true"],"by":{"Agent":"fence"},"from":"tern","asked_by":"Person"}}"#;
        let request = serde_json::from_str::<Request>(said).expect("a run reads");
        let Request::Run(run) = &request else {
            panic!("a run: {request:?}");
        };
        assert_eq!(run.asked_by, Some(By::Person), "{said}");
        assert_eq!(run.by, Some(By::Agent(Kind::Fence)), "{said}");
        let written = serde_json::to_string(&request).expect("a run writes");
        assert!(written.contains(r#""asked_by":"Person""#), "{written}");
        assert_eq!(
            serde_json::from_str::<Request>(&written).expect("it reads back"),
            request
        );
        let plain = Run {
            asked_by: None,
            ..run.clone()
        };
        assert!(
            !serde_json::to_string(&plain)
                .expect("a run writes")
                .contains("asked_by"),
            "a run no node recast says nothing of it"
        );
    }

    #[test]
    fn a_run_says_a_link_proved_it_only_where_one_did() {
        let said = r#"{"Run":{"work":{},"command":["true"],"from":"tern"}}"#;
        let Request::Run(run) = serde_json::from_str::<Request>(said).expect("a run reads") else {
            panic!("a run: {said}");
        };
        assert!(
            !run.proven,
            "a run saying nothing of it is proven by no link"
        );
        assert!(
            !serde_json::to_string(&run)
                .expect("a run writes")
                .contains("proven"),
            "and says nothing of it, as nodes before it wrote runs"
        );
        let proven = Run {
            proven: true,
            ..run
        };
        let written = serde_json::to_string(&proven).expect("a run writes");
        assert!(written.contains(r#""proven":true"#), "{written}");
        assert_eq!(
            serde_json::from_str::<Run>(&written).expect("it reads back"),
            proven
        );
    }

    // KP0L6A's 45a01eb2, 6 December 2026: a carry the machine that
    // made a room asks of it for the person was refused by the room's
    // node, where no person works, before any session was told, since
    // nothing said what the link's end had proved of who asked. This
    // holds the word's shape alone: the refusal stands until an end
    // says the word and a node reads it.
    #[test]
    fn a_steer_and_a_carrys_takes_say_a_link_proved_them_only_where_one_did() {
        let steer = |proven| Request::Steer {
            address: "@20KSI7".to_owned(),
            steer: serde_json::json!({"act": "carry", "from": "person"}),
            proven,
        };
        let takes = |proven| {
            Request::Takes(Taking {
                starts: Vec::new(),
                ordered: false,
                proven,
            })
        };
        for (kind, said) in [
            ("Steer", &steer as &dyn Fn(bool) -> Request),
            ("Takes", &takes),
        ] {
            let unproven = serde_json::to_value(said(false)).expect("it writes");
            assert_eq!(
                unproven[kind].get("proven"),
                None,
                "{kind}: one no link proved leaves it out, as nodes before it wrote one"
            );
            assert_eq!(
                serde_json::from_value::<Request>(unproven).expect("it reads back"),
                said(false),
                "{kind}: and one that leaves it out reads as proven by no link"
            );
            let proven = serde_json::to_value(said(true)).expect("it writes");
            assert_eq!(
                proven[kind]["proven"],
                serde_json::json!(true),
                "{kind}: one a link's end proved says so"
            );
            assert_eq!(
                serde_json::from_value::<Request>(proven).expect("it reads back"),
                said(true),
                "{kind}: and reads back as said"
            );
        }
    }

    // J181AW's 14e6c0d2 and KP0L6A's afd99a88, 6 December 2026: a node
    // asked what a room senses couldn't tell a later ask of a source
    // from the one it took the place of, nor one link's asks from the
    // next's, since the request said neither the ask's number nor its
    // link.
    #[test]
    fn a_rooms_senses_say_their_asks_number_and_when_their_link_opened() {
        let asked = Request::RoomSenses {
            room: "tern".to_owned(),
            source: "threads".to_owned(),
            units: vec!["threads/harbour/rooms/1".to_owned()],
            after: 7,
            ask: 3,
            opened: 1_796_500_000_000,
            fences: BTreeMap::new(),
        };
        let written = serde_json::to_value(&asked).expect("it writes");
        assert_eq!(
            written["RoomSenses"]["ask"],
            serde_json::json!(3),
            "the number the room's end gave the ask"
        );
        assert_eq!(
            written["RoomSenses"]["opened"],
            serde_json::json!(1_796_500_000_000_i64),
            "and when the link it came over opened"
        );
        assert_eq!(
            serde_json::from_value::<Request>(written).expect("it reads back"),
            asked,
            "both read back as said"
        );
        let older = r#"{"RoomSenses":{"room":"tern","source":"threads","units":[]}}"#;
        assert_eq!(
            serde_json::from_str::<Request>(older).expect("an older end's reads"),
            Request::RoomSenses {
                room: "tern".to_owned(),
                source: "threads".to_owned(),
                units: Vec::new(),
                after: 0,
                ask: 0,
                opened: 0,
                fences: BTreeMap::new(),
            },
            "one an end built before the words wrote reads as nought of each"
        );
    }

    // A row of 10 December 2026: the fence each unit's cell runs in on
    // a room is said by the unit, in the words a fence reads by, and
    // none is written where none is said.
    #[test]
    fn a_rooms_senses_say_the_fence_of_each_units_cell_and_write_none_unsaid() {
        use crate::declared::Kind;
        let fenced = BTreeMap::from([
            ("threads/harbour/rooms/1".to_owned(), Kind::None),
            ("threads/harbour/rooms/2".to_owned(), Kind::Strict),
        ]);
        let asked = |fences: BTreeMap<String, Kind>| Request::RoomSenses {
            room: "tern".to_owned(),
            source: "threads".to_owned(),
            units: vec!["threads/harbour/rooms/1".to_owned()],
            after: 7,
            ask: 3,
            opened: 1_796_500_000_000,
            fences,
        };
        let written = serde_json::to_value(asked(fenced.clone())).expect("it writes");
        assert_eq!(
            written["RoomSenses"]["fences"],
            serde_json::json!({
                "threads/harbour/rooms/1": "none",
                "threads/harbour/rooms/2": "strict",
            }),
            "each unit's fence by the unit, in a fence's own words"
        );
        assert_eq!(
            serde_json::from_value::<Request>(written).expect("it reads back"),
            asked(fenced),
            "and reads back as said"
        );
        let unsaid = serde_json::to_value(asked(BTreeMap::new())).expect("it writes");
        assert_eq!(
            unsaid["RoomSenses"].get("fences"),
            None,
            "none is written where none is said, so an older node reads it as before"
        );
        let unknown = r#"{"RoomSenses":{"room":"tern","source":"threads","units":[],"fences":{"threads/harbour/rooms/1":"loose"}}}"#;
        assert!(
            serde_json::from_str::<Request>(unknown).is_err(),
            "a fence of a word this end doesn't know fails the ask whole, as the page says"
        );
    }

    #[test]
    fn a_run_saying_its_quest_reads_and_writes_as_said_and_one_naming_none_says_nothing() {
        let said = r#"{"Run":{"work":{},"command":["true"],"from":"tern","quest":"QEST-20261201-HARBOR"}}"#;
        let request = serde_json::from_str::<Request>(said).expect("a run reads");
        let Request::Run(run) = &request else {
            panic!("a run: {request:?}");
        };
        assert_eq!(run.quest.as_deref(), Some("QEST-20261201-HARBOR"));
        let written = serde_json::to_string(&request).expect("a run writes");
        assert!(
            written.contains(r#""quest":"QEST-20261201-HARBOR""#),
            "{written}"
        );
        let none = Run {
            quest: None,
            ..run.clone()
        };
        assert!(
            !serde_json::to_string(&none)
                .expect("a run writes")
                .contains("quest"),
            "a run of no quest says nothing of one, as nodes before it wrote runs"
        );
    }

    // The asker of a node's folders reads nodes older and newer than
    // itself: one sharing nothing leaves `shares` out, and a later one
    // may say a folder this build doesn't know.
    #[test]
    fn a_nodes_folders_read_with_no_shares_and_with_more_than_is_known() {
        let bare = serde_json::json!({"Ok": {"Keeps": {
            "steers": "/s", "waiting": "/w", "parked": "/p",
            "held": "/h", "mesh": "/m", "state": "/st",
        }}});
        let read: Answer =
            serde_json::from_value(bare.clone()).expect("a node sharing nothing reads");
        assert_eq!(
            serde_json::to_value(&read).expect("it writes"),
            bare,
            "and is written again as it was said, no shares named"
        );
        let mut known = bare;
        known["Ok"]["Keeps"]["shares"] =
            serde_json::json!({"quests": "/q", "scratch": "/c", "home": "/home"});
        let mut more = known.clone();
        more["Ok"]["Keeps"]["later"] = serde_json::json!("/l");
        more["Ok"]["Keeps"]["shares"]["later"] = serde_json::json!("/l");
        let read: Answer = serde_json::from_value(more).expect("a later node's answer reads");
        assert_eq!(
            serde_json::to_value(&read).expect("it writes"),
            known,
            "what this build doesn't know is passed over, and the rest is kept"
        );
        // Each folder named here is said by every node that answers, so
        // an answer lacking one is no answer, never a folder read empty.
        for folder in ["steers", "waiting", "parked", "held", "mesh", "state"] {
            let mut lacking = known.clone();
            lacking["Ok"]["Keeps"]
                .as_object_mut()
                .expect("the folders")
                .remove(folder);
            assert!(
                serde_json::from_value::<Answer>(lacking).is_err(),
                "an answer lacking its {folder} doesn't read"
            );
        }
        for place in ["quests", "scratch", "home"] {
            let mut lacking = known.clone();
            lacking["Ok"]["Keeps"]["shares"]
                .as_object_mut()
                .expect("the places it shares from")
                .remove(place);
            assert!(
                serde_json::from_value::<Answer>(lacking).is_err(),
                "nor does one whose shares lack their {place}"
            );
        }
    }

    // A link that comes in never hears its node's start line, so the
    // node says the name it is told the machine that keeps copies
    // says with its folders (the design row of 9 December 2026).
    #[test]
    fn a_nodes_folders_carry_the_name_it_is_told_for_copies() {
        let told = serde_json::json!({"Ok": {"Keeps": {
            "steers": "/s", "waiting": "/w", "parked": "/p",
            "held": "/h", "mesh": "/m", "state": "/st", "copies": "tern",
        }}});
        let read: Answer = serde_json::from_value(told.clone()).expect("its answer reads");
        assert_eq!(
            serde_json::to_value(&read).expect("it writes"),
            told,
            "the name is read, and written again as it was said"
        );
    }

    // A node that the machine that keeps copies dials says that
    // name apart, so a link that comes in lets it in by a key whose
    // line says so and keeps no record of it (the security seat's
    // row on a room, 10 December 2026).
    #[test]
    fn a_nodes_folders_carry_the_name_of_a_machine_that_keeps_copies_and_dials_it() {
        let told = serde_json::json!({"Ok": {"Keeps": {
            "steers": "/s", "waiting": "/w", "parked": "/p",
            "held": "/h", "mesh": "/m", "state": "/st", "copies_in": "tern",
        }}});
        let read: Answer = serde_json::from_value(told.clone()).expect("its answer reads");
        assert_eq!(
            serde_json::to_value(&read).expect("it writes"),
            told,
            "the name is read, and written again as it was said"
        );
    }

    // KP0L6A's 93b90d67, 6 December 2026: a room's node started where
    // no person works can't tell what the machine that made it relays
    // from a room beside it's, so it takes each as an agent's or not at
    // all. Its link's end says which its maker asked, in a word an
    // older node passes over.
    #[test]
    fn a_relay_and_a_run_say_their_maker_asked_only_where_it_did_so_an_older_node_reads_them() {
        fn relay(made: bool) -> Request {
            Request::Relayed {
                from: "kestrel".to_owned(),
                start: serde_json::from_str(r#"{"work":{},"command":["pi"]}"#).expect("a start"),
                proven: true,
                made,
            }
        }
        fn run(made: bool) -> Request {
            let run: Run =
                serde_json::from_str(r#"{"work":{},"command":["true"]}"#).expect("a run");
            Request::Run(Run { made, ..run })
        }
        let holds = |kind: &str, said: fn(bool) -> Request| {
            let unmade = serde_json::to_value(said(false)).expect("it writes");
            assert_eq!(
                unmade[kind].get("made"),
                None,
                "{kind}: one its maker didn't ask leaves the word out: {unmade}"
            );
            assert_eq!(
                serde_json::from_value::<Request>(unmade).expect("it reads back"),
                said(false),
                "{kind}: and one that leaves it out reads as not its maker's"
            );
            let made = serde_json::to_value(said(true)).expect("it writes");
            assert_eq!(
                made[kind]["made"],
                serde_json::Value::Bool(true),
                "{kind}: one its maker asked says so: {made}"
            );
            assert_eq!(
                serde_json::from_value::<Request>(made).expect("it reads back"),
                said(true),
                "{kind}: and reads back as said"
            );
        };
        holds("Relayed", relay);
        holds("Run", run);
    }

    #[test]
    fn a_relay_no_key_proved_says_nothing_of_it_so_an_older_node_reads_it() {
        let start = |proven| Request::Relayed {
            from: "tern".to_owned(),
            start: serde_json::from_str(r#"{"work":{},"command":["pi"]}"#).expect("a start"),
            proven,
            made: false,
        };
        let unproven = serde_json::to_value(start(false)).expect("a relay writes");
        assert_eq!(
            unproven["Relayed"].get("proven"),
            None,
            "a relay no key proved leaves it out: {unproven}"
        );
        assert_eq!(
            serde_json::from_value::<Request>(unproven).expect("it reads back"),
            start(false),
            "and one that leaves it out reads as unproven"
        );
        let proven = serde_json::to_value(start(true)).expect("a relay writes");
        assert_eq!(
            proven["Relayed"]["proven"],
            serde_json::Value::Bool(true),
            "one a key proved says so"
        );
    }

    // A recall a link's end asks its node for the machine at the
    // link's other end. Written as text, so the test reads as an
    // end built before the ask would write it.
    #[test]
    fn a_recall_asked_for_another_machine_says_its_two_words_only_where_they_hold() {
        let read_back = |said: &str| {
            serde_json::from_str::<Request>(said)
                .map(|asked| serde_json::to_string(&asked).expect("it writes"))
                .map_err(|error| error.to_string())
        };
        let bare = r#"{"Recall":{"from":"kestrel","asked":{"sessions":[]}}}"#;
        assert_eq!(
            read_back(bare),
            Ok(bare.to_owned()),
            "one no key proved, of a machine that made nothing here, says neither word"
        );
        let whole =
            r#"{"Recall":{"from":"kestrel","asked":{"sessions":[]},"proven":true,"made":true}}"#;
        assert_eq!(
            read_back(whole),
            Ok(whole.to_owned()),
            "and one its maker asked over a link its key proved says both"
        );
        let answer = r#"{"Recalled":{"recalled":[],"unread":["s-a"],"unread_why":{"s-a":"no reader here"}}}"#;
        let read = serde_json::from_str::<Response>(answer)
            .map(|answered| serde_json::to_string(&answered).expect("it writes"));
        assert_eq!(
            read.map_err(|error| error.to_string()),
            Ok(answer.to_owned()),
            "and its answer is the recall's own, whole"
        );
    }

    #[test]
    fn a_spawner_is_said_and_answered_as_the_protocol_writes_it() {
        let said = r#"{"Spawned":{"pid":82,"started":5,"session":"s-one"}}"#;
        assert_eq!(
            serde_json::from_str::<Request>(said).expect("a spawner's word reads"),
            Request::Spawned {
                pid: 82,
                started: 5,
                session: "s-one".to_owned(),
            },
            "{said}"
        );
        assert_eq!(
            serde_json::to_string(&Response::Spawned).expect("its answer writes"),
            r#""Spawned""#,
            "the answer is the bare word"
        );
    }

    #[test]
    fn a_take_is_said_and_answered_as_the_protocol_writes_it() {
        let said =
            r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium"}}"#;
        let take = Request::Take {
            machine: "kestrel".to_owned(),
            kind: crate::take::Kind::Mycelium,
            path: "/nix/store/abc-mycelium".into(),
            from: None,
            passed: false,
            vouched: None,
            onward: crate::take::Onward::No,
        };
        assert_eq!(
            serde_json::from_str::<Request>(said).expect("a take reads"),
            take,
            "{said}"
        );
        let for_tern = r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium","from":"tern"}}"#;
        assert!(
            matches!(
                serde_json::from_str::<Request>(for_tern),
                Ok(Request::Take { from: Some(from), .. }) if from == "tern"
            ),
            "a link's end says which machine it asks for: {for_tern}"
        );
        assert_eq!(
            serde_json::to_string(&take).expect("a take writes"),
            said,
            "it names the machine, the kind and the path, and no key"
        );
        let taken = serde_json::json!({"kind": "harness", "path": "/nix/store/abc-harness",
            "ended": "took", "at": "2026-12-01T12:00:00Z"});
        assert_eq!(
            serde_json::to_value(Response::Taken(taken.clone())).expect("its answer writes"),
            serde_json::json!({"Taken": taken}),
            "the answer is the `taken` fact"
        );
    }

    // A link's end hands its node a take with whether a room beside
    // the machine said its node proved the build and passes it on. A
    // take that says nothing of it, as an older end hands one and a
    // client asks one, reads as one that wasn't, and is written
    // without the word, so an older node reads it.
    #[test]
    fn a_take_says_it_was_passed_on_only_where_it_was() {
        let passed = r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium","from":"tern","passed":true}}"#;
        let written = |said: &str| {
            let take = serde_json::from_str::<Request>(said).expect("a take reads");
            serde_json::to_string(&take).expect("a take writes")
        };
        assert_eq!(written(passed), passed, "the word crosses whole");
        let asked = passed.replace(r#","passed":true"#, "");
        assert_eq!(written(&asked), asked, "one that wasn't says nothing of it");
        assert_eq!(
            written(&passed.replace("true", "false")),
            asked,
            "and one said not to be is written as one that says nothing"
        );
    }

    // KP0L6A ae8eebc8, 6 December 2026: a take asks for its build to
    // go onward, from the machine that takes it to the rooms beside
    // it, with a word of its own. A take that says nothing of it, as
    // each did before the word, is of the one machine, and is written
    // without it, so an older node reads the take it always read.
    #[test]
    fn a_take_says_it_goes_onward_only_where_it_was_asked_so() {
        let onward = r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium","from":"tern","passed":true,"onward":true}}"#;
        let written = |said: &str| {
            let take = serde_json::from_str::<Request>(said).expect("a take reads");
            serde_json::to_string(&take).expect("a take writes")
        };
        assert_eq!(written(onward), onward, "the word crosses whole");
        let alone = onward.replace(r#","onward":true"#, "");
        assert_eq!(
            written(&alone),
            alone,
            "one of the one machine says nothing"
        );
        assert_eq!(
            written(&onward.replace(r#""onward":true"#, r#""onward":false"#)),
            alone,
            "and one said not to go onward is written as one that says nothing"
        );
    }

    // KP0L6A a64e853f, 7 December 2026: the word went to every room
    // in reach of each room that took the build. A take names the
    // rooms its build may go onward to, and is written with them and
    // never with the bare word beside them: a node from before rooms
    // were named drops the names and reads a take of the one machine,
    // where the bare word would have it pass the build to every room.
    #[test]
    fn a_take_that_names_its_rooms_is_written_with_them_and_without_the_bare_word() {
        let take = |word: &str| {
            let asked = r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium""#;
            format!("{asked}{word}}}}}")
        };
        let written = |said: &str| {
            let take = serde_json::from_str::<Request>(said).expect("a take reads");
            serde_json::to_string(&take).expect("a take writes")
        };
        let named = take(r#","to":["tern","wren"]"#);
        assert_eq!(written(&named), named, "the rooms cross whole");
        assert_eq!(
            written(&take(r#","onward":true,"to":["wren","tern"]"#)),
            named,
            "rooms said with the bare word beside them are the word, and it is dropped"
        );
        let all = take(r#","onward":true,"to_all":true"#);
        assert_eq!(
            written(&all),
            all,
            "every room is said in a word of its own, with the bare word a node from before \
             reads as it"
        );
    }

    #[test]
    fn a_start_with_no_title_says_nothing_of_it_so_an_older_end_reads_it() {
        let said = r#"{"work":{},"command":["pi"]}"#;
        let start = serde_json::from_str::<Start>(said).expect("a start from an older end reads");
        assert_eq!(
            (&start.title, &start.owner),
            (&None, &None),
            "it names neither"
        );
        let written = serde_json::to_string(&start).expect("a start writes");
        assert!(
            !written.contains("title") && !written.contains("owner"),
            "{written}"
        );
        let titled = Start {
            title: Some("Draws the lane".to_owned()),
            owner: Some("OAR001".to_owned()),
            ..start
        };
        let written = serde_json::to_string(&titled).expect("a start writes");
        assert_eq!(
            serde_json::from_str::<Start>(&written).expect("a titled start reads"),
            titled,
            "the title and owner cross whole, as a relay carries them"
        );
    }

    // A start says who asked for its cell, a cell or the person, apart
    // from the hand that ran the start; one that names none, as an older
    // end writes it, reads as before, and one whose word this build
    // can't read is still a start, without it.
    #[test]
    fn a_start_carries_who_asked_for_its_cell_and_reads_without_one() {
        let bare = r#"{"work":{},"command":["pi"]}"#;
        let start = serde_json::from_str::<Start>(bare).expect("a start naming none reads");
        let written = serde_json::to_string(&start).expect("a start writes");
        assert!(!written.contains("made_by"), "{written}");
        // Each is read from a line's text, as a socket and a link read
        // it: a word read out of a value already held proves less.
        let read = |maker: &str| {
            let said = format!(r#"{{"work":{{}},"command":["pi"],"made_by":{maker}}}"#);
            serde_json::from_str::<Start>(&said)
        };
        for maker in [r#"{"cell":"TERN01"}"#, r#""person""#] {
            let start = read(maker).expect("a start naming one reads");
            let written = serde_json::to_value(&start).expect("a start writes");
            assert_eq!(
                written["made_by"].to_string(),
                maker,
                "who asked is written as it was read"
            );
        }
        // A start that didn't read would end the link it came over, so a
        // word a later build may write, or one that could be no cell's,
        // costs the start that word alone. Only a word written as this
        // build writes it names a maker.
        for unread in [
            "null",
            r#""TERN01""#,
            r#"{"cell":7}"#,
            r#"{"machine":"kestrel"}"#,
            r#"{"cell":"TERN 01"}"#,
            r#"{"cell":""}"#,
            r#"{"person":null}"#,
            r#"{"cell":"TERN01","machine":"kestrel"}"#,
            r#"{"cell":"OSPREY","cell":"TERN01"}"#,
            r#"{"cell":"TERN01","cell":"TERN01"}"#,
            r#"["person"]"#,
            "[]",
            "7",
            "0.5",
            "true",
        ] {
            let start = read(unread).expect("still a start");
            assert_eq!(
                (start.command.as_slice(), &start.made_by),
                (["pi".to_owned()].as_slice(), &None),
                "{unread} names no maker, and its start reads without one"
            );
        }
        // What a line's read can't hold at all is no start.
        let deep = format!("{}7{}", "[".repeat(200), "]".repeat(200));
        for unheld in ["1e999", r#""\ud800""#, &deep] {
            assert!(read(unheld).is_err(), "{unheld} is held by no read");
        }
        let twice = r#"{"work":{},"command":["pi"],"made_by":"person","made_by":"person"}"#;
        assert!(
            serde_json::from_str::<Start>(twice).is_err(),
            "nor is a start one that says it twice"
        );
    }

    // A start carries the zone its work is in to the machine that
    // begins it, and an older end, knowing none, reads it as before.
    #[test]
    fn a_start_carries_its_zone_and_one_with_none_says_nothing_of_it() {
        let said = r#"{"work":{},"command":["pi"]}"#;
        let start = serde_json::from_str::<Start>(said).expect("a start from an older end reads");
        assert_eq!(start.zone, None, "one that doesn't say has no zone");
        let written = serde_json::to_string(&start).expect("a start writes");
        assert!(
            !written.contains("zone"),
            "so an older end reads it: {written}"
        );
        let zoned = Start {
            zone: Some(PathBuf::from("home/someone/harbour")),
            ..start
        };
        let written = serde_json::to_string(&zoned).expect("a start writes");
        assert!(
            written.contains(r#""zone":"home/someone/harbour""#),
            "{written}"
        );
        assert_eq!(
            serde_json::from_str::<Start>(&written).expect("a zoned start reads"),
            zoned,
            "the zone crosses whole, as a relay carries it"
        );
    }

    #[test]
    fn a_title_is_one_short_line() {
        assert_eq!(title_refused("Draws the lane"), None);
        assert_eq!(
            title_refused(&"é".repeat(TITLE_LONGEST)),
            None,
            "characters, not bytes"
        );
        for refused in [
            String::new(),
            "  ".to_owned(),
            "x".repeat(TITLE_LONGEST + 1),
            "two\nlines".to_owned(),
            "a\tgap".to_owned(),
            "an \u{1b}[31mescape".to_owned(),
        ] {
            assert!(title_refused(&refused).is_some(), "{refused:?}");
        }
    }

    #[test]
    fn a_start_not_strict_says_nothing_of_it_so_an_older_node_reads_it() {
        let said = r#"{"work":{},"folder":"src/skiff","command":["pi"]}"#;
        let start = serde_json::from_str::<Start>(said).expect("a start reads");
        assert!(!start.strict, "a start that doesn't say is not strict");
        assert!(
            !serde_json::to_string(&start)
                .expect("a start writes")
                .contains("strict"),
            "one not strict is written as before it was said"
        );
        let strict = Start {
            strict: true,
            ..start
        };
        let written = serde_json::to_string(&strict).expect("a start writes");
        assert!(written.contains(r#""strict":true"#), "{written}");
        assert_eq!(
            serde_json::from_str::<Start>(&written).expect("a strict start reads"),
            strict
        );
        // A field this end doesn't know is passed over, as an older end
        // passes over strict.
        let later = r#"{"work":{},"folder":"src/skiff","command":["pi"],"said_later":true}"#;
        assert!(
            serde_json::from_str::<Start>(later).is_ok(),
            "a start saying more than this end knows still reads"
        );
    }

    #[test]
    fn a_sprout_saying_more_than_this_node_knows_is_refused() {
        let cloud = r#"{"Sprout":{"words":["fix it"],"needs":["cloud"]}}"#;
        let Request::Sprout(read) = serde_json::from_str::<Request>(cloud).expect("it reads")
        else {
            panic!("a sprout reads as a sprout");
        };
        assert_eq!(read.needs, vec![Need::Cloud]);
        let later = r#"{"Sprout":{"words":["fix it"],"needs_later":["cloud"]}}"#;
        assert!(
            serde_json::from_str::<Request>(later).is_err(),
            "a field it can't read may say where the work must go, so it never starts unsaid"
        );
    }

    #[test]
    fn a_sprout_says_the_model_it_names_and_reads_no_other_word_as_one() {
        let named = r#"{"Sprout":{"words":["fix it"],"model":"anthropic/claude-fable-5-2"}}"#;
        let read = serde_json::from_str::<Request>(named).expect("a sprout may name its model");
        assert_eq!(
            serde_json::to_string(&read).expect("it writes"),
            named,
            "said again as it was read"
        );
        let plain = r#"{"Sprout":{"words":["fix it"]}}"#;
        let read = serde_json::from_str::<Request>(plain).expect("it reads");
        assert_eq!(
            serde_json::to_string(&read).expect("it writes"),
            plain,
            "one naming none says none, so a node from before reads it"
        );
        for (model, why) in [
            ("-p", "a flag"),
            ("--session", "a flag that reopens"),
            ("/tmp/model", "a path"),
            ("./model", "a path from here"),
            ("x/../../model", "a path climbing"),
            ("a b", "two words"),
            ("m;sh", "a shell's words"),
            ("", "no name"),
        ] {
            let asked = serde_json::json!({"Sprout": {"words": ["fix it"], "model": model}});
            let refused = serde_json::from_value::<Request>(asked).expect_err(why);
            assert!(
                refused.to_string().contains("names no model"),
                "{why}: {refused}"
            );
        }
    }

    #[test]
    fn the_needs_a_node_places_by_are_said_with_its_offers_and_an_older_node_says_none() {
        let placed = Offers {
            needs: vec![Need::Cloud],
            ..Offers::default()
        };
        assert_eq!(
            serde_json::to_string(&placed).expect("offers write"),
            r#"{"offers":[],"unanswered":{},"needs":["cloud"]}"#
        );
        let older: Offers = serde_json::from_str(r#"{"offers":[],"unanswered":{}}"#)
            .expect("an older answer reads");
        assert!(older.needs.is_empty(), "an older node places by none");
    }

    /// A value no other test's words say, as it is said raw, in
    /// base64 and in hex.
    fn canary() -> [String; 3] {
        use base64::Engine;
        let raw = "kestrel-canary-7f3a91c2";
        [
            raw.to_owned(),
            base64::engine::general_purpose::STANDARD.encode(raw),
            raw.bytes()
                .map(|byte| format!("{byte:02x}"))
                .collect::<Vec<_>>()
                .concat(),
        ]
    }

    /// A secret's value as a request says it, its value being
    /// `value`.
    fn secret_asked(value: &str) -> serde_json::Value {
        serde_json::json!({"Secret": {
            "session": "s-harbour", "want": "secret-ask-1", "given": "TOKEN",
            "argv": ["gh", "auth", "status"], "minutes": 5, "value": value,
        }})
    }

    // The person, 10 December 2026: «cloud machines and non cloud
    // machines need to be treated the same». A room's session asked
    // for a secret as one on his laptop does, and its command ran at
    // home, where none of the room's work is. So the value crosses to
    // the room's node, and is held there as a type that says nothing
    // of itself: whatever prints a request that holds one, a log's
    // line or a panic's, prints none of it.
    #[test]
    fn a_secret_s_value_is_said_in_no_print_of_the_request_that_holds_it() {
        let [raw, coded, hex] = canary();
        let asked = secret_asked(&coded);
        let request: Request =
            serde_json::from_value(asked.clone()).expect("a secret's value reads");
        let printed = format!("{request:?} {:#?}", request.clone());
        for said in [&raw, &coded, &hex] {
            assert!(
                !printed.contains(said.as_str()),
                "it prints nothing of the value: {printed}"
            );
        }
        assert!(
            printed.contains("hidden"),
            "and says that it hides one: {printed}"
        );
        assert_eq!(
            serde_json::to_value(&request).expect("it is written"),
            asked,
            "written again it is the line that was read, so it crosses whole"
        );
    }

    // What a parser says of a line it can't read may quote the line.
    // A value that isn't base64 is refused in fixed words that say
    // nothing of it.
    #[test]
    fn a_secret_s_value_that_does_not_read_is_refused_in_words_that_quote_none_of_it() {
        let [raw, ..] = canary();
        let refused = serde_json::from_value::<Request>(secret_asked(&format!("{raw}!")))
            .expect_err("no value")
            .to_string();
        assert_eq!(
            refused, "a hidden value that doesn't read",
            "in fixed words"
        );
    }

    // Our council 000157 (F18), 11 December 2026: a node's answer of
    // its sessions' returns was read whole or not at all, so one word
    // of one session in a shape this build can't read, as a state a
    // later build adds, cost every session the answer named its
    // words, and the end that asked read the node as failing. Such a
    // word is read as none said, as a frame's is and a record's: it
    // costs that word alone.
    #[test]
    fn a_word_of_a_return_this_build_cant_read_costs_that_word_and_no_other() {
        let said = serde_json::json!({"Returns": {
            "lane01": {
                "held_before": ["hold01"],
                "returning": {"state": "later", "was": "hold01"},
            },
            "lane02": {
                "held_before": "hold01",
                "returning": {"state": "asked", "was": "hold02"},
            },
            "lane03": {"held_before": ["hold03", 4, "hold02"], "returning": 7},
        }});
        let read = match serde_json::from_value::<Response>(said) {
            Ok(Response::Returns(read)) => read,
            other => panic!("the answer is read as one of returns: {other:?}"),
        };
        let was = |lane: &str| read[lane].returning.as_ref().map(|back| back.was.as_str());
        let holds = |lane: &str| read[lane].held_before.join(" ");
        assert_eq!(
            (holds("lane01").as_str(), was("lane01")),
            ("hold01", None),
            "a state this build doesn't know costs the return and not the holds beside it"
        );
        assert_eq!(
            (holds("lane02").as_str(), was("lane02")),
            ("", Some("hold02")),
            "holds that are no list cost the holds and not the return beside them"
        );
        assert_eq!(
            (holds("lane03").as_str(), was("lane03")),
            ("hold03 hold02", None),
            "and what is no string among the holds is left out alone"
        );
    }

    // KP0L6A's ruling on that change (R2), 11 December 2026: a
    // session whose whole entry was no map of words still failed the
    // whole answer, so one such entry cost every session its words
    // as one word had. It costs that session alone.
    #[test]
    fn an_entry_of_returns_that_is_no_map_of_words_costs_its_session_and_no_other() {
        let said = serde_json::json!({"Returns": {
            "lane01": "said-some-later-way",
            "lane02": {"held_before": ["hold01"]},
            "lane03": ["hold02"],
        }});
        let read = match serde_json::from_value::<Response>(said) {
            Ok(Response::Returns(read)) => read,
            other => panic!("the answer is read as one of returns: {other:?}"),
        };
        assert_eq!(
            read["lane02"].held_before,
            ["hold01"],
            "a session beside one whose entry can't be read keeps its words"
        );
        let wordless = |lane: &str| {
            read.get(lane)
                .is_none_or(|one| one.held_before.is_empty() && one.returning.is_none())
        };
        assert!(
            wordless("lane01") && wordless("lane03"),
            "and an entry that can't be read says neither word: {read:?}"
        );
    }

    // Our council 000158 (F2), 11 December 2026: a node leaves a
    // word it has none of out of its answer, and nothing held what
    // that reads as; nor a word said as null, as some writer may
    // say none. Each is none said, the same as a session left out.
    #[test]
    fn a_word_of_a_return_left_out_or_said_as_null_is_none_said() {
        let said = serde_json::json!({"Returns": {
            "lane01": {},
            "lane02": {"held_before": null, "returning": null},
            "lane03": {"returning": {"state": "asked", "was": "hold03"}},
        }});
        let read = match serde_json::from_value::<Response>(said) {
            Ok(Response::Returns(read)) => read,
            other => panic!("the answer is read as one of returns: {other:?}"),
        };
        assert_eq!(
            (&read["lane01"], &read["lane02"]),
            (&Returned::default(), &Returned::default()),
            "words left out and words said as null are none said"
        );
        assert!(
            read["lane03"].held_before.is_empty() && read["lane03"].returning.is_some(),
            "and holds left out cost the return beside them nothing: {read:?}"
        );
    }

    // The same council (3FF1KI's c): a return that says a word more
    // than this build knows, as a later node's may, is read past
    // that word with all it does know.
    #[test]
    fn a_return_with_a_word_this_build_doesnt_know_is_read_past_that_word() {
        let said = serde_json::json!({"Returns": {"lane01": {
            "later": ["a word of a later build"],
            "returning": {"state": "asked", "was": "hold01", "later": 7},
        }}});
        let read = match serde_json::from_value::<Response>(said) {
            Ok(Response::Returns(read)) => read,
            other => panic!("the answer is read as one of returns: {other:?}"),
        };
        let back = read["lane01"].returning.as_ref();
        assert_eq!(
            back.map(|back| back.was.as_str()),
            Some("hold01"),
            "a word beside the ones this build knows costs none of them: {read:?}"
        );
    }

    // The person, 11 December 2026: "we need to support running
    // commands across machines connected to the mycelium", having just
    // run one by hand as root on a machine of his to let a cell use it.
    // A named act is asked of a node by its name and its machine and
    // by nothing else, so no word of an asker's is there to reach what
    // runs: an ask saying more, or less, is no request at all.
    #[test]
    fn an_act_is_asked_by_its_name_and_its_machine_and_by_no_other_word() {
        let said = r#"{"Act":{"name":"wake-watcher","on":"tern"}}"#;
        let request = serde_json::from_str::<Request>(said).expect("an act reads");
        assert_eq!(
            serde_json::to_string(&request).expect("an act writes"),
            said,
            "an act writes as it was said"
        );
        for other in [
            r#"{"Act":{"name":"wake-watcher","on":"tern","command":["true"]}}"#,
            r#"{"Act":{"name":"wake-watcher","on":"tern","folder":"/"}}"#,
            r#"{"Act":{"name":"wake-watcher","on":"tern","asker":"K3STR1"}}"#,
            r#"{"Act":{"name":"wake-watcher"}}"#,
            r#"{"Act":{"on":"tern"}}"#,
        ] {
            assert!(
                serde_json::from_str::<Request>(other).is_err(),
                "an act saying more than its name and its machine, or less, is no request: \
                 {other}"
            );
        }
    }

    // Between nodes an act is a run that names no command and says
    // its act, with who asked it where a node proved a session asks.
    // A run that is none writes no such key, so a node from before the
    // word is sent every run as it was. What that node makes of a run
    // that says its act is shown where a node hears it
    // (`src/node/tests/acted.rs`), not here.
    #[test]
    fn a_run_says_the_act_it_is_only_where_it_is_one_and_any_other_writes_no_such_key() {
        let act = r#""act":{"name":"wake-watcher","asker":"K3STR1"}"#;
        let said = format!(r#"{{"Run":{{"work":{{}},"command":[],"from":"tern",{act}}}}}"#);
        let request = serde_json::from_str::<Request>(&said).expect("a run saying its act reads");
        let written = serde_json::to_string(&request).expect("a run writes");
        assert!(
            written.contains(act),
            "its act and who asked it are written as said: {written}"
        );
        assert_eq!(
            serde_json::from_str::<Request>(&written).expect("it reads back"),
            request,
            "what it writes reads back as the run it was, its act and asker among it"
        );
        let unasked = r#"{"Run":{"work":{},"command":[],"act":{"name":"wake-watcher"}}}"#;
        let request = serde_json::from_str::<Request>(unasked).expect("an act of no asker reads");
        let written = serde_json::to_string(&request).expect("a run writes");
        assert!(
            written.contains(r#""act":{"name":"wake-watcher"}"#),
            "an act no session was proved to ask says no asker: {written}"
        );
        let plain = r#"{"Run":{"work":{},"command":["true"]}}"#;
        let request = serde_json::from_str::<Request>(plain).expect("a run reads");
        let written = serde_json::to_value(&request).expect("a run writes");
        assert_eq!(
            written["Run"].get("act"),
            None,
            "a run that is no act writes no such key, as nodes before the word wrote \
             runs: {written}"
        );
    }
}
