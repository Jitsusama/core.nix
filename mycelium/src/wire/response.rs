//! What a request is answered with when it succeeds: every reply a
//! client of the node's socket may read, each said once here.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    AgentMachinesNamed, Bearing, BulkFared, Business, Chemosensed, DialTurn, Forked, Hypha,
    HyphaFrom, Keeps, KeptHold, LaidAhead, MadeKept, Offers, OwnSessions, ReadsAs, Regrew, Rests,
    Returned, Settled, StandsSaid, Started, TakenUp, WouldLand, marked, relayed_ended,
};
use crate::facts::Machine;
use crate::placement::Placement;
use crate::record::{Message, Session};

/// What a request is answered with when it succeeds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Response {
    /// The sessions asked for.
    Sessions(Vec<Session>),
    /// The sessions shown beside those the node holds.
    Shown(Vec<Session>),
    /// What the node has on each machine it links itself
    /// ([`super::Request::Business`]).
    Business(Business),
    /// Which links the node would let rest ([`super::Request::Rests`]).
    Rests(Rests),
    /// The sessions the node keeps a line of ([`super::Request::HoldsKept`]).
    HoldsKept(Vec<KeptHold>),
    /// This machine, boxed since it is far larger than any other answer.
    Machine(Box<Machine>),
    /// Every machine, this one first.
    Machines(Vec<Machine>),
    /// The builders this machine sends Nix builds to.
    Builders(Vec<crate::builders::Builder>),
    /// The starter this node says of each held id asked about, by held
    /// id, as [`super::Request::StartedBy`] tells; one it says none of is
    /// left out.
    StartedBy(BTreeMap<String, String>),
    /// What [`super::Request::StartedOn`] is answered, as
    /// [`super::StartedOn`]'s note says.
    StartedOn(BTreeMap<String, Vec<super::StartedOn>>),
    /// What the node's row says of each session asked about, by its
    /// id; one whose row says neither word, and one it holds no row
    /// of on its machine, is left out ([`super::Request::Returns`]).
    Returns(BTreeMap<String, Returned>),
    /// How each session asked of stands here, by its id
    /// ([`super::Request::Stands`]).
    Stands(BTreeMap<String, StandsSaid>),
    /// What each session asked of uses, by its id; one its machine
    /// says none of is left out ([`super::Request::UsesOn`]).
    Uses(BTreeMap<String, crate::hold::uses::Uses>),
    /// That a window is being joined back by a stream from `from`,
    /// the one machine it takes a stream of
    /// ([`super::Request::JoinBack`]).
    JoiningBack {
        /// The machine the stream comes from.
        from: String,
    },
    /// A machine's own sessions, as its node says them to another
    /// machine's ([`super::Request::SessionsOn`]).
    SessionsOn(OwnSessions),
    /// What the node's providers offer.
    Offers(Offers),
    /// The places work can begin in ([`crate::places::on`]).
    Places(Vec<crate::places::Place>),
    /// The folders the node was started with, boxed since they are larger
    /// than any answer but a machine.
    Keeps(Box<Keeps>),
    /// The networks the node was started to guard, in the order given;
    /// none where it was started with none ([`super::Request::Guarded`]).
    Guarded(Vec<String>),
    /// The hyphae the node took up from the workers that began them;
    /// none where it shares none ([`super::Request::TakenUp`]).
    TakenUp(TakenUp),
    /// Whether the hold asked of reads a quest here as it would here
    /// ([`super::Request::ReadsAsHere`]).
    ReadsAsHere(ReadsAs),
    /// The quest's record asked for, with the document asked for of it if
    /// one was, boxed since a document is larger than any other answer.
    Hypha(Box<Hypha>),
    /// The same as a machine beside the node answered it, written under
    /// the same name and never read back ([`HyphaFrom`]).
    #[serde(rename = "Hypha", skip_deserializing)]
    HyphaFrom(Box<HyphaFrom>),
    /// What each machine asked said of its own quests' words
    /// ([`super::Request::Chemosense`]).
    Chemosense(Chemosensed),
    /// How each part a node sends of a session fares
    /// ([`super::Request::BulkSend`], [`super::Request::BulkFared`]).
    BulkFared(BulkFared),
    /// Where the work asked about goes.
    Placement(Placement),
    /// The program asked for, started, boxed so what it says may grow.
    Started(Box<Started>),
    /// The session asked for, forked, and present.
    Forked(Box<Forked>),
    /// The session asked for, regrown, and present.
    Regrew(Box<Regrew>),
    /// The command asked for is running on `machine`; [`super::Ran`] lines
    /// follow.
    Running {
        /// The machine it runs on.
        machine: String,
    },
    /// The steer asked for, in its session's inbox on `machine`; a wake, and
    /// a park that asks what is already so, leave no line. A talk's replies
    /// follow in its replies file on this machine, as for a session here.
    Steered {
        /// The machine the session runs on.
        machine: String,
        /// Who the node proved asked it, for a session's carry of
        /// itself: its own address, which the carried session arrives
        /// as carried by.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<String>,
        /// Whether the node carries the rest of this carry on itself,
        /// once the session has carried and ended, so the command
        /// that asked may end without leaving it half done. A node too
        /// old to say leaves the rest to the command, as before.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        carries_on: bool,
        /// Whether it carries on, with this one, every session the steer
        /// named `with`, told the same carry before it. Only a node
        /// that takes one session's order of another's carry says it;
        /// this one refuses such an order, so it says it of none.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        carries_with: bool,
        /// The surface the node proved asks it, where it laid one on its
        /// line, or on its mark where it crossed a link: a word
        /// [`super::Sprout::is_a_surface`] passes, though any text reads here.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        surface: Option<String>,
    },
    /// The held session asked for, ended on `machine`.
    Ended {
        /// The machine it ended on: the one that was asked, which is
        /// another than the one its start landed on where a carry
        /// moved its session since.
        machine: String,
        /// Its held id, as it was asked by.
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
    #[serde(deserialize_with = "super::words::word")]
    Updated(serde_json::Value),
    /// How the take of the build a machine runs went, as it kept it
    /// ([`super::Request::Stood`]). Every field it can't vouch for is null.
    Stood(Box<crate::take::stood::Stood>),
    /// What stands as the mark that keeps `machine` on the build it
    /// runs, once it was laid or lifted as asked
    /// ([`super::Request::Stays`]): why it holds, in the words a build
    /// passed on is refused by, or nothing where none stands.
    Stays {
        /// The machine whose mark it is.
        machine: String,
        /// What the mark says where it stands.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stands: Option<String>,
    },
    /// How a stop's record asked kept or dropped on a machine ended
    /// ([`super::Request::Stops`]): done, or which of the ways it wasn't.
    Stops(crate::stop_kept::Answered),
    /// How an ask of a machine's starts ended ([`super::Request::StartsOf`]):
    /// how they stand there after it, or which of the ways it wasn't answered.
    StartsOf(crate::starts_of::Answered),
    /// How the holds a machine's relayed starts began here ended
    /// ([`super::Request::RelayedEnded`]), by this node's book of starts.
    RelayedEnded(relayed_ended::Answered),
    /// How the take asked for ended, as the machine's `taken` fact says
    /// it ([`crate::take::Taken`]): its `kind`, its `path`, and `ended`
    /// as `took`, or `pointed back` or `unproved` with `why`; or
    /// `restarting`, from a machine asked of its own node to take
    /// mycelium, whose fact says the rest once it has started again.
    #[serde(deserialize_with = "super::words::word")]
    Taken(serde_json::Value),
    /// How the person's carry asked for ended: the carry's last line,
    /// naming the machine it went to and each session started there.
    #[serde(deserialize_with = "super::words::word")]
    Carried(serde_json::Value),
    /// What a say of who orchestrates, or a free, is answered: none kept.
    Orchestrated,
    /// What the session asking orchestrates, as a node that keeps none
    /// answers it: no quest it heads, and none below it.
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
        #[serde(deserialize_with = "super::words::list")]
        newest: Vec<serde_json::Value>,
        /// The machines that stop has to do with and why they may
        /// be too few, each said under two names
        /// ([`crate::starts_of::Named`]).
        #[serde(flatten)]
        named: crate::starts_of::Named,
    },
    /// The bidding the node keeps of a [`super::Request::Bid`], its person and
    /// its instant with it.
    Bidding(Box<crate::record::bidding::Bidding>),
    /// The arrangement the node keeps of a [`super::Request::Arrange`], its
    /// person and its instant with it; boxed, as the widest answer.
    Arrangement(Box<crate::record::arrangement::Arrangement>),
    /// The bearing the node keeps ([`super::Request::LayBearing`]), summed.
    Bearing(Box<Bearing>),
    /// The session whose fence was asked lowered, and the lowering
    /// the node keeps of it ([`super::Request::LowerFence`]).
    FenceLowered(Box<super::FenceLowered>),
    /// The machines named for agents to share, after the act asked.
    Rooms {
        /// Each, by name, in order.
        rooms: Vec<String>,
    },
    /// As [`Self::Rooms`], to a request by the word it is to have.
    AgentMachines(AgentMachinesNamed),
    /// Whether a maker's word was kept, and why ([`MadeKept`]).
    MadeSaid(MadeKept),
    /// Events follow, one per line.
    Watching,
    /// What moved follows, a line each time some of it does.
    Sensing,
    /// The process is counted present until it hangs up.
    Present,
    /// The join's window is said until it hangs up.
    Joined,
    /// The spawner said, registered for its session.
    Spawned,
    /// The session is tended until its tender hangs up.
    Tends,
    /// The line said typed is marked.
    Typed,
    /// The mark of the line asked of, or none where none is held.
    WasTyped(Option<marked::TypedMark>),
    /// The mark of the steer asked of, dropped as answered; none where none is held.
    WasSteered(Option<marked::SteerMark>),
    /// The mark of the start asked of, as a steer's is answered.
    WasStarted(Option<marked::SteerMark>),
    /// The steer that crossed is marked.
    SteerCrossed,
    /// That keys went to the cell is kept, and when to say it next.
    Keyed(marked::KeysKept),
    /// Asks follow, one per line, each to be answered on a line back.
    Carrying,
    /// How the lines of a link fared is noted ([`super::Request::Fared`]),
    /// an arrival asked after began no session
    /// ([`super::Request::Unbegun`]), how holds ended on another machine
    /// is kept ([`super::Request::EndedFrom`]), or a landing's lay is
    /// taken in hand ([`super::Request::BulkLanded`]).
    Noted,
    /// What became of the trees a carry left on the machine asked
    /// to let them go ([`super::Request::SettleAsked`]).
    Settled(Settled),
    /// What came of a pass ahead asked laid on the machine asked
    /// ([`super::Request::LayAheadAsked`]).
    LaidAhead(LaidAhead),
    /// The moves a node holds a line of, in the lines the command
    /// prints ([`super::Request::MovesFor`]).
    Moves(crate::moves::asked::Said),
    /// Whether a carry would land on the machine asked, as that
    /// machine says it ([`super::Request::LandsAsked`]): each thing
    /// that would refuse it, and none where it would land.
    WouldLand(WouldLand),
    /// Whether the person is at the machine that made this one, with
    /// when its file was written there and when this node heard it,
    /// or none where its maker said none ([`super::Request::HereMark`]).
    HereMark(Option<crate::facts::HereMark>),
    /// What was handed is lent from now on.
    Handed,
    /// This machine's own health, or none while it is unknown: one at
    /// first, and another each time it moves.
    Health(Option<crate::own_health::Health>),
    /// The session asked about may start now.
    Turn,
    /// When what asked may dial the machine it asked a turn at
    /// ([`super::Request::DialTurn`]).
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
    #[serde(deserialize_with = "super::words::list")]
    Sensed(Vec<serde_json::Value>),
    /// What may be sensed here by who asked
    /// ([`Senseable`](super::Senseable)): the fence its units were
    /// judged by, each source by name and, as `unmet`, what the
    /// sessions there want and are refused, where any is.
    #[serde(deserialize_with = "super::words::word")]
    Senseable(serde_json::Value),
    /// What a machine is told of the units it said its cells sense,
    /// written in its older word, which every node reads.
    #[serde(rename = "RoomSensed", alias = "MachineSensed")]
    MachineSensed {
        /// What each unit that moved holds, a line each.
        #[serde(deserialize_with = "super::words::list")]
        lines: Vec<serde_json::Value>,
        /// The count to ask after next.
        count: u64,
        /// The units this machine opens to no agents' machine.
        #[serde(default)]
        shut: Vec<String>,
    },
    /// What this machine's reader found of a recall asked for another
    /// machine ([`super::Request::Recall`]): `recalled`, `unread` and
    /// `unread_why`, as the daemon interface's answer carries them.
    #[serde(deserialize_with = "super::words::object")]
    Recalled(serde_json::Map<String, serde_json::Value>),
    /// A session's entries are being read on `machine`, and an
    /// [`super::Entered`] a line follows ([`super::Request::Entries`]).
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
