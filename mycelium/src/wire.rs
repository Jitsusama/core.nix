//! The node's local socket, in niri's shape, through which pi, Quickshell
//! and a terminal reach it: a client writes one request as a JSON line and
//! reads one reply as a JSON line. A `Watch` reply is followed by events,
//! one per line, for as long as the client stays: first the whole state,
//! then each change. A `Present` connection is held open by its process
//! for as long as it runs.
//!
//! Long because it holds every request a client may send, each said once
//! here, with what it may read back said once in the files beside it, so
//! the node, its clients and PROTOCOL.md hold to one shape.

use serde::{Deserialize, Serialize};

use crate::flow::Crossing;
use crate::group::Pattern;
use crate::placement::Work;

mod acts;
pub use acts::{Act, Acting};
mod arrange;
pub use arrange::{Arrange, Arranged};
mod agent_machines;
pub use agent_machines::{AgentMachines, AgentMachinesAct, AgentMachinesNamed};
mod answer;
pub use answer::{Answer, Reply};
mod asked;
pub use asked::{ArrivalKept, Asked, Asker, Behind};
mod bearing;
pub use bearing::{Bearing, LayBearing, TEXT_MOST, sum_of};
mod bid;
pub use bid::{Bid, Bidden};
mod bulk;
pub use bulk::{BulkAsked, BulkFared, BulkLanded, BulkPart};
mod by;
pub use by::By;
mod business;
pub use business::{Business, Linked};
mod carried;
pub use carried::{
    ScratchDid, Settle, SettleAsked, Settled, SettledScratch, SettledTree, Taking, TreeDid, Unbegun,
};
mod carry;
pub use carry::{Carry, Newer};
mod carry_asked;
pub use carry_asked::{ByAProgram, CarryAsked};
mod chemosense;
pub use chemosense::{Chemosense, Chemosensed, OneMachine, OneSaid, Row};
mod dial_turn;
pub use dial_turn::{DialTurn, DialTurnFor};
mod draft;
pub use draft::Draft;
mod end_orphan;
pub use end_orphan::EndOrphan;
mod entries;
pub use entries::{Entered, Entries, EntriesAs, EntriesFor, RecallFor};
mod event;
pub use event::Event;
mod fared;
pub use fared::{Fare, Fared, Stuck, stuck_within};
mod fork;
pub use fork::{Fork, Forked};
mod hypha;
pub use hypha::{
    AskedBy, Document, FROM_ITS_START, Hypha, HyphaAsked, HyphaFrom, HyphaPiece, Kept, Piece,
    Shares, Taken, TakenUp,
};
mod joined;
pub use joined::{Afar, Joined};
mod keeps;
pub use keeps::Keeps;
mod kept_hold;
pub use kept_hold::KeptHold;
mod laid;
pub use laid::{Laid, LaidAs, LaidStands, OfLaid};
mod lend_beside;
pub use lend_beside::LendBeside;
mod machine_senses;
pub use machine_senses::MachineSenses;
mod made_said;
pub use made_said::{BY_LONGEST, MadeKept, MadeSaid, MadeWord};
mod maker;
pub use maker::Maker;
pub mod marked;
mod model;
pub use model::Model;
mod no_such_ask;
pub use no_such_ask::NO_SUCH_ASK;
mod none_joined;
pub use none_joined::NoneJoined;
mod offers;
pub use offers::Offers;
mod open;
pub use open::{CELL, CELLS, Cell, Cells, Holder, OPEN, Open, OpenItem, Opened, View};
mod or_none;
use or_none::{Keys, OrNone, once, text};
pub mod passed;
mod ran;
pub use ran::Ran;
mod reads_as;
pub use reads_as::{ReadsAs, ReadsAsHere};
mod regrow;
pub use regrow::{Regrew, Regrow, RegrowFor};
pub mod relayed_ended;
mod response;
pub use response::Response;
mod rests;
pub use rests::{Rest, Rests};
mod returned;
pub use returned::{Returned, Unread};
mod run;
pub use run::{Cores, Run};
mod saying;
pub use saying::Saying;
mod sensed_within;
pub use sensed_within::SensedWithin;
pub mod sessions_on;
pub use sessions_on::{OwnSessions, SessionOn, SessionsOn};
mod spawned;
pub use spawned::Spawned;
mod sprout;
pub use sprout::{KindOfWork, PersonsModel, Screen, Sprout};
mod stands;
pub use stands::{FailedCarry, Stands, StandsOn, StandsSaid};
mod start;
pub use start::{RelayedStart, Start, TITLE_LONGEST, title_refused};
mod started;
pub use started::{CutTree, NOTHING_STARTED, Started, StartsAct, nothing_started};
mod started_on;
pub use started_on::{StartedOn, StartedOnSaid};
mod stay;
pub use stay::Stay;
mod take;
pub use take::TakeAsked;
mod tell;
pub use tell::Tell;
mod tends;
pub use tends::Tends;
mod typed;
pub use typed::Typed;
mod unattended;
pub use unattended::Unattended;
pub mod uses;
pub use uses::UsesOn;
mod watch;
pub use watch::Watch;
mod words;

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
    /// a session on an agents' machine reads to tell here from away. It
    /// changes nothing and asks no other machine.
    HereMark,
    /// What every machine of the realm is: this one measured now, then
    /// each other one as its links last carried it.
    Machines,
    /// The builders this machine sends Nix builds to, which are no
    /// machines of the realm, each as it was last heard.
    Builders,
    /// The cell this node says started each session held here under the
    /// ids given, its book's starter or else the cell its line keeps as asking
    /// a start relayed here, for a link's end to say beside presences.
    StartedBy(Vec<String>),
    /// The holds each address started elsewhere, as [`StartedOn`]'s note says.
    StartedOn(Vec<String>),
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
    /// How each session named stands on the machine named, asked of
    /// it by this node over the link that reaches it now, once
    /// ([`StandsOn`]). A node takes it at its own socket alone.
    StandsOn(StandsOn),
    /// What each session named uses on the machine named, asked of
    /// it as [`Request::StandsOn`] is, at a node's own socket alone.
    UsesOn(UsesOn),
    /// The sessions of the machine named, as its own node says them
    /// to another machine's, asked of it by this node over the link
    /// that reaches it now, once ([`SessionsOn`]). A node takes it
    /// at its own socket alone.
    SessionsOn(SessionsOn),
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
    /// A start another machine's node placed here ([`RelayedStart`]).
    Relayed(RelayedStart),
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
    /// Begin a session of this machine again on its own conversation
    /// under a new hold, as `mycelium regrow` says: in the folder,
    /// tree and fence this node kept of its last hold, a hold of it
    /// whose program is not presenting ended first. The person, a
    /// session of this machine not strictly fenced or the node asks
    /// it. Answered once it is present, with [`Response::Regrew`].
    Regrow(Regrow),
    /// As [`Request::Regrow`], asked of another machine's node and
    /// handed to this one by the end of its link with that machine
    /// alone ([`RegrowFor`]). A variant of its own: no asker's
    /// `Regrow` says where it came from, and a node too old to know
    /// this refuses it whole.
    RegrowFor(RegrowFor),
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
    /// The hyphae this node took up from the workers that began
    /// them: answered with [`Response::TakenUp`].
    TakenUp {},
    /// Whether a session in a hold on another machine reads a quest
    /// here as it would here, as an end of a link asks before it
    /// hands on that machine's ask for a quest it was not given:
    /// answered with [`Response::ReadsAsHere`], by this node's book
    /// of starts alone. It changes nothing.
    ReadsAsHere(ReadsAsHere),
    /// A quest this node's store holds, asked for ([`HyphaAsked`]).
    Hypha(HyphaAsked),
    /// One piece of a document too long for one answer
    /// ([`HyphaPiece`]): answered with [`Response::Hypha`], the
    /// document a piece of it ([`Piece`]), or as [`Request::Hypha`]
    /// answers where it is short enough by now for one answer or is
    /// kept. A node from before it reads this as no request.
    HyphaPiece(HyphaPiece),
    /// Which of this node's quests say a need's words ([`Chemosense`]):
    /// answered with [`Response::Chemosense`] of this node's own
    /// records, and refused whole past a bound. It asks the swarm's
    /// own records and watches nothing. A node from before it reads
    /// this as no request.
    Chemosense(Chemosense),
    /// Send a carried session's scratch parts to a machine by the
    /// bulk road ([`BulkAsked`]): answered with
    /// [`Response::BulkFared`] once the send is taken.
    BulkSend(BulkAsked),
    /// How each part of such a send fared ([`Response::BulkFared`]).
    BulkFared(BulkAsked),
    /// Every part of a session's scratch landed here ([`BulkLanded`]).
    BulkLanded(BulkLanded),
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
    /// A lend to a machine beside, asked by a link's end ([`LendBeside`]).
    LendBeside(LendBeside),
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
    /// machine running the session that goes by its address ([`Tell`]).
    Steer(Tell),
    /// End the session held as `held` for good, on the machine holding
    /// it: here, or through the link reaching that machine. The
    /// person's own login ends one, and so does the session that runs
    /// in it, on the machine where it runs, or the cell the asked
    /// node's book names its starter. No other session ends one,
    /// whatever it leads.
    End {
        /// Its held id, as `holds` lists it.
        held: String,
        /// What the ender may say of the tree it worked in: read, and
        /// nothing is judged or kept by it.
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
    /// An end asked for an ended starter's cell, refused ([`EndOrphan`]).
    EndOrphan(EndOrphan),
    /// The latest messages to the groups `groups` hears, oldest first.
    Messages {
        /// Which groups.
        groups: Pattern,
        /// At most this many.
        limit: usize,
    },
    /// Send a message on the mesh, as [`Saying`] says it.
    Send(Saying),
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
    /// A turn to dial a machine, asked by what dials it ([`DialTurnFor`]).
    DialTurn(DialTurnFor),
    /// Lay the mark that keeps `machine` on the build it runs,
    /// whatever the machines beside it pass on, or `lift` it, and say what
    /// stands there after ([`crate::take::passed::STAYS`]). A machine takes
    /// this only from the machine that made it, over a link its key proved:
    /// the end of that link hands it to the machine's node, saying which
    /// machine asked as `from`, and the node believes that word as it
    /// believes a start or a run said to be its maker's. Asked of a node
    /// for its own machine with no `from`, it is refused: a machine's own
    /// account lays the mark by hand, and a session there has no say in it.
    Stays(Stay),
    /// Keep the record of a stop the person said in the stops folder
    /// of `machine`, a machine this machine made, or drop one there
    /// ([`crate::stop_kept::Asked`]), answered by how that ended
    /// ([`Response::Stops`]). The node asked of another machine takes it
    /// only from an asker it judges the person, and puts it to the link
    /// that reaches that machine now, dialling none. A machine takes it
    /// only from the machine that made it, over a link its key proved: the
    /// end of that link hands it to the machine's node, saying which
    /// machine asked as `from`, and the node believes that word as it
    /// believes a mark asked laid or lifted ([`Self::Stays`]). The folder
    /// is the one the machine's node was told of as it started, never one
    /// the ask names. A request of its own, so a node too old to know it
    /// refuses it.
    Stops(crate::stop_kept::Asked),
    /// Stop, resume or list agents' starts on `machine`, a machine this
    /// machine made ([`crate::starts_of::Asked`]), answered by how that
    /// ended ([`Response::StartsOf`]). The node asked of another machine
    /// takes it only from an asker it judges the person, a list too, and
    /// puts it to the link that reaches that machine now, dialling none. A
    /// machine takes it only from the machine that made it, over a link its
    /// key proved, as it takes a stop's record ([`Self::Stops`]). A request
    /// of its own and no field on [`Self::Starts`]: a node too old to know
    /// a field would stop its own starts for an ask that named another's.
    StartsOf(crate::starts_of::Asked),
    /// Carry the one session of a quest that stands on this machine to a
    /// machine beside it, as a program on the machine that made this one
    /// asks ([`CarryAsked`]). A machine takes this only from the machine
    /// that made it, over a link its key proved: the end of that link hands
    /// it to the machine's node, saying which machine asked as `from`, and
    /// the node believes that word as it believes a mark asked laid or
    /// lifted ([`Self::Stays`]). The node tells the session, keeps the
    /// carry as ordered by its own name and carries it on, or refuses it
    /// with the session told nothing.
    CarryAsked(CarryAsked),
    /// Whether the arrival of a carried session that another
    /// machine's carry asked of this one began no session here
    /// ([`Unbegun`]), answered [`Response::Noted`] where none did:
    /// no hold here names the session, none of it waits to start, and
    /// none was present here since its start was asked. Anything else
    /// is refused saying which, and is no yes. It is answered only to the
    /// end of its link with the machine that asks, which says that
    /// machine as `from`; a client that says no `from` is refused:
    /// a session has no say in where another runs.
    Unbegun(Unbegun),
    /// That this node let go now the trees a carried session's carry
    /// left here ([`SettleAsked`]), answered [`Response::Settled`].
    /// A node answers it only to the end of its link with the
    /// machine that asks, which says that machine as `from`, and
    /// only where it sees the session run on that machine itself.
    SettleAsked(SettleAsked),
    /// That the machine the session asking was carried from let go
    /// the trees its carry left there ([`Settle`]): this node asks
    /// that machine's over its link, for the session it reads
    /// asking, and answers what that node says.
    Settle(Settle),
    /// How the holds that one machine's relayed starts began on this
    /// one ended ([`relayed_ended::Asked`]), answered
    /// [`Response::RelayedEnded`] by this node's own book of starts.
    /// A node answers it only to the end of its link with that
    /// machine, which says the machine as `from`; a client that says
    /// no `from` is refused: how another session's hold ended is no
    /// session's to read.
    RelayedEnded(relayed_ended::Asked),
    /// How holds ended on the machine `from`, as that machine's node
    /// answered them ([`relayed_ended::Told`]), for this node's book
    /// to keep each by the start it counted; answered
    /// [`Response::Noted`]. A node takes it only from the end of its
    /// link with that machine, and refuses one past its bounds whole.
    EndedFrom(relayed_ended::Told),
    /// A secret's value the person released at the machine that
    /// made this one, with the one command he approved for it
    /// ([`Secret`]). A node takes it only from the end of its link
    /// with the machine that made it, which says that machine as
    /// `from`, and only where it has a place to run that command
    /// where no session reads the value; anything else is refused in
    /// fixed words and the value let go, overwritten. A client that
    /// says no `from` is refused: no session hands one in.
    Secret(Secret),
    /// A signed build a machine is asked to take ([`TakeAsked`]).
    Take(TakeAsked),
    /// Says that the session asking heads the orchestrating quest
    /// `heads` and orchestrates `quests`, or with neither that it does
    /// no more. No node keeps who orchestrates what: it is answered
    /// [`Response::Orchestrated`] to whoever asks, changing nothing,
    /// for a harness from before this that says it.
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
    /// Keep what the person bids on a change ([`Bid`]); answered [`Response::Bidding`].
    Bid(Bid),
    /// Keep a bidding a link of this node's heard, as [`Bidden`] says.
    Bidden(Bidden),
    /// Keep what the person arranges with an author ([`Arrange`]).
    Arrange(Arrange),
    /// Keep an arrangement a link of this node's heard ([`Arranged`]).
    Arranged(Arranged),
    /// Lay the realm's bearing ([`LayBearing`]); answered [`Response::Bearing`].
    LayBearing(LayBearing),
    /// The machines named for agents to share, after naming `machine` one
    /// or taking it out, as `act` asks: the node writes `agent-rooms` so,
    /// and names only a machine its own book holds as made for an agent,
    /// though placement trusts a line put by hand.
    Rooms {
        /// What to do.
        act: AgentMachinesAct,
        /// The machine named or taken out, which a list needs none of.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
    },
    /// As [`Self::Rooms`], by the word it is to have: answered in that
    /// word too ([`Response::AgentMachines`]).
    AgentMachines(AgentMachines),
    /// What the program that made a machine did to it, said once at
    /// the node's own socket ([`MadeSaid`]).
    MadeSaid(MadeSaid),
    /// What the session asking orchestrates, which no node keeps: it
    /// is answered [`Response::Orchestrating`] naming none, to whoever
    /// asks, for a harness from before this that asks it. Its own
    /// request, never read as an `Orchestrates` naming nothing.
    Orchestrating,
    /// Asks `quest` freed from whichever session orchestrates it, which
    /// no node keeps: answered [`Response::Orchestrated`], freeing none.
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
    Joined(Joined),
    /// A pi host's word of the spawner it started ([`Spawned`]).
    Spawned(Spawned),
    /// A tender's word that it tends a session a pi host here holds,
    /// from the hold it runs in, kept while the connection stays open
    /// ([`Tends`]); see PROTOCOL.md's A Session's Tender.
    Tends(Tends),
    /// A pi's word that the person typed a line at its own terminal; see The Person's Marks.
    Typed(marked::Said<marked::TypedLine>),
    /// Whether a line of a sum was said typed ([`marked::WasTyped`]).
    WasTyped(marked::Said<marked::WasTyped>),
    /// Whether this node saw the person ask a steer a session took, answered once.
    WasSteered(marked::Said<marked::WasSteered>),
    /// Whether it began a session's start for the person, answered once.
    WasStarted(marked::Said<marked::WasStarted>),
    /// A link's end having its node mark a steer it carried ([`marked::SteerCrossed`]).
    SteerCrossed(marked::Said<marked::SteerCrossed>),
    /// A link's end having its node pass on a pick it heard ([`passed::SteerPassed`]).
    SteerPassed(marked::Said<passed::SteerPassed>),
    /// What this node asks of `machine`, handed to the connection one ask
    /// a line for as long as it stays, each answered on a line of its own:
    /// a link `machine` dialled, which runs outside the node, carries them.
    Carry(Carry),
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
        #[serde(deserialize_with = "words::list")]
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
    /// A recall for a linked machine, as [`RecallFor`]'s note says it.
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
    /// Say the entries of the log a session on this machine writes,
    /// as the node of the linked machine `from` asks for the session
    /// `asker`, which is no ask of the person's. Only the end of the
    /// link to `from` is to ask it. The request proves nothing of
    /// who asks, so a node judges `asker` only with the machine the
    /// link proved, by who its book of starts says asked the start
    /// of that session's hold. A variant of its own: a node too old
    /// to know it refuses it whole, never as [`Request::EntriesFor`].
    EntriesAs(EntriesAs),
    /// What a machine wants told of its cells' senses ([`MachineSenses`]).
    #[serde(rename = "RoomSenses", alias = "MachineSenses")]
    MachineSenses(MachineSenses),
    /// A cell's wait for a record of its own to move ([`SensedWithin`]).
    SensedWithin(SensedWithin),
    /// The whole state, then each change, for as long as the client stays.
    Watch(Watch),
    /// What the node reads of itself, cells and machines, sensed by a
    /// place that is no cell: how each unit beneath `senses` stands,
    /// then a line as one moves, for as long as the place stays.
    Sense {
        /// Each sense, as a cell says one.
        senses: Vec<String>,
        /// The count the place has read up to, or none for all.
        #[serde(default)]
        after: u64,
    },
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

#[cfg(test)]
mod tests;
