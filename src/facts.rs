//! What this machine is, as its node measures it: the facts work can be
//! placed by: what can be read from the machine itself, the room its own
//! queue says it has, and what its configuration declares. A fact that
//! can't be read is unknown, never a guess.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::busy;
use crate::declared::{self, Declared};
use crate::disk::{self, Band};
use crate::own_health::{self, Health};
use crate::place;
use crate::reach;
use crate::room::{self, Room};
use crate::update;
use crate::within;

/// Whom a machine is held for, as the node deciding where work goes holds
/// it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeldFor {
    /// As it is booked, or for anyone where it isn't.
    #[default]
    AsBooked,
    /// Agents to share, as a room made for them
    /// ([`crate::made::Book::agent_rooms`]): already up and paid for by
    /// being so, so work naming none of its workers may go to it though
    /// it costs money, an agent's whoever it is booked for, the person's
    /// only where it is booked for the person.
    Agents,
}

impl HeldFor {
    /// Whether it is held as it is booked, as a machine is unless its
    /// node says otherwise.
    #[must_use]
    pub fn is_as_booked(&self) -> bool {
        *self == Self::AsBooked
    }
}

/// Whether a link has spoken of a machine since the node answering
/// began, as that node alone says it. It crosses as `true` or `false`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Heard {
    /// Not since that node began, as after its restart, or by a node too
    /// old to say: what it is can't be told.
    #[default]
    Unheard,
    /// By a link let in with it, or standing linked with it, this run, so
    /// the node holds its worker mark.
    ThisRun,
}

impl Heard {
    /// Whether a link spoke of it this run.
    #[must_use]
    pub fn is_this_run(&self) -> bool {
        *self == Self::ThisRun
    }

    /// Whether no link spoke of it this run, as a machine measured is.
    #[must_use]
    pub fn is_unheard(&self) -> bool {
        *self == Self::Unheard
    }
}

impl From<bool> for Heard {
    fn from(this_run: bool) -> Self {
        if this_run {
            Self::ThisRun
        } else {
            Self::Unheard
        }
    }
}

impl From<Heard> for bool {
    fn from(heard: Heard) -> Self {
        heard.is_this_run()
    }
}

/// The fence a machine's node starts a carried session's arrival in,
/// where a link its key proved relays it, as that node alone says it.
/// It crosses as `true` or `false`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum ArrivalFence {
    /// Strict, whatever the arrival declares, as a room whose agent
    /// fence opens something of the person's starts it, or a node too
    /// old to say.
    #[default]
    Strict,
    /// The fence the arrival declares, strict where it declares none on
    /// a machine no person works at: a machine a person works at, or a
    /// room whose agent fence opens nothing of the person's. It says
    /// what the node could do, not what it will: a relay may still be
    /// raised, as one no key proved, or of a session seen strict there.
    AsDeclared,
}

impl ArrivalFence {
    /// Whether an arrival keeps the fence it declares there.
    #[must_use]
    pub fn is_as_declared(&self) -> bool {
        *self == Self::AsDeclared
    }

    /// Whether an arrival starts strict there, as one measured does.
    #[must_use]
    pub fn is_strict(&self) -> bool {
        *self == Self::Strict
    }
}

impl From<bool> for ArrivalFence {
    fn from(as_declared: bool) -> Self {
        if as_declared {
            Self::AsDeclared
        } else {
            Self::Strict
        }
    }
}

impl From<ArrivalFence> for bool {
    fn from(fence: ArrivalFence) -> Self {
        fence.is_as_declared()
    }
}

/// Whether a person works at a machine, as its node alone says it, by
/// how it was started: nothing else a machine says tells it, not what
/// it costs, when it leaves or who lent it. It crosses as `true` or
/// `false`, and not at all where it can't be told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Option<bool>", into = "Option<bool>")]
pub enum Attended {
    /// Not told: a node too old to say, or a machine only measured.
    #[default]
    Untold,
    /// A person works there, whose link's end relays as theirs.
    ByAPerson,
    /// No person works there, as in a room: every asker is an agent.
    ByNone,
}

impl Attended {
    /// Whether it can't be told, as of a machine measured.
    #[must_use]
    pub fn is_untold(&self) -> bool {
        *self == Self::Untold
    }

    /// The word as another machine's node said it, or untold where it
    /// is neither `true` nor `false`, so that a newer node's word costs
    /// its record only this, never the whole machine, and what can't be
    /// read is never taken as either.
    ///
    /// # Errors
    ///
    /// Fails only where what was said can't be read as a value at all.
    pub fn or_untold<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        Ok(match serde_json::Value::deserialize(said)? {
            serde_json::Value::Bool(by_a_person) => by_a_person.into(),
            _ => Self::Untold,
        })
    }
}

impl From<bool> for Attended {
    fn from(by_a_person: bool) -> Self {
        if by_a_person {
            Self::ByAPerson
        } else {
            Self::ByNone
        }
    }
}

impl From<Option<bool>> for Attended {
    fn from(said: Option<bool>) -> Self {
        said.map_or(Self::Untold, Self::from)
    }
}

/// The longest name a machine is kept as having been made by, as
/// another machine's node says it.
const LONGEST_MAKER: usize = 255;

/// Which machine made one, as another machine's node said it
/// ([`Machine::made_by`]), or none where the word isn't a machine's
/// name, as a hostname is: letters, digits, dots and dashes, starting
/// with neither, and no longer than [`LONGEST_MAKER`]. So a newer
/// node's word costs its record only this, never the whole machine,
/// and what can't be read is never taken as a name. The rule is the
/// one a node's own record of its maker is read by, less its bar on
/// a dot (`may_be_machine` and `sibling_name` in
/// [`crate::share::exchange`]), kept here as a second copy: a change
/// to either wants the other read. A name only this lets through
/// buys nothing, since the word is held to the very name a node
/// read by the stricter rule.
fn maker_heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let named = |name: &str| {
        name.len() <= LONGEST_MAKER
            && name
                .bytes()
                .next()
                .is_some_and(|first| first.is_ascii_alphanumeric())
            && (name.bytes())
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
    };
    Ok(match serde_json::Value::deserialize(said)? {
        serde_json::Value::String(name) if named(&name) => Some(name),
        _ => None,
    })
}

/// The most cells a machine's facts say the talk of
/// ([`Machine::talked`]): past them a record would grow with whatever
/// another machine's node said.
pub const MOST_TALKED: usize = 256;

/// How much a machine's cells talked, as its node said it
/// ([`Machine::talked`]): each count that is a number of none or more,
/// under a name a cell's address could be in capitals, the first
/// [`MOST_TALKED`] by name. Anything else costs its record only this,
/// never the whole machine.
fn talk_heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<BTreeMap<String, f64>>, D::Error> {
    let serde_json::Value::Object(said) = serde_json::Value::deserialize(said)? else {
        return Ok(None);
    };
    let named = |name: &str| {
        crate::forage::is_address(name) && !name.bytes().any(|byte| byte.is_ascii_lowercase())
    };
    let mut talked: BTreeMap<String, f64> = said
        .into_iter()
        .filter(|(name, _)| named(name))
        .filter_map(|(name, count)| Some((name, count.as_f64()?)))
        // Minus nothing is no less than nothing, and no count either.
        .filter(|(_, count)| count.is_finite() && count.is_sign_positive())
        .collect();
    // By name, whatever order the word came in.
    while talked.len() > MOST_TALKED {
        talked.pop_last();
    }
    Ok(Some(talked).filter(|talked| !talked.is_empty()))
}

impl From<Attended> for Option<bool> {
    fn from(attended: Attended) -> Self {
        match attended {
            Attended::Untold => None,
            Attended::ByAPerson => Some(true),
            Attended::ByNone => Some(false),
        }
    }
}

/// Whether the person is at a machine, the word of [`HereMark`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Here {
    /// At it.
    Here,
    /// Away from it.
    Away,
}

/// Whether the person is at a machine or away from it, as its desktop
/// marks it in a file the machine's node is told of (`mycelium node
/// --here-mark`): the one word the file holds and when the file was
/// last written. A room has no other way to learn it, reading none
/// of its maker's files, so the node that reads the file says it
/// with its machine, and a node keeps it only of the machine that
/// made its own, with when it heard it ([`Machine::here_mark`]). It
/// is the machine's own word, as all it says of itself is, and opens
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HereMark {
    /// The word the file held.
    pub mark: Here,
    /// When the file was last written, in milliseconds since 1970.
    pub written: i64,
    /// When the node that keeps this heard it, in milliseconds since
    /// 1970 by its own clock: set by the end of the link that kept
    /// it, whatever was said, and none as a machine says its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard: Option<i64>,
}

impl HereMark {
    /// The most bytes read of the file: a word and a line's end fit
    /// in fewer, and one holding more holds neither word alone.
    const MOST: u64 = 16;

    /// How long after a file read empty it is read once more, and
    /// how lately it must have been written for that: a desktop
    /// that empties the file and then writes its word leaves it
    /// empty for a moment, and a reader that met it then would say
    /// no mark where there is one. A file left empty longer than
    /// this holds no word, and is read once.
    const EMPTY_AGAIN: std::time::Duration = std::time::Duration::from_millis(100);

    /// The mark `file` holds, with when it was last written, or none
    /// where it is no plain file, can't be read, or holds anything
    /// but `here` or `away` with or without space about it. No more
    /// than [`Self::MOST`] bytes are read, whatever the file holds.
    /// One that reads empty within [`Self::EMPTY_AGAIN`] of its
    /// writing is read once more that long after, on the thread
    /// that asked, before it is said to hold no word.
    #[must_use]
    pub fn read(file: &Path) -> Option<Self> {
        let (mut word, mut written) = Self::word(file)?;
        let lately = || {
            let since = jiff::Timestamp::now()
                .as_millisecond()
                .saturating_sub(written);
            u128::try_from(since).is_ok_and(|since| since <= Self::EMPTY_AGAIN.as_millis())
        };
        if word.trim().is_empty() && lately() {
            std::thread::sleep(Self::EMPTY_AGAIN);
            (word, written) = Self::word(file)?;
        }
        let mark = match word.trim() {
            "here" => Here::Here,
            "away" => Here::Away,
            _ => return None,
        };
        Some(Self {
            mark,
            written,
            heard: None,
        })
    }

    /// What `file` holds, [`Self::MOST`] bytes of it at the most,
    /// and when it was last written, in milliseconds since 1970:
    /// none where it can't be opened or read, or is no plain file.
    fn word(file: &Path) -> Option<(String, i64)> {
        use rustix::fs::{Mode, OFlags};
        use std::io::Read as _;
        // Opened without waiting and judged once open: a pipe laid
        // there would hold whoever opens it to read, which is the
        // node as it says its machine, and a file judged plain by
        // its path could be a pipe by the time it is opened.
        let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
        let opened = rustix::fs::open(file, flags, Mode::empty()).ok()?;
        let opened = std::fs::File::from(opened);
        let facts = opened.metadata().ok()?;
        if !facts.is_file() {
            return None;
        }
        let written = jiff::Timestamp::try_from(facts.modified().ok()?).ok()?;
        let mut word = String::new();
        opened.take(Self::MOST).read_to_string(&mut word).ok()?;
        Some((word, written.as_millisecond()))
    }
}

/// Whether the person is at a machine, as another machine's node
/// said it ([`Machine::here_mark`]), or none where the word isn't
/// one: so a newer node's word costs its record only this, never the
/// whole machine, and what can't be read is never taken as either.
fn here_mark_heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<HereMark>, D::Error> {
    let said = serde_json::Value::deserialize(said)?;
    Ok(serde_json::from_value(said).ok().flatten())
}

/// This machine, as measured when asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    /// Its name, up to its first dot.
    pub name: String,
    /// When it was measured, as an RFC 3339 time.
    pub measured_at: String,
    /// Whether it takes work.
    #[serde(deserialize_with = "state_known_here")]
    pub state: Readiness,
    /// Its operating system, as it names itself, such as "NixOS 26.11
    /// (Zokor)" or "macOS 26.1".
    pub os: Option<String>,
    /// Its kind of system, as Rust names it: `linux` or `macos`; unknown
    /// from a node too old to say.
    #[serde(default)]
    pub system: Option<String>,
    /// Its architecture, as Rust names it: `x86_64` or `aarch64`.
    pub arch: String,
    /// Its maker's name for it, such as "Dell Inc. XPS 14 DA14260", or
    /// the identifier a Mac goes by, such as "Mac14,2".
    pub model: Option<String>,
    /// What its maker calls its kind, in words, such as `MacBook Air` or
    /// `XPS 14 DA14260`, where `model` may be only an identifier; unknown
    /// from a node too old to say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_name: Option<String>,
    /// Its processor.
    pub cpu: Cpu,
    /// Its memory, in bytes.
    pub memory: Option<u64>,
    /// The size of the disk holding its account's home, in bytes.
    pub disk: Option<u64>,
    /// How much of that disk its account may still write, in bytes;
    /// unknown from a node too old to say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_free: Option<u64>,
    /// How full that disk is, as the machine's disk guard bands it, or
    /// unknown where no guard keeps one, or where another machine's node
    /// names a band this build doesn't know.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "disk::band_or_none"
    )]
    pub disk_band: Option<Band>,
    /// Its graphics and neural processors, by the driver that runs each;
    /// unknown where they can't be listed. One of a kind this build
    /// doesn't know is left out of what is read
    /// ([`accelerators_known_here`]).
    #[serde(default, deserialize_with = "accelerators_known_here")]
    pub accelerators: Option<Vec<Accelerator>>,
    /// What it runs on now, or unknown where that can't be read.
    pub power: Option<Power>,
    /// The room it has for more work, as its queue says, or unknown where
    /// nobody keeps one.
    pub room: Option<Room>,
    /// What its configuration says of it, or unknown where it says
    /// nothing.
    pub declared: Option<Declared>,
    /// Whether its node answered that it declares nothing of itself, as
    /// one whose declaration was taken away does, where `declared` is
    /// unknown: a link's end says so, apart from an end whose node didn't
    /// answer, as one restarting doesn't, so the end hearing it drops what
    /// the machine declared before at once rather than keeping it through
    /// a silence. Unset from an end too old to say, and never kept.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub declares_nothing: bool,
    /// Whether each network its configuration probes answered when its
    /// node last probed, by name; a network not in it is unknown.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reached: BTreeMap<String, bool>,
    /// The machines that tell it their sessions themselves and are in
    /// reach of it now, by name: those it links, whichever end dialled,
    /// each named a little while after its last session ended, while
    /// its link stands ([`crate::link::stubs::Linked::saying`]).
    /// Only a link's end says it, of what its store holds, and only one
    /// whose node tells no link of the sessions living through its
    /// others ([`crate::link::stubs`]), so the node that does tells it
    /// no stub of a session its own machine tells it of. None from any
    /// other end, from one too old to say, and from measuring.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
    /// The machines whose own link with it stood as it was measured,
    /// by name, with a session or none: each whose link it let in,
    /// its name held to more than its hello's word, with no drop
    /// marked since, and marked standing within the five minutes
    /// before. Only a link's end says it, of its store's marks, and
    /// only to the end that made its machine, read anew each time it
    /// measures its machine; said again between, as its `links`
    /// move, it is the last reading. It is the machine's own word of
    /// its own links, kept with its record while a link with it
    /// stands and no longer: the machine that made both may let its
    /// own link with a room named so rest, and reads nothing else of
    /// that room by it. None from any other end, from one too old to
    /// say, and from measuring.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stands: Vec<String>,
    /// How its last update to its configuration's main ended, as its
    /// updater keeps it ([`crate::update`]): the commit it runs after it,
    /// and whether it waits on a restart. Unknown where no updater keeps
    /// one, as since the machine last started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<serde_json::Value>,
    /// How the last take of a signed build it was asked ended, as its
    /// node keeps it ([`crate::take::Taken`]): the build's kind and
    /// path, and whether it took, was pointed back or stands unproved,
    /// and why. Unknown
    /// where it has taken none, or its node is too old to say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<serde_json::Value>,
    /// The revision of the build of mycelium its node runs, as that
    /// build says it of itself ([`crate::take::revision_run_by`]): the
    /// time of the commit it was made from, in whole seconds. It says
    /// which commit's time and no commit: two builds of one commit say
    /// the same, on any system. Unknown where its node runs no build
    /// of its store or one that says none, or is too old to say.
    /// Measuring leaves it unknown: only a node knows which build it
    /// is, and a link's end that measures in its place may be another
    /// program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    /// How it stands, as its own health daemon says ([`own_health`]):
    /// unknown where its node asks none, none answers, or the node is too
    /// old to say. Measuring leaves it unknown; the node and its links set
    /// it from the health they keep.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "own_health::cleaned"
    )]
    pub health: Option<Health>,
    /// The realm's kit as its node was given it: the tools each session
    /// and run it starts finds first on its path, or, where the node
    /// refused it, why, with no tools. Unknown where its node was given
    /// none, the folder it carries can no longer be listed, or the node is
    /// too old to say. Measuring leaves it unknown; the node sets it from
    /// the kit as it checked it at its start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kit: Option<Kit>,
    /// Whether the node keeping these facts reached the machine as a
    /// worker, one a provider made that may be administered by others, so
    /// all it says of itself, its costs included, is its own word. Set by
    /// that node's link, and by its booking of an agent's make while the
    /// link is down, never taken from what the machine says, nor read
    /// back from the record the node's store keeps, which a session may
    /// write ([`crate::store::Store::machines`]); measuring leaves it
    /// unset.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub worker: bool,
    /// Since when, and on whose word, it is stopped, where it reads
    /// [`Readiness::Stopped`]. Set by the node whose way in to it said
    /// so, never taken from what the machine says, since a machine that
    /// answers isn't stopped; its next link clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Stopped>,
    /// Whether a link has spoken of it since the node answering started,
    /// one that node keeps or one another machine dialled: let in with it,
    /// or standing linked with it, this run ([`crate::store::last_linked`]).
    /// Only that node's answer to `"Machines"` says it, set both ways,
    /// never taken from what the machine says nor from its record; unset
    /// from a node too old to say, which reads as never spoken of, and
    /// measuring leaves it unset. A machine a link spoke of this run is
    /// one whose worker mark the node holds, so a carry to it out of reach
    /// waits for its link to come back rather than being refused.
    #[serde(
        default,
        rename = "heard_this_run",
        skip_serializing_if = "Heard::is_unheard"
    )]
    pub heard: Heard,
    /// Whom the node deciding where work goes holds it for. Set by that
    /// node alone as it places, never taken from what the machine says;
    /// measuring leaves it [`HeldFor::AsBooked`], and a word this build
    /// doesn't know reads as that ([`held_for_known_here`]).
    #[serde(
        default,
        skip_serializing_if = "HeldFor::is_as_booked",
        deserialize_with = "held_for_known_here"
    )]
    pub held_for: HeldFor,
    /// Whether its node starts an agent's held session through the launcher
    /// the session's fence declares there, as a Mac's node now does, so a
    /// Mac saying it may take an agent's held start. A node too old to say
    /// starts one through the login shell alone, where pi on a Mac runs
    /// outside any fence, so its Mac is refused every agent's held start.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fences_held: bool,
    /// The fence its node starts a carried session's arrival in, relayed
    /// over a link its key proved: the one the arrival declares on a
    /// machine a person works at, and on a room whose agent fence opens
    /// nothing of the person's. A room that would raise it to strict
    /// doesn't say so, nor does a node too old to say, so a node
    /// carrying a session there judges its strict fence too. Measuring
    /// leaves it strict; the node says how it would start one.
    #[serde(
        default,
        rename = "arrives_as_declared",
        skip_serializing_if = "ArrivalFence::is_strict"
    )]
    pub arrival_fence: ArrivalFence,
    /// Whether a person works there, as its node says by how it was
    /// started, so a node carrying a session there can tell a machine
    /// that starts an arrival as the person's from one that starts it as
    /// an agent's. Measuring leaves it untold; the node says it, so a
    /// link's end that measures alone, as while its node restarts,
    /// says none. It says how the node was started, not what it will
    /// make of an arrival: a node a person works at still refuses a
    /// carry whose link's end it judges an agent's. A worker's is its
    /// own word, as all it says of itself is, and a record keeps the
    /// last one said after its link has gone, until a new link puts
    /// it back as ready: from then it is untold until the node says
    /// it again ([`crate::store::reached`]). A word that is neither
    /// `true` nor `false` reads as untold.
    #[serde(
        default,
        skip_serializing_if = "Attended::is_untold",
        deserialize_with = "Attended::or_untold"
    )]
    pub attended: Attended,
    /// How many sessions its node holds running, parked ones aside, each
    /// a start's whether or not it says it is a session: a fenced pi on a
    /// worker runs with no mesh, so no presence counts it. Weighed against
    /// how many it holds at most ([`crate::placement::full`]). Unknown
    /// from a node too old to say; measuring leaves it unknown, and the
    /// node and its links set it from the sessions they hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds: Option<u32>,
    /// The runs it takes for the rooms beside it ([`RunsBeside`]), as
    /// its node counts them: unknown from a node too old to say, and
    /// from one that has taken none since it started; measuring
    /// leaves it unknown, and the node sets it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "RunsBeside::heard"
    )]
    pub beside: Option<RunsBeside>,
    /// Which machine made it, as its node reads for itself from the
    /// record laid as the machine was made: unknown where that node
    /// shares nothing, keeps no such record, can't read it, or kept it
    /// on the first word of an end that said it made it, and from a
    /// node too old to say. It is the machine's own word, as all it
    /// says of itself is, and tells one thing alone: a worker that
    /// says the maker a node reads as its own is a room beside that
    /// node, which may begin an agent's lane there in the agent fence
    /// its record declares. It is no reason to believe anything else
    /// of the machine, and nothing of a person's goes by it. A record
    /// put back as ready by a new link says none until its node says
    /// the machine again ([`crate::store::reached`]), and measuring
    /// leaves it unknown. A word that is no machine's name reads as
    /// none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "maker_heard"
    )]
    pub made_by: Option<String>,
    /// How much each of its own cells that holds a subject talked
    /// lately, by the address a session is reached at, in capitals:
    /// the count its node orders a subject's fits by
    /// (`crate::node::hub`), so a node that is carried only a part
    /// of that talk, as a room is, orders the cell as its own machine
    /// does. None from measuring, which counts no talk, from a node
    /// too old to say, and where no cell of its holds a subject. Only
    /// a node says it, and a link tells it on of a cell only where it
    /// sent the other end that cell's subjects. It is the machine's
    /// own word, as all it says of itself is: it orders which cell a
    /// need is offered first and opens nothing. No more than
    /// [`MOST_TALKED`] cells are kept, the first by address; a count
    /// that is no number, or under none, and a name that is no cell's
    /// address in capitals are dropped, and a word that is no map of
    /// them reads as none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "talk_heard"
    )]
    pub talked: Option<BTreeMap<String, f64>>,
    /// Whether the person is at it or away, as its desktop marks it
    /// in the file its node is told of ([`HereMark`]). None from
    /// measuring, which reads no such file, from a node told of none
    /// or too old to say, and where the file holds no such word.
    /// Only a node says it, and an end keeps it only of the machine
    /// that made its own, over a link a key proved, with when it
    /// heard it; of any other machine the record keeps none,
    /// whatever it said. A word that is no such mark reads as none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "here_mark_heard"
    )]
    pub here_mark: Option<HereMark>,
}

