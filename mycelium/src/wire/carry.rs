//! What a link says to its node as it connects to carry that node's
//! asks: the machine it reaches and each kind of ask it carries, a
//! word a kind, read and written by one table.

use std::fmt;

use serde::de::{Error, IgnoredAny, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A kind of ask added after the first links ran, which a link says it
/// carries as it connects, since one older than it can't read one.
/// Each is said under a word of its own ([`WORDS`]), and its note
/// says what that word says. The kinds stand here as their rows do,
/// in the alphabetical order of their words, so a kind added goes
/// at its word's place and two changes that each add one touch
/// lines apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newer {
    /// Whether the link's end holds a take of mycelium that
    /// names its machine to a machine beside this one
    /// ([`crate::link::beside`]), which one older than that hold
    /// sends on whatever the machine is; a link that doesn't say is
    /// handed none.
    Beside,
    /// Whether the link's end asks such a take only of an end
    /// that says it holds one (`brakes`), which one older than
    /// that asks of any machine beside; a link that doesn't say is
    /// handed none.
    Braked,
    /// Whether the link carries a carry asked by the starter of a
    /// lane ([`super::Starter`]), which one from before it would
    /// send on as a program's, its starter unsaid; a link that
    /// doesn't say is handed none.
    CarriesStarts,
    /// Whether the link carries a chemosense asked of the machine
    /// it reaches ([`super::Chemosense`]), which one older than that
    /// can't read; a link that doesn't say is handed none.
    Chemosense,
    /// No kind of ask: whether the link's end was started with the
    /// word that the machine it reaches keeps copies of the quests
    /// shared with it, as the line that let its key in says
    /// ([`crate::link`]); a link that doesn't say was started
    /// without it. It is that link's word alone, for as long as it
    /// carries.
    Copies,
    /// Whether the link carries a node's ask for a session's
    /// entries ([`super::Request::Entries`]), which one older than that
    /// can't read; a link that doesn't say is handed none.
    Entries,
    /// Whether the link carries a session's entries asked as a
    /// session ([`super::Request::EntriesAs`]), which one older than
    /// that would hand on as the person's; a link that doesn't
    /// say is handed none.
    EntriesAs,
    /// Whether the link carries a run's input, a piece a line
    /// ([`crate::run::fed`]), which one older than that can't
    /// read; a link that doesn't say is handed no fed run.
    Feeds,
    /// Whether the link sends an ask of how a machine's take went
    /// on only to an end something held to its name before it
    /// said one, which a link from before that hold sent to any;
    /// a link that doesn't say is handed none.
    Held,
    /// Whether the link carries a quest's ask, which one older than
    /// those can't read; a link that doesn't say is handed none.
    Hypha,
    /// Whether the link carries an ask to join a window back
    /// ([`super::JoinBack`]), which one from before the ask can't
    /// read; a link that doesn't say is handed none.
    JoinsBack,
    /// No kind of ask: whether the machine the link reaches said in
    /// its hello that its end weighs an arrival that lands parked as
    /// an arrival (`carry::parked_arrival`); a link that
    /// doesn't say reaches one that reads those words as any start,
    /// so its node gives no arrival that shape. It is that link's
    /// word alone, for as long as it carries.
    LandsParked,
    /// Whether the link carries an ask that the machine it reaches
    /// lay a pass ahead of a session's carry
    /// ([`super::LayAhead`]), which one from before the ask can't
    /// read; a link that doesn't say is handed none.
    LaysAhead,
    /// No kind of ask: whether the link reads the line its node
    /// writes it as what its machine says of itself moves
    /// (`link/carried/moved.rs`), which one older than that
    /// reads as none of a node's and ends its connection on;
    /// a link that doesn't say is written none.
    MachineMoved,
    /// Whether the link carries an ask of the moves the machine it
    /// reaches holds ([`crate::moves::asked`]), which one from before
    /// the ask can't read; a link that doesn't say is handed none.
    Moves,
    /// Whether the link carries a node's ask to regrow a session
    /// of the machine it reaches ([`super::RegrowFor`]), which one
    /// older than that can't read; a link that doesn't say is
    /// handed none.
    Regrows,
    /// Whether the link carries a reopening, which one older than
    /// reopenings can't read; a link that doesn't say carries none.
    Reopening,
    /// Whether the link carries a run, which one older than that
    /// can't read; a link that doesn't say is handed none.
    Run,
    /// Whether the link carries an ask of what a machine senses, which
    /// one older than those can't read; a link that doesn't say is
    /// handed none.
    Senses,
    /// Whether the link carries a node's ask of the own sessions
    /// of the machine it reaches ([`super::SessionsOn`]), which one
    /// older than that can't read; a link that doesn't say is
    /// handed none.
    Sessions,
    /// Whether the link carries an ask that the machine it
    /// reaches let go the trees a carry left there
    /// ([`super::Settle`]), which one from before the ask can't read; a
    /// link that doesn't say is handed none.
    Settles,
    /// Whether the link carries an ask that the machine it
    /// reaches take the scratch a carry left there
    /// ([`super::SettleLanded`]), which one from before the ask can't
    /// read; a link that doesn't say is handed none.
    SettlesLanded,
    /// Whether the link carries a node's ask how sessions stand
    /// on the machine it reaches ([`super::Request::Stands`]), which
    /// one older than that can't read; a link that doesn't say
    /// is handed none.
    Stands,
    /// Whether the link reads such an ask that names the machine
    /// whose starts they are; one that doesn't say is handed none.
    StartsNamed,
    /// Whether the link carries a node's ask of a machine's starts
    /// ([`super::Request::StartsOf`]), which one older than that can't
    /// read; a link that doesn't say is handed none.
    StartsOf,
    /// Whether the link carries an ask to lay or lift the mark
    /// that keeps a machine on its build, which one older than
    /// that can't read; a link that doesn't say is handed none.
    Stays,
    /// Whether the link carries an ask of how a machine's take
    /// went, which one older than that can't read; a link that
    /// doesn't say is handed none.
    Stood,
    /// Whether the link carries a node's ask that a stop's record
    /// be kept or dropped ([`super::Request::Stops`]), which one older
    /// than that can't read; a link that doesn't say is handed
    /// none.
    Stops,
    /// Whether the link carries a take of a build, which one older
    /// than that can't read; a link that doesn't say is handed
    /// none.
    Take,
    /// Whether the link carries a node's ask whether an arrival
    /// began no session ([`super::Request::Unbegun`]), which one older
    /// than that can't read; a link that doesn't say is handed
    /// none.
    Unbegun,
    /// Whether the link carries a node's ask what sessions use on
    /// the machine it reaches; a link that doesn't say is handed none.
    Uses,
    /// Whether the link carries a node's ask whether the machine
    /// it reaches would let an arrival, before the carry tells
    /// its session anything ([`super::Response::Weighed`]), which one
    /// older than that can't read; a link that doesn't say is
    /// handed none.
    Weighs,
}

