//! What a worker's session asks at the worker socket, a line each,
//! what the node answers each ask with, and what a watch hears.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::holding::Told;
use super::{carry, hyphae, lend, own, receptor_said, run, sensed, share, sprout, unlike};
use crate::group::Pattern;
use crate::node::typed_said;
use crate::wire::{Started, marked};

/// What a worker's session asks, a line each.
#[derive(Debug, Deserialize)]
pub(super) enum Asked {
    /// Its presence, as the harness writes its file: first on the
    /// connection that holds it, and again whenever it changes.
    Presence {
        /// The presence.
        #[serde(deserialize_with = "written")]
        presence: Value,
    },
    /// A message, as the harness writes its file, on the connection that
    /// holds its sender's presence.
    Send {
        /// The message.
        #[serde(deserialize_with = "written")]
        message: Value,
    },
    /// A message said as the session present in the hold the asking
    /// process runs in, as the kernel names it
    /// ([`super::Holdings::said_from_a_hold`]): the first ask of a
    /// connection, or one after a presence, so a command a session
    /// runs says a line though it holds no presence.
    SendOwn {
        /// The message, as `Send` takes one.
        #[serde(deserialize_with = "written")]
        message: Value,
    },
    /// The leases its session holds, the whole of them, as the harness
    /// writes them in its holding: on the connection that holds its
    /// presence, and again whenever they change.
    Leases {
        /// Each lease, as the mesh writes one: a list, which the node
        /// asks for itself, so that one that is none is refused in
        /// words a node from before the ask never says.
        #[serde(default, deserialize_with = "written")]
        leases: Value,
    },
    /// What of the mesh's folder this node tidies, as its store says
    /// ([`Store::tidies`]), on the connection that holds its presence.
    /// It names nothing, and one that names anything is refused: the
    /// answer is of the node's own folder, whatever an ask names.
    ///
    /// [`Store::tidies`]: crate::store::Store::tidies
    #[serde(deserialize_with = "named")]
    Tidies(serde_json::Map<String, Value>),
    /// An end of the hold `held`, on the connection that holds its
    /// presence, when the session asking runs in it.
    End {
        /// The hold to end, which the session runs in.
        held: String,
    },
    /// An end of whichever hold the asking process runs in, as the
    /// kernel names it, naming none: a fenced session isn't told its
    /// hold's id, and nothing an asker says could prove it anyway. It may
    /// be a connection's first and only ask, so a command a session runs
    /// ends the hold it runs in though it holds no presence.
    EndOwn {},
    /// The program the asker's own hold starts next ([`own::Naming`]).
    AgainOwn(own::Naming),
    /// What `AgainOwn` named for the asker's own hold, taken back
    /// ([`own::named`]), naming none, as `EndOwn` names none.
    UnnameOwn {},
    /// The asker's own hold marked parked by the node ([`own::park`]).
    ParkOwn {
        /// When its node wakes the parked hold, where nothing woke
        /// it before (`own/timed.rs`): an RFC 3339 time, acted on
        /// no sooner than an hour after the park. Left out, no time
        /// wakes it. One that can't be read is passed over and said
        /// in the node's log, and the park goes on.
        #[serde(default, deserialize_with = "crate::heard::word")]
        wakes_at: Value,
    },
    /// That hold marked as begun with no tree ([`own::stood`]).
    StoodOwn {},
    /// Who its book says started the asker's hold ([`own::started`]),
    /// naming nothing that is read: what it names is passed over.
    StartedOwn {},
    /// The lanes its book says the asker's cell sprouted from the hold
    /// it runs in ([`sprout::tell_own`]), naming nothing: what it
    /// names is kept, so one that names anything is refused.
    #[serde(deserialize_with = "named")]
    SproutedOwn(serde_json::Map<String, Value>),
    /// The record its holder keeps of the asker's hold ([`own::held`]).
    HeldOwn {},
    /// A lane sprouted below the hold the asking process runs in, as the
    /// kernel names it, on a connection of its own: its words, and at most
    /// a folder within that hold's tree. Boxed, since it names far more
    /// than any other ask.
    Sprout(Box<sprout::Sprouting>),
    /// The entries of a session the asker's session started, on a
    /// connection of its own ([`super::entries`]).
    Entries(crate::wire::Entries),
    /// That the asking process tends a session a pi host here holds,
    /// from the hold the kernel names for it, as the node's own
    /// socket takes the word ([`crate::wire::Tends`]): the first and
    /// only ask of a connection it keeps for as long as it tends.
    Tends(crate::wire::Tends),
    /// An end of a lane its cell sprouted beside ([`sprout::EndStarted`]).
    EndStarted(sprout::EndStarted),
    /// A carry of a lane its cell sprouted beside, to another machine
    /// ([`sprout::carried::CarryStarted`]).
    CarryStarted(sprout::carried::CarryStarted),
    /// A run on a worker beside this one ([`run::Running`]), kept
    /// apart since it is by far the widest of what is asked.
    Run(Box<run::Running>),
    /// The asker's own session carried to a worker beside this one, as the
    /// first and only ask of a connection of its own ([`carry::Carrying`]).
    CarryOwn(carry::Carrying),
    /// A quest made on this machine shared by its node, as the first and
    /// only ask of a connection of its own ([`share::Sharing`]).
    ShareOwn(share::Sharing),
    /// A builder borrowed of the machine this one borrows from, for the
    /// quest the asking process's session says it works on, on a
    /// connection of its own: the kernel names its hold, its presence.
    Lend(lend::Lending),
    /// A machine's starts asked stopped, resumed or listed, as the
    /// node's own socket takes the ask, on a connection of its own
    /// ([`super::starts_of`]).
    StartsOf(crate::starts_of::Asked),
    /// The hour's moves, as `mycelium timings --moves` prints them,
    /// asked of the machine that made this one, on a connection of
    /// its own ([`super::moves`]).
    Moves(crate::moves::asked::Asked),
    /// The cover: the units this machine's cells are taken to sense of
    /// outside sources, as the first and only ask of a connection of
    /// its own, answered only by a node started to say it. It names
    /// nothing, so nothing said narrows or widens what is answered.
    #[serde(deserialize_with = "named")]
    Wanted(serde_json::Map<String, Value>),
    /// What a worker's reader found of a source, on a connection of its own
    /// that more of the same may follow, taken only by a node started to
    /// ([`sensed`]).
    Found(sensed::Found),
    /// How a worker's reader stands as a source's receptor, as the first
    /// and only ask of a connection of its own, taken only by a node
    /// started to take what it found ([`receptor_said`]).
    ReceptorSays(receptor_said::Says),
    /// What the cell at an address was told of what it senses, as the first
    /// and only ask of a connection of its own, for the hold that runs it.
    Sensed(sensed::Read),
    /// As `Sensed`, held open until a record of the cell's own moves.
    SensedWithin(sensed::Read),
    /// What the node reads of itself, cells and machines, sensed as its
    /// own socket takes it ([`crate::wire::Request::Sense`]), on a
    /// connection of its own, for a process in a hold here
    /// ([`sensed::sense`]).
    Sense {
        /// Each sense, as a cell says one.
        senses: Vec<String>,
        /// The count the asker has read up to, or none for all.
        #[serde(default)]
        after: u64,
    },
    /// What may be sensed on this machine, as the node's own socket
    /// takes it ([`crate::wire::Request::Senseable`]), as the first
    /// and only ask of a connection of its own, to any asker
    /// ([`sensed::senseable`]).
    Senseable(crate::wire::Senseable),
    /// The cells of this machine alone, as `mycelium cells` draws them,
    /// for a process the node holds in a hold here, as the first and only
    /// ask of a connection of its own. It names nothing, so a read can't
    /// reach past this machine (ISXEG8, 2 December).
    #[serde(deserialize_with = "named")]
    Cells(serde_json::Map<String, Value>),
    /// The quests this node's store holds, for a process in a hold that
    /// reads the realm, as the first and only ask of a connection of its
    /// own: a page of their index, one's record, or one document of one
    /// ([`hyphae`]).
    Hyphae(hyphae::Asking),
    /// Which of this node's quests say a need's words, for a process
    /// in a hold that reads the realm, as the first and only ask of a
    /// connection of its own ([`hyphae::chemosense`]).
    Chemosense(crate::wire::Chemosense),
    /// How each session named stands here, as the node's own socket
    /// answers it ([`crate::wire::Request::Stands`]), to any asker.
    Stands(Vec<String>),
    /// The trees the asker's own session left on the machine it was
    /// carried from let go there, as the node's own socket takes it
    /// ([`crate::wire::Request::Settle`]), as the first and only ask
    /// of a connection of its own ([`super::own::settle`]).
    Settle(crate::wire::Settle),
    /// Whether the asker's own session's carry would land on the
    /// machine it names, as the node's own socket takes it
    /// ([`crate::wire::Request::Lands`]), as the first and only ask
    /// of a connection of its own ([`super::own::lands`]).
    Lands(crate::wire::Lands),
    /// A session of this machine begun again on its own conversation
    /// under a new hold, as the node's own socket takes it
    /// ([`crate::wire::Request::Regrow`]), as the first and only ask
    /// of a connection of its own, from a hold here that isn't
    /// strictly fenced ([`super::regrow`]).
    Regrow(crate::wire::Regrow),
    /// A short reading of what a daemon this node was given serves,
    /// as the first and only ask of a connection of its own
    /// ([`crate::node::glimpse`]).
    Glimpse(crate::node::glimpse::Asked),
    /// A refusal its own harness made because its machine is a
    /// worker's, by its kind's name, on the connection that holds its
    /// presence ([`unlike::Saying`]).
    Unlike(unlike::Saying),
    /// A line the person typed in the session this connection holds,
    /// on the connection that holds its presence ([`own::marks`]).
    Typed(marked::Said<marked::TypedLine>),
    /// Whether a line of a sum was said typed, to any asker.
    WasTyped(marked::Said<marked::WasTyped>),
    /// Whether the node saw the person ask a steer sent to an address
    /// the session this connection holds goes by, answered once.
    WasSteered(marked::Said<marked::WasSteered>),
    /// Whether the node began for the person the start of the
    /// session this connection holds, answered once.
    WasStarted(marked::Said<marked::WasStarted>),
    /// The messages its session hears ([`Holding::hears`]), on a
    /// connection of its own.
    ///
    /// [`Holding::hears`]: super::holding::Holding::hears
    Watch {
        /// The session, present through this process, that hears them.
        session: String,
        /// Narrows what is sent to these groups, among those it hears.
        #[serde(default)]
        groups: Option<Pattern>,
        /// The message after which the first state begins.
        #[serde(default)]
        since: Option<String>,
        /// How many of the latest messages the first state holds.
        #[serde(default)]
        recent: Option<usize>,
    },
}