/// The runs a machine takes for the rooms beside it: what a room's
/// door turned away and its room beside ran. A machine's own word of
/// itself, the names in it the rooms that asked as its links' ends
/// said them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunsBeside {
    /// How many go on it now for each room that asked, a room with
    /// none left out.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub going: BTreeMap<String, u32>,
    /// How many it has taken since its node started, each counted as
    /// it began, so those refused are left out.
    #[serde(default)]
    pub ran: u64,
}

impl RunsBeside {
    /// The most rooms another machine's word of them is kept for,
    /// more than a node of this build runs for at once.
    const MOST_ROOMS: usize = 16;

    /// The longest name a room in another machine's word is kept by.
    const LONGEST_ROOM: usize = 64;

    /// The word as another machine's node said it, bounded where it
    /// is read: a room with none going, one not named as a machine is
    /// (letters, digits, `-`, `_` and `@`) and any past
    /// [`Self::MOST_ROOMS`] are left out, and a word that doesn't read
    /// as this build's is none, so that a newer node's word costs its
    /// record only this, never the whole machine.
    ///
    /// # Errors
    ///
    /// Fails only where what was said can't be read as a value at all.
    pub fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        let said = serde_json::Value::deserialize(said)?;
        let Ok(Some(mut heard)) = serde_json::from_value::<Option<Self>>(said) else {
            return Ok(None);
        };
        let named = |room: &str| {
            !room.is_empty()
                && room.len() <= Self::LONGEST_ROOM
                && (room.bytes())
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'@'))
        };
        (heard.going).retain(|room, going| *going > 0 && named(room));
        while heard.going.len() > Self::MOST_ROOMS {
            heard.going.pop_last();
        }
        Ok(Some(heard))
    }
}

/// A realm's kit on one machine: a folder whose `bin` holds the tools
/// every machine in the realm is to have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kit {
    /// Where it is, with any link it was given through resolved as its node
    /// checked it, so a Nix profile's link names the store path it was then,
    /// which names its version: two machines with the same path have the
    /// same tools. Where it is refused, the folder as it was given.
    pub path: String,
    /// The name of each tool in its `bin`, in order as this node lists
    /// them, though a record read from another may not be. None where it
    /// is refused.
    pub tools: Vec<String>,
    /// Why its node leaves it off the path of all it starts, where it does: its path is
    /// then the folder as given, and it names no tools, so a node too old
    /// to read why still finds none in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
    /// When it was made, in seconds since 1970 began, as whoever built
    /// it laid in the file `made` at its root, and none where it says
    /// nothing of it. It is what tells a kit of older sources from a
    /// newer one whenever each was heard, and it is its builder's word:
    /// what weighs it bounds it. Heard from another node, a word that
    /// counts no such seconds is none, so a node that says it another
    /// way costs its machine's record only this.
    #[serde(
        default,
        deserialize_with = "Kit::made_heard",
        skip_serializing_if = "Option::is_none"
    )]
    pub made: Option<i64>,
}

impl Kit {
    /// The longest first line of the file `made` at a kit's root that
    /// says anything, in bytes, a count of seconds being far shorter.
    /// One byte more than this is read, so a longer line is known for
    /// one and never taken for the shorter count its start would be.
    const MADE_READ: usize = 64;

    /// When the kit at `root` says it was made: the first line of its
    /// file `made`, where that is digits alone, no longer than
    /// [`Self::MADE_READ`], counting more than no seconds, and none
    /// otherwise. Only a plain file is opened, since a pipe laid there
    /// would hold its reader until something wrote.
    fn made_at(root: &Path) -> Option<i64> {
        use std::io::Read as _;
        let file = root.join("made");
        if !std::fs::metadata(&file).ok()?.is_file() {
            return None;
        }
        let mut said = String::new();
        std::fs::File::open(file)
            .ok()?
            .take(Self::MADE_READ as u64 + 1)
            .read_to_string(&mut said)
            .ok()?;
        let line = said.split('\n').next()?;
        if line.is_empty()
            || line.len() > Self::MADE_READ
            || !line.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        line.parse().ok().filter(|made| *made > 0)
    }

    /// When a kit heard says it was made, none where what was said
    /// counts no seconds more than none.
    fn made_heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<i64>, D::Error> {
        let said = serde_json::Value::deserialize(said)?;
        Ok(said.as_i64().filter(|made| *made > 0))
    }

    /// Whether it holds the tool `name`.
    #[must_use]
    pub fn holds(&self, name: &str) -> bool {
        self.tools.iter().any(|tool| tool == name)
    }
}

/// The kit in `folder`, its tools listed from its `bin`, or unknown where
/// they can't be: a kit whose tools are unknown would meet no need for
/// one, so it is none rather than one with no tools.
#[must_use]
pub fn kit(folder: &Path) -> Option<Kit> {
    // Resolved before it is listed, so a profile switched between the two
    // can't pair one generation's path with another's tools.
    let path = std::fs::canonicalize(folder).ok()?;
    let mut tools: Vec<String> = std::fs::read_dir(path.join("bin"))
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|tool| tool.file_name().into_string().ok())
        // A start-up file's dotted names are no tools a need could name.
        .filter(|tool| !tool.starts_with('.'))
        .collect();
    tools.sort_unstable();
    Some(Kit {
        made: Kit::made_at(&path),
        path: path.display().to_string(),
        tools,
        refused: None,
    })
}

/// The system a machine measured here says it is, as Rust names it.
#[cfg(not(test))]
pub(crate) const SYSTEM: &str = std::env::consts::OS;

/// The system every machine measured in a test says it is, whatever
/// builds the tests: a Mac takes no agent's held start, so a test node
/// and its stand-ins measured on one would refuse every such start the
/// tests make. A test's Mac says its system itself.
#[cfg(test)]
pub(crate) const SYSTEM: &str = "linux";

/// Where a machine's facts are read from, beyond the machine itself.
#[derive(Debug, Clone)]
pub struct Sources {
    /// Its account's home, whose disk is the one measured.
    pub home: PathBuf,
    /// Its queue's record, if it keeps one anywhere.
    pub queue: Option<PathBuf>,
    /// A queue's record its node is told of, which another account than
    /// the node's keeps, as a room's worker does.
    pub told_queue: Option<PathBuf>,
    /// Where a queue's record another account keeps is looked for by a
    /// node told of none, as a room's door keeps one in the data home
    /// its node and its worker share; none where nothing is looked for.
    pub found_queue: Option<PathBuf>,
    /// Its disk guard's status, if it keeps one anywhere.
    pub disk_guard: Option<PathBuf>,
    /// What its configuration declares, or none where nothing it declares
    /// is to be trusted, so its facts say only what is measured.
    pub declared: Option<PathBuf>,
    /// Its node's record of which probed networks answered.
    pub reached: PathBuf,
    /// Its updater's last update's ending.
    pub updated: PathBuf,
    /// Its node's last take's ending.
    pub taken: PathBuf,
    /// Its kernel's folder of what it says, `/proc` or a stand-in, whose
    /// processor pressure over the last minute its room carries.
    pub procs: PathBuf,
    /// Its kernel's root of control groups, `/sys/fs/cgroup` or a
    /// stand-in, below which a ceiling names the groups its disk pressure
    /// is read from.
    pub cgroups: PathBuf,
    /// Whether how busy its processors are is counted from what its system
    /// says. Unlike its other facts the count moves with the work beside
    /// it, so a machine measured to stand in for another leaves it unsaid.
    /// A caller measuring the machine it runs on keeps it as
    /// [`Sources::here`] sets it: false drops the count from what the
    /// machine says, and nothing says it was dropped.
    pub busy: bool,
}

impl Sources {
    /// Where this machine's account keeps each. A machine measured in
    /// this crate's own tests looks for no record in its data home: one
    /// a door keeps on the machine building the tests would say that
    /// machine's runs for every node such a test starts, so such a test
    /// looks only where it has its thread look ([`find_at`]). A test
    /// outside the crate gives what it starts a data home of its own.
    #[must_use]
    pub fn here() -> Self {
        Self {
            home: std::env::home_dir().unwrap_or_else(std::env::temp_dir),
            queue: place::queue(),
            told_queue: None,
            found_queue: found_here(),
            disk_guard: place::disk_guard(),
            declared: Some(place::declared()),
            reached: place::reached(),
            updated: place::updated(),
            taken: crate::take::kept_in(&place::state()),
            procs: "/proc".into(),
            cgroups: "/sys/fs/cgroup".into(),
            busy: true,
        }
    }

    /// Why the queue's record this node is told of can't be read as of
    /// `now`, where one is told and can't be ([`room::told`]), one that
    /// isn't there among them: nothing
    /// where it reads or is kept by nobody. Its room says it
    /// takes none either way, so this is the node's to say on its log.
    /// Told of none, it is the fault of the one found in its place
    /// ([`Sources::kept_by_another`]), which is that it isn't there
    /// only where it went between being found and being read, as one
    /// removed then is; one renamed over never is.
    #[must_use]
    pub fn told_fault(&self, now: jiff::Timestamp) -> Option<String> {
        let told = self.kept_by_another()?;
        room::told(told, now.as_second()).err()
    }

    /// The queue's record another account keeps that says this machine's
    /// room, of the two it may have: the one its node is told of, there
    /// or not, and told of none the one found where it looks for one
    /// ([`Sources::found_queue`]), once anything of that name is there.
    /// A link, a folder or a record gone stale is something there, so
    /// one found that says nothing still speaks ahead of its own
    /// login's: a door that stopped never reads as an idle room. So is
    /// one that can't be looked for, as behind a fault of its folder's.
    /// Nothing is there where the name isn't, or sits below a plain
    /// file.
    fn kept_by_another(&self) -> Option<&Path> {
        self.told_queue.as_deref().or_else(|| self.found())
    }

    /// The queue's record found where this looks for one
    /// ([`Sources::found_queue`]) that speaks for this machine's room:
    /// none where its node is told of one, which wins, or where nothing
    /// of that name is there.
    #[must_use]
    pub fn found(&self) -> Option<&Path> {
        if self.told_queue.is_some() {
            return None;
        }
        let found = self.found_queue.as_deref()?;
        let absent = std::fs::symlink_metadata(found).is_err_and(|error| {
            matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            )
        });
        (!absent).then_some(found)
    }

    /// Nothing beyond the machine itself: no queue, guard, declaration,
    /// reached networks or update, and no disk. A machine measured
    /// from them still says its own processors, memory and power, but
    /// not how busy those processors are or how much of a disk is free,
    /// since a test's machine judged by either would turn on whatever
    /// else its builder runs: two measured a moment apart from the
    /// root's disk differed by the bytes written between them.
    #[cfg(test)]
    pub(crate) fn nowhere() -> Self {
        Self {
            home: "/nowhere".into(),
            queue: None,
            told_queue: None,
            found_queue: None,
            disk_guard: None,
            declared: None,
            reached: "/nowhere".into(),
            updated: "/nowhere".into(),
            taken: "/nowhere".into(),
            procs: "/nowhere/proc".into(),
            cgroups: "/nowhere/cgroup".into(),
            busy: false,
        }
    }

    /// What `declared` declares, and otherwise nothing beyond the machine
    /// itself, as [`Sources::nowhere`] says.
    #[cfg(test)]
    pub(crate) fn declaring(declared: PathBuf) -> Self {
        Self {
            declared: Some(declared),
            ..Self::nowhere()
        }
    }
}

/// Whether a machine takes work. A node answering for itself is ready,
/// and so is another machine while a link carries what it says; a state
/// for a machine taken back comes later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Readiness {
    /// It takes work.
    Ready,
    /// No link reaches it now, so what it says is as of when one last did.
    Unreachable,
    /// Its way in said it is stopped, on purpose, as a cloud machine
    /// someone stopped is: no link reaches it, as for one out of reach,
    /// but nothing is wrong, so it is never read as lost. Its machine's
    /// [`Machine::stopped`] says since when and what said so.
    Stopped,
}

/// How many states, and other words a machine says, unknown to this
/// build are said in the log within [`UNKNOWN_STATES_SAID_FOR`]
/// ([`passed_over`]), so another machine's words can't fill it.
const UNKNOWN_STATES_SAID: usize = 8;

/// How long a state said is not said again by a process that reads
/// it over and over: an hour from the first it said, so one that runs
/// for weeks beside a build ahead says so in each hour's log, and
/// words another machine made up to be said spend one hour's lines,
/// not the run's. A program run anew says it at each run, and a node
/// reads a row it keeps once, as the row changes.
const UNKNOWN_STATES_SAID_FOR: std::time::Duration = std::time::Duration::from_secs(3600);

/// How many ways a thing is said that this build doesn't read are
/// told in the log within [`UNKNOWN_STATES_SAID_FOR`] ([`unread`]):
/// as many as the ways there are, ten of a queue's record and six
/// heard from another node (`room`'s `lacks_unread`), so each has its
/// line whatever others were told first. A way is this build's own
/// word for a shape and never the words unread, so nothing a session
/// writes makes a seventeenth.
const UNREAD_WAYS_SAID: usize = room::LACKS_UNREAD_WAYS;

/// The states unknown to this build that it said of late.
#[derive(Debug)]
struct UnknownStates {
    /// Each said since `since`, as shown.
    said: Vec<String>,
    /// When the first of them was said.
    since: Option<std::time::Instant>,
    /// How many are said before the rest wait for the hour to turn.
    most: usize,
}

impl UnknownStates {
    /// None said yet, and `most` to be said in an hour.
    const fn new(most: usize) -> Self {
        Self {
            said: Vec::new(),
            since: None,
            most,
        }
    }

    /// Whether `shown` is to be said at `now`: it wasn't within
    /// [`UNKNOWN_STATES_SAID_FOR`] of the first said, and fewer than
    /// the list's most others were.
    fn says(&mut self, shown: &str, now: std::time::Instant) -> bool {
        let lapsed = |since| now.duration_since(since) >= UNKNOWN_STATES_SAID_FOR;
        if self.since.is_none_or(lapsed) {
            self.said.clear();
            self.since = Some(now);
        }
        let says = self.said.len() < self.most && !self.said.iter().any(|one| one == shown);
        if says {
            self.said.push(shown.to_owned());
        }
        says
    }
}

/// A list of what was said of late, as a process keeps it.
#[cfg(not(test))]
type SaidOfLate = std::sync::Mutex<UnknownStates>;

/// As a process's, kept by a test's thread for itself, as it keeps
/// its lines, so no test spends what another counts on.
#[cfg(test)]
type SaidOfLate = std::thread::LocalKey<std::cell::RefCell<UnknownStates>>;

/// Whether the log is to be told now of `shown`, by `list`
/// ([`UnknownStates::says`]).
#[cfg(not(test))]
fn says_by(list: &'static SaidOfLate, shown: &str) -> bool {
    list.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .says(shown, std::time::Instant::now())
}

/// As a process's, of this thread's own list.
#[cfg(test)]
fn says_by(list: &'static SaidOfLate, shown: &str) -> bool {
    list.with_borrow_mut(|said| said.says(shown, std::time::Instant::now()))
}

/// A list of what was said of late, none yet and `$most` to be said
/// in an hour: a process's one, or each test thread's own.
macro_rules! said_of_late {
    ($name:ident, $most:expr) => {
        #[cfg(not(test))]
        static $name: SaidOfLate = std::sync::Mutex::new(UnknownStates::new($most));
        #[cfg(test)]
        thread_local! {
            static $name: std::cell::RefCell<UnknownStates> =
                const { std::cell::RefCell::new(UnknownStates::new($most)) };
        }
    };
}

/// Whether the log is to be told now of a state `shown` so, or of
/// another word a machine says that this build doesn't know.
fn says_unknown(shown: &str) -> bool {
    said_of_late!(UNKNOWN, UNKNOWN_STATES_SAID);
    says_by(&UNKNOWN, shown)
}

/// Whether the log is to be told now of a thing said in a way this
/// build doesn't read, `shown` so. It has a list of its own, and so
/// its own lines an hour, [`UNREAD_WAYS_SAID`] of them: what goes
/// unread is a session's to write, as its queue's record is, and one
/// that cycled its ways would otherwise spend the lines a machine's
/// unknown state is told by ([`says_unknown`]), which is how a node
/// behind a build is seen.
fn says_unread(shown: &str) -> bool {
    said_of_late!(UNREAD, UNREAD_WAYS_SAID);
    says_by(&UNREAD, shown)
}

/// A state this build doesn't know, as the log shows it. A word is
/// another machine's, set between this node's own: its first 32
/// characters between backticks, each that is no letter, digit, dash
/// or underscore as `?`, so it can neither close the quote nor begin
/// a line. Anything else is named by its shape.
pub(crate) fn shown(state: &serde_json::Value) -> String {
    match state {
        serde_json::Value::String(word) => {
            let plain = |one: char| one.is_ascii_alphanumeric() || matches!(one, '-' | '_');
            let word: String = (word.chars().take(32))
                .map(|one| if plain(one) { one } else { '?' })
                .collect();
            format!("`{word}`")
        }
        serde_json::Value::Null => "nothing".to_owned(),
        serde_json::Value::Bool(_) => "a yes or no".to_owned(),
        serde_json::Value::Number(_) => "a number".to_owned(),
        serde_json::Value::Array(_) => "a list".to_owned(),
        serde_json::Value::Object(_) => "a map".to_owned(),
    }
}

/// The state a machine says, where this build knows it. One it
/// doesn't, a word or any other shape a later build may say, reads as
/// out of reach: no work goes there, and what reads a machine out of
/// reach as lost, as `health` does, reads this one so until the
/// program is a build that knows the state. That is the nearest a
/// reader can act on, and far nearer than no machine at all. The log
/// is told ([`passed_over`]). Only a machine that says no state is
/// refused.
///
/// A node and the program beside it differ by days on every machine,
/// since a take moves the node and a switch moves the program. Read
/// strictly, one machine in a state the older of the two didn't know
/// cost it every machine in the answer: on 7 December a program older
/// than `stopped` read none once one read so, and run asks were placed
/// blind for 55 minutes.
///
/// Over a link the state read here is set aside, since the end that
/// hears a machine says itself that it is ready, so the line then
/// tells only that the two builds differ.
fn state_known_here<'de, D>(from: D) -> Result<Readiness, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let state = serde_json::Value::deserialize(from)?;
    Ok(Readiness::deserialize(&state).unwrap_or_else(|_| {
        passed_over("a machine's state", &state, "reads as out of reach");
        Readiness::Unreachable
    }))
}

/// Tells the log that `what` was said in a way this build doesn't
/// read, and so `reads` as it says: `how` names the way and never the
/// words, which are a session's to write. Once for each way of each
/// thing in an hour, and each way there is has its line
/// ([`says_unread`], [`UNREAD_WAYS_SAID`]).
pub(crate) fn unread(what: &str, how: &str, reads: &str) {
    if says_unread(&format!("{what} {how}")) {
        said!("{what} {how}, which this build doesn't read, {reads}");
    }
}

/// Tells the log that `what` was said as `word`, which this build
/// doesn't know, and so `reads` as it says: once for each word of
/// each thing, of the eight an hour has ([`says_unknown`],
/// [`shown`]). The line names no machine, since what reads one field
/// can't see whose it is.
pub(crate) fn passed_over(what: &str, word: &serde_json::Value, reads: &str) {
    let shown = shown(word);
    if says_unknown(&format!("{what} {shown}")) {
        said!("{what} was said as {shown}, which this build doesn't know and {reads}");
    }
}

/// Whom a machine is held for, where this build knows the word. One
/// it doesn't, or any other shape, reads as held as it is booked, as
/// a machine is whose node says nothing of it, where read strictly it
/// cost a reader the machine and every other in the answer
/// ([`state_known_here`]). The log is told ([`passed_over`]).
fn held_for_known_here<'de, D>(from: D) -> Result<HeldFor, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let held = serde_json::Value::deserialize(from)?;
    Ok(HeldFor::deserialize(&held).unwrap_or_else(|_| {
        let reads = "reads as held as it is booked";
        passed_over("whom a machine is held for", &held, reads);
        HeldFor::AsBooked
    }))
}

/// A machine's accelerators as it says them, those of a kind this
/// build knows. One of a kind it doesn't is left out, since no work
/// asks for a kind this build can't name, where read strictly it cost
/// a reader the machine and every other in the answer
/// ([`state_known_here`]). The log is told ([`passed_over`]). One that
/// names no driver is refused as it was, whatever its kind.
fn accelerators_known_here<'de, D>(from: D) -> Result<Option<Vec<Accelerator>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    struct Said {
        kind: serde_json::Value,
        driver: String,
    }
    let said = Option::<Vec<Said>>::deserialize(from)?;
    let known = |Said { kind, driver }| {
        let known = AcceleratorKind::deserialize(&kind).ok();
        if known.is_none() {
            passed_over("an accelerator's kind", &kind, "is left out");
        }
        known.map(|kind| Accelerator { kind, driver })
    };
    Ok(said.map(|said| said.into_iter().filter_map(known).collect()))
}

/// Since when, and on whose word, a machine reads [`Readiness::Stopped`]:
/// its provider's, said by the way in to it, or, in what a node
/// answers of a machine out of reach, that machine's own that it holds
/// the node's off for a while ([`Stopped::holds_off`]), or the node's
/// own that it let the machine's link rest ([`Stopped::rests`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stopped {
    /// When it was first said stopped, in whole seconds since the epoch,
    /// kept while each later word says so again.
    pub since: i64,
    /// When its way in last said so, in whole seconds since the epoch, so
    /// a node reads it stopped only where its own way in said so since
    /// it began, not on a record left from before; one that doesn't say
    /// reads as said at the epoch, before any began. It lies in the record
    /// it vouches for, as the link marks lie beside the claims, where a
    /// session of this machine could write it too, so it keeps out a
    /// stale record, not a session set on faking a stop.
    #[serde(default)]
    pub said: i64,
    /// What its way in said, as its provider's own words, or the words
    /// the machine refused the node's hello by where it holds it off.
    pub by: String,
}

impl Stopped {
    /// Whether this is a machine that holds the node's own off for a
    /// while, by the words that end such a refusal
    /// ([`crate::link::membership::HOLD_OFF`]), not one its provider
    /// says is stopped: it runs still, and comes back by itself.
    #[must_use]
    pub fn holds_off(&self) -> bool {
        self.by.ends_with(crate::link::membership::HOLD_OFF)
    }