/// Each kind beside the word a link says it under, in the order it
/// writes them after its machine, which is alphabetical: a row added
/// goes at its word's place. An end from before a kind reads the
/// line by these words and by no order, so a kind keeps its word,
/// and a kind with no row here is one no link says and no node
/// reads.
const WORDS: &[(Newer, &str)] = &[
    (Newer::Beside, "beside"),
    (Newer::Braked, "braked"),
    (Newer::CarriesStarts, "carries_starts"),
    (Newer::Chemosense, "chemosense"),
    (Newer::Copies, "copies"),
    (Newer::Entries, "entries"),
    (Newer::EntriesAs, "entries_as"),
    (Newer::Feeds, "feeds"),
    (Newer::Held, "held"),
    (Newer::Hypha, "hyphae"),
    (Newer::JoinsBack, "joins_back"),
    (Newer::LandsParked, "lands_parked"),
    (Newer::LaysAhead, "lays_ahead"),
    (Newer::MachineMoved, "machine_moved"),
    (Newer::Moves, "moves"),
    (Newer::Regrows, "regrows"),
    (Newer::Reopening, "reopens"),
    (Newer::Run, "runs"),
    (Newer::Senses, "senses"),
    (Newer::Sessions, "sessions"),
    (Newer::Settles, "settles"),
    (Newer::SettlesLanded, "settles_landed"),
    (Newer::Stands, "stands"),
    (Newer::StartsNamed, "starts_named"),
    (Newer::StartsOf, "starts_of"),
    (Newer::Stays, "stays"),
    (Newer::Stood, "stood"),
    (Newer::Stops, "stops"),
    (Newer::Take, "takes"),
    (Newer::Unbegun, "unbegun"),
    (Newer::Uses, "uses"),
    (Newer::Weighs, "weighs"),
];