/// What an ask's reading fails with where a word of it was written
/// and can't be read at all.
const PAST: &str = "a word of a worker's ask can't be read";

/// A word of an ask, as it was written. A map of the name the
/// library keeps for a word's text is that map, never the text under
/// it read again, so a session, a message's words or a list of
/// leases is never taken from text a map hid. A word that can't be
/// read at all, a number past any counted or one nested deeper than
/// is read, fails its ask's whole reading: read as a word that says
/// nothing it would be judged as one left out, and an ask is held to
/// less by a word it leaves out than by one it says.
fn written<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Value, D::Error> {
    let (word, past) = crate::heard::word_or_past(said)?;
    if past {
        return Err(serde::de::Error::custom(PAST));
    }
    Ok(word)
}

/// What an ask that may name nothing names, each word of it read as
/// [`written`] reads one: a map, so an ask that names anything is
/// told from one that names nothing by what it wrote. What is no map
/// is refused by its kind and never in its words: a refusal is
/// written wherever its asker logs an answer, and has no bound
/// where it says back what it was sent.
fn named<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<serde_json::Map<String, Value>, D::Error> {
    let kind = match written(said)? {
        Value::Object(named) => return Ok(named),
        Value::Null => "a word that says nothing",
        Value::Bool(_) => "a yes or no",
        Value::Number(_) => "a number",
        Value::String(_) => "text",
        Value::Array(_) => "a list",
    };
    Err(serde::de::Error::custom(format_args!(
        "what an ask names is a map, which {kind} isn't"
    )))
}