    /// Whether this is a machine whose link the node that answers let
    /// rest, by the words that end what it is said stopped by
    /// ([`crate::link::at_rest::SAID`]): nothing was on it, it runs
    /// still, and the node dials it again before anything is asked
    /// of it.
    #[must_use]
    pub fn rests(&self) -> bool {
        self.by.ends_with(crate::link::at_rest::SAID)
    }

    /// Whether the machine runs still, though it reads stopped: it
    /// holds the node's own off for a while, or the node let its
    /// link rest.
    #[must_use]
    pub fn runs_still(&self) -> bool {
        self.holds_off() || self.rests()
    }
}

/// A machine's processor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cpu {
    /// Its name, such as "Intel(R) Core(TM) Ultra X7 358H".
    pub model: Option<String>,
    /// How many it runs at once: the machine's, not what this process may
    /// use.
    pub cores: Option<u32>,
    /// The share of the last few seconds its cores spent busy, 0 to 1, as
    /// [`busy`](crate::busy) counts it; unknown from a node too old to say,
    /// a system that doesn't count it, or before a stretch has passed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy: Option<f64>,
}

/// This boot's id, where the system mints one at each boot: the id the
/// harness writes in a session's owner, so the two agree on which parks
/// this boot made. None where the system names no boot, or hasn't said.
#[must_use]
pub fn boot_id() -> Option<String> {
    said_boot(&here::boot()?)
}

/// A boot's id as the system said it, its line's end let go; none where
/// nothing is left.
fn said_boot(said: &str) -> Option<String> {
    let id = said.trim();
    (!id.is_empty()).then(|| id.to_owned())
}

/// The count processor use is measured from, kept between measures.
static SAMPLER: std::sync::Mutex<Option<busy::Sampler>> = std::sync::Mutex::new(None);

/// How busy this machine's processors were over the last stretch, where
/// its system counts it.
fn busy_now() -> Option<f64> {
    let ticks = here::ticks()?;
    // A measure that panicked holding the count left it whole, since a
    // take writes it at once, so its count is still good to read on.
    let mut sampler = SAMPLER
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    sampler
        .get_or_insert_with(busy::Sampler::default)
        .take(std::time::Instant::now(), ticks)
}

/// How busy the machine measured from `sources` is, as `count` says, where
/// they say it is counted.
fn busy_of(sources: &Sources, count: impl FnOnce() -> Option<f64>) -> Option<f64> {
    if sources.busy { count() } else { None }
}

/// A graphics or neural processor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accelerator {
    /// Which kind.
    pub kind: AcceleratorKind,
    /// The driver that runs it, such as `xe` or `intel_vpu`.
    pub driver: String,
}

/// What a machine runs on, as it was measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Power {
    /// Whether it runs on its battery, with nothing plugged in.
    pub on_battery: bool,
    /// How full its battery is, in percent, or unknown where it has none.
    pub charge: Option<u8>,
}

/// The kinds of accelerator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AcceleratorKind {
    /// A graphics processor.
    Gpu,
    /// A neural processor.
    Npu,
}

/// Measures this machine, named `name`, as `realm` hears it: what it
/// declares of other realms is left out.
#[must_use]
pub fn measure_in(name: &str, realm: &str, sources: &Sources) -> Machine {
    let mut machine = measure(name, sources);
    machine.declared = machine.declared.map(|said| said.in_realm(realm));
    machine
}

/// This machine's room as of `now`: its queue's where a harness keeps one
/// here, and its kernel's own, [`room::felt`], where no queue's record is
/// written at all, so a machine no harness runs on, as a room made in the
/// cloud, still says the memory it has free and the pressure it is under
/// for work to be placed by. A record gone stale or of another shape says
/// no room, as before, since a harness that stopped keeping its queue
/// is a fault no kernel's reading should hide; and a machine within
/// another never feels its own, since its kernel doesn't see its host's
/// work, so it has its host's word or none. Nor has a machine whose
/// kernel can't say all of its pressure and memory free, as a Mac's.
/// A record that can't be looked for, as behind a fault of its folder's,
/// is taken as written and so says no room. The record lives in the
/// runtime folder, which a restart empties, so a harness that never came
/// back from one reads as none kept: its kernel's room is said until a
/// declaration says a harness keeps a queue there.
///
/// Where its node is told of a record another account keeps
/// ([`Sources::told_queue`]), or told of none finds one in its data
/// home ([`Sources::found_queue`]), that is the queue whose room is read
/// and its own login's is left unread for it, kept, stale or not there, so
/// neither a stale one nor one that can't be looked for says no room
/// any longer. The told record is a session's word rather than the
/// node's own: it says only what its queue would start now, the heavy
/// runs it has in hand, which nothing places or eases by (a run's
/// need of cores reads them; no start does), and what a session
/// started there would lack, which keeps starts, carries and eased
/// sessions off that machine alone ([`Room::lacks`]), the one run it
/// lent the room whole to, which keeps eased sessions alone off it
/// ([`Room::lent`]), and nothing
/// where nobody keeps it or it can't be read
/// ([`Sources::told_fault`]),
/// while the memory free, the pressure and the limits it is past stay
/// its kernel's, so no session's file makes a room look empty or full to
/// what places work or eases a machine. A machine within another, and
/// one whose kernel can't say its room, say no room once told, their
/// own login's record unread as any told node's is: a node is told of
/// a record only where its kernel says the rest, as a room's does.
/// Whose work is queued is still read from its own login's record.
fn room_of(declared: Option<&Declared>, sources: &Sources, now: jiff::Timestamp) -> Option<Room> {
    let told = sources.kept_by_another();
    let record = sources
        .queue
        .as_deref()
        .filter(|_| told.is_none())
        .filter(|queue| queue.try_exists().unwrap_or(true));
    if let Some(queue) = record {
        // The queue says the last ten seconds' pressure; the last minute's
        // is the kernel's own, which no queue's record carries.
        return room::read(queue, now.as_second()).map(|room| Room {
            cpu_minute: room::cpu_minute(&sources.procs),
            memory_full_minute: room::memory_full_minute(&sources.procs),
            io_full_minute: io_full_minute(declared, sources),
            ..room
        });
    }
    if declared.is_some_and(|declared| declared.within.is_some()) {
        return None;
    }
    let read = told.map(|told| (told, room::told(told, now.as_second())));
    let lacks_unsaid = (read.as_ref()).and_then(|(told, read)| room::lacks_unsaid(told, read));
    let said = read.and_then(|(_, read)| read.ok().flatten());
    room::felt(&sources.procs, &now.to_string()).map(|felt| match said {
        Some(said) => Room {
            io_full_minute: io_full_minute(declared, sources),
            takes: said.takes,
            in_hand: said.in_hand,
            lent: said.lent,
            store_main_age: said.store_main_age,
            lacks: said.lacks,
            ..felt
        },
        None => Room {
            io_full_minute: io_full_minute(declared, sources),
            lacks_unsaid,
            ..felt
        },
    })
}

/// The share of the last minute in which its disks held all its work at
/// once, read from the groups its ceiling names where it names any, since
/// machine-wide a task held back by a cap of its own counts, and from the
/// machine's otherwise. Where a group it names says no minute, the
/// machine's is read beside the rest, said on the node's log as one
/// saying none or one that isn't a path below the root of control groups,
/// so a misspelt group holds the machine to the stricter minute rather
/// than turning its disk ceiling off; where the machine says none either,
/// the line says the part holds nothing. One that wasn't a name, read as
/// naming none, was said as written where the ceiling was read, so it
/// isn't said again here, though where the part holds nothing that is
/// said. Each line names the file that declared the ceiling, and none is
/// said of a ceiling with no disk part, to which its groups don't matter.
fn io_full_minute(declared: Option<&Declared>, sources: &Sources) -> Option<f64> {
    let groups = declared
        .and_then(|declared| declared.kept_lively.as_ref())
        .filter(|lively| lively.io_full.is_some())
        .map_or(&[][..], |lively| &lively.io_full_from[..]);
    if groups.is_empty() {
        return room::io_full_minute(&sources.procs);
    }
    let minutes = room::io_full_minutes_of(&sources.cgroups, groups);
    if minutes.iter().all(Option::is_some) {
        return minutes.into_iter().flatten().reduce(f64::max);
    }
    let (outside, unread): (Vec<&String>, Vec<&String>) = groups
        .iter()
        .zip(&minutes)
        .filter_map(|(group, minute)| minute.is_none().then_some(group))
        .filter(|group| !group.is_empty())
        .partition(|group| !room::is_below_the_root(Path::new(group)));
    let worst = minutes.into_iter().flatten().reduce(f64::max);
    let machine = room::io_full_minute(&sources.procs);
    let then = match (worst, machine) {
        (None, None) => "and the machine says none either, so disk pressure holds nothing",
        (Some(_), None) => "and the machine says none, so the rest are read without them",
        (_, Some(_)) => "so the machine's disks are read beside the rest",
    };
    let file = sources
        .declared
        .as_deref()
        .map_or_else(String::new, |file| file.display().to_string());
    if !outside.is_empty() {
        said!(
            "{file}: {}, of the groups a ceiling reads its disks from, aren't paths \
             below the root of control groups, {then}",
            declared::quoted(&format!("{outside:?}"))
        );
    }
    if !unread.is_empty() {
        said!(
            "{file}: {}, of the groups a ceiling reads its disks from, say no \
             minute, {then}",
            declared::quoted(&format!("{unread:?}"))
        );
    }
    if outside.is_empty() && unread.is_empty() && worst.is_none() && machine.is_none() {
        said!(
            "{file}: none of the groups a ceiling reads its disks from is a name, \
             {then}"
        );
    }
    worst.into_iter().chain(machine).reduce(f64::max)
}

/// Measures this machine, named `name`, reading the rest from `sources`.
#[must_use]
pub fn measure(name: &str, sources: &Sources) -> Machine {
    let read = here::read();
    let now = jiff::Timestamp::now();
    let declared = sources.declared.as_deref().and_then(declared::read);
    // A machine given a share of its host lists the host's processors, so
    // what it declares it is given comes first.
    let cpu = Cpu {
        cores: declared
            .as_ref()
            .and_then(|declared| declared.cores)
            .or(read.cpu.cores),
        busy: busy_of(sources, busy_now),
        ..read.cpu
    };
    let room = room_of(declared.as_ref(), sources, now);
    // A machine within another has its host's power and room while its
    // host's word stands, since it reads neither of its own truly.
    let host = declared
        .as_ref()
        .and_then(|declared| declared.within.as_ref())
        .and_then(|within| within::told(&within.file, now));
    // The runs in hand stay its host's to say, whose queue has them:
    // said by both, whatever sums them would count them twice. Who
    // borrowed the host and how old its store is stay the host's too,
    // as does what a session on the host would lack: one started within
    // is fed by the machine within, so what it would lack there is what
    // this machine's own queue says, where its own login keeps one.
    let (power, room) = match host {
        Some(host) => (
            host.power,
            host.room.map(|hosts| Room {
                in_hand: None,
                lent: None,
                store_main_age: None,
                lacks: room.as_ref().and_then(|own| own.lacks.clone()),
                lacks_unsaid: room.as_ref().and_then(|own| own.lacks_unsaid.clone()),
                ..hosts
            }),
        ),
        None => (read.power, room),
    };
    let disk = disk_of(&sources.home);
    Machine {
        name: name.to_owned(),
        measured_at: now.to_string(),
        state: Readiness::Ready,
        os: read.os,
        system: Some(SYSTEM.to_owned()),
        arch: std::env::consts::ARCH.to_owned(),
        model: read.model,
        model_name: read.model_name,
        cpu,
        memory: read.memory,
        disk: disk.map(|(size, _)| size),
        disk_free: disk.map(|(_, free)| free),
        disk_band: sources
            .disk_guard
            .as_deref()
            .and_then(|status| disk::band(status, &sources.home, now.as_second())),
        accelerators: read.accelerators,
        power,
        room,
        declared,
        // Only a link's end says it, of its node's answer.
        declares_nothing: false,
        reached: reach::read(&sources.reached, now.as_second()),
        // Only a link's end says it, of what its store holds.
        links: Vec::new(),
        // Only a link's end says it, of its store's marks.
        stands: Vec::new(),
        updated: update::last(&sources.updated),
        taken: crate::take::last(&sources.taken),
        // Only a node says it, of the build it runs.
        revision: None,
        health: None,
        kit: None,
        worker: false,
        // Only the node whose way in said so says it.
        stopped: None,
        // Only a node's answer for its links says it.
        heard: Heard::Unheard,
        held_for: HeldFor::AsBooked,
        fences_held: FENCES_HELD,
        // Only a node says it, of how it would start one.
        arrival_fence: ArrivalFence::Strict,
        // Only a node says it, of how it was started.
        attended: Attended::Untold,
        holds: None,
        // Only a node says it, of the runs it took.
        beside: None,
        // Only a node says it, of the record it reads for itself.
        made_by: None,
        talked: None,
        // Only a node says it, of the file it is told of.
        here_mark: None,
    }
}

/// Whether this build's node starts an agent's held session through the
/// launcher its fence declares: on a Mac, where pi lifts its own fence for
/// want of Landlock, so a held start needs the launcher round it. A Linux
/// node leaves it to pi's own fence, as it always has. A node is given it
/// to do and says what it was given, so what it says and what it does are
/// one value.
pub const FENCES_HELD: bool = cfg!(target_os = "macos");

/// What this machine runs on now, read alone and as [`measure`] reads it:
/// a machine within another has its host's power while its host's word
/// stands. Not cheap: a laptop's battery is read from its embedded
/// controller, and each read blocks until it answers, so the node reads it
/// once a minute, never as each session changes.
#[must_use]
pub fn power(sources: &Sources) -> Option<Power> {
    let host = sources
        .declared
        .as_deref()
        .and_then(declared::read)
        .and_then(|declared| declared.within)
        .and_then(|within| within::told(&within.file, jiff::Timestamp::now()));
    match host {
        Some(host) => host.power,
        None => here::power(),
    }
}

/// What the system's own files or tools say, before the parts every
/// system reads alike.
struct Read {
    os: Option<String>,
    model: Option<String>,
    model_name: Option<String>,
    cpu: Cpu,
    memory: Option<u64>,
    accelerators: Option<Vec<Accelerator>>,
    power: Option<Power>,
}

/// The size of the disk holding `home` and how much of it is free to its
/// account, which leaves out what only root may write.
fn disk_of(home: &Path) -> Option<(u64, u64)> {
    let stat = rustix::fs::statvfs(home).ok()?;
    Some((
        stat.f_blocks.checked_mul(stat.f_frsize)?,
        stat.f_bavail.checked_mul(stat.f_frsize)?,
    ))
}

#[cfg(target_os = "linux")]
mod here {
    //! Linux says what it is in /etc, /proc and /sys.

    use std::fs;
    use std::io;
    use std::sync::OnceLock;

    use super::{Accelerator, AcceleratorKind, Cpu, Power, Read, linux};

    const SUPPLIES: &str = "/sys/class/power_supply";

    /// Each reading of the files that say what a boot fixes, for the
    /// test that holds them to one.
    #[cfg(test)]
    static FIXED_READS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    pub(super) fn read() -> Read {
        let (cpu_model, cores) = cpu();
        let (model, model_name) = names();
        Read {
            os: fs::read_to_string("/etc/os-release")
                .ok()
                .and_then(|text| linux::os(&text)),
            model,
            model_name,
            cpu: Cpu {
                model: cpu_model,
                cores,
                busy: None,
            },
            memory: fs::read_to_string("/proc/meminfo")
                .ok()
                .and_then(|text| linux::memory(&text)),
            accelerators: Some(
                drivers("/sys/class/drm", "card", AcceleratorKind::Gpu)
                    .chain(drivers("/sys/class/accel", "accel", AcceleratorKind::Npu))
                    .collect(),
            ),
            power: power(),
        }
    }

    /// The cpu's model and how many cores it runs at once, as
    /// /proc/cpuinfo says them. A boot fixes both, and the file has the
    /// kernel say each core afresh, which is dear where there are many
    /// and a node measures at every ask. So they are kept from the first
    /// time the file is read, as the Mac's side keeps what its programs
    /// say, and it is read again only while it hasn't been. A core taken
    /// off or put on while this runs isn't seen until it starts again.
    fn cpu() -> (Option<String>, Option<u32>) {
        static SAID: OnceLock<(Option<String>, Option<u32>)> = OnceLock::new();
        if let Some(said) = SAID.get() {
            return said.clone();
        }
        #[cfg(test)]
        FIXED_READS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") else {
            return (None, None);
        };
        let said = SAID.get_or_init(|| (linux::cpu_model(&cpuinfo), linux::cores(&cpuinfo)));
        said.clone()
    }

    /// What this machine's maker calls it, with the maker's name and
    /// without, as its firmware's table says. A boot fixes them too, so
    /// they are kept as [`cpu`] keeps: from the first time both files
    /// answer, or are found not to be there.
    fn names() -> (Option<String>, Option<String>) {
        static SAID: OnceLock<(Option<String>, Option<String>)> = OnceLock::new();
        if let Some(said) = SAID.get() {
            return said.clone();
        }
        #[cfg(test)]
        FIXED_READS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let vendor = held("/sys/class/dmi/id/sys_vendor");
        let product = held("/sys/class/dmi/id/product_name");
        let named = |vendor: Option<&str>, product: Option<&str>| {
            (linux::model(vendor, product), linux::model(None, product))
        };
        match (vendor, product) {
            (Ok(vendor), Ok(product)) => {
                let said = SAID.get_or_init(|| named(vendor.as_deref(), product.as_deref()));
                said.clone()
            }
            (vendor, product) => named(
                vendor.ok().flatten().as_deref(),
                product.ok().flatten().as_deref(),
            ),
        }
    }

    /// What the file at `path` holds: none where no such file is, and
    /// an error where it is there and can't be read now.
    fn held(path: &str) -> io::Result<Option<String>> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// What it runs on now, as its power supplies say.
    pub(super) fn power() -> Option<Power> {
        supplies().and_then(|supplies| linux::power(&supplies))
    }

    /// What the kernel has counted of its cores' time.
    pub(super) fn ticks() -> Option<crate::busy::Ticks> {
        crate::busy::linux(&fs::read_to_string("/proc/stat").ok()?)
    }

    /// This boot's id, as procfs says it.
    pub(super) fn boot() -> Option<String> {
        fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()
    }

    /// Each power supply the kernel lists, or none where it can't list
    /// them.
    fn supplies() -> Option<Vec<linux::Supply>> {
        let said = |entry: &fs::DirEntry, file: &str| {
            fs::read_to_string(entry.path().join(file))
                .map(|text| text.trim().to_owned())
                .unwrap_or_default()
        };
        Some(
            fs::read_dir(SUPPLIES)
                .ok()?
                .filter_map(Result::ok)
                .map(|entry| linux::Supply {
                    kind: said(&entry, "type"),
                    scope: said(&entry, "scope"),
                    online: said(&entry, "online") == "1",
                    capacity: said(&entry, "capacity").parse().ok(),
                })
                .collect(),
        )
    }

    /// The driver of each device in `class` named `prefix` and a number:
    /// `card0`, not its outputs, `card0-eDP-1`.
    fn drivers(
        class: &str,
        prefix: &str,
        kind: AcceleratorKind,
    ) -> impl Iterator<Item = Accelerator> {
        let mut found: Vec<_> = fs::read_dir(class)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|entry| {
                entry.file_name().to_str().is_some_and(|name| {
                    name.strip_prefix(prefix)
                        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                })
            })
            .filter_map(|entry| {
                let driver = fs::read_link(entry.path().join("device/driver")).ok()?;
                Some(Accelerator {
                    kind,
                    driver: driver.file_name()?.to_str()?.to_owned(),
                })
            })
            .collect();
        found.sort_by(|a, b| a.driver.cmp(&b.driver));
        found.into_iter()
    }

    #[cfg(test)]
    mod tests {
        use std::sync::atomic::Ordering;

        use super::{FIXED_READS, read};

        // The files that say them are dear to read where a machine has
        // many cores, and a node measures at every ask.
        #[test]
        fn what_a_boot_fixes_is_read_once_and_said_the_same_after() {
            let first = read();
            assert!(first.cpu.cores.is_some(), "this system says its cores");
            let reads = FIXED_READS.load(Ordering::Relaxed);
            for _ in 0..3 {
                let again = read();
                assert_eq!(again.cpu.model, first.cpu.model);
                assert_eq!(again.cpu.cores, first.cpu.cores);
                assert_eq!(again.model, first.model);
                assert_eq!(again.model_name, first.model_name);
            }
            let after = FIXED_READS.load(Ordering::Relaxed);
            assert_eq!(after, reads, "none of them read again");
        }
    }
}

#[cfg(target_os = "macos")]
mod here {
    //! macOS says what it is through `sysctl` and `sw_vers`.