/// What a link says to its node as it connects
/// ([`super::Request::Carry`]): the machine it reaches and each kind
/// of ask it carries. On the socket it is an object that holds
/// `machine` and then each word of a kind with `true` or `false`, in
/// one order. A word left out is a kind not carried, and a word no
/// build knows is read past, whatever it holds. One that names no
/// machine, says a word twice, or says a kind as no `true` or
/// `false`, is refused whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carry {
    /// The machine the link reaches.
    pub machine: String,
    /// Each kind the link carries, in the order their words are
    /// written.
    carries: Vec<Newer>,
}

impl Carry {
    /// A link's word that it reaches `machine` and carries each kind
    /// among `carries`, in whatever order those come.
    #[must_use]
    pub fn of(machine: String, carries: &[Newer]) -> Self {
        let carries = Self::kinds()
            .filter(|kind| carries.contains(kind))
            .collect();
        Self { machine, carries }
    }

    /// Every kind a link may say it carries, in the order their words
    /// are written.
    pub fn kinds() -> impl Iterator<Item = Newer> {
        WORDS.iter().map(|(kind, _)| *kind)
    }

    /// Each kind the link carries, in the order their words are
    /// written.
    #[must_use]
    pub fn carries(&self) -> &[Newer] {
        &self.carries
    }

    /// Whether the link carries `kind`.
    #[must_use]
    pub fn says(&self, kind: Newer) -> bool {
        self.carries.contains(&kind)
    }
}

impl Serialize for Carry {
    fn serialize<S: Serializer>(&self, writer: S) -> Result<S::Ok, S::Error> {
        let mut said = writer.serialize_map(Some(WORDS.len() + 1))?;
        said.serialize_entry("machine", &self.machine)?;
        for &(kind, word) in WORDS {
            said.serialize_entry(word, &self.says(kind))?;
        }
        said.end()
    }
}

impl<'de> Deserialize<'de> for Carry {
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        reader.deserialize_map(AsSaid)
    }
}

/// Reads a [`Carry`] as a link said it, word by word.
struct AsSaid;

impl<'de> Visitor<'de> for AsSaid {
    type Value = Carry;

    fn expecting(&self, wanted: &mut fmt::Formatter) -> fmt::Result {
        wanted.write_str("what a link says it carries, an object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut said: A) -> Result<Carry, A::Error> {
        let mut machine = None;
        let mut kinds: Vec<(Newer, bool)> = Vec::new();
        while let Some(word) = said.next_key::<String>()? {
            if word == "machine" {
                if machine.is_some() {
                    return Err(A::Error::duplicate_field("machine"));
                }
                machine = Some(said.next_value::<String>()?);
            } else if let Some((kind, known)) = WORDS.iter().find(|(_, known)| *known == word) {
                if kinds.iter().any(|(heard, _)| heard == kind) {
                    return Err(A::Error::duplicate_field(known));
                }
                kinds.push((*kind, said.next_value::<bool>()?));
            } else {
                said.next_value::<IgnoredAny>()?;
            }
        }
        let machine = machine.ok_or_else(|| A::Error::missing_field("machine"))?;
        let carried: Vec<_> = kinds
            .into_iter()
            .filter_map(|(kind, carries)| carries.then_some(kind))
            .collect();
        Ok(Carry::of(machine, &carried))
    }
}