/// What the node answers a worker's ask with, when it is done.
#[derive(Debug, Serialize)]
pub(super) enum Said {
    /// Its presence is held.
    Present,
    /// Its presence is held, and lists groups that don't count: the
    /// first [`holding::MOST_TOLD`] of them, each with where it was
    /// listed and why, and how many `more` there are. One that lists
    /// none such is answered as before, so a client that reads
    /// `Present` alone reads what it did.
    ///
    /// [`holding::MOST_TOLD`]: super::holding::MOST_TOLD
    #[serde(rename = "Present")]
    PresentBut {
        uncounted: Vec<Told>,
        #[serde(skip_serializing_if = "Option::is_none")]
        more: Option<usize>,
    },
    /// Its message is kept, as the node wrote it.
    Sent(Value),
    /// Its leases are kept, as the node wrote its holding.
    Leased,
    /// The kinds of file this node's store tidies, so its harness
    /// needn't; none where it tidies nothing.
    Tidies { kinds: &'static [&'static str] },
    /// Its watch has begun.
    Watching,
    /// The hold it runs in is ending, as it asked: its program ends next.
    Ending,
    /// The hold it runs in, `held`, starts next with what it named.
    Named { held: String },
    /// The hold it runs in, `held`, starts next as if it named nothing.
    Unnamed { held: String },
    /// The hold it runs in is marked parked, as its program would.
    Parked,
    /// The hold it runs in is marked as begun with no tree.
    Stood,
    /// Who started the hold it runs in, as this node's book says.
    StartedOwn(Box<own::Started>),
    /// The lanes its cell sprouted from the hold it runs in, as this
    /// node's book says, those that ended left out.
    SproutedOwn { lanes: Vec<sprout::Sprouted> },
    /// The record of the hold it runs in, as its holder keeps it, and
    /// the session this node holds as that hold's own.
    HeldOwn(own::ItsHold),
    /// The lane it sprouted started: where it is held, and the address
    /// a session of it is present as where the node waited for one.
    Sprouted(sprout::Lane),
    /// Its session is told to carry its work for `quest` and end, and its
    /// node carries it on to `to`.
    Carrying { quest: String, to: String },
    /// The lane its cell sprouted beside ended: the machine and hold asked.
    Ended(sprout::Ended),
    /// The lane its cell sprouted beside is told to carry, and its
    /// machine's node carries it on: the machine and hold asked, and
    /// the machine it goes to.
    CarriedStarted(sprout::carried::Carried),
    /// The builder it borrows is being lent, as the machine it borrows
    /// from started the lend.
    Started(Started),
    /// The cells of this machine: the node's realm, and its records of
    /// the sessions here and of this machine, as the daemon interface
    /// lists them; and whether the hold that asked reads the realm
    /// whole ([`reads`]), or why it reads this machine `alone`.
    ///
    /// [`reads`]: super::reads
    Cells {
        realm: String,
        sessions: Vec<Value>,
        machines: Vec<Value>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        whole: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        alone: Option<String>,
    },
    /// A page of the index of quests: each record as the daemon
    /// interface lists it, the first by id, and how many `more` follow
    /// the last of them.
    Hyphae(hyphae::Page),
    /// One quest's record, and the document asked for of it, if one
    /// was: sent whole, or kept and why.
    Hypha(hyphae::One),
    /// Which quests say the words asked, each machine with what its
    /// node said, as the node's own socket says it.
    Chemosense(crate::wire::Chemosensed),
    /// The cover, each unit as written, and nothing of which cell wants one.
    Wanted { units: Vec<String> },
    /// How each session asked of stands here, by its id.
    Stands(BTreeMap<String, crate::wire::StandsSaid>),
    /// What became of the trees its session left on the machine it
    /// asked, as that machine said it.
    Settled(crate::wire::Settled),
    /// Each thing the machine its session's carry is bound for said
    /// would refuse that carry, and none where it would land.
    WouldLand(crate::wire::WouldLand),
    /// The session asked for, regrown, and present.
    Regrew(Box<crate::wire::Regrew>),
    /// What a glimpse read of a daemon, as it wrote it.
    Glimpsed(crate::node::glimpse::Glimpsed),
    /// The refusal its harness said is counted, under its kind's name.
    Counted { kind: &'static str },
    /// The refusal its harness said is dropped: its hold has had that
    /// kind counted `most` times this UTC day, the most one hold may.
    Uncounted { kind: &'static str, most: u64 },
    /// The receptor's record is written as its reader said it stands.
    #[serde(rename = "ReceptorSaid")]
    Receptor,
    /// The line said typed is marked.
    Typed,
    /// The mark of the line asked of, or none where none is held.
    WasTyped(Option<marked::TypedMark>),
    /// The mark of the steer asked of, dropped as it is answered, or
    /// none where none is held.
    WasSteered(Option<marked::SteerMark>),
    /// The mark of the start asked of, as a steer's is answered.
    WasStarted(Option<marked::SteerMark>),
}

/// A worker socket, as a line of the node's log names it.
const WORKER: &str = "a worker socket";

/// What `line` asks as a connection opens, a sprout's read first
/// for how it says what was typed ([`typed_said::read`]), so one
/// that says it twice is read without it and refused for nothing,
/// and the node's log told what of it that read keeps none of
/// ([`typed_said::unkept`]).
///
/// # Errors
///
/// Where the line reads as no ask, in its parser's words.
pub(super) fn opening(line: String) -> Result<Asked, serde_json::Error> {
    let (line, typed) = typed_said::read(line);
    let asked = serde_json::from_str::<Asked>(&line)?;
    if let Asked::Sprout(sprout) = &asked
        && let Some(unkept) = typed_said::unkept(typed, sprout.says_typed(), WORKER)
    {
        said!("{unkept}");
    }
    Ok(asked)
}

/// The node's answer to one ask.
pub(super) type Reply = Result<Said, String>;

/// What a watch hears, each message as the mesh's file holds it.
#[derive(Debug, Serialize)]
pub(super) enum Heard {
    /// The latest within its reach, oldest first.
    MessagesChanged { messages: Vec<Value> },
    /// One more within its reach.
    Message { message: Value },
}