    use std::io::Read as _;
    use std::process::{Command, Stdio};
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};

    use super::{Cpu, Power, Read, macos};

    /// How long a program asked what this Mac is has to answer. A node
    /// measures on the thread that serves it, so one that hangs, as one
    /// did for 35 minutes under a load of 168 on 2026-11-21, stops the
    /// node answering anything.
    const SAID_WITHIN: Duration = Duration::from_secs(3);

    /// What Apple calls this Mac's kind, as `system_profiler` says it.
    /// It is kept once said, since it never changes and the asking takes a
    /// good part of a second, and asked again only while it hasn't been.
    fn model_name() -> Option<String> {
        static NAME: OnceLock<String> = OnceLock::new();
        said_once(
            &NAME,
            "/usr/sbin/system_profiler",
            &["-json", "SPHardwareDataType"],
        )
        .and_then(|said| macos::model_name(&said))
    }

    /// What `program` says, asked with `args`, kept in `kept` from the
    /// first time it answers, for what doesn't change while the node runs.
    fn said_once(kept: &OnceLock<String>, program: &'static str, args: &[&str]) -> Option<String> {
        if let Some(said) = kept.get() {
            return Some(said.clone());
        }
        let answer = said_lately(program, args)?;
        Some(kept.get_or_init(|| answer).clone())
    }

    /// What `program` says, asked with `args`, as [`said`] asks it, but
    /// without asking where what was heard of that asking last still
    /// stands ([`macos::Asked`]): its answer for [`macos::SAID_FOR`],
    /// so measurings that follow close run it once; or nothing, where
    /// it failed, for [`macos::ASKED_AGAIN_AFTER`], so a loaded Mac
    /// waits out its deadline once in that while rather than at every
    /// measuring.
    fn said_lately(program: &str, args: &[&str]) -> Option<String> {
        static ASKED: Mutex<macos::Asked> = Mutex::new(macos::Asked::new());
        let asking = format!("{program} {}", args.join(" "));
        let known = ASKED.lock().map_or(macos::Known::Unasked, |asked| {
            asked.known(&asking, Instant::now())
        });
        if let macos::Known::Said(answer) = known {
            return answer;
        }
        let answer = said(program, args);
        if let Ok(mut asked) = ASKED.lock() {
            asked.heard(&asking, Instant::now(), answer.as_deref());
        }
        answer
    }

    /// How long a program that ended is given to finish saying what it
    /// said, however near its deadline it ended.
    const SAID_AFTER_ENDING: Duration = Duration::from_millis(200);

    /// What `program` says, asked with `args`, or nothing where it fails
    /// or hasn't answered within [`SAID_WITHIN`], when it is killed. What
    /// it says is read beside the wait, so a long answer never fills the
    /// pipe and stalls it; a reader still held open by something it
    /// started is left to end with that, as a killed program is left to
    /// be reaped beside, since one stuck in the kernel can't end at once.
    /// Where no thread can be started beside, nothing is said.
    fn said(program: &str, args: &[&str]) -> Option<String> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut stdout = child.stdout.take()?;
        let (read, reading) = std::sync::mpsc::channel();
        // Its output is waited on no longer than the program, since a
        // program it left behind may hold it open after it ends.
        let reader = std::thread::Builder::new().spawn(move || {
            let mut out = Vec::new();
            let _ = read.send(stdout.read_to_end(&mut out).map(|_| out));
        });
        if reader.is_err() {
            let _ = child.kill();
            reap(child);
            return None;
        }
        let deadline = Instant::now() + SAID_WITHIN;
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Ok(None) => {
                    let _ = child.kill();
                    reap(child);
                    return None;
                }
                Ok(Some(_)) | Err(_) => return None,
            }
        }
        let left = deadline.saturating_duration_since(Instant::now());
        let out = reading
            .recv_timeout(left.max(SAID_AFTER_ENDING))
            .ok()?
            .ok()?;
        String::from_utf8(out).ok()
    }

    /// Waits beside for the killed `child` to end, so the node's thread
    /// never waits on it and it leaves no zombie. Where no thread can be
    /// started it is let go unreaped, which costs a zombie, not the node.
    fn reap(mut child: std::process::Child) {
        let reaping = std::thread::Builder::new().spawn(move || child.wait());
        if let Err(error) = reaping {
            said!("a killed probe couldn't be reaped beside: {error}");
        }
    }

    /// What it runs on, as `pmset` said within [`macos::SAID_FOR`].
    pub(super) fn power() -> Option<Power> {
        said_lately("/usr/bin/pmset", &["-g", "batt"]).and_then(|said| macos::power(&said))
    }

    /// What the Mach host has counted of its cores' time.
    pub(super) fn ticks() -> Option<crate::busy::Ticks> {
        mach::cores().map(|cores| crate::busy::mac(&cores))
    }

    /// This boot's id, `kern.bootsessionuuid`, which macOS mints at each
    /// boot as Linux mints its own. `kern.boottime` beside it is no id: it
    /// follows the clock, so a park made this boot would read as an earlier
    /// boot's once NTP moved it.
    pub(super) fn boot() -> Option<String> {
        static BOOT: OnceLock<String> = OnceLock::new();
        said_once(&BOOT, "/usr/sbin/sysctl", &["-n", "kern.bootsessionuuid"])
    }

    mod mach {
        //! The Mach host's count of each core's time. A Mac says it
        //! nowhere else: no file holds it, and `top` or `iostat` would
        //! have to watch for a second each time asked.

        use std::ffi::c_int;
        use std::ptr;

        use crate::busy::{self, MachCore};

        /// `PROCESSOR_CPU_LOAD_INFO`: each core's ticks by state.
        const CPU_LOAD_INFO: c_int = 2;
        /// `KERN_SUCCESS`.
        const SUCCEEDED: c_int = 0;

        #[expect(
            unsafe_code,
            reason = "the Mach calls a core's ticks are said through, which no crate here binds"
        )]
        unsafe extern "C" {
            static mach_task_self_: u32;
            fn mach_host_self() -> u32;
            fn mach_port_deallocate(task: u32, name: u32) -> c_int;
            fn host_processor_info(
                host: u32,
                flavor: c_int,
                processors: *mut u32,
                info: *mut *mut c_int,
                words: *mut u32,
            ) -> c_int;
            fn vm_deallocate(task: u32, address: usize, size: usize) -> c_int;
        }

        /// Each core's ticks, or none where the host won't say. The host
        /// port it asks through is given back, and so is the array the
        /// kernel lent the answer in, so asking every few seconds keeps
        /// nothing.
        #[expect(
            unsafe_code,
            reason = "Mach says a core's ticks only through these calls, and no crate here binds them"
        )]
        pub(in super::super) fn cores() -> Option<Vec<MachCore>> {
            // SAFETY: a process's own task port, set before main runs.
            let task = unsafe { mach_task_self_ };
            // SAFETY: takes no arguments; the right it hands back is given
            // back below.
            let host = unsafe { mach_host_self() };
            let mut processors: u32 = 0;
            let mut info: *mut c_int = ptr::null_mut();
            let mut words: u32 = 0;
            // SAFETY: each out pointer is to a live local of the type the
            // call writes.
            let said = unsafe {
                host_processor_info(
                    host,
                    CPU_LOAD_INFO,
                    &raw mut processors,
                    &raw mut info,
                    &raw mut words,
                )
            };
            // SAFETY: gives back the send right mach_host_self made. A
            // failure leaves one right more, which nothing can mend.
            unsafe { mach_port_deallocate(task, host) };
            if said != SUCCEEDED || info.is_null() {
                return None;
            }
            // Widened, never narrowed, on a Mac's 64 bits, so nothing from
            // here returns before the array is given back.
            let (words, processors) = (words as usize, processors as usize);
            // SAFETY: on success the kernel lent `words` ints at `info`,
            // read here before they are given back.
            let counts = unsafe { std::slice::from_raw_parts(info.cast::<u32>(), words) };
            let cores = busy::mach_cores(counts, processors);
            // SAFETY: gives back the whole array lent above, once, after
            // its last read.
            unsafe { vm_deallocate(task, info.addr(), words * size_of::<c_int>()) };
            Some(cores)
        }

        #[cfg(test)]
        mod tests {
            #[test]
            fn the_mach_host_counts_every_core_it_has() {
                let cores = super::cores().expect("the host says its cores' ticks");
                let had = std::thread::available_parallelism().expect("a core count");
                // At least as many as this process may use, since a process
                // held to fewer cores than the host has still sees them all.
                assert!(cores.len() >= had.get(), "a count for each core");
                assert!(
                    cores.iter().any(|&[user, system, idle, nice]| {
                        u64::from(user) + u64::from(system) + u64::from(idle) + u64::from(nice) > 0
                    }),
                    "a running host has counted some time: {cores:?}"
                );
            }
        }
    }

    pub(super) fn read() -> Read {
        // Neither changes while the node runs, so each is asked until it
        // answers once, and only `pmset` is asked again after that.
        static SYSCTL: OnceLock<String> = OnceLock::new();
        static VERSION: OnceLock<String> = OnceLock::new();
        let sysctl = said_once(
            &SYSCTL,
            "/usr/sbin/sysctl",
            &[
                "hw.model",
                "machdep.cpu.brand_string",
                "hw.ncpu",
                "hw.memsize",
            ],
        )
        .unwrap_or_default();
        let value = |key| macos::sysctl(&sysctl, key);
        Read {
            os: said_once(&VERSION, "/usr/bin/sw_vers", &["-productVersion"])
                .map(|version| format!("macOS {}", version.trim())),
            model: value("hw.model"),
            model_name: model_name(),
            cpu: Cpu {
                model: value("machdep.cpu.brand_string"),
                cores: value("hw.ncpu").and_then(|n| n.parse().ok()),
                busy: None,
            },
            memory: value("hw.memsize").and_then(|n| n.parse().ok()),
            // A Mac's graphics and neural engines can't be listed without
            // a binding this crate doesn't have.
            accelerators: None,
            power: power(),
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod here {
    //! Elsewhere, only what Rust itself knows.

    use super::{Cpu, Power, Read};

    /// Nothing says what it runs on.
    pub(super) fn power() -> Option<Power> {
        None
    }

    /// Nothing counts its cores' time.
    pub(super) fn ticks() -> Option<crate::busy::Ticks> {
        None
    }

    /// Nothing names a boot.
    pub(super) const fn boot() -> Option<String> {
        None
    }

    pub(super) fn read() -> Read {
        Read {
            os: None,
            model: None,
            model_name: None,
            cpu: Cpu {
                model: None,
                cores: None,
                busy: None,
            },
            memory: None,
            accelerators: None,
            power: power(),
        }
    }
}

/// Reading what Linux's files say.
#[cfg_attr(
    not(any(target_os = "linux", test)),
    expect(dead_code, reason = "read on Linux only, tested everywhere")
)]
mod linux {
    /// The system's name from os-release: its pretty name, else its name
    /// and version.
    pub(super) fn os(release: &str) -> Option<String> {
        let field = |key: &str| {
            release.lines().find_map(|line| {
                let value = line.strip_prefix(key)?.strip_prefix('=')?;
                let value = value.trim().trim_matches('"').trim();
                (!value.is_empty()).then(|| value.to_owned())
            })
        };
        field("PRETTY_NAME").or_else(|| {
            let name = field("NAME")?;
            Some(match field("VERSION") {
                Some(version) => format!("{name} {version}"),
                None => name,
            })
        })
    }

    /// The maker and product, as the firmware names them.
    pub(super) fn model(vendor: Option<&str>, product: Option<&str>) -> Option<String> {
        let words: Vec<&str> = [vendor, product]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .collect();
        (!words.is_empty()).then(|| words.join(" "))
    }

    /// The first processor's model name.
    pub(super) fn cpu_model(cpuinfo: &str) -> Option<String> {
        cpuinfo.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            (key.trim() == "model name").then(|| value.trim().to_owned())
        })
    }

    /// How many processors the machine runs at once.
    pub(super) fn cores(cpuinfo: &str) -> Option<u32> {
        let count = cpuinfo
            .lines()
            .filter(|line| {
                line.split_once(':')
                    .is_some_and(|(key, _)| key.trim() == "processor")
            })
            .count();
        u32::try_from(count).ok().filter(|&n| n > 0)
    }

    /// The machine's memory from meminfo, which counts in KiB.
    pub(super) fn memory(meminfo: &str) -> Option<u64> {
        meminfo.lines().find_map(|line| {
            let kib = line.strip_prefix("MemTotal:")?.trim().strip_suffix("kB")?;
            kib.trim().parse::<u64>().ok()?.checked_mul(1024)
        })
    }

    /// A power supply, as the kernel says it in its folder's files.
    pub(super) struct Supply {
        /// `Mains`, `USB`, `Battery` and the like.
        pub(super) kind: String,
        /// `Device` for a peripheral's own, such as a mouse's battery.
        pub(super) scope: String,
        /// Whether it supplies power now.
        pub(super) online: bool,
        /// A battery's charge, in percent.
        pub(super) capacity: Option<u8>,
    }

    /// What the machine runs on: its battery when it has one and nothing
    /// else supplies it, its batteries' charge being their mean.
    /// Peripherals' batteries are none of its own.
    pub(super) fn power(supplies: &[Supply]) -> Option<super::Power> {
        let own = |supply: &&Supply| supply.scope != "Device";
        let batteries: Vec<&Supply> = supplies
            .iter()
            .filter(own)
            .filter(|supply| supply.kind == "Battery")
            .collect();
        let plugged = supplies
            .iter()
            .filter(own)
            .any(|supply| supply.kind != "Battery" && supply.online);
        let charges: Vec<u32> = batteries
            .iter()
            .filter_map(|battery| battery.capacity.map(u32::from))
            .collect();
        let count = u32::try_from(charges.len()).ok()?;
        Some(super::Power {
            on_battery: !batteries.is_empty() && !plugged,
            charge: charges
                .iter()
                .sum::<u32>()
                .checked_div(count)
                .and_then(|mean| u8::try_from(mean).ok()),
        })
    }
}

/// Reading what macOS's tools say.
#[cfg_attr(
    not(any(target_os = "macos", test)),
    expect(dead_code, reason = "read on macOS only, tested everywhere")
)]
mod macos {
    use std::collections::BTreeMap;
    use std::time::{Duration, Instant};

    /// How long a program that failed to answer is left unasked.
    pub(super) const ASKED_AGAIN_AFTER: Duration = Duration::from_secs(600);

    /// How long what a program answered is taken as what it would
    /// answer again. A node measures at each minute of its own clock,
    /// so a clock that passes many of those in this while, as a test's
    /// does, runs the program once in it rather than once a minute.
    pub(super) const SAID_FOR: Duration = Duration::from_secs(5);

    /// What is known of what an asking says, without asking it.
    #[derive(Debug, PartialEq, Eq)]
    pub(super) enum Known {
        /// Nothing that still stands: it is to be asked.
        Unasked,
        /// What was heard of it last, lately enough that it isn't to
        /// be asked: its answer for [`SAID_FOR`], or nothing, where it
        /// failed, for [`ASKED_AGAIN_AFTER`].
        Said(Option<String>),
    }

    /// What was heard last of each asking of the programs that say
    /// what this Mac is. An asking is named by one line, which its
    /// caller makes of the program's path and the words it is asked
    /// with, so a program asked two things is kept twice.
    pub(super) struct Asked {
        /// When each was last heard of, and what it said then.
        last: BTreeMap<String, (Instant, Option<String>)>,
    }

    impl Asked {
        /// Nothing heard yet.
        pub(super) const fn new() -> Self {
            Self {
                last: BTreeMap::new(),
            }
        }

        /// What is known at `now` of what `asking` says, without
        /// asking it.
        pub(super) fn known(&self, asking: &str, now: Instant) -> Known {
            let Some((heard, said)) = self.last.get(asking) else {
                return Known::Unasked;
            };
            let stands_for = if said.is_some() {
                SAID_FOR
            } else {
                ASKED_AGAIN_AFTER
            };
            if now.saturating_duration_since(*heard) < stands_for {
                Known::Said(said.clone())
            } else {
                Known::Unasked
            }
        }

        /// Takes in what was heard of `asking` at `now`: `answer`, or
        /// nothing where it failed. It takes the place of whatever
        /// was heard of that asking before.
        pub(super) fn heard(&mut self, asking: &str, now: Instant, answer: Option<&str>) {
            self.last
                .insert(asking.to_owned(), (now, answer.map(str::to_owned)));
        }
    }

    /// The value `sysctl` gave for `key`, from lines of `key: value`.
    pub(super) fn sysctl(said: &str, key: &str) -> Option<String> {
        said.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            let value = value.trim();
            (name.trim() == key && !value.is_empty()).then(|| value.to_owned())
        })
    }

    /// What Apple calls the Mac's kind, such as `MacBook Air`, from what
    /// `system_profiler -json SPHardwareDataType` says.
    pub(super) fn model_name(said: &str) -> Option<String> {
        let said: serde_json::Value = serde_json::from_str(said).ok()?;
        let name = said["SPHardwareDataType"][0]["machine_name"]
            .as_str()?
            .trim();
        (!name.is_empty()).then(|| name.to_owned())
    }

    /// What the machine runs on, as `pmset -g batt` says it: what it
    /// draws from first, then a line for its battery, if it has one.
    pub(super) fn power(said: &str) -> Option<super::Power> {
        let mut lines = said.lines();
        let drawing = lines.next()?.strip_prefix("Now drawing from ")?;
        let charge = lines.find_map(|line| {
            let (_, after) = line.split_once("-InternalBattery")?;
            let (_, percent) = after.split_once('\t')?;
            percent.split_once('%')?.0.trim().parse().ok()
        });
        Some(super::Power {
            on_battery: drawing.contains("'Battery Power'"),
            charge,
        })
    }
}

/// Has every [`Sources::here`] made on this thread look for the
/// queue's record another account keeps at `found`, as a node's data
/// home would hold it, for as long as what it answers is kept. The
/// crate's own tests otherwise look for none, since the data home they
/// run in is whoever builds them's.
#[cfg(test)]
#[must_use = "the thread looks there only while this is kept"]
pub(crate) fn find_at(found: PathBuf) -> Looking {
    FOUND_AT.set(Some(found));
    Looking
}

/// A test's thread looking for a record found where the test said
/// ([`find_at`]), until this is dropped: a thread that runs a test
/// after it looks for none again.
#[cfg(test)]
pub(crate) struct Looking;

#[cfg(test)]
impl Drop for Looking {
    fn drop(&mut self) {
        FOUND_AT.set(None);
    }
}

#[cfg(test)]
thread_local! {
    /// Where a test has this thread look for a record found.
    static FOUND_AT: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// Where [`Sources::here`] looks for a record found: in the data home
/// ([`place::found_queue`]).
#[cfg(not(test))]
fn found_here() -> Option<PathBuf> {
    place::found_queue()
}

/// Where [`Sources::here`] looks for a record found in the crate's own
/// tests: only where one had its thread look ([`find_at`]), since the
/// data home they run in is whoever builds them's.
#[cfg(test)]
fn found_here() -> Option<PathBuf> {
    FOUND_AT.with_borrow(Clone::clone)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The owner's seat, 10 December 2026 (eb50ded9): a desktop that
    // empties the file and then writes its word leaves it empty for
    // a moment, and a node that read it then said no mark, which a
    // room reads as «here».
    #[test]
    fn a_mark_met_empty_as_it_is_written_is_read_once_more() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("here-or-away");
        std::fs::write(&file, "").expect("the desktop empties its file");
        let writes = std::thread::spawn({
            let file = file.clone();
            move || {
                std::thread::sleep(std::time::Duration::from_millis(20));
                std::fs::write(&file, "away\n").expect("and writes its word");
            }
        });
        let read = HereMark::read(&file);
        writes.join().expect("the desktop's write ends");
        assert_eq!(
            read.map(|mark| mark.mark),
            Some(Here::Away),
            "the word written a moment after the file was met empty"
        );
    }

    // A pipe laid where the mark is read would hold whoever opens
    // it to read, which is the node as it says its machine: it is
    // no plain file, so it is no mark and nobody waits on it.
    #[test]
    fn a_pipe_laid_where_the_mark_is_read_is_no_mark_and_holds_nobody() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("here-or-away");
        let made = std::process::Command::new("mkfifo")
            .arg(&file)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe is laid at {}", file.display());
        assert!(
            HereMark::read(&file).is_none(),
            "a pipe holds no word, and the read of it comes back"
        );
    }

    #[test]
    fn a_boot_is_named_by_what_its_system_said_less_its_line_end() {
        assert_eq!(
            said_boot("0B5E4C1A-55F2-4B7E-9C2D-3A1F6E8D7B40\n").as_deref(),
            Some("0B5E4C1A-55F2-4B7E-9C2D-3A1F6E8D7B40"),
            "sysctl's line and procfs's each end in a newline the id lacks"
        );
        assert_eq!(said_boot(" \n"), None, "a blank answer names no boot");
    }

    #[test]
    fn this_machine_names_its_boot_where_its_system_mints_one() {
        // Both systems the node is built for mint an id at each boot, so
        // the link's test of parks from an earlier boot holds on each.
        if cfg!(any(target_os = "linux", target_os = "macos")) {
            assert!(boot_id().is_some(), "this boot is named");
        }
    }

    // Our hunt for a test that chose between two rooms by chance (10
    // December 2026): each room was measured from nowhere, which read
    // the free disk of the root of whatever ran the test, and a byte
    // written between the two measures left one a hair roomier. A
    // machine measured from nowhere says no disk and no room of its
    // builder's, so two measured a moment apart differ by neither.
    #[test]
    fn a_machine_measured_from_nowhere_says_no_disk_or_room_of_its_builder() {
        let machine = measure("kestrel", &Sources::nowhere());
        assert_eq!(
            (machine.disk, machine.disk_free, machine.disk_band),
            (None, None, None),
            "no disk of the machine that runs the test"
        );
        assert_eq!(machine.room, None, "and no room, its free memory with it");
    }

    #[test]
    fn each_state_reads_back_as_it_was_said() {
        let said = |state: serde_json::Value| {
            let mut machine =
                serde_json::to_value(measure("kestrel", &Sources::nowhere())).expect("it writes");
            machine["state"] = state;
            serde_json::from_value::<Machine>(machine).map(|machine| machine.state)
        };
        for (word, state) in [
            ("ready", Readiness::Ready),
            ("unreachable", Readiness::Unreachable),
            ("stopped", Readiness::Stopped),
        ] {
            assert_eq!(
                serde_json::to_value(state).expect("it writes"),
                word,
                "as it is said"
            );
            assert_eq!(said(word.into()).ok(), Some(state), "as `{word}` reads");
        }
    }

    // A node and the program beside it differ by days on every machine:
    // a take moves the node and a switch moves the program. On 7
    // December a program older than `stopped` read no machine at all
    // once one read so, and run asks were placed blind for 55 minutes.
    #[test]
    fn a_state_this_build_does_not_know_reads_as_out_of_reach_and_the_rest_read() {
        let said = |name: &str, state: &str| {
            let mut machine =
                serde_json::to_value(measure(name, &Sources::nowhere())).expect("it writes");
            machine["state"] = state.into();
            machine
        };
        let answer = serde_json::json!([
            said("kestrel", "ready"),
            said("osprey", "resting"),
            said("tern", "resting"),
        ]);
        let read = serde_json::from_value::<Vec<Machine>>(answer)
            .map(|read| read.iter().map(|one| one.state).collect::<Vec<_>>())
            .map_err(|refused| refused.to_string());
        assert_eq!(
            read,
            Ok(vec![
                Readiness::Ready,
                Readiness::Unreachable,
                Readiness::Unreachable,
            ]),
            "each machine reads, one in a state unknown here as out of reach"
        );
        let told: Vec<String> = (crate::lines::said().into_iter())
            .filter(|line| line.contains("`resting`"))
            .collect();
        assert_eq!(
            told,
            [
                "a machine's state was said as `resting`, which this build doesn't know and \
                 reads as out of reach"
            ],
            "and said, once a word however many machines read so"
        );
    }

    /// A machine as it measures itself, named `name`, its state said
    /// as `state`.
    fn in_state(name: &str, state: serde_json::Value) -> serde_json::Value {
        let mut machine =
            serde_json::to_value(measure(name, &Sources::nowhere())).expect("it writes");
        machine["state"] = state;
        machine
    }

    /// Each line said on this thread that holds `words`.
    fn lines_with(words: &str) -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.contains(words))
            .collect()
    }

    #[test]
    fn a_machine_that_says_no_state_is_refused() {
        let mut machine = in_state("kestrel", "ready".into());
        (machine.as_object_mut().expect("a map")).remove("state");
        assert!(
            serde_json::from_value::<Machine>(machine).is_err(),
            "a machine says its state, whatever else it leaves unsaid"
        );
    }

    // The read that failed on 7 December: a program's, of the answer
    // its node gives when asked for the realm's machines.
    #[test]
    fn a_programs_read_of_its_nodes_machines_passes_a_state_unknown_here() {
        let line = serde_json::json!({"Ok": {"Machines": [
            in_state("kestrel", "ready".into()),
            in_state("osprey", "dozing".into()),
        ]}})
        .to_string();
        let states: Vec<Readiness> = match serde_json::from_str(&line) {
            Ok(crate::wire::Answer::Ok(crate::wire::Response::Machines(machines))) => {
                machines.iter().map(|one| one.state).collect()
            }
            other => panic!("the answer reads as no machines: {other:?}"),
        };
        assert_eq!(states, [Readiness::Ready, Readiness::Unreachable]);
    }

    // The word is another machine's, so the log takes a bounded part.
    #[test]
    fn a_long_state_unknown_here_is_shown_cut_to_its_first_characters() {
        let shown = "w".repeat(31) + "x";
        let read =
            serde_json::from_value::<Machine>(in_state("kestrel", (shown.clone() + "yz").into()));
        assert_eq!(
            read.map(|machine| machine.state).ok(),
            Some(Readiness::Unreachable)
        );
        let told = lines_with(&shown);
        assert_eq!(told.len(), 1, "said once: {told:?}");
        assert!(!told[0].contains("xy"), "32 characters are shown: {told:?}");
    }

    // A later build may say a state that carries more than a word, and
    // read strictly that costs a reader every machine in the answer,
    // as an unknown word did.
    #[test]
    fn a_state_that_is_no_word_reads_as_out_of_reach_as_well() {
        for (state, shown) in [
            (serde_json::json!(1), "a number"),
            (serde_json::Value::Null, "nothing"),
            (serde_json::json!(true), "a yes or no"),
            (serde_json::json!(["resting"]), "a list"),
            (serde_json::json!({"resting": {"until": 5}}), "a map"),
        ] {
            let read = serde_json::from_value::<Machine>(in_state("kestrel", state))
                .map(|machine| machine.state)
                .map_err(|refused| refused.to_string());
            assert_eq!(read, Ok(Readiness::Unreachable), "said as {shown}");
            let told = lines_with(&format!("state was said as {shown},"));
            assert_eq!(told.len(), 1, "and said in the log as {shown}: {told:?}");
        }
    }

    // What is shown is another machine's word between this node's own:
    // a backtick in it would close the quote, and a line end begin a
    // line that reads as the node's.
    #[test]
    fn a_state_unknown_here_is_shown_with_only_plain_characters() {
        let read = serde_json::from_value::<Machine>(in_state(
            "kestrel",
            "re_st-1`ing now\n\u{e9}".into(),
        ));
        assert_eq!(
            read.map(|machine| machine.state).ok(),
            Some(Readiness::Unreachable)
        );
        let told = lines_with("re_st-1");
        assert_eq!(told.len(), 1, "said once: {told:?}");
        assert!(
            told[0].contains("as `re_st-1?ing?now??`, "),
            "a plain letter, digit, dash or underscore is shown, any other as `?`: {told:?}"
        );
    }

    #[test]
    fn states_unknown_here_are_said_once_each_eight_an_hour_and_again_the_next() {
        let mut said = UnknownStates::new(UNKNOWN_STATES_SAID);
        let began = std::time::Instant::now();
        let within = began + std::time::Duration::from_secs(3599);
        let shown: Vec<String> = (0..=UNKNOWN_STATES_SAID)
            .map(|one| format!("`state-{one}`"))
            .collect();
        assert!(said.says(&shown[0], began), "the first is said");
        assert!(
            !said.says(&shown[0], began),
            "and not again, with seven yet to say"
        );
        let told: Vec<bool> = (shown.iter().map(|one| said.says(one, began))).collect();
        assert_eq!(
            told.iter().filter(|told| **told).count(),
            UNKNOWN_STATES_SAID - 1,
            "seven more are said, the one said again spending none: {told:?}"
        );
        assert_eq!(told.last(), Some(&false), "and the ninth isn't");
        assert!(!said.says(&shown[0], within), "one said isn't again");
        assert!(
            !said.says(&shown[8], within),
            "nor the ninth, the hour's spent"
        );
        let next = began + UNKNOWN_STATES_SAID_FOR;
        assert!(said.says(&shown[8], next), "an hour on the ninth is said");
        assert!(said.says(&shown[0], next), "and the first again");
    }

    // Our council on what a room lacks (2026-12-07): what a session
    // writes in its queue's record can go unread in more ways than
    // the hour's eight lines, and it spent them from the list a
    // machine's unknown state is told by, so a record cycling its
    // shapes left none for the line that list is for. Its own list
    // then held eight lines for sixteen ways, so the ninth way went
    // unsaid: it holds as many as the ways there are.
    #[test]
    fn what_is_said_unread_spends_none_of_the_lines_an_unknown_state_has() {
        for way in 0..UNREAD_WAYS_SAID + 2 {
            unread(
                "what a room lacks",
                &format!("was said as way {way}"),
                "so none is said",
            );
        }
        passed_over(
            "a machine's state",
            &serde_json::json!("resting"),
            "reads as out of reach",
        );
        let said = crate::lines::said();
        let of = |what: &str| said.iter().filter(|line| line.starts_with(what)).count();
        assert_eq!(
            (
                of("what a room lacks"),
                of("a machine's state was said as `resting`")
            ),
            (UNREAD_WAYS_SAID, 1),
            "what is unread has sixteen lines an hour of its own, and a state unknown \
             here is still told: {said:?}"
        );
    }

    // A map that names a state this build knows over nothing reads as
    // that state, as it did before a state of any shape was read.
    #[test]
    fn a_map_naming_a_state_known_here_over_nothing_reads_as_that_state() {
        let read = serde_json::from_value::<Machine>(in_state(
            "kestrel",
            serde_json::json!({"stopped": null}),
        ));
        assert_eq!(
            read.map(|machine| machine.state).ok(),
            Some(Readiness::Stopped)
        );
        assert!(
            lines_with("state was said as").is_empty(),
            "and nothing is said of it"
        );
    }

    #[test]
    fn a_machine_that_says_no_accelerators_reads_them_as_unknown() {
        let mut machine = in_state("kestrel", "ready".into());
        machine["accelerators"] = serde_json::Value::Null;
        let read = serde_json::from_value::<Machine>(machine.clone());
        assert_eq!(
            read.map(|machine| machine.accelerators).ok(),
            Some(None),
            "said as nothing"
        );
        (machine.as_object_mut().expect("a map")).remove("accelerators");
        let read = serde_json::from_value::<Machine>(machine);
        assert_eq!(
            read.map(|machine| machine.accelerators).ok(),
            Some(None),
            "and left unsaid"
        );
    }

    #[test]
    fn an_accelerator_that_says_no_driver_is_refused_whatever_its_kind() {
        for kind in ["gpu", "tpu"] {
            let mut machine = in_state("kestrel", "ready".into());
            machine["accelerators"] = serde_json::json!([{"kind": kind}]);
            assert!(
                serde_json::from_value::<Machine>(machine).is_err(),
                "a {kind} that names no driver"
            );
        }
    }

    #[test]
    fn whom_a_machine_is_held_for_reads_back_as_it_was_said() {
        let mut machine = in_state("kestrel", "ready".into());
        let read = |machine: &serde_json::Value| {
            serde_json::from_value::<Machine>(machine.clone())
                .map(|machine| machine.held_for)
                .ok()
        };
        assert_eq!(
            read(&machine),
            Some(HeldFor::AsBooked),
            "none said is as booked"
        );
        for (word, held) in [
            ("as_booked", HeldFor::AsBooked),
            ("agents", HeldFor::Agents),
        ] {
            machine["held_for"] = word.into();
            assert_eq!(read(&machine), Some(held), "as `{word}` reads");
        }
    }

    // A later build may name a kind of accelerator this one doesn't
    // know, and read strictly that cost a reader the machine, and with
    // it every machine in the answer, as an unknown state did.
    #[test]
    fn a_kind_of_accelerator_unknown_here_is_left_out_and_the_rest_read() {
        let mut machine = in_state("kestrel", "ready".into());
        machine["accelerators"] = serde_json::json!([
            {"kind": "gpu", "driver": "xe"},
            {"kind": "tpu", "driver": "tensor"},
            {"kind": "npu", "driver": "intel_vpu"},
            {"kind": "tpu", "driver": "tensor"},
        ]);
        let read = serde_json::from_value::<Machine>(machine)
            .map(|machine| machine.accelerators)
            .map_err(|refused| refused.to_string());
        let known = |kind, driver: &str| Accelerator {
            kind,
            driver: driver.to_owned(),
        };
        assert_eq!(
            read,
            Ok(Some(vec![
                known(AcceleratorKind::Gpu, "xe"),
                known(AcceleratorKind::Npu, "intel_vpu"),
            ])),
            "those of a kind known here are kept, in their order"
        );
        assert_eq!(
            lines_with("accelerator"),
            [
                "an accelerator's kind was said as `tpu`, which this build doesn't know and \
                 is left out"
            ],
            "and the one left out is said, once however many are"
        );
    }

    #[test]
    fn whom_a_machine_is_held_for_in_a_word_unknown_here_reads_as_booked() {
        for (said, shown) in [
            (serde_json::json!("people"), "`people`"),
            (serde_json::json!(3), "a number"),
            (serde_json::Value::Null, "nothing"),
        ] {
            let mut machine = in_state("kestrel", "ready".into());
            machine["held_for"] = said;
            let read = serde_json::from_value::<Machine>(machine)
                .map(|machine| machine.held_for)
                .map_err(|refused| refused.to_string());
            assert_eq!(read, Ok(HeldFor::AsBooked), "said as {shown}");
            let told = lines_with(&format!("held for was said as {shown},"));
            assert_eq!(
                told,
                [format!(
                    "whom a machine is held for was said as {shown}, which this build \
                     doesn't know and reads as held as it is booked"
                )],
                "and said in the log"
            );
        }
    }

    // The read of 7 December, a program's of the line its node
    // answers, with each word a later node may say in a machine.
    #[test]
    fn a_programs_read_of_its_nodes_machines_passes_each_word_unknown_here() {
        let mut later = in_state("osprey", "ready".into());
        later["held_for"] = "people".into();
        later["accelerators"] = serde_json::json!([{"kind": "tpu", "driver": "tensor"}]);
        later["room"] = serde_json::json!({
            "said_at": "2026-12-07T11:00:00Z",
            "memory_available": 8_589_934_592_u64,
            "pressure": {"cpu": 1.0, "memory": 0.0, "io": 0.0},
            "takes": {"builds": 1, "vm_tests": 0},
            "over": ["disk"],
        });
        let line = serde_json::json!({"Ok": {"Machines": [
            in_state("kestrel", "ready".into()),
            later,
        ]}})
        .to_string();
        let names: Vec<String> = match serde_json::from_str(&line) {
            Ok(crate::wire::Answer::Ok(crate::wire::Response::Machines(machines))) => {
                machines.into_iter().map(|one| one.name).collect()
            }
            other => panic!("the answer reads as no machines: {other:?}"),
        };
        assert_eq!(names, ["kestrel", "osprey"], "each machine reads");
    }

    // The same read, with each word a later node may say in what a
    // machine declares.
    #[test]
    fn a_programs_read_of_its_nodes_machines_passes_each_word_one_declares() {
        let mut later = in_state("osprey", "ready".into());
        later["declared"] = serde_json::json!({
            "reach": ["internet"],
            "probes": {"home": {"ping": "192.0.2.1"}},
            "outlives": ["sleep", "moving"],
            "costs_money": false,
            "taints": [{"key": "person-works", "effect": "mostly", "why": "a person works here"}],
        });
        let line = serde_json::json!({"Ok": {"Machines": [
            in_state("kestrel", "ready".into()),
            later,
        ]}})
        .to_string();
        let machines = match serde_json::from_str(&line) {
            Ok(crate::wire::Answer::Ok(crate::wire::Response::Machines(machines))) => machines,
            other => panic!("the answer reads as no machines: {other:?}"),
        };
        let names: Vec<&str> = machines.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["kestrel", "osprey"], "each machine reads");
        let its = machines[1].declared.as_ref().expect("what osprey declares");
        assert_eq!(
            its.taints[0].effect,
            declared::Effect::Never,
            "osprey refusing as hard as any taint does"
        );
        assert_eq!(its.outlives, [declared::Outlives::Sleep]);
        assert!(
            its.probes.contains_key("home"),
            "and its network kept by name, whatever its probe's kind"
        );
    }

    #[test]
    fn a_machine_keeps_the_revision_its_node_said_and_one_that_said_none_says_none() {
        let said = |machine: &Machine| serde_json::to_value(machine).expect("its facts write");
        let mut heard = said(&measure("kestrel", &Sources::nowhere()));
        assert_eq!(
            heard.get("revision"),
            None,
            "measuring says no build: only a node knows which it runs"
        );
        heard["revision"] = serde_json::json!(1_796_605_410_u64);
        let kept: Machine = serde_json::from_value(heard).expect("a machine");
        assert_eq!(
            said(&kept)["revision"],
            serde_json::json!(1_796_605_410_u64),
            "what its node said of its build is kept and said on"
        );
    }

    #[test]
    fn a_machine_keeps_the_maker_its_node_said_and_a_word_that_is_no_name_says_none() {
        let said = |machine: &Machine| serde_json::to_value(machine).expect("its facts write");
        let mut heard = said(&measure("kestrel", &Sources::nowhere()));
        assert_eq!(
            heard.get("made_by"),
            None,
            "measuring says no maker: only a node reads which machine made it"
        );
        heard["made_by"] = serde_json::json!("osprey");
        let kept: Machine = serde_json::from_value(heard.clone()).expect("a machine");
        assert_eq!(
            said(&kept)["made_by"],
            serde_json::json!("osprey"),
            "what its node said made it is kept and said on"
        );
        let long = "k".repeat(256);
        for no_name in [
            serde_json::json!(7),
            serde_json::json!(null),
            serde_json::json!(""),
            serde_json::json!("-osprey"),
            serde_json::json!("os/prey"),
            serde_json::json!("os prey"),
            serde_json::json!(["osprey"]),
            serde_json::json!(long),
        ] {
            heard["made_by"] = no_name.clone();
            let kept: Machine =
                serde_json::from_value(heard.clone()).expect("it costs the record only the word");
            assert_eq!(
                said(&kept).get("made_by"),
                None,
                "{no_name}: a word that is no machine's name says none"
            );
        }
        heard["made_by"] = serde_json::json!("k".repeat(255));
        let kept: Machine = serde_json::from_value(heard).expect("a machine");
        assert!(
            said(&kept).get("made_by").is_some(),
            "the longest name kept"
        );
    }

    // Minus nothing is not below nothing, so it was kept as a count
    // and said on as `-0.0` (our round on #1910, 000054 F18).
    #[test]
    fn a_count_of_minus_nothing_is_no_cells_count() {
        let mut heard =
            serde_json::to_value(measure("kestrel", &Sources::nowhere())).expect("its facts write");
        heard["talked"] = serde_json::json!({"KELP01": -0.0, "TERN01": 1});
        let kept: Machine = serde_json::from_value(heard).expect("a machine");
        let counted: Vec<String> = kept
            .talked
            .into_iter()
            .flatten()
            .map(|(cell, _)| cell)
            .collect();
        assert_eq!(counted, ["TERN01"], "only a count of none or more is kept");
    }

    // A room counts a cell elsewhere by the part of its talk the room's
    // own store holds, so a need asked on a room found another hub than
    // home's (8 December 2026). A machine says how much its own cells
    // talked, and a record keeps it as it keeps the rest.
    #[test]
    fn a_machine_keeps_how_much_its_cells_talked_and_drops_what_is_no_cells_count() {
        let said = |machine: &Machine| serde_json::to_value(machine).expect("its facts write");
        let mut heard = said(&measure("kestrel", &Sources::nowhere()));
        assert_eq!(
            heard.get("talked"),
            None,
            "measuring says none: only a node counts its cells' talk"
        );
        heard["talked"] = serde_json::json!({
            "KELP01": 2.5, "TERN01": 0, "kelp02": 1, "NO CELL": 1, "": 1,
            "GULL01": -1, "REED01": "much", "A".repeat(33): 1,
        });
        let kept: Machine = serde_json::from_value(heard.clone()).expect("a machine");
        assert_eq!(
            said(&kept)["talked"],
            serde_json::json!({"KELP01": 2.5, "TERN01": 0.0}),
            "a count of a cell named in capitals is kept and said on, and nothing else"
        );
        for no_count in [
            serde_json::json!("much"),
            serde_json::json!([1]),
            serde_json::json!(7),
        ] {
            heard["talked"] = no_count.clone();
            let kept: Machine =
                serde_json::from_value(heard.clone()).expect("it costs the record only the word");
            assert_eq!(
                said(&kept).get("talked"),
                None,
                "{no_count}: a word that counts no cell says none"
            );
        }
        let many: serde_json::Map<String, serde_json::Value> = (0..300)
            .map(|nth| (format!("CELL{nth:03}"), serde_json::json!(1)))
            .collect();
        heard["talked"] = many.into();
        let kept: Machine = serde_json::from_value(heard).expect("a machine");
        assert_eq!(
            said(&kept)["talked"].as_object().map(serde_json::Map::len),
            Some(256),
            "no more cells than a machine may say of"
        );
    }

    #[test]
    fn a_machine_heard_this_run_says_so_as_true_and_one_unheard_leaves_it_out() {
        let heard = Machine {
            heard: Heard::ThisRun,
            ..measure("osprey", &Sources::nowhere())
        };
        let said = serde_json::to_value(&heard).expect("a machine says itself");
        assert_eq!(
            said["heard_this_run"], true,
            "heard this run is said as true"
        );
        let back: Machine = serde_json::from_value(said).expect("and is heard back");
        assert_eq!(back.heard, Heard::ThisRun, "as heard this run");
        let mut said = serde_json::to_value(measure("osprey", &Sources::nowhere()))
            .expect("a machine says itself");
        assert!(
            said.get("heard_this_run").is_none(),
            "one unheard leaves it out, as a node too old to say does"
        );
        said["heard_this_run"] = false.into();
        let back: Machine = serde_json::from_value(said).expect("heard");
        assert_eq!(back.heard, Heard::Unheard, "and false reads as unheard");
    }

    // Council 000038 (F12): a node carrying a session judges the strict
    // fence of a machine that doesn't say the word, so how it is heard,
    // absent or false, is held as how it is said.
    #[test]
    fn a_machine_keeping_an_arrivals_fence_says_so_as_true_and_one_that_doesnt_leaves_it_out() {
        let mut said = serde_json::to_value(measure("osprey", &Sources::nowhere()))
            .expect("a machine says itself");
        assert!(
            said.get("arrives_as_declared").is_none(),
            "measuring leaves it out, as a node too old to say does"
        );
        said["arrives_as_declared"] = true.into();
        let heard: Machine = serde_json::from_value(said.clone()).expect("heard");
        let again = serde_json::to_value(&heard).expect("a machine says itself");
        assert_eq!(
            again.get("arrives_as_declared"),
            Some(&serde_json::Value::Bool(true)),
            "one that keeps it is heard and said again as true"
        );
        said["arrives_as_declared"] = false.into();
        let heard: Machine = serde_json::from_value(said).expect("heard");
        let again = serde_json::to_value(&heard).expect("a machine says itself");
        assert!(
            again.get("arrives_as_declared").is_none(),
            "and false reads as one that starts it strict, left out again"
        );
    }

    // Council 000047 (F1, F8, F10, F13, F18, F20): a node reading whether
    // a person works at a machine acts on each of the three, so each is
    // held as read, and a word this build can't read costs only itself:
    // it is untold, never either, and the rest of the machine stays.
    #[test]
    fn a_word_on_whether_a_person_works_there_that_cant_be_read_is_untold() {
        let mut said = serde_json::to_value(measure("osprey", &Sources::nowhere()))
            .expect("a machine says itself");
        let mut heard_as = |word: Option<serde_json::Value>| {
            match word {
                Some(word) => said["attended"] = word,
                None => drop(said.as_object_mut().expect("an object").remove("attended")),
            }
            let heard: Machine = serde_json::from_value(said.clone()).expect("the rest is heard");
            let again = serde_json::to_value(&heard).expect("a machine says itself");
            (heard.attended, again.get("attended").cloned())
        };
        for unread in [
            "sometimes".into(),
            1.into(),
            serde_json::json!({"by": "one"}),
        ] {
            assert_eq!(
                heard_as(Some(unread)),
                (Attended::Untold, None),
                "a word that is neither is untold, and left out again"
            );
        }
        assert_eq!(
            heard_as(Some(false.into())),
            (Attended::ByNone, Some(false.into())),
            "false is no person, said again as false, never as silence"
        );
        assert_eq!(
            heard_as(Some(true.into())),
            (Attended::ByAPerson, Some(true.into())),
            "true is a person, said again as true"
        );
        assert_eq!(
            heard_as(Some(serde_json::Value::Null)),
            (Attended::Untold, None),
            "null is untold"
        );
        assert_eq!(
            heard_as(None),
            (Attended::Untold, None),
            "and so is a node too old to say"
        );
    }

    #[test]
    fn a_machine_naming_a_band_this_build_doesnt_know_keeps_the_rest() {
        let mut said = serde_json::to_value(Machine {
            disk_band: Some(Band::Filling),
            ..measure("osprey", &Sources::nowhere())
        })
        .expect("a machine says itself");
        assert_eq!(said["disk_band"], "filling", "its band is said");
        said["disk_band"] = "overflowing".into();
        let heard: Machine = serde_json::from_value(said).expect("the machine is still heard");
        assert_eq!(heard.name, "osprey", "the rest of the machine stays");
        assert_eq!(heard.disk_band, None, "only the band it can't read goes");
    }

    #[test]
    fn a_kit_lists_the_tools_in_its_bin_in_order() {
        let folder = tempfile::tempdir().expect("a temporary kit");
        assert_eq!(
            kit(folder.path()),
            None,
            "a kit with no bin to list has tools unknown, so it is none"
        );
        let bin = folder.path().join("bin");
        std::fs::create_dir(&bin).expect("its bin");
        for tool in ["websocat", "gh", "git", ".keep"] {
            std::fs::write(bin.join(tool), "").expect("a tool");
        }
        let listed = kit(folder.path()).expect("a kit whose bin is listed");
        let resolved = std::fs::canonicalize(folder.path()).expect("the kit resolves");
        assert_eq!(
            listed,
            Kit {
                path: resolved.display().to_string(),
                tools: ["gh", "git", "websocat"].map(str::to_owned).to_vec(),
                refused: None,
                made: None,
            },
            "its tools, sorted, and no start-up file among them"
        );
        assert!(
            listed.holds("gh") && listed.holds("websocat"),
            "it holds each"
        );
        assert!(!listed.holds("gcloud"), "and only those");

        let link = tempfile::tempdir().expect("a folder for a link");
        let profile = link.path().join("profile");
        std::os::unix::fs::symlink(folder.path(), &profile).expect("a link to the kit");
        assert_eq!(
            kit(&profile).map(|linked| linked.path),
            Some(resolved.display().to_string()),
            "a kit given through a link names what it is now"
        );
    }

    /// What the kit in a folder holding `made`, where it holds one,
    /// says of when it was made, as its machine's record says it.
    fn said_made(made: Option<&str>) -> Option<serde_json::Value> {
        let folder = tempfile::tempdir().expect("a temporary kit");
        std::fs::create_dir(folder.path().join("bin")).expect("its bin");
        if let Some(made) = made {
            std::fs::write(folder.path().join("made"), made).expect("when it was made");
        }
        let said = serde_json::to_value(kit(folder.path()).expect("a kit")).expect("said");
        said.get("made").cloned()
    }

    // A file there that counts no seconds a kit could have been made
    // at says nothing, and its kit is one that never said: only a
    // first line of digits alone, more than none, is a time.
    #[test]
    fn a_kit_says_no_time_it_was_made_where_its_root_counts_none() {
        for laid in [
            None,
            Some(""),
            Some("\n1796774400\n"),
            Some("soon\n"),
            Some("-5\n"),
            Some("0\n"),
            Some("+1796774400\n"),
            Some(" 1796774400\n"),
            Some("1796774400 or so\n"),
            Some("1796774400\r\n"),
            Some("17967744001796774400\n"),
        ] {
            assert_eq!(said_made(laid), None, "no time is said of {laid:?}");
        }
    }

    // A first line longer than what is read was read as cut, so a
    // count laid with noughts before it counted another number than
    // its file holds (said of the page's 64 bytes on 11 December
    // 2026). A line that long says nothing, and one as long as is read
    // says what it counts.
    #[test]
    fn a_kit_says_no_time_where_its_first_line_is_longer_than_is_read() {
        let longer = format!("{}1796774400", "0".repeat(58));
        for laid in [longer.clone(), format!("{longer}\n")] {
            assert_eq!(
                said_made(Some(&laid)),
                None,
                "no time is said of a first line of {} bytes",
                longer.len()
            );
        }
        let whole = format!("{}1796774400", "0".repeat(54));
        for laid in [whole.clone(), format!("{whole}\nof its sources\n")] {
            assert_eq!(
                said_made(Some(&laid)),
                Some(serde_json::json!(1_796_774_400_i64)),
                "the seconds a first line of {} bytes counts",
                whole.len()
            );
        }
    }

    // Placement took the kit a node first heard latest for the newest,
    // and one of older sources heard later for newer than it was:
    // nothing a machine said told the two apart. A kit says when it
    // was made where whoever built it laid that at its root.
    #[test]
    fn a_kit_says_when_it_was_made_as_the_first_line_at_its_root_says() {
        for laid in ["1796774400", "1796774400\n", "1796774400\nof its sources\n"] {
            assert_eq!(
                said_made(Some(laid)),
                Some(serde_json::json!(1_796_774_400_i64)),
                "the seconds the first line of {laid:?} counts"
            );
        }
        let said = serde_json::json!({"path": "/nix/store/kit", "tools": [], "made": 7});
        let heard: Kit = serde_json::from_value(said.clone()).expect("a kit is heard");
        assert_eq!(
            serde_json::to_value(heard).expect("said again"),
            said,
            "and it is heard as it was said"
        );
    }

    // A test's tern judged busy by its builder's load had no room on a
    // busy builder, so a look at easing chose nothing it was to choose.
    #[test]
    fn only_a_machine_measured_where_it_is_says_how_busy_it_is() {
        let builder = || Some(0.89);
        assert_eq!(
            busy_of(&Sources::nowhere(), builder),
            None,
            "how busy the machine running the test is isn't tern's"
        );
        assert_eq!(
            busy_of(&Sources::here(), builder),
            Some(0.89),
            "but a node measuring itself says its own"
        );
    }

    #[test]
    fn a_machine_says_its_kit_only_where_it_has_one_as_an_older_node_reads_it() {
        let mut machine = measure("osprey", &Sources::nowhere());
        let said = serde_json::to_value(&machine).expect("it says itself");
        assert!(
            said.get("kit").is_none(),
            "no kit is said as an older node says it"
        );
        let heard: Machine = serde_json::from_value(said).expect("an older record is heard");
        assert_eq!(heard.kit, None, "with no kit");

        machine.kit = Some(Kit {
            path: "/nix/store/kit".to_owned(),
            tools: vec!["gh".to_owned()],
            refused: None,
            made: None,
        });
        let said = serde_json::to_value(&machine).expect("it says itself");
        assert_eq!(
            said["kit"],
            serde_json::json!({"path": "/nix/store/kit", "tools": ["gh"]}),
            "a kit is said as PROTOCOL.md says it"
        );
        let heard: Machine = serde_json::from_value(said).expect("a record with a kit is heard");
        assert_eq!(heard.kit, machine.kit, "and heard as it was said");

        machine.kit = Some(Kit {
            path: "/home/kit".to_owned(),
            tools: Vec::new(),
            refused: Some("its bin may be written by others".to_owned()),
            made: None,
        });
        let said = serde_json::to_value(&machine).expect("it says itself");
        assert_eq!(
            said["kit"],
            serde_json::json!({
                "path": "/home/kit",
                "tools": [],
                "refused": "its bin may be written by others"
            }),
            "a refused kit is said with why, and no tools"
        );
        let heard: Machine = serde_json::from_value(said).expect("a refused kit is heard");
        assert_eq!(heard.kit, machine.kit, "and heard as it was said");
    }

    #[test]
    fn linux_says_what_it_is_in_its_own_words() {
        let release = "NAME=NixOS\nID=nixos\nVERSION=\"26.11 (Zokor)\"\nPRETTY_NAME=\"NixOS 26.11 (Zokor)\"\n";
        assert_eq!(
            linux::os(release).as_deref(),
            Some("NixOS 26.11 (Zokor)"),
            "the pretty name is taken"
        );
        assert_eq!(
            linux::os("NAME=Debian\nVERSION=\"13\"\n").as_deref(),
            Some("Debian 13"),
            "without one, the name and version"
        );
        assert_eq!(linux::os("ID=x\n"), None, "nothing named is unknown");

        assert_eq!(
            linux::model(Some("Dell Inc.\n"), Some("XPS 14 DA14260\n")).as_deref(),
            Some("Dell Inc. XPS 14 DA14260"),
            "maker and product"
        );
        assert_eq!(
            linux::model(None, Some(" \n")),
            None,
            "blank firmware is unknown"
        );

        let cpuinfo = "processor\t: 0\nmodel name\t: Intel(R) Core(TM) Ultra X7 358H\n\nprocessor\t: 1\nmodel name\t: Intel(R) Core(TM) Ultra X7 358H\n";
        assert_eq!(
            linux::cpu_model(cpuinfo).as_deref(),
            Some("Intel(R) Core(TM) Ultra X7 358H"),
            "the processor's name"
        );
        assert_eq!(linux::cores(cpuinfo), Some(2), "one per processor listed");
        assert_eq!(linux::cores(""), None, "none listed is unknown, not zero");

        assert_eq!(
            linux::memory("MemTotal:       65011712 kB\nMemFree: 1 kB\n"),
            Some(65_011_712 * 1024),
            "meminfo's KiB as bytes"
        );
    }

    #[test]
    fn a_machine_runs_on_its_battery_only_with_nothing_plugged_in() {
        let supply = |kind: &str, scope: &str, online, capacity| linux::Supply {
            kind: kind.to_owned(),
            scope: scope.to_owned(),
            online,
            capacity,
        };
        let power = |on_battery, charge| Some(Power { on_battery, charge });
        assert_eq!(
            linux::power(&[
                supply("Mains", "", true, None),
                supply("Battery", "", false, Some(56)),
                supply("USB", "System", true, None),
            ]),
            power(false, Some(56)),
            "a laptop plugged in, as skiff says it"
        );
        assert_eq!(
            linux::power(&[
                supply("Mains", "", false, None),
                supply("Battery", "", false, Some(80)),
                supply("Battery", "", false, Some(40)),
                supply("Battery", "Device", false, Some(5)),
                supply("USB", "System", false, None),
            ]),
            power(true, Some(60)),
            "unplugged, its own batteries' mean, not a mouse's"
        );
        assert_eq!(
            linux::power(&[supply("Battery", "Device", true, Some(5))]),
            power(false, None),
            "a desktop with a wireless mouse has no battery of its own"
        );

        let unplugged = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=27525219)\t73%; discharging; 5:12 remaining present: true\n";
        assert_eq!(
            macos::power(unplugged),
            power(true, Some(73)),
            "a Mac on its battery"
        );
        assert_eq!(
            macos::power("Now drawing from 'AC Power'\n"),
            power(false, None),
            "a Mac with no battery"
        );
        assert_eq!(macos::power(""), None, "nothing said is unknown");
    }

    #[test]
    fn a_mac_is_named_in_words_as_system_profiler_says() {
        let said = r#"{"SPHardwareDataType": [{"machine_model": "Mac14,2",
            "machine_name": "MacBook Air", "chip_type": "Apple M2"}]}"#;
        assert_eq!(
            macos::model_name(said).as_deref(),
            Some("MacBook Air"),
            "its kind in words, not its identifier"
        );
        assert_eq!(
            macos::model_name(r#"{"SPHardwareDataType": []}"#),
            None,
            "no hardware said is unknown"
        );
        assert_eq!(macos::model_name(""), None, "nothing said is unknown");
    }

    #[test]
    fn macos_says_what_it_is_through_sysctl() {
        let said = "hw.model: Mac16,8\nmachdep.cpu.brand_string: Apple M4 Pro\nhw.ncpu: 14\nhw.memsize: 51539607552\n";
        assert_eq!(
            macos::sysctl(said, "hw.model").as_deref(),
            Some("Mac16,8"),
            "a value by its key"
        );
        assert_eq!(
            macos::sysctl(said, "hw.ncpu").as_deref(),
            Some("14"),
            "a number as said"
        );
        assert_eq!(
            macos::sysctl(said, "hw.cpu"),
            None,
            "a key not said is unknown"
        );
    }

    #[test]
    fn a_probe_that_failed_is_known_to_say_nothing_until_it_is_asked_again() {
        use std::time::{Duration, Instant};

        let pmset = "/usr/bin/pmset -g batt";
        let mut asked = macos::Asked::new();
        let failed = Instant::now();
        assert_eq!(
            asked.known(pmset, failed),
            macos::Known::Unasked,
            "nothing was heard of it yet"
        );
        asked.heard(pmset, failed, None);
        let last = failed + macos::ASKED_AGAIN_AFTER.saturating_sub(Duration::from_secs(1));
        assert_eq!(
            asked.known(pmset, last),
            macos::Known::Said(None),
            "a second short of the while it is left unasked"
        );
        assert_eq!(
            asked.known("/usr/bin/sw_vers -productVersion", last),
            macos::Known::Unasked,
            "its failing says nothing of another"
        );
        assert_eq!(
            asked.known(pmset, failed + macos::ASKED_AGAIN_AFTER),
            macos::Known::Unasked,
            "the while is over"
        );
    }

    #[test]
    fn a_probe_that_answered_is_known_by_its_answer_for_seconds() {
        use std::time::{Duration, Instant};

        let pmset = "/usr/bin/pmset -g batt";
        let mut asked = macos::Asked::new();
        let answered = Instant::now();
        asked.heard(pmset, answered, Some("on its battery"));
        assert_eq!(
            asked.known(pmset, answered + Duration::from_secs(4)),
            macos::Known::Said(Some("on its battery".to_owned())),
            "four seconds on, what it said stands"
        );
        assert_eq!(
            asked.known("/usr/bin/pmset -g ps", answered + Duration::from_secs(4)),
            macos::Known::Unasked,
            "the same program asked another thing is still to be asked"
        );
        assert_eq!(
            asked.known(pmset, answered + Duration::from_secs(5)),
            macos::Known::Unasked,
            "five seconds on, it is asked again"
        );
    }

    #[test]
    fn a_probe_is_known_by_what_was_heard_of_it_last() {
        use std::time::{Duration, Instant};

        let pmset = "/usr/bin/pmset -g batt";
        let mut asked = macos::Asked::new();
        let failed = Instant::now();
        asked.heard(pmset, failed, None);
        let answered = failed + Duration::from_secs(1);
        asked.heard(pmset, answered, Some("on its battery"));
        assert_eq!(
            asked.known(pmset, answered + Duration::from_secs(1)),
            macos::Known::Said(Some("on its battery".to_owned())),
            "an answer heard after a failure is what stands"
        );
        assert_eq!(
            asked.known(pmset, answered + Duration::from_secs(5)),
            macos::Known::Unasked,
            "and the failure before it is no longer waited out"
        );
        let failed_again = answered + Duration::from_secs(5);
        asked.heard(pmset, failed_again, None);
        assert_eq!(
            asked.known(pmset, failed_again + Duration::from_secs(6)),
            macos::Known::Said(None),
            "a failure heard after an answer is what stands"
        );
    }

    #[test]
    fn this_machine_is_measured_without_guessing() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let machine = measure(
            "trial",
            &Sources {
                home: home.path().to_owned(),
                queue: Some(home.path().join("queue.json")),
                told_queue: None,
                found_queue: None,
                disk_guard: Some(home.path().join("status.json")),
                declared: Some(home.path().join("declared.json")),
                reached: home.path().join("reached.json"),
                updated: home.path().join("last.json"),
                taken: home.path().join("taken.json"),
                procs: home.path().join("proc"),
                cgroups: home.path().join("cgroup"),
                busy: true,
            },
        );
        assert_eq!(machine.name, "trial", "it carries the name it was given");
        assert_eq!(
            machine.arch,
            std::env::consts::ARCH,
            "the architecture Rust was built for"
        );
        assert!(
            machine.disk.is_some_and(|bytes| bytes > 0),
            "a home's disk has a size"
        );
        assert!(
            machine
                .disk_free
                .zip(machine.disk)
                .is_some_and(|(free, size)| free <= size),
            "what's free of a home's disk is said, and no more than its size"
        );
        if cfg!(target_os = "linux") {
            assert!(
                machine.cpu.cores.is_some_and(|n| n > 0),
                "Linux lists its processors"
            );
            assert!(
                machine.memory.is_some_and(|bytes| bytes > 0),
                "Linux says its memory"
            );
        }
        let said = serde_json::to_value(&machine).expect("it serializes");
        assert!(
            said["os"].is_string() || said["os"].is_null(),
            "an unknown is said as null"
        );
        assert_eq!(
            said["state"], "ready",
            "a node answering for itself is ready"
        );
        assert!(
            said["room"].is_null(),
            "with no queue kept and no kernel to feel, its room is unknown"
        );
        assert!(
            said["declared"].is_null(),
            "with no configuration, nothing declared is known"
        );
    }

    /// A disk pressure line saying `at` over its minute.
    fn io_full_at(at: f64) -> String {
        format!("full avg10=0.00 avg60={at:.2} avg300=0.00 total=1\n")
    }

    /// Where a machine in `home` keeps its queue and declares itself, its
    /// disks stalling 8.5 percent of the minute and its `agents.slice`
    /// group's 2.2.
    fn disks_stalling(home: &Path) -> Sources {
        let queue = home.join("queue.json");
        let kept = serde_json::json!({
            "v": 1,
            "at": "2026-11-26T07:30:00.000Z",
            "heartbeat": jiff::Timestamp::now().as_second(),
            "machine": {"cores": 16, "availableGib": 23.5,
                "pressure": {"cpu": 4.0, "memory": 0.0, "io": 0.0}, "vms": 0},
            "room": {"vms": 1, "builds": 8},
            "quiet": null,
            "jobs": []
        });
        std::fs::write(&queue, kept.to_string()).expect("the queue keeps its record");
        let procs = home.join("proc");
        std::fs::create_dir_all(procs.join("pressure")).expect("its pressure");
        std::fs::write(procs.join("pressure").join("io"), io_full_at(8.5)).expect("written");
        let cgroups = home.join("cgroup");
        std::fs::create_dir_all(cgroups.join("agents.slice")).expect("its group");
        std::fs::write(
            cgroups.join("agents.slice").join("io.pressure"),
            io_full_at(2.2),
        )
        .expect("written");
        Sources {
            queue: Some(queue),
            declared: Some(home.join("declared.json")),
            procs,
            cgroups,
            ..Sources::nowhere()
        }
    }

    #[test]
    fn a_ceiling_naming_groups_reads_its_disks_from_them_not_the_machine() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let sources = disks_stalling(home.path());
        let declared = home.path().join("declared.json");
        let io_with = |lively: &str| io_full_declaring(&sources, lively);
        let before = crate::lines::said().len();
        assert_eq!(
            io_with(r#"{"cpu": 28, "io_full": 1, "io_full_from": ["agents.slice"]}"#),
            Some(2.2),
            "the group it names, not the machine its capped survey stalls"
        );
        assert!(
            !crate::lines::said()[before..]
                .iter()
                .any(|line| line.contains("of the groups a ceiling reads")),
            "and a group that reads is said on no line"
        );
        assert_eq!(
            io_with(r#"{"cpu": 28, "io_full": 1}"#),
            Some(8.5),
            "and the machine's where it names none"
        );
        std::fs::create_dir_all(sources.cgroups.join("hot.slice")).expect("its group");
        let hot = sources.cgroups.join("hot.slice").join("io.pressure");
        std::fs::write(hot, io_full_at(9.6)).expect("written");
        // Each group it can't read leaves the machine's minute read beside
        // the rest, the worst of them standing, said on the log with why.
        let (none, rooted) = ("say no minute", "below the root of control groups");
        for (groups, minute, said) in [
            (r#"["gone.slice"]"#, 8.5, none),
            (r#"["agents.slice", "gone.slice"]"#, 8.5, none),
            (r#"["hot.slice", "gone.slice"]"#, 9.6, none),
            (r#"["agents.slice", "/agents.slice"]"#, 8.5, rooted),
            (r#"["agents.slice", "../agents.slice"]"#, 8.5, rooted),
            (r#"["agents.slice", 1]"#, 8.5, "that aren't names"),
        ] {
            let before = crate::lines::said().len();
            assert_eq!(
                io_with(&format!(
                    r#"{{"cpu": 28, "io_full": 1, "io_full_from": {groups}}}"#
                )),
                Some(minute),
                "{groups} reads the worst of the machine's and the rest"
            );
            let said_now = crate::lines::said();
            let lines: Vec<&String> = said_now[before..]
                .iter()
                .filter(|line| line.contains(said))
                .collect();
            assert!(
                lines.len() == 1 && lines[0].contains(&declared.display().to_string()),
                "{groups} is said once on the log as one that {said}, naming its file: {lines:?}"
            );
            assert!(
                !crate::lines::said()[before..]
                    .iter()
                    .any(|line| line.contains(r#"[""]"#)),
                "{groups} is said as written, never as a group naming none"
            );
        }
    }

    /// The disk minute `sources`' machine reads, its ceiling declared as
    /// `lively`.
    fn io_full_declaring(sources: &Sources, lively: &str) -> Option<f64> {
        std::fs::write(
            sources.declared.as_ref().expect("it declares"),
            format!(
                r#"{{"reach": [], "outlives": [], "costs_money": false,
                    "taints": [], "kept_lively": {lively}}}"#
            ),
        )
        .expect("declared");
        measure("skiff", sources)
            .room
            .expect("its queue says its room")
            .io_full_minute
    }

    // Where the machine says no disk minute, a disk ceiling whose groups
    // say none either holds nothing, and its line says so; one with no
    // disk part says nothing of its groups, which matter to no part.
    #[test]
    fn a_disk_ceiling_with_no_minute_to_read_says_it_holds_nothing() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let sources = disks_stalling(home.path());
        let io_with = |lively: &str| io_full_declaring(&sources, lively);
        let file = sources
            .declared
            .as_deref()
            .expect("declared")
            .display()
            .to_string();
        // With no disk part its groups aren't read: the minute is the machine's.
        assert_eq!(
            io_with(r#"{"cpu": 28, "io_full_from": ["agents.slice"]}"#),
            Some(8.5),
            "the machine's minute, its groups mattering to no part"
        );
        std::fs::remove_file(sources.procs.join("pressure").join("io")).expect("removed");
        let before = crate::lines::said().len();
        assert_eq!(
            io_with(r#"{"cpu": 28, "io_full": 1, "io_full_from": ["agents.slice", "gone.slice"]}"#),
            Some(2.2),
            "the worst of what says one where the machine says none"
        );
        let said = crate::lines::said();
        assert!(
            said[before..]
                .iter()
                .any(|line| line.contains("\"gone.slice\"")
                    && !line.contains("machine's disks are read beside")),
            "a misspelt group isn't said to read the machine's when it says none"
        );
        // Where no group it names reads and the machine says none either,
        // the part holds nothing, and its line says so once, naming its file.
        let before = crate::lines::said().len();
        assert_eq!(
            io_with(r#"{"cpu": 28, "io_full": 1, "io_full_from": ["gone.slice"]}"#),
            None,
            "no minute at all"
        );
        let said = crate::lines::said();
        let nothing: Vec<&String> = said[before..]
            .iter()
            .filter(|line| line.contains("\"gone.slice\"") && line.contains("says none either"))
            .collect();
        assert!(
            nothing.len() == 1 && nothing[0].starts_with(&format!("{file}: ")),
            "said once as holding nothing, naming its file: {nothing:?}"
        );
        // As is one whose groups aren't names at all.
        let before = crate::lines::said().len();
        assert_eq!(
            io_with(r#"{"cpu": 28, "io_full": 1, "io_full_from": [1, ""]}"#),
            None,
            "no minute from groups that aren't names"
        );
        let said = crate::lines::said();
        let nothing: Vec<&String> = said[before..]
            .iter()
            .filter(|line| line.contains("is a name") && line.contains("holds nothing"))
            .collect();
        assert!(
            nothing.len() == 1 && nothing[0].starts_with(&format!("{file}: ")),
            "said once as holding nothing, naming its file: {nothing:?}"
        );
        // A ceiling with no disk part says nothing of the groups it names.
        let before = crate::lines::said().len();
        io_with(r#"{"cpu": 28, "io_full_from": ["gone.slice"]}"#);
        assert!(
            !crate::lines::said()[before..]
                .iter()
                .any(|line| line.contains("gone.slice")),
            "its groups matter to no part"
        );
    }

    #[test]
    fn a_machines_room_carries_its_kernels_minute_beside_its_queues_seconds() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let queue = home.path().join("queue.json");
        let kept = serde_json::json!({
            "v": 1,
            "at": "2026-11-26T07:30:00.000Z",
            "heartbeat": jiff::Timestamp::now().as_second(),
            "machine": {"cores": 16, "availableGib": 23.5,
                "pressure": {"cpu": 44.0, "memory": 0.0, "io": 0.0}, "vms": 0},
            "room": {"vms": 1, "builds": 8},
            "quiet": null,
            "jobs": []
        });
        std::fs::write(&queue, kept.to_string()).expect("the queue keeps its record");
        let procs = home.path().join("proc");
        std::fs::create_dir_all(procs.join("pressure")).expect("its pressure");
        std::fs::write(
            procs.join("pressure").join("cpu"),
            "some avg10=44.00 avg60=31.00 avg300=9.00 total=1\n\
             full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n",
        )
        .expect("its kernel says its processors' pressure");
        std::fs::write(
            procs.join("pressure").join("memory"),
            "some avg10=9.00 avg60=7.00 avg300=2.00 total=1\n\
             full avg10=4.00 avg60=3.20 avg300=1.00 total=1\n",
        )
        .expect("its kernel says its memory's pressure");
        std::fs::write(
            procs.join("pressure").join("io"),
            "some avg10=30.00 avg60=20.00 avg300=9.00 total=1\n\
             full avg10=12.00 avg60=8.70 avg300=4.00 total=1\n",
        )
        .expect("its kernel says its disks' pressure");
        let sources = Sources {
            queue: Some(queue),
            procs: procs.clone(),
            ..Sources::nowhere()
        };
        let roomed = || {
            measure("skiff", &sources)
                .room
                .expect("its queue says its room")
        };
        let room = roomed();
        assert!(
            (room.pressure.cpu - 44.0).abs() < f64::EPSILON,
            "ten seconds, as its queue says"
        );
        assert_eq!(
            room.cpu_minute,
            Some(31.0),
            "and the last minute, as its own kernel says"
        );
        assert_eq!(
            room.memory_full_minute,
            Some(3.2),
            "and the last minute all its work waited on memory at once"
        );
        assert_eq!(room.io_full_minute, Some(8.7), "and on its disks at once");
        std::fs::remove_file(procs.join("pressure").join("cpu")).expect("removed");
        std::fs::remove_file(procs.join("pressure").join("memory")).expect("removed");
        std::fs::remove_file(procs.join("pressure").join("io")).expect("removed");
        let unsaid = roomed();
        assert_eq!(
            unsaid.cpu_minute, None,
            "a kernel saying no pressure, as a Mac's, says no minute"
        );
        assert_eq!(
            unsaid.memory_full_minute, None,
            "of its processors or its memory"
        );
        assert_eq!(unsaid.io_full_minute, None, "or its disks");
    }

    /// The sources of a machine whose kernel, in `home`, feels pressure on
    /// its processors, memory and disks, and half its memory free.
    fn a_kernel_feeling_its_room(home: &Path) -> Sources {
        let procs = home.join("proc");
        std::fs::create_dir_all(procs.join("pressure")).expect("its pressure");
        // Each window says its own number, so a reading taken from the
        // wrong one shows.
        let pressure = |some: f64, full: f64| {
            let (some_minute, full_ten) = (some / 2.0, full * 2.0);
            format!(
                "some avg10={some:.2} avg60={some_minute:.2} avg300=0.00 total=1\n\
                 full avg10={full_ten:.2} avg60={full:.2} avg300=0.00 total=1\n"
            )
        };
        let write = |name: &str, said: &str| {
            std::fs::write(procs.join(name), said).expect("its kernel says it");
        };
        write("pressure/cpu", &pressure(82.0, 0.0));
        write("pressure/memory", &pressure(3.0, 1.5));
        write("pressure/io", &pressure(6.0, 2.5));
        write("meminfo", "MemTotal: 2048 kB\nMemAvailable: 1024 kB\n");
        Sources {
            procs,
            ..Sources::nowhere()
        }
    }

    #[test]
    fn a_machine_no_queue_is_kept_on_says_the_room_its_kernel_feels() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let sources = a_kernel_feeling_its_room(home.path());
        let room = measure("tern", &sources)
            .room
            .expect("a machine no harness runs on still feels its room");
        assert_eq!(room.memory_available, 1024 * 1024, "the memory it has free");
        assert!(
            (room.pressure.cpu - 82.0).abs() < f64::EPSILON,
            "and the pressure on its processors"
        );
        assert_eq!(
            room.over,
            Some(vec![room::Limit::Cpu]),
            "judged over by the node's own lines, with no queue to judge it"
        );
        assert_eq!(
            room.cpu_minute,
            Some(41.0),
            "and its processors' last minute"
        );
        assert_eq!(room.io_full_minute, Some(2.5), "and its disks' last minute");
        assert_eq!(
            (room.takes.builds, room.takes.vm_tests),
            (0, 0),
            "a room no queue keeps starts no build or VM test"
        );
        std::fs::remove_file(sources.procs.join("meminfo")).expect("removed");
        assert_eq!(
            measure("tern", &sources).room,
            None,
            "a kernel saying no memory free, as a Mac's, says no room"
        );
    }

    #[test]
    fn a_kernel_feels_its_room_only_with_no_queue_kept_and_within_no_other() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let sources = a_kernel_feeling_its_room(home.path());
        let unwritten = Sources {
            queue: Some(home.path().join("queue.json")),
            ..sources.clone()
        };
        let unkept = measure("tern", &unwritten)
            .room
            .expect("a queue named but never written is no queue kept");
        assert!(
            (unkept.pressure.cpu - 82.0).abs() < f64::EPSILON,
            "so its kernel's room is said"
        );
        std::fs::write(home.path().join("jobs"), "").expect("a file where a folder would be");
        let unlooked = Sources {
            queue: Some(home.path().join("jobs").join("queue.json")),
            ..sources.clone()
        };
        assert_eq!(
            measure("tern", &unlooked).room,
            None,
            "a record that can't be looked for is no proof none is kept, so no room"
        );
        let queue = |heartbeat: i64| {
            serde_json::json!({
                "v": 1,
                "at": "2026-11-26T07:30:00.000Z",
                "heartbeat": heartbeat,
                "machine": {"cores": 16, "availableGib": 23.5,
                    "pressure": {"cpu": 44.0, "memory": 0.0, "io": 0.0}, "vms": 0},
                "room": {"vms": 1, "builds": 8},
                "quiet": null,
                "jobs": []
            })
            .to_string()
        };
        let kept = unwritten.queue.clone().expect("a queue");
        std::fs::write(&kept, queue(jiff::Timestamp::now().as_second())).expect("kept");
        let queued = measure("tern", &unwritten)
            .room
            .expect("its queue says its room");
        assert!(
            (queued.pressure.cpu - 44.0).abs() < f64::EPSILON,
            "a queue kept outranks the kernel, since the queue starts its work"
        );
        assert_eq!(queued.takes.builds, 8, "and says what it would start");
        let long_ago = jiff::Timestamp::now().as_second() - 3600;
        std::fs::write(&kept, queue(long_ago)).expect("kept");
        assert_eq!(
            measure("tern", &unwritten).room,
            None,
            "a queue gone stale says no room, so a harness stopped isn't hidden"
        );
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            serde_json::json!({
                "reach": [], "outlives": [], "costs_money": false, "taints": [],
                "within": {"machine": "osprey", "file": home.path().join("osprey.json")}
            })
            .to_string(),
        )
        .expect("declared");
        let within = Sources {
            declared: Some(declared),
            ..sources.clone()
        };
        assert_eq!(
            measure("tern", &within).room,
            None,
            "a machine within another never feels its own, whose kernel misses its host's work"
        );
    }

    #[test]
    fn a_queue_another_account_keeps_says_only_what_it_takes() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let felt = a_kernel_feeling_its_room(home.path());
        // A record saying the machine idle, with far more memory free than
        // its kernel has: what a session there could write to look empty.
        let claiming = |heartbeat: i64, builds: u32| {
            serde_json::json!({
                "v": 1,
                "at": "2026-11-26T07:30:00.000Z",
                "heartbeat": heartbeat,
                "machine": {"cores": 16, "availableGib": 4096.0,
                    "pressure": {"cpu": 0.0, "memory": 0.0, "io": 0.0}, "vms": 0,
                    "over": []},
                "room": {"vms": 6, "builds": builds},
                "quiet": null,
                "jobs": []
            })
            .to_string()
        };
        let now = jiff::Timestamp::now().as_second();
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..felt.clone()
        };
        let takes = |sources: &Sources| {
            let room = measure("tern", sources).room.expect("its kernel's room");
            (room.takes.builds, room.takes.vm_tests)
        };
        assert_eq!(takes(&sources), (0, 0), "a record never written takes none");

        std::fs::write(&told, claiming(now, 84)).expect("kept");
        let room = measure("tern", &sources).room.expect("its kernel's room");
        assert_eq!(
            (room.takes.builds, room.takes.vm_tests),
            (84, 6),
            "what the queue it is told of would start is passed on"
        );
        let own = measure("tern", &felt).room.expect("its kernel's room");
        assert_eq!(
            Room {
                takes: own.takes,
                said_at: own.said_at.clone(),
                ..room
            },
            own,
            "a record claiming all its memory free changes nothing but what it takes"
        );

        let kept = home.path().join("queue.json");
        std::fs::write(&kept, claiming(now, 8)).expect("kept");
        let both = Sources {
            queue: Some(kept),
            ..sources.clone()
        };
        let room = measure("tern", &both).room.expect("its kernel's room");
        assert_eq!(
            room.takes.builds, 84,
            "the queue it is told of is the one read"
        );
        assert!(
            (room.pressure.cpu - 82.0).abs() < f64::EPSILON,
            "and its own login's record is left unread, its kernel still judging"
        );

        std::fs::write(&told, claiming(now - 3600, 84)).expect("kept");
        assert_eq!(
            takes(&sources),
            (0, 0),
            "a record nobody keeps takes none, and its kernel's room is still said"
        );
        std::fs::write(&told, "{\"v\": 2}").expect("kept");
        assert_eq!(takes(&sources), (0, 0), "as one of another shape does");
    }

    /// A record as a harness writes it for a reader of another account,
    /// kept at `heartbeat`, whose queue would start `builds` builds and
    /// six VM tests, claiming far more memory free than its kernel has.
    fn told_record(heartbeat: i64, builds: u32) -> String {
        serde_json::json!({
            "v": 1,
            "at": "2026-11-26T07:30:00.000Z",
            "heartbeat": heartbeat,
            "machine": {"cores": 16, "availableGib": 4096.0,
                "pressure": {"cpu": 0.0, "memory": 0.0, "io": 0.0}, "vms": 0,
                "over": []},
            "room": {"vms": 6, "builds": builds}
        })
        .to_string()
    }

    /// The builds and VM tests the room `sources` measure says its queue
    /// would start; none where they measure no room.
    fn takes(sources: &Sources) -> Option<(u32, u32)> {
        measure("tern", sources)
            .room
            .map(|room| (room.takes.builds, room.takes.vm_tests))
    }

    #[test]
    fn a_told_record_is_read_only_as_a_small_plain_file() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now();
        let kept = told_record(now.as_second(), 84);
        let said = |sources: &Sources| {
            let fault = sources.told_fault(now);
            (
                takes(sources),
                fault.is_some_and(|why| why.contains("told.json")),
            )
        };
        std::fs::write(&told, &kept).expect("kept");
        assert_eq!(
            said(&sources),
            (Some((84, 6)), false),
            "a record kept says what its queue would start, and nothing is wrong with it"
        );
        std::fs::write(&told, format!("{kept}{}", " ".repeat(64 * 1024))).expect("kept");
        assert_eq!(
            said(&sources),
            (Some((0, 0)), true),
            "one past 64 KiB is never read whole, so it takes none and the node can say why"
        );
        std::fs::remove_file(&told).expect("removed");
        let elsewhere = home.path().join("elsewhere.json");
        std::fs::write(&elsewhere, &kept).expect("kept");
        std::os::unix::fs::symlink(&elsewhere, &told).expect("a link");
        assert_eq!(
            said(&sources),
            (Some((0, 0)), true),
            "a link is never followed, even to a record that would read"
        );
        std::fs::remove_file(&told).expect("removed");
        let made = std::process::Command::new("mkfifo").arg(&told).status();
        assert!(made.is_ok_and(|made| made.success()), "a pipe is made");
        assert_eq!(
            said(&sources),
            (Some((0, 0)), true),
            "a pipe nobody writes is never waited on"
        );
        // Refused for what it is, not for what reading it gave.
        let plain = |sources: &Sources| {
            let fault = sources.told_fault(now);
            fault.is_some_and(|why| why.contains("no plain file"))
        };
        assert!(plain(&sources), "a pipe is refused as no plain file");
        std::fs::remove_file(&told).expect("removed");
        std::fs::create_dir(&told).expect("a folder");
        assert_eq!(
            said(&sources),
            (Some((0, 0)), true),
            "nor is a folder a record"
        );
        assert!(plain(&sources), "a folder is refused as no plain file");
        std::fs::remove_dir(&told).expect("removed");
        assert_eq!(
            said(&sources),
            (Some((0, 0)), true),
            "a record not there may be a queue nobody keeps yet or a file told wrong, so \
             the node can say it isn't there"
        );
    }

    // The line for the node's log carried serde's words whole, which
    // quote what the session wrote, up to 64 KiB of it; and a record of
    // a newer shape whose parts changed read as no record at all.
    #[test]
    fn a_told_record_s_fault_says_its_shape_and_never_quotes_it() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now();
        let fault = |record: &str| {
            std::fs::write(&told, record).expect("kept");
            sources.told_fault(now).expect("a fault")
        };
        let long = "x".repeat(60 * 1024);
        let quoted = fault(&format!(
            r#"{{"v": 1, "heartbeat": "{long}", "room": {{"vms": 6, "builds": 84}}}}"#
        ));
        assert!(
            !quoted.contains("xxxx") && quoted.len() < 512,
            "what the session wrote stays out of the node's log: {} bytes",
            quoted.len()
        );
        let newer = fault(r#"{"v": 2, "heartbeat": "soon", "room": []}"#);
        assert!(
            newer.contains("shape 2"),
            "a newer shape is said as one, whatever became of its parts: {newer}"
        );
        for (record, why) in [
            (
                r#"{"v": 1, "room": {"vms": 6, "builds": 84}}"#,
                "no heartbeat",
            ),
            (r#"{"v": 1, "heartbeat": 7}"#, "no room"),
            ("not a record", "no JSON"),
            (r#"{"heartbeat": 7}"#, "no shape"),
        ] {
            assert!(
                fault(record).contains("no queue's record"),
                "one with {why} is no queue's record"
            );
        }
        // Read by the clock as it goes, after whatever a measure probes
        // first, so each is half a minute clear of the two minutes.
        let kept = |from_now: i64| {
            let heartbeat = jiff::Timestamp::now().as_second() + from_now;
            std::fs::write(&told, told_record(heartbeat, 84)).expect("kept");
            takes(&sources) == Some((84, 6))
        };
        assert_eq!(
            (kept(90), kept(150), kept(-90), kept(-150)),
            (true, false, true, false),
            "a record lapses at two minutes, ahead as behind"
        );
        assert_eq!(
            sources.told_fault(jiff::Timestamp::now()),
            None,
            "and one lapsed is kept by nobody, which is no fault to say"
        );
    }

    #[test]
    fn a_told_record_s_borrower_and_store_age_are_said_beside_its_kernel_s_room() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now();
        let until = jiff::Timestamp::from_second(now.as_second() + 1800)
            .expect("a time")
            .to_string();
        let record = |heartbeat: i64| {
            serde_json::json!({
                "v": 1,
                "at": "2026-11-26T07:30:00.000Z",
                "heartbeat": heartbeat,
                "room": {"vms": 0, "builds": 0,
                    "running": {"run": 1}, "waiting": 0,
                    "runningCores": {"said": 96, "unsaid": 0},
                    "lent": {"to": "osprey", "until": until},
                    "storeMainAge": 5640}
            })
            .to_string()
        };
        std::fs::write(&told, record(now.as_second())).expect("kept");
        let room = measure("tern", &sources).room.expect("its kernel's room");
        assert_eq!(
            (room.lent, room.store_main_age),
            (
                Some(room::Lent {
                    to: "osprey".to_owned(),
                    until: until.clone(),
                }),
                Some(5640)
            ),
            "who holds the room whole and how old its store's main is, as its queue's record says"
        );
        assert_eq!(
            room.memory_available,
            1024 * 1024,
            "beside the memory its kernel says is free"
        );
        std::fs::write(&told, record(now.as_second() - 3600)).expect("kept");
        assert_eq!(
            measure("tern", &sources)
                .room
                .map(|room| (room.lent, room.store_main_age)),
            Some((None, None)),
            "and neither from a record nobody keeps, which says what was"
        );
    }

    #[test]
    fn a_told_record_s_runs_in_hand_are_said_beside_its_kernel_s_room() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now();
        let record = |heartbeat: i64| {
            serde_json::json!({
                "v": 1,
                "at": "2026-11-26T07:30:00.000Z",
                "heartbeat": heartbeat,
                "machine": {"cores": 16, "availableGib": 4096.0},
                "room": {"vms": 6, "builds": 84,
                    "running": {"build": 2}, "waiting": 1,
                    "runningCores": {"said": 48, "unsaid": 0},
                    "waitingCores": {"said": 24, "unsaid": 0}}
            })
            .to_string()
        };
        std::fs::write(&told, record(now.as_second())).expect("kept");
        let room = measure("tern", &sources).room.expect("its kernel's room");
        assert_eq!(
            room.in_hand.map(|in_hand| (
                in_hand.running,
                in_hand.waiting,
                in_hand.cores.said,
                in_hand.waiting_cores.map(|cores| cores.said)
            )),
            Some((2, 1, 48, Some(24))),
            "the heavy runs the room's queue has in hand are said as its harness counts them"
        );
        assert_eq!(
            room.memory_available,
            1024 * 1024,
            "beside the memory its kernel says is free, never the record's"
        );
        std::fs::write(&told, record(now.as_second() - 3600)).expect("kept");
        assert_eq!(
            measure("tern", &sources).room.map(|room| room.in_hand),
            Some(None),
            "and none from a record nobody keeps, which says what ran before"
        );
    }

    #[test]
    fn a_told_record_dated_ahead_is_kept_by_nobody() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now().as_second();
        std::fs::write(&told, told_record(now + 60, 84)).expect("kept");
        assert_eq!(
            takes(&sources),
            Some((84, 6)),
            "a clock a minute ahead of the node's still keeps its queue"
        );
        std::fs::write(&told, told_record(now + 3600, 84)).expect("kept");
        assert_eq!(
            takes(&sources),
            Some((0, 0)),
            "one written an hour ahead would outlive its keeper, so it lapses as one behind"
        );
    }

    #[test]
    fn a_told_record_s_other_parts_are_never_read() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now();
        let record = |v: u64| {
            serde_json::json!({
                "v": v,
                "at": {"not": "a time"},
                "heartbeat": now.as_second(),
                "machine": "whatever a session writes",
                "room": {"vms": 6, "builds": 84}
            })
            .to_string()
        };
        std::fs::write(&told, record(1)).expect("kept");
        assert_eq!(
            (takes(&sources), sources.told_fault(now)),
            (Some((84, 6)), None),
            "what it says of the machine is never parsed, so it can't take away what the \
             queue would start"
        );
        std::fs::write(&told, told_record(now.as_second(), 84)).expect("kept");
        let room = measure("tern", &sources).room.expect("its kernel's room");
        assert_ne!(
            room.said_at, "2026-11-26T07:30:00.000Z",
            "when the room was said is the kernel's reading, not the record's word"
        );
        std::fs::write(&told, record(2)).expect("kept");
        assert_eq!(
            takes(&sources),
            Some((0, 0)),
            "a record of a shape this node doesn't read takes none"
        );
        assert!(
            sources
                .told_fault(now)
                .is_some_and(|why| why.contains("shape")),
            "and the node can say so, since its harness and it have parted"
        );
    }

    #[test]
    fn a_node_told_of_a_queue_reads_its_own_login_s_no_longer() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let felt = a_kernel_feeling_its_room(home.path());
        let (told, own) = (
            home.path().join("told.json"),
            home.path().join("queue.json"),
        );
        let sources = Sources {
            told_queue: Some(told.clone()),
            queue: Some(own.clone()),
            ..felt.clone()
        };
        let now = jiff::Timestamp::now().as_second();
        std::fs::write(&own, told_record(now, 8)).expect("kept");
        let room = measure("tern", &sources).room.expect("its kernel's room");
        assert_eq!(
            (room.takes.builds, room.pressure.cpu.to_bits()),
            (0, 82.0_f64.to_bits()),
            "with the told record unwritten, its own login's fresh one is still left unread"
        );
        std::fs::write(&own, told_record(now - 3600, 8)).expect("kept");
        std::fs::write(&told, told_record(now, 84)).expect("kept");
        assert_eq!(
            takes(&sources),
            Some((84, 6)),
            "nor does its own login's record gone stale say no room any longer"
        );
        let unfelt = Sources {
            procs: home.path().join("no-proc"),
            ..sources.clone()
        };
        assert_eq!(
            takes(&unfelt),
            None,
            "a kernel that can't say its room says none, whatever the told queue would start"
        );
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            serde_json::json!({
                "reach": [], "outlives": [], "costs_money": false, "taints": [],
                "within": {"machine": "osprey", "file": home.path().join("osprey.json")}
            })
            .to_string(),
        )
        .expect("declared");
        let within = Sources {
            declared: Some(declared),
            ..sources
        };
        assert_eq!(
            takes(&within),
            None,
            "and a machine within another has its host's word or none, told or not"
        );
    }

    /// A record as a room's door writes it: no machine, what a run could
    /// ask now as `builds`, and four runs in hand asking 52 cores.
    fn door_record(heartbeat: i64, builds: u32) -> String {
        serde_json::json!({
            "v": 1,
            "at": "2026-12-05T17:26:45.000Z",
            "heartbeat": heartbeat,
            "room": {"vms": 0, "builds": builds,
                "running": {"run": 4}, "waiting": 0,
                "runningCores": {"said": 52, "unsaid": 0},
                "waitingCores": {"said": 0, "unsaid": 0}}
        })
        .to_string()
    }

    /// What the room `sources` measure says its queue would start, the
    /// cores its runs in hand asked and its processor pressure.
    fn started_asked_and_felt(sources: &Sources) -> (u32, Option<u32>, u64) {
        let room = measure("tern", sources).room.expect("its kernel's room");
        (
            room.takes.builds,
            room.in_hand.map(|in_hand| in_hand.cores.said),
            room.pressure.cpu.to_bits(),
        )
    }

    #[test]
    fn a_node_told_of_no_record_reads_the_one_found_in_its_data_home() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let (found, told, own) = (
            home.path().join("found.json"),
            home.path().join("told.json"),
            home.path().join("queue.json"),
        );
        let sources = Sources {
            found_queue: Some(found.clone()),
            queue: Some(own.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now();
        let (kernel, harness) = (82.0_f64.to_bits(), 0.0_f64.to_bits());
        std::fs::write(&own, told_record(now.as_second(), 8)).expect("kept");
        assert_eq!(
            started_asked_and_felt(&sources),
            (8, None, harness),
            "where none is found, its own login's record is read as before"
        );
        let below_a_file = Sources {
            found_queue: Some(own.join("mycelium").join("queue.json")),
            ..sources.clone()
        };
        assert_eq!(
            (
                started_asked_and_felt(&below_a_file),
                below_a_file.told_fault(now)
            ),
            ((8, None, harness), None),
            "as where the name is below a plain file, which holds nothing of that name"
        );
        std::fs::write(&found, door_record(now.as_second(), 44)).expect("kept");
        assert_eq!(
            started_asked_and_felt(&sources),
            (44, Some(52), kernel),
            "one found is read as a told one is: what it takes and has in hand, beside its \
             kernel's room, its own login's left unread"
        );
        assert_eq!(
            sources.told_fault(now),
            None,
            "and nothing is wrong with it"
        );

        let both = Sources {
            told_queue: Some(told.clone()),
            ..sources.clone()
        };
        std::fs::write(&told, told_record(now.as_second(), 21)).expect("kept");
        assert_eq!(
            started_asked_and_felt(&both),
            (21, None, kernel),
            "a record the node is told of is read ahead of one found"
        );
        std::fs::remove_file(&told).expect("removed");
        assert_eq!(
            started_asked_and_felt(&both),
            (0, None, kernel),
            "and where the told one isn't there, the one found doesn't speak in its place"
        );
        assert!(
            both.told_fault(now)
                .is_some_and(|why| why.contains("told.json")),
            "the fault the node can say being the told one's"
        );
    }

    #[test]
    fn a_record_found_that_says_nothing_is_not_passed_over_for_its_login_s() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let (found, own) = (
            home.path().join("found.json"),
            home.path().join("queue.json"),
        );
        let sources = Sources {
            found_queue: Some(found.clone()),
            queue: Some(own.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now();
        let kernel = 82.0_f64.to_bits();
        let faulted = |sources: &Sources| {
            let fault = sources.told_fault(now);
            fault.is_some_and(|why| why.contains("found.json"))
        };
        std::fs::write(&own, told_record(now.as_second(), 8)).expect("kept");

        std::fs::write(&found, door_record(now.as_second() - 3600, 44)).expect("kept");
        assert_eq!(
            started_asked_and_felt(&sources),
            (0, None, kernel),
            "one found that nobody keeps says no runs in hand, and its login's fresh record \
             isn't read in its place, so a door that stopped never reads as an idle room"
        );
        std::fs::write(
            &found,
            format!(
                "{}{}",
                door_record(now.as_second(), 44),
                " ".repeat(64 * 1024)
            ),
        )
        .expect("kept");
        assert_eq!(
            (started_asked_and_felt(&sources), faulted(&sources)),
            ((0, None, kernel), true),
            "nor is one past 64 KiB, which the node can say"
        );
        std::fs::remove_file(&found).expect("removed");
        let elsewhere = home.path().join("elsewhere.json");
        std::fs::write(&elsewhere, door_record(now.as_second(), 44)).expect("kept");
        std::os::unix::fs::symlink(&elsewhere, &found).expect("a link");
        assert_eq!(
            (started_asked_and_felt(&sources), faulted(&sources)),
            ((0, None, kernel), true),
            "a link there is never followed, even to a record that would read"
        );
        std::fs::remove_file(&found).expect("removed");
        std::os::unix::fs::symlink(home.path().join("nowhere.json"), &found).expect("a link");
        assert_eq!(
            (started_asked_and_felt(&sources), faulted(&sources)),
            ((0, None, kernel), true),
            "a link to nothing is still something there"
        );
        std::fs::remove_file(&found).expect("removed");
        std::fs::create_dir(&found).expect("a folder");
        assert_eq!(
            (started_asked_and_felt(&sources), faulted(&sources)),
            ((0, None, kernel), true),
            "and a folder of that name is no record"
        );
        std::fs::remove_dir(&found).expect("removed");
        assert_eq!(
            (started_asked_and_felt(&sources), faulted(&sources)),
            ((8, None, 0.0_f64.to_bits()), false),
            "once nothing is there, its own login's record is read again"
        );
        // A folder that is a link to itself can't be looked in, whoever
        // asks.
        let unlookable = home.path().join("loop");
        std::os::unix::fs::symlink(&unlookable, &unlookable).expect("a link to itself");
        let behind_a_fault = Sources {
            found_queue: Some(unlookable.join("queue.json")),
            ..sources.clone()
        };
        assert_eq!(
            (
                started_asked_and_felt(&behind_a_fault),
                behind_a_fault.told_fault(now).is_some()
            ),
            ((0, None, kernel), true),
            "a name that can't be looked for is taken as there, so a fault of its folder's \
             never has its login's record speak for a door that may be keeping one"
        );
    }

    #[test]
    fn a_machine_declaring_its_processors_is_taken_at_its_word() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            r#"{"reach": [], "outlives": [], "costs_money": true, "taints": [],
                "cores": 3}"#,
        )
        .expect("the configuration is written");
        let machine = measure(
            "trial",
            &Sources {
                home: home.path().to_owned(),
                queue: None,
                told_queue: None,
                found_queue: None,
                disk_guard: None,
                declared: Some(declared),
                reached: home.path().join("reached.json"),
                updated: home.path().join("last.json"),
                taken: home.path().join("taken.json"),
                procs: home.path().join("proc"),
                cgroups: home.path().join("cgroup"),
                busy: false,
            },
        );
        assert_eq!(
            machine.cpu.cores,
            Some(3),
            "the processors it is given, not those it lists"
        );
    }

    #[test]
    fn a_machine_within_another_has_its_hosts_power_while_its_host_says_it() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let host_says = home.path().join("osprey.json");
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            serde_json::json!({
                "reach": [], "outlives": [], "costs_money": false, "taints": [],
                "within": {"machine": "osprey", "file": host_says}
            })
            .to_string(),
        )
        .expect("declared");
        let sources = Sources {
            home: home.path().to_owned(),
            queue: None,
            told_queue: None,
            found_queue: None,
            disk_guard: None,
            declared: Some(declared),
            reached: home.path().join("reached.json"),
            updated: home.path().join("last.json"),
            taken: home.path().join("taken.json"),
            procs: home.path().join("proc"),
            cgroups: home.path().join("cgroup"),
            busy: false,
        };
        // A charge no machine running these tests reads of itself.
        let draining = Power {
            on_battery: true,
            charge: Some(37),
        };
        let says = |at| within::Said {
            at,
            power: Some(draining),
            room: None,
        };

        within::tell(&host_says, &says(jiff::Timestamp::now())).expect("told");
        assert_eq!(
            measure("osprey-linux", &sources).power,
            Some(draining),
            "it is on its battery while its host is"
        );
        assert_eq!(
            power(&sources),
            Some(draining),
            "and its power read alone says so too"
        );
        let long_ago = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
        within::tell(&host_says, &says(long_ago)).expect("told");
        assert_ne!(
            measure("osprey-linux", &sources).power,
            Some(draining),
            "and reads its own once its host has long said nothing"
        );
        assert_ne!(power(&sources), Some(draining), "read alone too");
    }

    #[test]
    fn a_machine_within_another_says_none_of_its_host_s_runs_in_hand() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let host_says = home.path().join("osprey.json");
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            serde_json::json!({
                "reach": [], "outlives": [], "costs_money": false, "taints": [],
                "within": {"machine": "osprey", "file": host_says}
            })
            .to_string(),
        )
        .expect("declared");
        let sources = Sources {
            declared: Some(declared),
            ..a_kernel_feeling_its_room(home.path())
        };
        let hosts = Room {
            in_hand: Some(room::InHand {
                running: 2,
                waiting: 1,
                cores: room::Cores {
                    said: 48,
                    unsaid: 0,
                },
                waiting_cores: None,
                turned_away: None,
                memory: None,
                waiting_memory: None,
            }),
            lent: None,
            store_main_age: None,
            lacks: None,
            ..room::felt(&sources.procs, "2026-11-26T07:30:00Z").expect("a room felt")
        };
        let said = within::Said {
            at: jiff::Timestamp::now(),
            power: None,
            room: Some(hosts.clone()),
        };
        within::tell(&host_says, &said).expect("told");
        assert_eq!(
            measure("osprey-linux", &sources).room,
            Some(Room {
                in_hand: None,
                lent: None,
                store_main_age: None,
                lacks: None,
                ..hosts
            }),
            "its room is its host's, and the runs in hand stay the host's to say, \
             whose queue has them: said by both, they would be counted twice"
        );
    }

    #[test]
    fn a_machine_within_another_says_neither_its_host_s_borrower_nor_its_store_s_age() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let host_says = home.path().join("osprey.json");
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            serde_json::json!({
                "reach": [], "outlives": [], "costs_money": false, "taints": [],
                "within": {"machine": "osprey", "file": host_says}
            })
            .to_string(),
        )
        .expect("declared");
        let sources = Sources {
            declared: Some(declared),
            ..a_kernel_feeling_its_room(home.path())
        };
        let hosts = Room {
            lent: Some(room::Lent {
                to: "kestrel".to_owned(),
                until: "2026-11-26T08:00:00Z".to_owned(),
            }),
            store_main_age: Some(5640),
            ..room::felt(&sources.procs, "2026-11-26T07:30:00Z").expect("a room felt")
        };
        let said = within::Said {
            at: jiff::Timestamp::now(),
            power: None,
            room: Some(hosts.clone()),
        };
        within::tell(&host_says, &said).expect("told");
        assert_eq!(
            measure("osprey-linux", &sources).room,
            Some(Room {
                lent: None,
                store_main_age: None,
                lacks: None,
                ..hosts
            }),
            "its room is its host's, and who borrowed the host and how old the host's \
             store is stay the host's to say, as its runs in hand do"
        );
    }

    #[test]
    fn a_told_record_s_lacks_are_said_beside_its_kernel_s_room() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        let now = jiff::Timestamp::now();
        let record = |heartbeat: i64| {
            serde_json::json!({
                "v": 1,
                "at": "2026-11-26T07:30:00.000Z",
                "heartbeat": heartbeat,
                "room": {"vms": 0, "builds": 0,
                    "running": {"run": 1}, "waiting": 0,
                    "runningCores": {"said": 96, "unsaid": 0},
                    "lacks": "tool-gateway github"}
            })
            .to_string()
        };
        std::fs::write(&told, record(now.as_second())).expect("kept");
        assert_eq!(
            measure("tern", &sources).room.and_then(|room| room.lacks),
            Some(vec!["tool-gateway".to_owned(), "github".to_owned()]),
            "what a session started there would lack, as its queue's record says"
        );
        std::fs::write(&told, record(now.as_second() - 3600)).expect("kept");
        assert_eq!(
            measure("tern", &sources).room.map(|room| room.lacks),
            Some(None),
            "and none of it from a record nobody keeps, which says what was"
        );
    }

    /// Why the room `sources` measure says none of what a session
    /// started there would lack, as any node hears it: by the room's
    /// own words.
    fn lacks_unsaid_of(sources: &Sources) -> Option<String> {
        let room = measure("tern", sources).room.expect("a room felt");
        let said = serde_json::to_value(&room).expect("a room says itself");
        said["lacks_unsaid"].as_str().map(str::to_owned)
    }

    /// Whether `word` is one plain line that holds neither the path
    /// of the record these cases keep nor what they wrote in it.
    fn one_plain_line(word: &str) -> bool {
        !word.contains("told.json")
            && !word.contains("xxxx")
            && word.chars().count() <= 160
            && !word.chars().any(char::is_control)
            && !word.contains(['\u{2028}', '\u{2029}'])
    }

    // The last hole in placement's order of work (2026-12-11): told of
    // a record that says nothing, a room said none of what a session
    // started there would lack and nothing of why, so every node that
    // heard it read a room whose harness says none of it.
    #[test]
    fn a_told_record_that_says_nothing_has_its_room_say_why_its_lacks_go_unsaid() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let told = home.path().join("told.json");
        let sources = Sources {
            told_queue: Some(told.clone()),
            ..a_kernel_feeling_its_room(home.path())
        };
        assert_eq!(
            lacks_unsaid_of(&sources).as_deref(),
            Some(
                "its queue's record isn't there: no queue keeps it yet, or this node was \
                 told the wrong file"
            ),
            "a record not there, as after a boot until its keeper first writes it"
        );
        let now = || jiff::Timestamp::now().as_second();
        let long = "x".repeat(60 * 1024);
        for (record, why) in [
            ("not a record".to_owned(), "is no queue's record"),
            (
                r#"{"v": 2, "heartbeat": "soon", "room": []}"#.to_owned(),
                "is of shape 2",
            ),
            (
                r#"{"v": 1, "room": {"vms": 6, "builds": 84}}"#.to_owned(),
                "says no heartbeat or no room",
            ),
            (
                format!(r#"{{"v": 1, "heartbeat": "{long}", "room": {{"vms": 6, "builds": 84}}}}"#),
                "is no queue's record",
            ),
            (
                format!("{}{}", told_record(now(), 84), " ".repeat(64 * 1024)),
                "is larger than 64 KiB",
            ),
        ] {
            std::fs::write(&told, &record).expect("kept");
            let word = lacks_unsaid_of(&sources).unwrap_or_default();
            assert!(
                word.starts_with("its queue's record ")
                    && word.contains(why)
                    && one_plain_line(&word),
                "one that {why} says so in one line, its path and what it holds left \
                 out: {word:?}"
            );
        }
        std::fs::remove_file(&told).expect("removed");
        std::fs::create_dir(&told).expect("a folder");
        let folder = lacks_unsaid_of(&sources).unwrap_or_default();
        assert!(
            folder.contains("is no plain file") && one_plain_line(&folder),
            "a folder in its place is said as no plain file: {folder:?}"
        );
        std::fs::remove_dir(&told).expect("removed");
        for from_now in [-3600, -86_400, 3600] {
            std::fs::write(&told, told_record(now() + from_now, 84)).expect("kept");
            assert_eq!(
                lacks_unsaid_of(&sources).as_deref(),
                Some("its queue's record wasn't kept within two minutes"),
                "one nobody keeps says so in words that hold no age and no time, so \
                 what keeps the room's row finds the same word at every look"
            );
        }
        std::fs::write(&told, told_record(now(), 84)).expect("kept");
        assert_eq!(
            (
                lacks_unsaid_of(&sources),
                measure("tern", &sources).room.map(|room| room.lacks)
            ),
            (None, Some(None)),
            "a record kept that leaves out what a session would lack, as an older \
             harness writes it, says none of it and nothing of why"
        );
        let lacking = serde_json::json!({
            "v": 1,
            "at": "2026-11-26T07:30:00.000Z",
            "heartbeat": now(),
            "room": {"vms": 0, "builds": 0, "lacks": "github"}
        });
        std::fs::write(&told, lacking.to_string()).expect("kept");
        assert_eq!(
            (
                lacks_unsaid_of(&sources),
                measure("tern", &sources).room.and_then(|room| room.lacks)
            ),
            (None, Some(vec!["github".to_owned()])),
            "nor does one that says what a session would lack"
        );
        assert_eq!(
            lacks_unsaid_of(&a_kernel_feeling_its_room(home.path())),
            None,
            "and a node told of no record says nothing of one: its room is its own \
             to feel"
        );
    }

    #[test]
    fn a_machine_within_another_says_nothing_of_what_its_host_lacks() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let host_says = home.path().join("osprey.json");
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            serde_json::json!({
                "reach": [], "outlives": [], "costs_money": false, "taints": [],
                "within": {"machine": "osprey", "file": host_says}
            })
            .to_string(),
        )
        .expect("declared");
        let sources = Sources {
            declared: Some(declared),
            ..a_kernel_feeling_its_room(home.path())
        };
        let hosts = Room {
            lacks: Some(vec!["delta".to_owned()]),
            ..room::felt(&sources.procs, "2026-11-26T07:30:00Z").expect("a room felt")
        };
        let said = within::Said {
            at: jiff::Timestamp::now(),
            power: None,
            room: Some(hosts.clone()),
        };
        within::tell(&host_says, &said).expect("told");
        assert_eq!(
            measure("osprey-linux", &sources).room,
            Some(Room {
                lacks: None,
                ..hosts.clone()
            }),
            "its room is its host's, and what a session on the host would lack stays \
             the host's to say: a session within is fed by the machine within"
        );
        // Its own queue's record is where its own harness says what a
        // session within would lack, which no word of its host's says.
        let queue = home.path().join("queue.json");
        std::fs::write(
            &queue,
            serde_json::json!({
                "v": 1,
                "at": "2026-11-26T07:30:00.000Z",
                "heartbeat": jiff::Timestamp::now().as_second(),
                "machine": {"cores": 16, "availableGib": 23.5,
                    "pressure": {"cpu": 4.0, "memory": 0.0, "io": 0.0}, "vms": 0},
                "room": {"vms": 1, "builds": 8, "lacks": "tool-gateway"},
                "quiet": null,
                "jobs": []
            })
            .to_string(),
        )
        .expect("kept");
        let sources = Sources {
            queue: Some(queue),
            ..sources
        };
        assert_eq!(
            measure("osprey-linux", &sources).room,
            Some(Room {
                lacks: Some(vec!["tool-gateway".to_owned()]),
                ..hosts.clone()
            }),
            "and what a session within would lack is its own record's to say, beside \
             its host's room"
        );
        // Told of a record another account keeps, a machine within
        // another reads neither that one nor its own login's: it says
        // no room of its own once told, so nothing of what it lacks.
        let told = home.path().join("told.json");
        std::fs::copy(home.path().join("queue.json"), &told).expect("kept");
        let within_told = |told: Option<PathBuf>| Sources {
            declared: Some(home.path().join("declared.json")),
            queue: Some(home.path().join("queue.json")),
            told_queue: told,
            ..a_kernel_feeling_its_room(home.path())
        };
        assert_eq!(
            measure("osprey-linux", &within_told(Some(told))).room,
            Some(Room {
                lacks: None,
                ..hosts.clone()
            }),
            "told of a record, it says none of what a session within would lack"
        );
        // And where its host's word says no room, it says none, and
        // with it nothing of what it lacks.
        let roomless = within::Said {
            at: jiff::Timestamp::now(),
            power: None,
            room: None,
        };
        within::tell(&host_says, &roomless).expect("told");
        assert_eq!(
            measure("osprey-linux", &within_told(None)).room,
            None,
            "its host saying no room, it says no room, whatever its own record lacks"
        );
    }

    // Why a host's room says none of what it lacks is a word of the
    // host's queue: a session within is fed by the machine within,
    // whose own record says none while it is told of none.
    #[test]
    fn a_machine_within_another_says_nothing_of_why_its_hosts_lacks_go_unsaid() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let host_says = home.path().join("osprey.json");
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            serde_json::json!({
                "reach": [], "outlives": [], "costs_money": false, "taints": [],
                "within": {"machine": "osprey", "file": host_says}
            })
            .to_string(),
        )
        .expect("declared");
        let sources = Sources {
            declared: Some(declared),
            ..a_kernel_feeling_its_room(home.path())
        };
        let felt = room::felt(&sources.procs, "2026-11-26T07:30:00Z").expect("a room felt");
        // As the host's node says it: by the room's own words.
        let mut hosts = serde_json::to_value(&felt).expect("a room says itself");
        hosts["lacks_unsaid"] = serde_json::json!("its queue's record isn't there");
        let said = within::Said {
            at: jiff::Timestamp::now(),
            power: None,
            room: Some(serde_json::from_value(hosts).expect("a room still")),
        };
        within::tell(&host_says, &said).expect("told");
        let room = measure("osprey-linux", &sources)
            .room
            .expect("its host's room");
        let says = serde_json::to_value(&room).expect("a room says itself");
        assert_eq!(
            (&says["lacks_unsaid"], room.memory_available),
            (&serde_json::Value::Null, felt.memory_available),
            "its room is its host's, and why the host's says none of what it lacks \
             stays the host's to say"
        );
    }

    #[test]
    fn a_machine_says_how_its_last_update_ended() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let sources = Sources {
            home: home.path().to_owned(),
            queue: None,
            told_queue: None,
            found_queue: None,
            disk_guard: None,
            declared: Some(home.path().join("declared.json")),
            reached: home.path().join("reached.json"),
            updated: home.path().join("last.json"),
            taken: home.path().join("taken.json"),
            procs: home.path().join("proc"),
            cgroups: home.path().join("cgroup"),
            busy: false,
        };
        assert_eq!(
            measure("tern", &sources).updated,
            None,
            "unknown before its updater keeps an ending"
        );
        assert_eq!(
            measure("tern", &sources).taken,
            None,
            "and before it keeps how a take ended"
        );
        // How its last take ended is said as its node kept it.
        let take = crate::take::Take {
            kind: crate::take::Kind::Mycelium,
            path: "/nix/store/abc-mycelium".into(),
            onward: crate::take::Onward::No,
            named: false,
        };
        let why = Some("its health failed: no node answers".to_owned());
        let taken = crate::take::Taken::now(&take, crate::take::POINTED_BACK, why);
        crate::take::keep(&sources.taken, &taken);
        let said = measure("tern", &sources).taken;
        assert_eq!(
            said,
            Some(taken.value()),
            "then its kind, its path, how it ended and why, as its `taken` fact"
        );
        assert_eq!(
            said.map(|said| said["ended"].clone()),
            Some(serde_json::json!("pointed back"))
        );
        // Its updater says when it ended, so the file's time isn't asked.
        let done = serde_json::json!({"step": "done", "commit": "c0ffee",
            "applied": "next-boot", "restart": "a new kernel", "restarted": [],
            "at": "2026-11-08T23:40:00Z"});
        std::fs::write(&sources.updated, done.to_string()).expect("kept");
        assert_eq!(
            measure("tern", &sources).updated,
            Some(done),
            "then as its updater kept it, a restart it waits on included"
        );
    }

    #[test]
    fn a_realm_measures_nothing_a_machine_declares_of_another() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let declared = home.path().join("declared.json");
        std::fs::write(
            &declared,
            r#"{"reach": [], "outlives": [], "costs_money": false, "taints": [],
                "agents": {"work": "pi", "personal": "pi-claude"}}"#,
        )
        .expect("the configuration is written");
        let sources = Sources {
            home: home.path().to_owned(),
            queue: None,
            told_queue: None,
            found_queue: None,
            disk_guard: None,
            declared: Some(declared),
            reached: home.path().join("reached.json"),
            updated: home.path().join("last.json"),
            taken: home.path().join("taken.json"),
            procs: home.path().join("proc"),
            cgroups: home.path().join("cgroup"),
            busy: false,
        };
        let agents = measure_in("skiff", "work", &sources)
            .declared
            .map(|said| said.agents);
        assert_eq!(
            agents,
            Some(BTreeMap::from([("work".to_owned(), "pi".to_owned())])),
            "the work realm hears what work's sessions start with, and of no other realm"
        );
    }
}
