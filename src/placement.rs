//! Placement: which machine of the realm work should go to, judged from
//! what each machine last said it is. Work names what it needs, what it
//! would prefer, and the taints it tolerates; the answer is the machine
//! it goes to, that it waits, or that it can't go anywhere, with each
//! machine's reasons.
//!
//! A machine's taints are those its configuration declares and those its
//! conditions set while they last: running on its battery, running on it
//! below the mark at which it is let sleep, which refuses all new work,
//! being past its queue's memory or processor limit, its processors
//! saturated, its disk filling, or its room saying it lacks a thing a
//! session started there needs, which refuses all new work too. A taint
//! that refuses keeps work off a
//! machine. Those that qualify rank in tiers: heard lately and neither
//! past a limit of its queue's nor saturated, then past a limit, then
//! saturated, then those whose room hasn't been said lately, with a
//! machine its configuration keeps lively after every other heard one
//! with room or over, and past its ceiling after every heard one. Within a
//! tier, machines are ranked by the preferences each meets,
//! then by their [`headroom`], where each taint that would rather not is
//! only a weight, and one of those near the best is chosen at random. A
//! start this node placed counts against its machine
//! until the machine's room shows it ([`Starts`]), so a burst spreads.
//!
//! Where the best and every machine near it cost money, the draw is
//! among machines that cost money instead, tightest first: the one with
//! the least headroom that still keeps [`KEEPS_WEIGHT`] of it, and those
//! near it. Such a machine is paid for by being up, so filling one and
//! leaving another to empty is what lets that other go. Only a machine
//! with room of every kind is filled so: one that minds nothing, keeps
//! [`KEEPS_PART`] of its memory and of its processors, and has taken
//! fewer than [`PACKS_AT_ONCE`] starts its room doesn't yet show. Where
//! none is, the one with the most room takes the work, as among the
//! person's own machines, which is the sign another is needed. A machine
//! of the person's own near the best keeps its share of the draw.
//!
//! Where no machine of the realm takes work, an offer may
//! ([`to_make`]): each is judged by the facts its provider promises, the
//! same way, and what isn't promised meets no need.
//!
//! Placement only chooses. Whether work starts is the machine's to say
//! when it is asked, by its own queue and its own taints, so nothing here
//! fits work against the room a machine has: its room only ranks it.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::hash::{BuildHasher, RandomState};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::awake;
use crate::declared::Declared;
use crate::declared::{Effect, Lively, Taint};
use crate::disk::Band;
use crate::facts::{AcceleratorKind, HeldFor, Machine, Readiness};
use crate::guarded::Guarded;
use crate::offer::Offer;
use crate::room::{Limit, Room};

/// The key a worker's refusal carries: a machine lent or paid for takes
/// only work that names it.
pub const WORKER: &str = "worker";

/// Work to be placed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Work {
    /// What a machine must be to take it.
    #[serde(default)]
    pub needs: Vec<Need>,
    /// What it would rather a machine were, most wanted first.
    #[serde(default)]
    pub prefers: Vec<Need>,
    /// The keys of the taints it doesn't mind.
    #[serde(default)]
    pub tolerates: Vec<String>,
    /// Whether it may wait for a machine out of reach to come back.
    #[serde(default)]
    pub may_wait: bool,
    /// How long it runs, where it says: a machine that leaves before then
    /// is passed over, as one that has left always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lasts: Option<jiff::SignedDuration>,
    /// The fence a session started for it declares it runs in, where its
    /// asker says: never looser than the agent fence, and only ever
    /// raising the node's judgement of an agent, never lowering it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "declared_or_none"
    )]
    pub fence: Option<DeclaredFence>,
}

/// The fence a start declares its session runs in, and what declared it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredFence {
    /// Which fence.
    pub kind: FenceKind,
    /// What declared it.
    pub from: FenceFrom,
}

/// A fence a start may declare: none looser than the agent fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FenceKind {
    /// The agent fence.
    Fence,
    /// The strict fence.
    Strict,
}

impl From<FenceKind> for crate::declared::Kind {
    fn from(kind: FenceKind) -> Self {
        match kind {
            FenceKind::Fence => Self::Fence,
            FenceKind::Strict => Self::Strict,
        }
    }
}

/// What declared a start's fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FenceFrom {
    /// The spawn that asked for the start.
    Spawn,
    /// The README of the quest it works on.
    Quest,
    /// Nothing: the fence the asker's harness runs it in by default,
    /// said for the record, which vouches for nothing.
    Default,
    /// A source this build doesn't know, as a newer asker may name one.
    /// What declared a fence moves nothing, since a declaration only
    /// ever raises, so its kind still counts.
    #[serde(other)]
    Unknown,
}

/// A declared fence in the shape this build reads, or none: one naming a
/// kind it doesn't know, as a newer asker or node may say it, is passed
/// over, as a node older than the field passes it over, rather than
/// refusing the ask or the line it is in. One naming a kind it knows
/// keeps it whatever it says of its source, a source left out, null or
/// not a word among them ([`FenceFrom::Unknown`]), since a source moves
/// nothing and a kind only ever raises.
///
/// # Errors
///
/// Only where what is said can't be read at all.
pub fn declared_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<DeclaredFence>, D::Error> {
    let Some(declared) = Option::<serde_json::Value>::deserialize(said)? else {
        return Ok(None);
    };
    let Some(kind) = read_field::<FenceKind>(&declared, "kind") else {
        return Ok(None);
    };
    let from = read_field(&declared, "from").unwrap_or(FenceFrom::Unknown);
    Ok(Some(DeclaredFence { kind, from }))
}

/// `field` of `declared`, where it is there and reads as a `T`.
fn read_field<T: serde::de::DeserializeOwned>(
    declared: &serde_json::Value,
    field: &str,
) -> Option<T> {
    serde_json::from_value(declared.get(field)?.clone()).ok()
}

impl Work {
    /// Whether this work doesn't mind the taint keyed `key`.
    #[must_use]
    pub fn tolerating(&self, key: &str) -> bool {
        self.tolerates.iter().any(|tolerated| {
            tolerated == key || (tolerated == DISK_FILLING_BEFORE && key == DISK_FILLING)
        })
    }

    /// This work as it is asked of the machine already chosen for it,
    /// with only the needs and preferences its node can read, as
    /// [`Need::crosses`] says: a node that can't read one drops the link
    /// rather than answer, and once a machine is chosen a preference
    /// changes nothing.
    #[must_use]
    pub fn asked_there(mut self) -> Self {
        self.needs.retain(|need| need.crosses(true));
        self.prefers.retain(|need| need.crosses(false));
        self
    }
}

impl Need {
    /// Whether this need, `needed` or only preferred, goes with work asked
    /// of the machine already chosen for it. Each need is named here, so a
    /// new one says whether a node from before it, which can't read it,
    /// may have been chosen.
    fn crosses(&self, needed: bool) -> bool {
        match self {
            Self::Machine(_)
            | Self::System(_)
            | Self::Arch(_)
            | Self::Reach(_)
            | Self::Accelerator(_) => true,
            // Only a node that names its kit, and so reads a tool, can
            // have been chosen for a tool it needs; one preferred may
            // have chosen any node.
            Self::Tool(_) => needed,
            // Met here, by the machine's declaration or its make, while a
            // made machine's node may be too old to read it. The need for
            // itself that the machine's node adds names it as the worker
            // it is. A cutter of trees is preferred only by the node
            // placing a start carrying a zone, for that start alone.
            // Cores and memory are met here too, from what the machine's
            // room said of its runs in hand: its own node may be too old
            // to read them, and its queue takes the run or turns it away
            // whatever was read here. Another machine than one named is
            // met here as well, by the name of the machine chosen.
            Self::Cloud | Self::Trees | Self::Cores(_) | Self::Memory(_) | Self::Other(_) => false,
        }
    }
}

/// Something a machine is, which work can need or prefer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    /// This machine, by name.
    Machine(String),
    /// Its kind of system, such as `linux` or `macos`.
    System(String),
    /// Its architecture, such as `x86_64` or `aarch64`.
    Arch(String),
    /// A network it reaches, as its configuration declares.
    Reach(String),
    /// A kind of accelerator it has.
    Accelerator(AcceleratorKind),
    /// A tool its realm's kit holds, by name, such as `gcloud`: a machine
    /// whose node names no kit hasn't said, as with any unsaid fact.
    Tool(String),
    /// A machine in the cloud: one linked that costs money, or one a
    /// provider makes for it. It names a worker, so a worker's refusal of
    /// work that names none doesn't refuse it.
    Cloud,
    /// A machine that cuts a start a tree of its own, as its declaration
    /// says ([`Declared::trees`]): preferred by a start carrying a zone,
    /// so its zone is cut where one can be.
    Trees,
    /// A machine with this many of its cores free: those neither said by
    /// the heavy runs its queue has in hand ([`crate::room::InHand`]) nor
    /// busy now ([`cores_free`]). Unknown of a machine whose room says no
    /// runs in hand, so needed it keeps a run off such a machine, and
    /// preferred it sends a run first to one known to have them. Unknown
    /// of every machine not yet made, so none is made for it. Never none:
    /// work that takes no core names no need of them.
    Cores(std::num::NonZeroU32),
    /// A machine with this many GiB of its memory free: what neither
    /// it uses now nor the heavy runs its queue has in hand said
    /// ([`crate::room::InHand`]), a fifth of it kept back
    /// ([`memory_free`]). Unknown where cores are: of a machine whose
    /// room says no runs in hand, so needed it keeps a run off such a
    /// machine, and of every machine not yet made, so none is made
    /// for it. Never none: work that takes no memory to speak of names
    /// no need of it.
    Memory(std::num::NonZeroU32),
    /// Any machine but this one, by name: what a run asks as it is asked
    /// again once this machine's queue turned it away, so it is placed
    /// on the next. Unknown of every machine not yet made, so none is
    /// made for it: it passes over a machine standing, and is no lever
    /// to rent a new one beside it.
    Other(String),
}

/// Where work goes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    /// To `machine`; every other machine is in `passed`, with why.
    Placed {
        /// The machine chosen.
        machine: String,
        /// Each machine passed over, and why.
        passed: Vec<Miss>,
    },
    /// Nowhere now, but a machine out of reach would do once it is back.
    Pending {
        /// Each machine, and why not now.
        misses: Vec<Miss>,
    },
    /// Nowhere the realm has.
    Refused {
        /// Each machine, and why not.
        misses: Vec<Miss>,
    },
}

/// Why work didn't go to a machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Miss {
    /// The machine.
    pub machine: String,
    /// Each reason.
    pub because: Vec<Because>,
}

/// A reason work didn't go to a machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Because {
    /// It isn't what the work needs.
    Lacks(Need),
    /// Whether it is what the work needs isn't known.
    Unknown(Need),
    /// A taint it carries refuses the work.
    Refuses(Taint),
    /// A taint would rather not, and another machine qualified.
    RatherNot(Taint),
    /// It was a lesser choice than the one chosen.
    Ranked,
    /// No link reaches it now.
    Unreachable,
    /// It is stopped on purpose, since this time where it says one, so
    /// no link reaches it until someone starts it.
    Stopped(Option<jiff::Timestamp>),
    /// It leaves at this time, before the work would end.
    LeavesFirst(jiff::Timestamp),
    /// One made would live only this long, ending before the work would.
    LivesOnly(jiff::SignedDuration),
    /// Its room hasn't been said lately, so it earns no headroom.
    Unheard,
    /// It holds as many sessions as it holds at most, counting the starts
    /// placed there that it doesn't yet show.
    Full(u32),
}

impl fmt::Display for Need {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Need::Machine(name) => write!(f, "machine {name}"),
            Need::System(system) => write!(f, "system {system}"),
            Need::Arch(arch) => write!(f, "arch {arch}"),
            Need::Reach(network) => write!(f, "reach {network}"),
            Need::Accelerator(AcceleratorKind::Gpu) => write!(f, "a gpu"),
            Need::Accelerator(AcceleratorKind::Npu) => write!(f, "an npu"),
            Need::Tool(tool) => write!(f, "tool {tool}"),
            Need::Cloud => write!(f, "a cloud machine"),
            Need::Trees => write!(f, "a machine cutting trees"),
            Need::Cores(asked) if asked.get() == 1 => write!(f, "1 core free"),
            Need::Cores(asked) => write!(f, "{asked} cores free"),
            Need::Memory(asked) => write!(f, "{asked} GiB of memory free"),
            Need::Other(name) => write!(f, "a machine other than {name}"),
        }
    }
}

impl fmt::Display for Because {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Because::Lacks(Need::Machine(name)) => write!(f, "isn't {name}"),
            Because::Lacks(Need::Cloud) => write!(f, "isn't a cloud machine"),
            Because::Lacks(Need::Other(_)) => write!(f, "is the machine it asks another than"),
            Because::Lacks(need) => write!(f, "lacks {need}"),
            Because::Unknown(need) => write!(f, "hasn't said {need}"),
            Because::Refuses(taint) => write!(f, "refuses: {}", taint.why),
            Because::RatherNot(taint) => write!(f, "would rather not: {}", taint.why),
            Because::Ranked => write!(f, "ranked lower"),
            Because::Unreachable => write!(f, "is out of reach"),
            Because::Stopped(Some(since)) => write!(f, "is stopped, since {since}"),
            Because::Stopped(None) => write!(f, "is stopped"),
            Because::LeavesFirst(at) => write!(f, "leaves at {at}, before the work ends"),
            Because::LivesOnly(lives) => {
                write!(f, "would live only {lives:#}, ending before the work")
            }
            Because::Unheard => write!(f, "hasn't said its room lately"),
            Because::Full(most) => write!(f, "holds the {most} sessions it holds at most"),
        }
    }
}

/// Each machine's reasons, in words a person reads: `skiff lacks system
/// macos; tern is out of reach`.
#[must_use]
pub fn said(misses: &[Miss]) -> String {
    if misses.is_empty() {
        return "the realm knows no machine".to_owned();
    }
    misses
        .iter()
        .map(|miss| {
            let reasons: Vec<String> = miss.because.iter().map(ToString::to_string).collect();
            format!("{} {}", miss.machine, reasons.join(", "))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The key of the taint a machine on its battery carries.
pub const ON_BATTERY: &str = "on-battery";

/// The key of the taint a machine on its battery below the mark carries
/// (`awake::LOW_CHARGE`), which takes no new work, as it is let sleep.
pub const LOW_BATTERY: &str = "low-battery";

/// The key of the taint a machine past its queue's memory limit carries.
pub const MEMORY_PRESSURE: &str = "memory-pressure";

/// The key of the taint a machine whose home's disk is past healthy
/// carries: filling, nearly full or critically full.
pub const DISK_FILLING: &str = "disk-filling";

/// The key [`DISK_FILLING`] had before, by which work still tolerates it:
/// disk pressure is waiting on the disk, not how full it is.
pub const DISK_FILLING_BEFORE: &str = "disk-pressure";

/// The key of the taint a machine whose processors are saturated carries:
/// as its room's own node judged them (a [`Saturation`]), or at
/// [`SATURATED_PRESSURE`] or more where its room says no verdict. It goes after
/// every machine that isn't, so work goes to one that can run it at once,
/// and never refuses work, since every machine saturated still runs what
/// it must somewhere. A machine declaring it for itself ranks saturated
/// while its room is heard, as one declaring `memory-pressure` ranks over:
/// a key means one thing whoever sets it.
pub const CPU_SATURATED: &str = "cpu-saturated";

/// The processor pressure, in percent of the last ten seconds, at which a
/// machine's processors are saturated where its room says no verdict of
/// its node's, as an older node's doesn't: so much waits on them that a
/// session started there is slow for everyone on it.
pub const SATURATED_PRESSURE: f64 = 80.0;

/// The processor pressure at which a node judges its machine's processors
/// saturated, for a [`Saturation`].
pub const SATURATES_AT: f64 = 85.0;

/// The processor pressure a machine its node judges saturated must fall
/// under before it isn't. The band from here to [`SATURATES_AT`] sits
/// about [`SATURATED_PRESSURE`], so a machine is held saturated about as
/// often as the line alone holds it, while one whose ten-second reading
/// swings about the line, as it does under bursty work, isn't judged
/// saturated and then not with each reading, sending each ask elsewhere.
pub const UNSATURATES_UNDER: f64 = 75.0;

/// Whether a machine's processors are saturated, as its own node judges
/// them across its measures: saturated from [`SATURATES_AT`] until under
/// [`UNSATURATES_UNDER`], and between the two as it was last judged. Its
/// node says the verdict in its room, so every node places by the same
/// one and a replay reads what was decided.
#[derive(Debug, Default)]
pub struct Saturation(Mutex<bool>);

impl Saturation {
    /// Whether processors at `cpu` pressure are saturated, given what this
    /// judged last. A pressure that is no number changes nothing.
    pub fn judge(&self, cpu: f64) -> bool {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if cpu >= SATURATES_AT {
            *held = true;
        } else if cpu < UNSATURATES_UNDER {
            *held = false;
        }
        *held
    }

    /// Says this machine's verdict in `room`, its room as just measured.
    /// A host's room told to a machine within it keeps the host's verdict,
    /// where the host said one. No room, or a host's verdict, forgets this
    /// one's, so a reading of its own after either is never judged by one
    /// from before it.
    pub fn say(&self, room: Option<&mut Room>) {
        match room {
            Some(room) if room.saturated.is_none() => {
                room.saturated = Some(self.judge(room.pressure.cpu));
            }
            Some(_) | None => self.forget(),
        }
    }

    /// Forgets the verdict, so the next is judged afresh.
    fn forget(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = false;
    }
}

/// Whether `room` is saturated: as its node judged it, or by the line
/// where a node too old to judge said none.
fn saturated(room: &Room) -> bool {
    room.saturated
        .unwrap_or(room.pressure.cpu >= SATURATED_PRESSURE)
}

/// The key of the taint a machine whose home's disk is critically full
/// carries, which takes no work: what it starts would fail to write.
pub const DISK_FULL: &str = "disk-full";

/// What the key of a taint begins with that a machine carries for each
/// thing its room says a session started there would lack in its first
/// minute ([`Room::lacks`]), the thing's name after it, as
/// `lacks-tool-gateway`: each takes no start, since a session placed
/// there would start and fail, and a start that needs none of a thing
/// tolerates it by its key. A run is kept off by none of them
/// ([`as_a_run_meets`]): it starts no session. No name a room may
/// say makes [`LACKS_FOLDER`], which is the node's own
/// ([`crate::room::Room::lacks`]).
pub const LACKS: &str = "lacks-";

/// The key of the taint a machine carries while its room says why it
/// says none of what a session started there would lack
/// ([`Room::lacks_unsaid`]): its node is told of a queue's record that
/// isn't there, can't be read or wasn't kept, as a room is from its
/// boot until its keeper's first record and where its keeper stopped.
/// It would rather not take a start, carry or eased session, so one
/// goes to a room that says what it lacks where any will take it, and
/// lands there still where none will: it refuses nothing and nothing
/// waits for it, so keepers stopped on every room at once cost no
/// start. A run meets none of it ([`as_a_run_meets`]).
pub const ROOM_UNSAID: &str = "room-unsaid";

/// The key of the refusal an agent's work meets on a machine whose ground
/// is looser than where it asks, which would refuse to run it there.
pub const LOOSER_GROUND: &str = "looser-ground";

/// The key of the refusal an agent's run meets on a machine whose fence
/// for it names no way to run a command, which would refuse it there.
pub const RUNS_NOTHING: &str = "runs-nothing";

/// The key of the refusal an agent's held start meets on a Mac, whose
/// holder starts it outside any fence.
pub const LIFTS_FENCE: &str = "lifts-fence";

/// The key of the refusal a start meets, for the rest of its placing, on
/// a machine that answered it hasn't the folder the start names.
pub const LACKS_FOLDER: &str = "lacks-folder";

/// The key of the taint a machine past its queue's processor limit carries.
pub const CPU_PRESSURE: &str = "cpu-pressure";

/// The key of the taint a machine kept lively ([`Declared::kept_lively`])
/// carries past its ceiling, which ranks it over, as being past a limit
/// of its queue's does.
pub const KEPT_LIVELY: &str = "kept-lively";

/// The key of the taint a machine being emptied carries, as `prefer_not`.
/// Besides weighing as any such taint, it orders machines ahead of
/// headroom: of machines ranked alike, meeting the same preferences and
/// with kits weighed as new, one cordoned goes after every one that isn't,
/// however idle it is and however loaded they are within their room.
/// It yields to all that is ordered before headroom, so emptying a
/// machine leaves no work worse placed by any of it: a cordoned machine
/// heard with room still goes before one kept lively, over, saturated
/// or unheard, takes a run whose cores are free only there, work that
/// prefers what only it has, and work that weighs kits where its kit is
/// newest.
/// It refuses nothing placement places, so no machine is made for it;
/// only a look easing a machine carries no session to one cordoned
/// (`carry::ease`). Said as `never`, the key refuses as any taint does.
pub const CORDONED: &str = "cordoned";

/// How long a start placed counts against its machine at most, where its
/// room isn't said after it sooner.
pub const STARTS_COUNT_FOR: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

/// How long after a start its machine's room must be said to show it: a
/// room is said every few seconds here, sooner than a session begun can
/// register or load its machine, and a burst of spawns on 17 Nov showed
/// its sessions within about sixteen seconds of being asked.
pub const A_START_SHOWS_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_secs(30);

/// How old a machine's room may be and still earn it headroom: three of
/// the minutes a link carries another machine's facts in, so one gone
/// quiet never wins on what it said long ago.
pub const ROOM_HEARD_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_mins(3);

/// How far below the best headroom a machine may be and still be chosen at
/// random beside it.
pub const NEAR_BEST: f64 = 0.05;

/// What a processor's whole headroom is worth: all of it free of pressure.
pub const CPU_WEIGHT: f64 = 1.0;

/// What a machine's whole memory free is worth.
pub const MEMORY_WEIGHT: f64 = 1.0;

/// What a machine's whole disk free is worth.
pub const DISK_WEIGHT: f64 = 0.5;

/// What each start a core carries costs, while its machine's room doesn't
/// show it yet.
pub const SESSION_WEIGHT: f64 = 0.5;

/// What each session running a turn costs a core it runs on. What it
/// uses already shows in its machine's room, as processor and memory
/// taken, so this weighs only the burst it may make before the next
/// reading: at the start weight, 40 sessions mostly waiting on a model
/// cost a 16-core machine more than its whole processor headroom, and
/// sent work to a machine whose processors were busier.
pub const RUNNING_WEIGHT: f64 = 0.1;

/// What each taint that would rather not costs, beside those that say a
/// machine is over, which rank it after every machine that isn't.
pub const RATHER_NOT_WEIGHT: f64 = 1.0;

/// What a disk filling costs, beside one nearly or critically full, which
/// costs as any taint that would rather not: a guard clearing what has
/// waited a while is no reason to keep work off.
pub const FILLING_WEIGHT: f64 = 0.25;

/// How much headroom a machine that costs money still has when it is the
/// tightest one taken: 1.0 of the 2.5 a whole room weighs, by judgement
/// until kept placements say better. It moves up where the machines
/// filled go over a limit or saturate soon after, and down where
/// machines stand mostly empty.
pub const KEEPS_WEIGHT: f64 = 1.0;

/// The least share of its memory, and of its processors, a machine that
/// costs money has free when it is the tightest one taken: a quarter of
/// each, by judgement. Headroom is one sum, so without this a machine
/// with idle processors and free disk would be filled until no memory is
/// left, and its queue says it is past its memory limit only under a
/// fifth.
pub const KEEPS_PART: f64 = 0.25;

/// The most starts its room doesn't yet show that a machine that costs
/// money may carry and still be the tightest one taken, so a burst moves
/// on to the next tightest after this many: what a start costs a machine's
/// headroom falls with its cores, and a room says what it took only
/// [`A_START_SHOWS_AFTER`] on, so on a large machine the sum alone would
/// let scores land unseen. It bounds one node's starts; each node counts
/// its own.
pub const PACKS_AT_ONCE: u32 = 4;

/// What each part of a machine's room is worth to placing, and how near
/// the best a machine may be and still be drawn: the one set of knobs a
/// replay of kept placements varies to tune placing. A set read with
/// [`Weights::read`] takes the starting weight for each it leaves out, so a
/// candidate names only the knob it turns; one deserialized as a record's
/// does too, but for `running` and `keeps`, which it leaves none, as a
/// record kept before each was said was weighed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weights {
    /// What a processor's whole headroom is worth.
    pub cpu: f64,
    /// What a machine's whole memory free is worth.
    pub memory: f64,
    /// What a machine's whole disk free is worth.
    pub disk: f64,
    /// What each start a core carries costs, and each session running
    /// where `running` says none.
    pub session: f64,
    /// What each session running a turn costs a core; none in weights
    /// kept before it was said, which weighed a session running as a
    /// start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running: Option<f64>,
    /// What each taint that would rather not costs.
    pub rather_not: f64,
    /// What a disk filling costs.
    pub filling: f64,
    /// How far below the best headroom a machine may be and still be drawn.
    pub near_best: f64,
    /// The headroom a machine that costs money keeps to be the tightest
    /// taken; none in weights kept before it was said, which took the
    /// one with the most.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keeps: Option<f64>,
}

impl Weights {
    /// The weights placing starts from, chosen by judgement until kept
    /// placements say better.
    pub const STARTING: Self = Self {
        cpu: CPU_WEIGHT,
        memory: MEMORY_WEIGHT,
        disk: DISK_WEIGHT,
        session: SESSION_WEIGHT,
        running: Some(RUNNING_WEIGHT),
        rather_not: RATHER_NOT_WEIGHT,
        filling: FILLING_WEIGHT,
        near_best: NEAR_BEST,
        keeps: Some(KEEPS_WEIGHT),
    };

    /// Reads weights `said` as a JSON object, each left out taking its
    /// starting weight. A field that isn't a weight, a weight that isn't a
    /// number or is below zero, and a weight said twice are each refused by
    /// name, so a misspelt knob is never quietly the starting one and a
    /// negative one never turns its sense around.
    ///
    /// # Errors
    ///
    /// Why `said` isn't a set of weights, in a line for a person.
    pub fn read(said: &str) -> Result<Self, String> {
        let serde_json::Value::Object(fields) =
            serde_json::from_str(said).map_err(|error| error.to_string())?
        else {
            return Err("weights are a JSON object, such as {\"session\": 1.0}".to_owned());
        };
        let serde_json::Value::Object(known) =
            serde_json::to_value(Self::STARTING).map_err(|error| error.to_string())?
        else {
            return Err("the starting weights didn't say themselves as an object".to_owned());
        };
        for (name, weight) in &fields {
            // Quoted, so a name can't write to a terminal it's said on.
            if !known.contains_key(name) {
                let names: Vec<&str> = known.keys().map(String::as_str).collect();
                return Err(format!(
                    "{name:?} isn't a weight; the weights are {}",
                    names.join(", ")
                ));
            }
            // JSON holds no infinity or NaN, so a number is finite here.
            let Some(number) = weight.as_f64() else {
                return Err(format!("{name} is {weight}, not a number"));
            };
            if number < 0.0 {
                return Err(format!("{name} is {number}, below zero"));
            }
        }
        // Read again from the text, which, unlike the object, still holds a
        // weight said twice for serde to refuse by name.
        let mut read: Self = serde_json::from_str(said).map_err(|error| error.to_string())?;
        // A record's weights without `running` were weighed before it was
        // said, but a candidate's leave it to the starting one, as they
        // do `keeps`.
        if !fields.contains_key("running") {
            read.running = Self::STARTING.running;
        }
        if !fields.contains_key("keeps") {
            read.keeps = Self::STARTING.keeps;
        }
        Ok(read)
    }

    /// What weighed a decision kept before it said its weights: the
    /// starting ones of then, which weighed a session running as a start
    /// and took the machine with the most room.
    fn before_said() -> Self {
        Self {
            running: None,
            keeps: None,
            ..Self::STARTING
        }
    }

    /// What weighs a run: the starting weights, keeping to nothing, so
    /// it goes to the machine with the most room. No start is kept for
    /// a run: until its room shows it, only the cores it names count
    /// against its machine ([`Load::cores`]), and those weigh nothing
    /// in its headroom, so a burst of them kept to rooms being filled
    /// would all fill the tightest.
    pub(crate) const fn for_a_run() -> Self {
        Self {
            keeps: None,
            ..Self::STARTING
        }
    }
}

impl Default for Weights {
    fn default() -> Self {
        Self::STARTING
    }
}

/// What `taint`, which would rather not have the work, costs `machine`.
fn costs(machine: &Machine, taint: &Taint, weights: &Weights) -> f64 {
    if taint.key == DISK_FILLING && machine.disk_band == Some(Band::Filling) {
        weights.filling
    } else {
        weights.rather_not
    }
}

/// How much room `machine` has for more work, carrying `load` and taints
/// that would rather not have the work costing `rather_not` between them,
/// where its room was `heard` lately: one sum of what is free of its
/// processor, memory and disk, less what its sessions and starts take of
/// its cores and what its taints cost, each by its weight. Its processor
/// is the more of how busy its cores are and how much work waits on them,
/// since the first tells apart machines that wait on none and the second
/// still counts where its cores are shared out short. A share never said
/// counts as none. This is the one place placement weighs a
/// machine's room, to be tuned.
#[must_use]
pub fn headroom(
    machine: &Machine,
    load: Load,
    rather_not: f64,
    heard: bool,
    weights: &Weights,
) -> f64 {
    let (cpu, memory) = spare(machine, heard);
    let disk = share(machine.disk_free, machine.disk);
    let cores = machine
        .declared
        .as_ref()
        .and_then(|declared| declared.cores)
        .or(machine.cpu.cores)
        .unwrap_or(1)
        .max(1);
    let running = weights.running.unwrap_or(weights.session);
    let carried = (running * f64::from(load.sessions) + weights.session * f64::from(load.placed))
        / f64::from(cores);
    weights.cpu * cpu + weights.memory * memory + weights.disk * disk - carried - rather_not
}

/// The share `part` is of `whole`; none where either is unsaid.
#[expect(
    clippy::cast_precision_loss,
    reason = "a share needs no more precision than a double gives bytes"
)]
fn share(part: Option<u64>, whole: Option<u64>) -> f64 {
    match (part, whole) {
        (Some(part), Some(whole)) if whole > 0 => (part as f64 / whole as f64).clamp(0.0, 1.0),
        _ => 0.0,
    }
}

/// The share of `machine`'s processors idle and of its memory available,
/// as its room says where it was `heard` lately; none of either unheard.
fn spare(machine: &Machine, heard: bool) -> (f64, f64) {
    let room = machine.room.as_ref().filter(|_| heard);
    let cpu = room.map_or(0.0, |room| {
        let pressed = room.pressure.cpu / 100.0;
        let processor = machine.cpu.busy.map_or(pressed, |busy| busy.max(pressed));
        // A reading that isn't a number says nothing, so it counts as
        // none: a NaN would rank by nothing and leave no machine near
        // the best.
        if processor.is_nan() {
            0.0
        } else {
            (1.0 - processor).clamp(0.0, 1.0)
        }
    });
    let memory = share(room.map(|room| room.memory_available), machine.memory);
    (cpu, memory)
}

/// Whether `machine`'s room was said within [`ROOM_HEARD_WITHIN`] of `now`,
/// either way: a room dated further ahead than that is no more heard than
/// one as far behind, or a clock set wrong would keep it heard, and so
/// saturated, for good.
#[must_use]
pub fn heard(machine: &Machine, now: jiff::Timestamp) -> bool {
    said_at(machine).is_some_and(|said| now.duration_since(said).abs() <= ROOM_HEARD_WITHIN)
}

/// When `machine` last said its room, where it has and the time reads.
fn said_at(machine: &Machine) -> Option<jiff::Timestamp> {
    machine.room.as_ref()?.said_at.parse().ok()
}

/// What a machine carries beyond what its room says.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Load {
    /// The sessions running on it.
    pub sessions: u32,
    /// The starts placed on it that its room doesn't yet show.
    pub placed: u32,
    /// The cores of the runs placed on it that still go on and that
    /// its room doesn't yet show: read as taken there, beside those its
    /// room says, where a run that names cores is sent first, and left
    /// out of its headroom, which its busy cores weigh once they run.
    #[serde(default, skip_serializing_if = "none_placed")]
    pub cores: u32,
    /// The GiB of memory of the runs placed on it that still go on and
    /// that its room doesn't yet show: read as held there, beside what
    /// its room says, where a run that names memory is sent first, as
    /// their cores are.
    #[serde(default, skip_serializing_if = "none_placed")]
    pub memory: u32,
}

/// Whether `carried` is what a load starts with, which it then leaves
/// unsaid.
fn none_placed<T: Default + PartialEq>(carried: &T) -> bool {
    *carried == T::default()
}

/// Each machine's load, by name; a machine not in it carries none.
pub type Loads = BTreeMap<String, Load>;

/// The starts a node placed lately, and the runs taking cores or
/// holding memory, kept in memory only: each is load on its machine
/// until that machine says its room [`A_START_SHOWS_AFTER`] it or
/// later, as its room then shows it, or for [`STARTS_COUNT_FOR`] at
/// most, and is then forgotten. A run is forgotten as soon as it ends
/// besides ([`Starts::ended`]), so its cores and its memory are counted
/// only while it may hold them.
#[derive(Debug, Default)]
pub struct Starts {
    placed: Vec<(String, jiff::Timestamp)>,
    ran: Vec<(String, u32, jiff::Timestamp)>,
    held: Vec<(String, u32, jiff::Timestamp)>,
}

impl Starts {
    /// Keeps that a start was placed on `machine` at `at`.
    pub fn placed(&mut self, machine: &str, at: jiff::Timestamp) {
        self.placed.push((machine.to_owned(), at));
    }

    /// Keeps that a run taking `cores` was placed on `machine` at `at`.
    pub fn ran(&mut self, machine: &str, cores: u32, at: jiff::Timestamp) {
        self.ran.push((machine.to_owned(), cores, at));
    }

    /// Keeps that a run holding `memory` GiB was placed on `machine` at
    /// `at`, counted and forgotten as its cores are.
    pub fn holds(&mut self, machine: &str, memory: u32, at: jiff::Timestamp) {
        self.held.push((machine.to_owned(), memory, at));
    }

    /// Forgets the run kept as placed on `machine` at `at`, which ended,
    /// never began, or whose asker stopped waiting, so its cores and its
    /// memory count there no longer. One already forgotten, as its
    /// machine's room showed it, or that took neither, is left so.
    /// Nothing tells apart two placed on one machine at one instant, so
    /// both are forgotten as either ends, rather than the one still
    /// going forgotten and the one ended left counted: the count errs
    /// to more read free ([`cores_free`]).
    pub fn ended(&mut self, machine: &str, at: jiff::Timestamp) {
        let ended = |(one, _, when): &(String, u32, jiff::Timestamp)| one == machine && *when == at;
        self.ran.retain(|run| !ended(run));
        self.held.retain(|run| !ended(run));
    }

    /// Forgets the start kept as placed on `machine` at `at`, which it
    /// refused before it began, so it weighs there no longer. One already
    /// forgotten, as its machine's room showed it, is left so, rather than
    /// another start's load forgotten in its place.
    pub fn unplaced(&mut self, machine: &str, at: jiff::Timestamp) {
        let this = |(one, when): &(String, jiff::Timestamp)| one == machine && *when == at;
        if let Some(kept) = self.placed.iter().position(this) {
            self.placed.remove(kept);
        }
    }

    /// Whether a start placed on `machine` still counts there at `now`, as
    /// one that hasn't yet shown in its room, so a machine a start is on
    /// its way to never reads as standing empty.
    #[must_use]
    pub fn placed_on(&self, machine: &str, now: jiff::Timestamp) -> bool {
        self.placed
            .iter()
            .any(|(one, at)| one == machine && now.duration_since(*at) < STARTS_COUNT_FOR)
    }

    /// Each of `machines`' load as of `now`, with `sessions` naming the
    /// machine each session running runs on; forgets each start and
    /// each run its machine's room now shows, or that is past its time.
    pub fn loads<'a>(
        &mut self,
        machines: &[Machine],
        sessions: impl IntoIterator<Item = &'a str>,
        now: jiff::Timestamp,
    ) -> Loads {
        let said: BTreeMap<&str, Option<jiff::Timestamp>> = machines
            .iter()
            .map(|one| (one.name.as_str(), said_at(one)))
            .collect();
        let counts = |machine: &str, at: jiff::Timestamp| {
            let shown = said
                .get(machine)
                .copied()
                .flatten()
                // By this node's clock at the latest, so a room whose
                // clock leads shows no start the moment it is placed.
                .is_some_and(|said| said.min(now).duration_since(at) >= A_START_SHOWS_AFTER);
            !shown && now.duration_since(at) < STARTS_COUNT_FOR
        };
        self.placed.retain(|(machine, at)| counts(machine, *at));
        self.ran.retain(|(machine, _, at)| counts(machine, *at));
        self.held.retain(|(machine, _, at)| counts(machine, *at));
        let mut loads: Loads = machines
            .iter()
            .map(|one| (one.name.clone(), Load::default()))
            .collect();
        for machine in sessions {
            let load = loads.entry(machine.to_owned()).or_default();
            load.sessions = load.sessions.saturating_add(1);
        }
        for (machine, _) in &self.placed {
            let load = loads.entry(machine.clone()).or_default();
            load.placed = load.placed.saturating_add(1);
        }
        for (machine, cores, _) in &self.ran {
            let load = loads.entry(machine.clone()).or_default();
            load.cores = load.cores.saturating_add(*cores);
        }
        for (machine, memory, _) in &self.held {
            let load = loads.entry(machine.clone()).or_default();
            load.memory = load.memory.saturating_add(*memory);
        }
        loads
    }
}

/// The cores a run of `work` placed on `machine`, which carried `load`
/// as it was weighed at `now`, is counted as taking there
/// ([`Starts::ran`]): the most it needs, which the room of a machine it
/// was placed on said free, else the most it prefers that the machine
/// was read to have free of those counted there too, and none where it
/// names none. A preference the machine didn't meet counts nothing: the
/// run was sent where the cores weren't, so counting them would read
/// cores taken that nothing takes.
#[must_use]
pub fn cores_counted(
    work: &Work,
    machine: &Machine,
    load: Load,
    now: jiff::Timestamp,
) -> Option<u32> {
    let named = |need: &Need| match need {
        Need::Cores(asked) => Some(asked.get()),
        _ => None,
    };
    let free = |asked: &u32| cores_free(machine, *asked, load.cores, now) == Some(true);
    let needed = work.needs.iter().filter_map(named).max();
    needed.or_else(|| work.prefers.iter().filter_map(named).filter(free).max())
}

/// The GiB of memory a run of `work` placed on `machine`, which
/// carried `load` as it was weighed at `now`, is counted as holding
/// there ([`Starts::holds`]), by the rule its cores are counted by
/// ([`cores_counted`]): the most it needs, else the most it prefers
/// that the machine was read to have free of that counted there too,
/// and none where it names none.
#[must_use]
pub fn memory_counted(
    work: &Work,
    machine: &Machine,
    load: Load,
    now: jiff::Timestamp,
) -> Option<u32> {
    let named = |need: &Need| match need {
        Need::Memory(asked) => Some(asked.get()),
        _ => None,
    };
    let free = |asked: &u32| memory_free(machine, *asked, load.memory, now) == Some(true);
    let needed = work.needs.iter().filter_map(named).max();
    needed.or_else(|| work.prefers.iter().filter_map(named).filter(free).max())
}

/// Where work went, and how each machine was judged for it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    /// Where it went.
    pub placement: Placement,
    /// Each machine, in the order given.
    pub judged: Vec<Judgement>,
    /// What weighed them; the starting weights of then where a kept
    /// decision predates saying so.
    #[serde(default = "Weights::before_said")]
    pub weights: Weights,
}

/// How one machine was judged for work.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a field of the placement log apart, so a record kept before one was \
              judged still reads, and replay and hindsight read each by name"
)]
pub struct Judgement {
    /// The machine.
    pub machine: String,
    /// Whether it could take the work at all.
    pub qualifies: bool,
    /// Whether it was past a limit of its queue's the work minds.
    pub over: bool,
    /// Whether its room hadn't been said lately.
    pub unheard: bool,
    /// Whether its processors were saturated, as its room said lately.
    /// Records kept before it was judged read as not.
    #[serde(default)]
    pub saturated: bool,
    /// Whether it was kept lively, so ranked after machines that weren't,
    /// and not where the work tolerated [`KEPT_LIVELY`]. Records kept
    /// before it was judged read as not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kept_lively: bool,
    /// Whether it carried [`CORDONED`] and the work didn't tolerate it,
    /// so it went after machines as good but for headroom. Records kept
    /// before it was judged read as not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cordoned: bool,
    /// How many of the work's preferences it met, each count of cores
    /// the work needs being one more, met where the machine had them
    /// free of the runs counted there too ([`Load::cores`]).
    pub preferred: usize,
    /// The room it had for more work, as [`headroom`] weighs it.
    pub headroom: f64,
    /// The chance it was the one chosen: one in as many as the draw was
    /// among, those near the best or, where machines that cost money are
    /// filled tightest first, the tightest and those near it, and none
    /// for the rest.
    pub chance: f64,
    /// Whether the draw fell among it as a machine that costs money
    /// filled tightest first while a roomier one near the best was
    /// passed for it on purpose: not where the tightest are the very
    /// machines drawn among before. Records kept before it was judged
    /// read as not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub filled: bool,
}

/// Places `work` among `machines`, each carrying its `loads`.
#[must_use]
pub fn place(work: &Work, machines: &[Machine], loads: &Loads, guarded: &Guarded) -> Placement {
    decide(work, machines, loads, guarded).placement
}

/// Whether `decision` placed its work on a machine heard lately but past
/// its room, over a limit of its queue's or saturated, or on one kept
/// lively, which the person would have take work only where nothing else
/// does. Machines are ranked by those tiers first, so then every heard
/// machine that takes it is past its room or kept lively, and a machine
/// made for it would have more. One unheard isn't judged past it, as
/// nothing says so.
#[must_use]
pub fn placed_past_room(decision: &Decision) -> bool {
    let Placement::Placed { machine, .. } = &decision.placement else {
        return false;
    };
    decision.judged.iter().any(|one| {
        one.machine == *machine && !one.unheard && (one.over || one.saturated || one.kept_lively)
    })
}

/// Whether `decision` placed its work on a machine heard lately and within
/// its room, neither over a limit of its queue's nor saturated: one that
/// says it takes more, where one silent may be stuck.
#[must_use]
pub fn placed_with_room(decision: &Decision) -> bool {
    let Placement::Placed { machine, .. } = &decision.placement else {
        return false;
    };
    decision
        .judged
        .iter()
        .any(|one| one.machine == *machine && !one.unheard && !one.over && !one.saturated)
}

/// Each of `machines` that holds as many sessions as it holds at most,
/// refused for it: its live sessions, as `holding` counts them by
/// machine, and the starts `loads` says were placed there that it doesn't
/// yet show. How many it holds at most is its own configuration's word,
/// or, where that says none, what `promised` says the offer it was made
/// of promised; a machine neither caps takes any number, as before.
///
/// Live sessions are counted rather than a load's busy ones, since an
/// idle session holds its memory and its worker home all the same. Where
/// the machine's node says it holds more running than `holding` knows of
/// ([`Machine::holds`]), that is counted instead, as a start whose pi
/// says nothing of itself, a fenced worker's, is a session there all the
/// same. The larger is taken rather than their sum, since a held session
/// that says it is one is counted in both.
#[must_use]
pub fn full(
    machines: &[Machine],
    holding: &BTreeMap<String, u32>,
    loads: &Loads,
    promised: &BTreeMap<String, u32>,
) -> Vec<Miss> {
    full_keeping(machines, holding, loads, promised, &BTreeSet::new())
}

/// As [`full`], each machine named in `keeping` full one session short of
/// the most it holds, and said to hold that many at most, so the last is
/// kept for the person whose machine it is.
#[must_use]
pub fn full_keeping(
    machines: &[Machine],
    holding: &BTreeMap<String, u32>,
    loads: &Loads,
    promised: &BTreeMap<String, u32>,
    keeping: &BTreeSet<String>,
) -> Vec<Miss> {
    machines
        .iter()
        .filter_map(|machine| {
            let most = machine
                .declared
                .as_ref()
                .and_then(|declared| declared.sessions_at_most)
                .or_else(|| promised.get(&machine.name).copied())?;
            let most = most.saturating_sub(u32::from(keeping.contains(&machine.name)));
            let held = holding
                .get(&machine.name)
                .copied()
                .unwrap_or(0)
                .max(machine.holds.unwrap_or(0));
            let placed = loads.get(&machine.name).map_or(0, |load| load.placed);
            (held.saturating_add(placed) >= most).then(|| Miss {
                machine: machine.name.clone(),
                because: vec![Because::Full(most)],
            })
        })
        .collect()
}

/// Places `work` among `machines`, each carrying its `loads`, saying how
/// each was judged.
#[must_use]
pub fn decide(work: &Work, machines: &[Machine], loads: &Loads, guarded: &Guarded) -> Decision {
    decide_refusing(work, machines, loads, &[], guarded)
}

/// When this node first heard each machine's kit, by the kit's path,
/// which names its version: a kit first heard later is newer, so work
/// that weighs kits ([`kits_weighed`]) goes first to one carrying it.
/// Kept in a file, where it has one, so a restart ties none of the kits
/// it had heard.
///
/// First heard is this node's word and never the kit's. A machine made
/// again from older sources carries their kit, heard before the newer
/// one, and stays as old as it was. A kit of older sources that this
/// node first hears after a newer one, as where its file was taken away
/// or those sources were never run here before, would be weighed as
/// the newer, wrongly. So a kit that says when it was made
/// ([`crate::facts::Kit::made`]) is weighed by that and no hearing,
/// after every kit that says nothing of it: whoever builds kits comes
/// to say it at some change of theirs, and each built after says it.
/// Two kits that both say nothing are told apart by first heard alone,
/// as they were, and so are two that say the same second: nothing
/// bounds what a kit says behind, so a builder laying one count in
/// every kit would otherwise tell none of them apart.
#[derive(Debug, Default)]
pub struct Kits {
    file: Option<std::path::PathBuf>,
    heard: BTreeMap<String, jiff::Timestamp>,
    /// Whether the file ends partway through a line, as a write cut
    /// short leaves it, so the next line kept first ends that one with a
    /// tab, which no path kept holds, and it reads as no kit.
    torn: bool,
}

/// The most kits a node keeps, so machines naming ever more paths can't
/// grow its file or its memory without end: a kit past it ranks as one
/// never heard.
const KITS_KEPT: usize = 1024;

/// The longest kit path kept, a store path being far shorter.
const KIT_PATH_KEPT: usize = 1024;

impl Kits {
    /// The kits heard as kept in `file`, each line a time and a path, a
    /// last line cut short aside. One it can't read is said, and its kits
    /// are heard afresh.
    #[must_use]
    pub fn at(file: std::path::PathBuf) -> Self {
        let mut heard = BTreeMap::new();
        let mut torn = false;
        match std::fs::read(&file) {
            Ok(kept) => {
                torn = !kept.is_empty() && !kept.ends_with(b"\n");
                let kept = String::from_utf8_lossy(&kept);
                let mut lines: Vec<&str> = kept.lines().collect();
                if torn {
                    lines.pop();
                }
                for (at, path) in lines.into_iter().filter_map(|line| line.split_once('\t')) {
                    if let Ok(at) = at.parse()
                        && !path.contains('\t')
                    {
                        heard.entry(path.to_owned()).or_insert(at);
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => said!(
                "the kits this node heard can't be read from {}: {error}",
                file.display()
            ),
        }
        Self {
            file: Some(file),
            heard,
            torn,
        }
    }

    /// Notes each kit `machines` carry, a refused one aside, as first
    /// heard `now` where it wasn't heard before: what is to be kept of
    /// them in its file, kept by [`Unkept::keep`] once no lock is held.
    #[must_use]
    pub fn hear(&mut self, machines: &[Machine], now: jiff::Timestamp) -> Option<Unkept> {
        let mut lines = String::new();
        for kit in machines.iter().filter_map(|one| one.kit.as_ref()) {
            if kit.refused.is_some()
                || self.heard.contains_key(&kit.path)
                || self.heard.len() >= KITS_KEPT
                || kit.path.len() > KIT_PATH_KEPT
            {
                continue;
            }
            self.heard.insert(kit.path.clone(), now);
            // A path that would break its line is kept in memory alone.
            if !kit.path.contains(['\t', '\n', '\r']) {
                lines.push_str(&now.to_string());
                lines.push('\t');
                lines.push_str(&kit.path);
                lines.push('\n');
            }
        }
        let file = self.file.clone().filter(|_| !lines.is_empty())?;
        if std::mem::take(&mut self.torn) {
            lines.insert_str(0, "\t\n");
        }
        Some(Unkept { file, lines })
    }

    /// When this node first heard `kit`, or none where it never did or
    /// the kit is refused, which ranks below one never heard: what
    /// placement reads of a kit, for whatever asks which is the newest.
    #[must_use]
    pub fn heard(&self, kit: &crate::facts::Kit) -> Option<jiff::Timestamp> {
        let heard = self.heard.get(&kit.path).copied();
        heard.filter(|_| kit.refused.is_none())
    }

    /// How new the kit `machine` carries is at `now`, before any work
    /// weighs it ([`kits_weighed`]). A kit dated past [`MADE_AHEAD`]
    /// after `now` is read as one that says nothing of when it was made.
    fn newness(&self, machine: &Machine, now: jiff::Timestamp) -> Newness {
        let soonest = now.as_second().saturating_add(MADE_AHEAD);
        match &machine.kit {
            Some(kit) if kit.refused.is_some() => Newness::Refused,
            Some(kit) => match kit.made.filter(|made| (1..=soonest).contains(made)) {
                Some(made) => Newness::Made(made, self.heard.get(&kit.path).copied()),
                None => self
                    .heard
                    .get(&kit.path)
                    .map_or(Newness::Unheard, |at| Newness::Heard(*at)),
            },
            None => Newness::Unheard,
        }
    }
}

/// Kits newly heard, to be kept in the file their [`Kits`] reads.
#[derive(Debug)]
#[must_use]
pub struct Unkept {
    file: std::path::PathBuf,
    lines: String,
}

impl Unkept {
    /// Appends them to their file. One it can't keep there is said, and
    /// heard while the node runs.
    pub fn keep(self) {
        use std::io::Write as _;
        let kept = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)
            .and_then(|mut kept| kept.write_all(self.lines.as_bytes()));
        if let Err(error) = kept {
            said!(
                "the kits this node heard aren't kept past it in {}: {error}",
                self.file.display()
            );
        }
    }
}

/// How new a machine's kit is, least first: refused, never heard, then
/// heard, first heard latest last, then one that says when it was made,
/// made latest last, and of those made the same second one never
/// heard, then first heard latest last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Newness {
    Refused,
    Unheard,
    Heard(jiff::Timestamp),
    Made(i64, Option<jiff::Timestamp>),
}

/// How far past now, in seconds, a kit may say it was made and be
/// believed: a day, which covers a builder's clock running ahead of
/// this node's. What the bound gives: sources are made before their kit
/// is heard, so a date further ahead says a clock was wrong where it
/// was built, and believed it would rank that kit the newest until that
/// date came, whatever was built after it.
const MADE_AHEAD: i64 = 86_400;

/// As [`decide`], each machine named in `refused` refused for its reasons
/// besides its own, whatever the work tolerates, as one whose ground is
/// looser than an agent asking stands on. Each still counts as one of the
/// realm's machines, as where the person's lasting machines reach.
#[must_use]
pub fn decide_refusing(
    work: &Work,
    machines: &[Machine],
    loads: &Loads,
    refused: &[Miss],
    guarded: &Guarded,
) -> Decision {
    decide_newest(work, machines, loads, refused, &Kits::default(), guarded)
}

/// As [`decide_refusing`], work that weighs kits ([`kits_weighed`])
/// going first to a machine whose kit `kits` heard latest, as the
/// newest.
#[must_use]
pub fn decide_newest(
    work: &Work,
    machines: &[Machine],
    loads: &Loads,
    refused: &[Miss],
    kits: &Kits,
    guarded: &Guarded,
) -> Decision {
    let now = jiff::Timestamp::now();
    decide_newest_as_of(work, machines, loads, refused, kits, now, guarded)
}

/// As [`decide_newest`], judged as of `now`, the clock of whoever
/// asks: a node hands the one it read its machines' loads by, and
/// reads what it says of a refusal by the same.
#[must_use]
pub fn decide_newest_as_of(
    work: &Work,
    machines: &[Machine],
    loads: &Loads,
    refused: &[Miss],
    kits: &Kits,
    now: jiff::Timestamp,
    guarded: &Guarded,
) -> Decision {
    decide_weighing(
        work,
        machines,
        loads,
        (refused, kits),
        now,
        &Weights::STARTING,
        guarded,
    )
}

/// As [`decide_newest_as_of`], for a run: it goes to the machine with
/// the most room and fills none ([`Weights::for_a_run`]), which its
/// decision's weights say by keeping to nothing. It is judged over
/// the machines as a run meets them ([`as_a_run_meets`]).
#[must_use]
pub fn decide_run_as_of(
    work: &Work,
    machines: &[Machine],
    loads: &Loads,
    refused: &[Miss],
    kits: &Kits,
    now: jiff::Timestamp,
    guarded: &Guarded,
) -> Decision {
    decide_weighing(
        work,
        &as_a_run_meets(machines),
        loads,
        (refused, kits),
        now,
        &Weights::for_a_run(),
        guarded,
    )
}

/// `machines` as a run is judged over them: none saying what a session
/// started there would lack ([`Room::lacks`]), nor why it says none of
/// it ([`Room::lacks_unsaid`]), since a run starts no
/// session. No run the node asks of a room beside may name a
/// toleration, so one judged as a start is would find every room that
/// lost a token closed to builds. What is set aside is the room's own
/// word, where it is said, and never a key: a taint a machine declares
/// under a room's key, or is given, keeps a run off as any taint does,
/// and so does whatever else refuses. What a node keeps of a run it
/// keeps so ([`crate::placements::Record::machines`]), so a replay,
/// which decides as a start is decided, answers as the node did.
/// Borrowed where no room lacks a thing or says why it says none.
#[must_use]
pub fn as_a_run_meets(machines: &[Machine]) -> Cow<'_, [Machine]> {
    let lacks = |one: &Machine| {
        (one.room.as_ref()).is_some_and(|room| {
            room.lacks.as_ref().is_some_and(|lacks| !lacks.is_empty())
                || room.lacks_unsaid.is_some()
        })
    };
    if !machines.iter().any(lacks) {
        return Cow::Borrowed(machines);
    }
    let unsaid = |one: &Machine| {
        let mut one = one.clone();
        if lacks(&one)
            && let Some(room) = &mut one.room
        {
            room.lacks = None;
            room.lacks_unsaid = None;
        }
        one
    };
    Cow::Owned(machines.iter().map(unsaid).collect())
}

/// Decides as of `now`, by a draw of its own, weighed by `weights`.
fn decide_weighing(
    work: &Work,
    machines: &[Machine],
    loads: &Loads,
    refused: (&[Miss], &Kits),
    now: jiff::Timestamp,
    weights: &Weights,
    guarded: &Guarded,
) -> Decision {
    let mut draw = |many: usize| {
        // Each `RandomState` is seeded afresh, so its hash of nothing is a
        // fresh draw.
        let draw = RandomState::new().hash_one(());
        usize::try_from(draw % u64::try_from(many.max(1)).unwrap_or(1)).unwrap_or(0)
    };
    decide_at(
        work,
        machines,
        loads,
        refused,
        now,
        &mut draw,
        (weights, guarded),
    )
}

/// Places `work` among `machines` as of `now`, with `pick` choosing which
/// of the machines near the best, given how many, takes it.
#[cfg(test)]
fn place_at(
    work: &Work,
    machines: &[Machine],
    loads: &Loads,
    now: jiff::Timestamp,
    pick: &mut dyn FnMut(usize) -> usize,
) -> Placement {
    let unheard = (&[][..], &Kits::default());
    decide_at(
        work,
        machines,
        loads,
        unheard,
        now,
        pick,
        (&Weights::STARTING, &Guarded::of(&[])),
    )
    .placement
}

/// Decides where `work` would go among `machines` as of `now`, weighed by
/// `weights`, choosing the first of those the draw is among rather than
/// at random, the best or the tightest, so replaying a kept placement
/// says the same each time.
#[must_use]
pub fn decide_as(
    work: &Work,
    machines: &[Machine],
    loads: &Loads,
    refused: &[Miss],
    now: jiff::Timestamp,
    weights: &Weights,
    guarded: &Guarded,
) -> Decision {
    let unheard = Kits::default();
    decide_at(
        work,
        machines,
        loads,
        (refused, &unheard),
        now,
        &mut |_| 0,
        (weights, guarded),
    )
}

/// Decides where `work` goes among `machines` as of `now`, weighed by
/// `weights`, each named in `refused` refused besides and the `kits`
/// heard weighed as the work weighs them ([`kits_weighed`]), with `pick`
/// choosing which of the machines near the best, given how many, takes
/// it.
fn decide_at(
    work: &Work,
    machines: &[Machine],
    loads: &Loads,
    (refused, kits): (&[Miss], &Kits),
    now: jiff::Timestamp,
    pick: &mut dyn FnMut(usize) -> usize,
    (weights, guarded): (&Weights, &Guarded),
) -> Decision {
    let lasting = lasting_reach(machines, guarded);
    let judged: Vec<Judged> = machines
        .iter()
        .map(|one| {
            let load = loads.get(&one.name).copied().unwrap_or_default();
            let mut judged = judge(work, one, load, now, weights);
            // A room made for agents to share is paid for by being up, so
            // it takes work that names none of the workers.
            if (one.declared.as_ref()).is_some_and(|said| said.is_worker(guarded))
                && one.held_for != HeldFor::Agents
                && !names_worker(work, &lasting)
                && !names_by_name(work, &one.name)
            {
                judged.hard.push(worker_refuses());
            }
            judged.hard.extend(
                refused
                    .iter()
                    .filter(|miss| miss.machine == one.name)
                    .flat_map(|miss| miss.because.iter().cloned()),
            );
            judged
        })
        .collect();
    let newness = kits_weighed(
        work,
        machines,
        &judged,
        (kits, now),
        weights.keeps.is_some(),
    );
    // Machines that qualify, by their tier first, then by how many
    // preferences each meets, earliest most, then by how new its kit is
    // as the work weighs it, then those not cordoned, then by the
    // headroom it has, then by name. Of the best and those as good
    // but for headroom within the band, one at random, so asks alike
    // spread rather than herd.
    let mut ranked: Vec<usize> = (0..judged.len())
        .filter(|&at| judged[at].hard.is_empty())
        .collect();
    ranked.sort_by(|&one, &other| {
        let newer = newness[other].cmp(&newness[one]);
        let (one, other) = (&judged[one], &judged[other]);
        rank(one)
            .cmp(&rank(other))
            .then_with(|| other.preferred.cmp(&one.preferred))
            .then(newer)
            .then_with(|| is_cordoned(&one.rather_not).cmp(&is_cordoned(&other.rather_not)))
            .then_with(|| other.headroom.total_cmp(&one.headroom))
            .then_with(|| one.name.cmp(&other.name))
    });
    // The draw, and where it is among rooms being filled the headroom
    // of the roomiest machine near the best that was passed for them.
    let (near, passed) = ranked.first().map_or_else(Default::default, |&first| {
        let best = &judged[first];
        // Those as good as the best but for headroom, most first.
        let alike: Vec<usize> = ranked
            .iter()
            .copied()
            .take_while(|&at| {
                let one = &judged[at];
                rank(one) == rank(best)
                    && one.preferred == best.preferred
                    && newness[at] == newness[first]
                    && is_cordoned(&one.rather_not) == is_cordoned(&best.rather_not)
            })
            .collect();
        let least = best.headroom - weights.near_best;
        let near: Vec<usize> = alike
            .iter()
            .copied()
            .take_while(|&at| judged[at].headroom >= least)
            .collect();
        // Only where every machine near the best is a room to fill, so
        // one of the person's own keeps the share of the draw it had.
        let packed = weights
            .keeps
            .filter(|_| near.iter().all(|&at| fills(&machines[at])))
            .map(|keeps| tightest(&alike, machines, &judged, keeps, weights.near_best))
            .filter(|fits| !fits.is_empty());
        // Those near the best are most first, so the first left out.
        let passed = packed.as_ref().and_then(|fits| {
            let roomiest = near.iter().find(|at| !fits.contains(at))?;
            Some(judged[*roomiest].headroom)
        });
        (packed.unwrap_or(near), passed)
    });
    #[expect(clippy::cast_precision_loss, reason = "a realm's machines are few")]
    let chance = 1.0 / near.len().max(1) as f64;
    let judgements = judged
        .iter()
        .enumerate()
        .map(|(at, one)| Judgement {
            machine: one.name.clone(),
            qualifies: one.hard.is_empty(),
            over: one.over,
            unheard: one.unheard,
            saturated: one.saturated,
            kept_lively: !matches!(one.kept, Kept::Not),
            cordoned: is_cordoned(&one.rather_not),
            preferred: one.preferred.iter().filter(|&&met| met).count(),
            headroom: one.headroom,
            chance: if near.contains(&at) { chance } else { 0.0 },
            filled: near.contains(&at) && passed.is_some_and(|roomier| roomier > one.headroom),
        })
        .collect();
    let chosen = (!near.is_empty()).then(|| near[pick(near.len()).min(near.len() - 1)]);
    Decision {
        placement: placement(work, judged, chosen),
        judged: judgements,
        weights: *weights,
    }
}

/// How new the kit of each of `machines` is as `work` weighs it, in
/// their order. Work needing a cloud machine weighs every machine's
/// own. Other work weighs a kit only where its placing fills rooms
/// (`filling`, as a start's does and a run's never, which goes where
/// the most room is whatever kit is there), and only among the rooms to
/// fill ([`fills`]): a room's kit says which image it was made from, so
/// a start that says nothing goes to the newest kit's rooms before an
/// older one's, as cloud work does, and lands on no image left behind
/// while a newer has room. A machine that is no room to fill was made
/// from no such image. It is weighed as the newest of the rooms to
/// fill that qualify and are ranked alike with it, meeting the same
/// preferences, so it stands among those rooms as it stood among all,
/// and each machine keeps one place in the order.
fn kits_weighed(
    work: &Work,
    machines: &[Machine],
    judged: &[Judged],
    (kits, now): (&Kits, jiff::Timestamp),
    filling: bool,
) -> Vec<Newness> {
    let own: Vec<Newness> = machines.iter().map(|one| kits.newness(one, now)).collect();
    if work.needs.contains(&Need::Cloud) {
        return own;
    }
    if !filling {
        return vec![Newness::Unheard; machines.len()];
    }
    let alike =
        |one: &Judged, other: &Judged| rank(one) == rank(other) && one.preferred == other.preferred;
    let newest_beside = |at: usize| {
        (0..machines.len())
            .filter(|&room| fills(&machines[room]) && judged[room].hard.is_empty())
            .filter(|&room| alike(&judged[room], &judged[at]))
            .map(|room| own[room])
            .max()
            .unwrap_or(Newness::Unheard)
    };
    (0..machines.len())
        .map(|at| {
            if fills(&machines[at]) {
                own[at]
            } else {
                newest_beside(at)
            }
        })
        .collect()
}

/// Whether `machine` is a room to fill: one held for agents to share
/// that declares it costs money while it is up. The person's own
/// machine in the cloud costs money too, and is never emptied and let
/// go, so filling it would only slow the person.
fn fills(machine: &Machine) -> bool {
    machine.held_for == HeldFor::Agents
        && machine
            .declared
            .as_ref()
            .is_some_and(|declared| declared.costs_money)
}

/// Of `alike`, the rooms to fill ([`fills`]) that have room of every kind
/// ([`Judged::packs`]) with `keeps` of headroom or more: the tightest and
/// those within `band` above it, tightest first, then by name. A machine
/// that costs money is paid for by being up, so work fills the one with
/// the least room that still keeps enough, and another is left to empty
/// and be let go; none where no such machine keeps that much.
fn tightest(
    alike: &[usize],
    machines: &[Machine],
    judged: &[Judged],
    keeps: f64,
    band: f64,
) -> Vec<usize> {
    let mut fits: Vec<usize> = alike
        .iter()
        .copied()
        .filter(|&at| {
            let one = &judged[at];
            fills(&machines[at]) && one.packs() && one.headroom >= keeps
        })
        .collect();
    fits.sort_by(|&one, &other| {
        let (one, other) = (&judged[one], &judged[other]);
        one.headroom
            .total_cmp(&other.headroom)
            .then_with(|| one.name.cmp(&other.name))
    });
    let most = fits.first().map_or(keeps, |&at| judged[at].headroom) + band;
    fits.retain(|&at| judged[at].headroom <= most);
    fits
}

/// Which tier `one` ranks in, first first: heard and neither over nor
/// saturated, heard and over, heard and saturated, then unheard. A
/// saturated machine goes after one only over, since over here is often
/// a build queue short of a processor, which says nothing of sessions,
/// while saturated is every session there waiting. An unheard machine
/// goes last of all, since a room nobody has said lately can't show it has
/// any, and its headroom, from its disk alone, isn't comparable with a
/// room's.
const fn tier(one: &Judged) -> u8 {
    match (one.unheard, one.saturated, one.over) {
        (false, false, false) => 0,
        (false, false, true) => 1,
        (false, true, _) => 2,
        (true, _, _) => 3,
    }
}

/// Where `one` ranks, first first: by its [`tier`], but a machine kept
/// lively within its ceiling and its queue's limits after every other
/// heard machine with room and before those over, whatever limit they
/// are over: one within its ceiling is light by the ceiling's own
/// measure, which keeps it short of every limit it holds to, while one
/// over has already passed one of its own; within its ceiling but over a limit of its
/// queue's, after those over too and before those saturated; and past
/// its ceiling or saturated after every other heard machine, so other
/// machines take what they can before it. Unheard, it ranks with the
/// unheard, since an unheard room shows no room for work.
const fn rank(one: &Judged) -> u8 {
    let tier = tier(one);
    match one.kept {
        Kept::Not => tier * 2,
        _ if tier == 3 => 6,
        Kept::Within if tier == 0 => 1,
        Kept::Within if tier == 1 => 3,
        _ => 5,
    }
}

/// Whether a machine is kept lively, as the work judging it sees it.
#[derive(Debug, Clone, Copy)]
enum Kept {
    /// Not kept lively, or kept so but the work tolerates
    /// [`KEPT_LIVELY`], so ranked as any machine.
    Not,
    /// Kept lively and within its ceiling.
    Within,
    /// Kept lively and past its ceiling.
    Past,
}

/// Where `work` goes, `chosen` from among those `judged`, if any was.
fn placement(work: &Work, mut judged: Vec<Judged>, chosen: Option<usize>) -> Placement {
    if let Some(at) = chosen {
        let machine = judged.remove(at).name;
        let passed = judged
            .into_iter()
            .map(|one| {
                let mut because = one.hard;
                because.extend(one.rather_not.into_iter().map(Because::RatherNot));
                if one.unheard {
                    because.push(Because::Unheard);
                }
                if because.is_empty() {
                    because.push(Because::Ranked);
                }
                Miss {
                    machine: one.name,
                    because,
                }
            })
            .collect();
        return Placement::Placed { machine, passed };
    }
    let waits = work.may_wait
        && judged.iter().any(|one| {
            one.hard
                .iter()
                .all(|reason| matches!(reason, Because::Unreachable))
        });
    let misses = judged
        .into_iter()
        .map(|one| Miss {
            machine: one.name,
            because: one.hard,
        })
        .collect();
    if waits {
        Placement::Pending { misses }
    } else {
        Placement::Refused { misses }
    }
}

/// The offer to make a machine of for `work`, where no machine of the
/// realm takes it, judged by the facts each promises: of those that would
/// take it, the one no taint would rather not have, then that meets the
/// most preferences, earliest most, then the cheapest an hour, one that
/// costs nothing before any that costs, whatever currency each names,
/// and two that cost by their currency's code before their amounts, then,
/// where the node placing the work would rather a machine cutting trees
/// for it (`rather_cuts`), one cutting trees, then by name, so one ask
/// answers the same as the next. A tree the work
/// prefers itself is weighed among its preferences, where it names it.
/// Otherwise each offer with why not, named as its shape from its
/// provider.
///
/// # Errors
///
/// When no offer would take the work, saying each one's reasons.
///
/// A machine made is a worker, lent or paid for and let go after its
/// work, so one is made only for work that names it: work needing a
/// network none of the person's own `machines` reach.
pub fn to_make<'a>(
    work: &Work,
    rather_cuts: bool,
    offers: &'a [Offer],
    machines: &[Machine],
    guarded: &Guarded,
) -> Result<&'a Offer, Vec<Miss>> {
    let named = names_worker(work, &lasting_reach(machines, guarded));
    let judged: Vec<(Judged, &Offer)> = offers
        .iter()
        .map(|offer| {
            let mut judged = judge_offer(work, offer);
            if !named {
                judged.hard.push(worker_refuses());
            }
            (judged, offer)
        })
        .collect();
    // A zone's tree is rather had only at no greater price, so it never
    // buys a dearer machine in the same currency; offers costing nothing
    // are one price, below any that costs, as no rate between two
    // currencies is known here, and the currency's code still decides
    // between two that cost.
    let chosen = judged
        .iter()
        .filter(|(one, _)| one.hard.is_empty())
        .min_by_key(|(one, offer)| {
            let cuts = offer
                .facts
                .declared
                .as_ref()
                .is_some_and(|declared| declared.trees.is_some());
            (
                !one.rather_not.is_empty(),
                Reverse(one.preferred.clone()),
                (!offer.costs.free()).then(|| offer.costs.order()),
                Reverse(rather_cuts && cuts),
                one.name.clone(),
            )
        });
    if let Some((_, offer)) = chosen {
        return Ok(offer);
    }
    Err(judged
        .into_iter()
        .map(|(one, _)| Miss {
            machine: one.name,
            because: one.hard,
        })
        .collect())
}

fn judge_offer(work: &Work, offer: &Offer) -> Judged {
    let mut hard = Vec::new();
    if let Some(lives) = offer
        .lasts
        .and_then(|lasts| i64::try_from(lasts).ok())
        .map(jiff::SignedDuration::from_secs)
        && work.lasts.is_some_and(|lasts| lives < lasts)
    {
        hard.push(Because::LivesOnly(lives));
    }
    let shape = &offer.facts;
    let promised = |need: &Need| match need {
        // A machine not yet made has no name of its own to need.
        Need::Machine(_) => Some(false),
        Need::System(system) => shape.system.as_ref().map(|its| its == system),
        Need::Arch(arch) => shape.arch.as_ref().map(|its| its == arch),
        Need::Reach(network) => reaches(shape.declared.as_ref(), &BTreeMap::new(), network),
        // What a machine not yet made would carry isn't offered yet. Nor
        // are cores free: one just made says no runs in hand, so the work
        // placed again on it would find them unknown, and none is made
        // for a need it couldn't then be shown to meet. Nor is one made
        // to be another than a machine standing, though it would be.
        Need::Accelerator(_)
        | Need::Tool(_)
        | Need::Cores(_)
        | Need::Memory(_)
        | Need::Other(_) => None,
        // Whatever a provider makes is in the cloud.
        Need::Cloud => Some(true),
        Need::Trees => shape
            .declared
            .as_ref()
            .map(|declared| declared.trees.is_some()),
    };
    for need in &work.needs {
        match promised(need) {
            Some(true) => {}
            Some(false) => hard.push(Because::Lacks(need.clone())),
            None => hard.push(Because::Unknown(need.clone())),
        }
    }
    let mut rather_not = Vec::new();
    let taints = shape.declared.iter().flat_map(|declared| &declared.taints);
    for taint in taints.filter(|taint| !work.tolerating(&taint.key)) {
        match taint.effect {
            Effect::Never => hard.push(Because::Refuses(taint.clone())),
            Effect::PreferNot => rather_not.push(taint.clone()),
        }
    }
    Judged {
        name: format!("{} from {}", offer.shape, offer.provider),
        hard,
        rather_not,
        preferred: work
            .prefers
            .iter()
            .map(|need| promised(need) == Some(true))
            .collect(),
        headroom: 0.0,
        over: false,
        unheard: false,
        saturated: false,
        kept: Kept::Not,
        scarcest: 0.0,
        unshown: 0,
    }
}

/// Whether one of `rather_not`, the taints a machine would rather not
/// take the work for, is [`CORDONED`].
fn is_cordoned(rather_not: &[Taint]) -> bool {
    rather_not.iter().any(|taint| taint.key == CORDONED)
}

/// The taints a machine carries now: those its configuration declares,
/// and those its conditions set while they last, what its room says a
/// session started there would lack last among them ([`lacked`]).
#[must_use]
pub fn taints(machine: &Machine) -> Vec<Taint> {
    let mut taints = apart_from_its_lacks(machine);
    taints.extend(lacked(machine));
    taints
}

/// Whether all that refuses on `machine` is what its room says a
/// session started there would lack: a run is kept off by none of
/// that ([`as_a_run_meets`]), so runs go there still, which what shows
/// its refusal says beside it. Not so of a machine that refuses for
/// any other reason too, a taint declared under a room's key among
/// them, nor of one whose room lacks nothing.
#[must_use]
pub fn refuses_by_its_lacks_alone(machine: &Machine) -> bool {
    let refuses = |taint: &Taint| taint.effect == Effect::Never;
    lacked(machine).next().is_some() && !apart_from_its_lacks(machine).iter().any(refuses)
}

/// Whether `work` is kept off `machine` by a thing its room says a
/// session started there would lack, which the work doesn't tolerate:
/// what a room just made or started again says until it is handed
/// what its sessions need, so a start it was woken for waits for that.
#[must_use]
pub fn kept_off_by_a_lack(work: &Work, machine: &Machine) -> bool {
    lacked(machine).any(|taint| !work.tolerating(&taint.key))
}

/// Whether all that keeps `work` off `machine`, as `misses` say of
/// it, is what its room says a session started there would lack:
/// each reason one of the room's own taints ([`lacked`]), and as many
/// reasons as the work doesn't tolerate of them. So a taint declared
/// under a room's key says no, and so does ground, a need, a full
/// room or a machine away beside them: handing the room what it lacks
/// mends none of those, and a start that waited for it would wait for
/// a refusal that was certain.
#[must_use]
pub fn kept_off_by_its_lacks_alone(work: &Work, machine: &Machine, misses: &[Miss]) -> bool {
    let lacked: Vec<Taint> = lacked(machine)
        .filter(|taint| !work.tolerating(&taint.key))
        .collect();
    let its: Vec<&Because> = (misses.iter())
        .filter(|miss| miss.machine == machine.name)
        .flat_map(|miss| &miss.because)
        .collect();
    let a_lack =
        |because: &&Because| matches!(because, Because::Refuses(taint) if lacked.contains(taint));
    !lacked.is_empty() && its.len() == lacked.len() && its.iter().all(a_lack)
}

/// The taints `machine` carries but for what its room lacks.
fn apart_from_its_lacks(machine: &Machine) -> Vec<Taint> {
    let mut taints = machine
        .declared
        .as_ref()
        .map(|declared| declared.taints.clone())
        .unwrap_or_default();
    let condition = |key: &str, why: &str| Taint {
        key: key.to_owned(),
        effect: Effect::PreferNot,
        why: why.to_owned(),
    };
    if machine.power.is_some_and(|power| power.on_battery) {
        taints.push(condition(ON_BATTERY, "it runs on its battery"));
    }
    if machine.power.as_ref().is_some_and(awake::low) {
        taints.push(Taint {
            key: LOW_BATTERY.to_owned(),
            effect: Effect::Never,
            why: format!(
                "its battery is below {}%, so it is let sleep",
                awake::LOW_CHARGE
            ),
        });
    }
    let past = |limit: Limit| {
        machine
            .room
            .as_ref()
            .and_then(|room| room.over.as_ref())
            .is_some_and(|over| over.contains(&limit))
    };
    if past(Limit::Memory) {
        taints.push(condition(
            MEMORY_PRESSURE,
            "it is past its memory limit, so it starts no work for want of memory",
        ));
    }
    if past(Limit::Cpu) {
        taints.push(condition(
            CPU_PRESSURE,
            "it is past its processor limit, so it starts no build beside a VM test",
        ));
    }
    if let Some(lively) = machine
        .declared
        .as_ref()
        .and_then(|said| said.kept_lively.as_ref())
        && let Some(room) = &machine.room
        && let Some(why) = past_lively(lively, room)
    {
        taints.push(condition(KEPT_LIVELY, &why));
    }
    if let Some(room) = &machine.room
        && saturated(room)
    {
        let cpu = room.pressure.cpu;
        taints.push(Taint {
            key: CPU_SATURATED.to_owned(),
            effect: Effect::PreferNot,
            why: if room.saturated == Some(true) && (UNSATURATES_UNDER..SATURATES_AT).contains(&cpu)
            {
                // Rounded down, so a pressure just under where it
                // saturates never reads as that pressure.
                let under = cpu.floor();
                format!(
                    "its processors are saturated still, at pressure {under:.0}, \
                     until it falls under {UNSATURATES_UNDER:.0}"
                )
            } else {
                format!("its processors are saturated, at pressure {cpu:.0}")
            },
        });
    }
    let full = match machine.disk_band {
        Some(Band::Filling) => Some("filling"),
        Some(Band::NearlyFull) => Some("nearly full"),
        Some(Band::CriticallyFull) => Some("critically full"),
        Some(Band::Healthy) | None => None,
    };
    if let Some(full) = full {
        taints.push(condition(
            DISK_FILLING,
            &format!("its disk guard says its disk is {full}"),
        ));
    }
    if machine.disk_band == Some(Band::CriticallyFull) {
        taints.push(Taint {
            key: DISK_FULL.to_owned(),
            effect: Effect::Never,
            why: format!(
                "its disk guard says its disk is critically full, so what it starts would \
                 fail to write (work that frees it may tolerate {DISK_FULL})"
            ),
        });
    }
    taints.extend(room_unsaid(machine));
    taints
}

/// The taint `machine` carries while its room says why it says none
/// of what a session started there would lack ([`ROOM_UNSAID`]), its
/// why the room's own word. Of a machine that takes work alone, as
/// what its room lacks is ([`lacked`]): what a room away last said is
/// no word of it now.
fn room_unsaid(machine: &Machine) -> Option<Taint> {
    let why = (machine.room.as_ref())
        .filter(|_| machine.state == Readiness::Ready)
        .and_then(|room| room.lacks_unsaid.as_deref())?;
    Some(Taint {
        key: ROOM_UNSAID.to_owned(),
        effect: Effect::PreferNot,
        why: format!("its room doesn't say what a session there would lack ({why})"),
    })
}

/// A taint that refuses for each thing `machine`'s room says a session
/// started there would lack, in the order the room said them; none where
/// it lacks nothing or says none of it. None of a machine stopped or
/// out of reach either: what its room last said it lacks says nothing
/// of it once it is back, as its room's cores and memory don't, and a
/// reason beside its being away would keep a stopped one from being
/// started again and a start that may wait from waiting for it. Where
/// it lacks several, each says how many more, since what shows one
/// refusal of a machine shows the first. Each why is short enough to
/// be shown whole ([`crate::balance::MOST_WHY_CHARS`]), with that no
/// run is kept off, for eight names of the most letters a name has;
/// one name alone is said with its key, so it is whole to
/// twenty-three letters. The key is named and nothing urged: a why
/// is read by agents, and one told to tolerate the key would land a
/// session that fails in its first minute.
fn lacked(machine: &Machine) -> impl Iterator<Item = Taint> + '_ {
    let lacks = machine
        .room
        .as_ref()
        .filter(|_| machine.state == Readiness::Ready)
        .and_then(|room| room.lacks.as_deref())
        .unwrap_or_default();
    let many = lacks.len();
    lacks.iter().map(move |name| {
        let why = if many == 1 {
            format!(
                "its room says a session there would lack {name} (key {LACKS}{name}); \
                 no run is kept off"
            )
        } else {
            format!(
                "its room says a session there would lack {name} and {} more, each by \
                 its own key; no run is kept off",
                many - 1
            )
        };
        Taint {
            key: format!("{LACKS}{name}"),
            effect: Effect::Never,
            why,
        }
    })
}

/// One machine, as work sees it.
struct Judged {
    name: String,
    /// Reasons it can't take the work at all.
    hard: Vec<Because>,
    /// Taints that would rather not have it.
    rather_not: Vec<Taint>,
    /// Whether it meets each preference, in the work's order, after
    /// whether it has each count of cores the work needs free of the
    /// runs counted there too ([`Load::cores`]).
    preferred: Vec<bool>,
    /// The room it has for more work, as [`headroom`] weighs it.
    headroom: f64,
    /// Whether it is past a limit of its queue's the work minds.
    over: bool,
    /// Whether its room hasn't been said lately.
    unheard: bool,
    /// Whether its processors are saturated, as its room said lately.
    saturated: bool,
    /// Whether it is kept lively, so ranked after machines that aren't.
    kept: Kept,
    /// The lesser of the share of its processors idle and of its memory
    /// available, as its room said lately; none unheard.
    scarcest: f64,
    /// The starts placed on it that its room doesn't yet show.
    unshown: u32,
}

impl Judged {
    /// Whether it may be the tightest machine taken: heard and neither
    /// over nor saturated, minding nothing, with [`KEEPS_PART`] of its
    /// memory and of its processors free, and fewer than
    /// [`PACKS_AT_ONCE`] starts its room doesn't yet show. Its headroom
    /// is one sum, which idle processors and free disk alone lift past
    /// what a machine keeps, and which each taint lowers as work would,
    /// so neither may make a machine the one to fill.
    fn packs(&self) -> bool {
        tier(self) == 0
            && self.rather_not.is_empty()
            && self.scarcest >= KEEPS_PART
            && self.unshown < PACKS_AT_ONCE
    }
}

/// Why a machine kept lively to `lively` is past its ceiling, as `room`
/// says, if it is.
pub(crate) fn past_lively(lively: &Lively, room: &Room) -> Option<String> {
    // Over the last minute where its node says it, so a burst of a few
    // seconds never crosses the ceiling; over ten from a node too old.
    let (cpu, over) = room
        .cpu_minute
        .map_or((room.pressure.cpu, "ten seconds"), |minute| {
            (minute, "a minute")
        });
    if cpu > f64::from(lively.cpu) {
        return Some(format!(
            "it is kept lively, at processor pressure {} at most, and is at {:.0} over {over}",
            lively.cpu,
            // Rounded up, so a pressure just past the ceiling never
            // reads as the ceiling.
            cpu.ceil()
        ));
    }
    // Over the last minute alone, since memory stalls that hold every task
    // at once are what the person at the machine feels as it stopping.
    if let (Some(most), Some(full)) = (lively.memory_full, room.memory_full_minute)
        && full > f64::from(most)
    {
        return Some(format!(
            "it is kept lively, at memory pressure {most} at most, and is at {:.1} over a minute",
            // Rounded up to a tenth, as the processor's is to a whole, less
            // a hair first, since tenths in binary land just above
            // themselves (1.1 times 10 is past 11) and would read a tenth
            // high; the kernel says hundredths, so the hair never reaches
            // the ceiling.
            ((full * 10.0) - 1e-9).ceil() / 10.0
        ));
    }
    // Over the last minute alone too: disk stalls that hold every task at
    // once stop the machine as surely as memory's do.
    if let (Some(most), Some(full)) = (lively.io_full, room.io_full_minute)
        && full > f64::from(most)
    {
        return Some(format!(
            "it is kept lively, at disk pressure {most} at most, and is at {:.1} over a minute",
            // Rounded as memory's is, a hair less first.
            ((full * 10.0) - 1e-9).ceil() / 10.0
        ));
    }
    lively
        .memory_available
        .filter(|&least| room.memory_available < least)
        .map(|least| {
            // Every byte is how strictly a misshapen part reads.
            let kept = if least == u64::MAX {
                "every byte".to_owned()
            } else {
                format!("{} MiB", least >> 20)
            };
            format!(
                "it is kept lively, with {kept} available at least, and has {}",
                room.memory_available >> 20
            )
        })
}

/// The networks the person's own lasting machines reach, always or by a
/// probe: what a worker alone reaches is the worker's, so work needing it
/// names the worker, and what one of the person's own reaches names none.
fn lasting_reach<'a>(machines: &'a [Machine], guarded: &Guarded) -> BTreeSet<&'a str> {
    machines
        .iter()
        .filter_map(|one| one.declared.as_ref())
        .filter(|declared| !declared.is_worker(guarded))
        .flat_map(|declared| {
            let always = declared.reach.iter().map(String::as_str);
            always.chain(declared.probes.keys().map(String::as_str))
        })
        .collect()
}

/// Whether `work` needs a network none of the person's `lasting` machines
/// reach, which names the workers that do, or needs a
/// cloud machine ([`Need::Cloud`]). Work names a worker otherwise only by
/// its name, needed or preferred ([`names_by_name`]): tolerating its refusal
/// isn't naming it, nor is needing a system, an architecture or an
/// accelerator, so work that says nothing of where it goes never goes to
/// a machine that costs money, leaves, or holds what only it was lent.
fn names_worker(work: &Work, lasting: &BTreeSet<&str>) -> bool {
    work.needs.iter().any(|need| match need {
        Need::Reach(network) => !lasting.contains(network.as_str()),
        Need::Cloud => true,
        _ => false,
    })
}

/// Whether `work` names the machine `name` outright, needed or only
/// preferred: whoever may say it would rather a machine may say it needs
/// it, so either names a worker as one that may take it, while a
/// preference for what a worker is, as the cloud, names none. Only what
/// a machine may take reads a preference so: a pin to where work was
/// asked ([`asked_on`]) and a machine booked for another read its needs
/// alone, since a preference only ranks and never narrows where work may
/// go, nor may a start of the person's cost unasked, since a machine's
/// rule of what work would rather is never his asking to pay.
fn names_by_name(work: &Work, name: &str) -> bool {
    work.needs
        .iter()
        .chain(&work.prefers)
        .any(|need| matches!(need, Need::Machine(machine) if machine == name))
}

/// A worker's refusal of work that doesn't name it, saying how to.
fn worker_refuses() -> Because {
    Because::Refuses(Taint {
        key: WORKER.to_owned(),
        effect: Effect::Never,
        why: "it is lent or paid for, so it takes only work that names it, by machine or by \
              a network only it reaches"
            .to_owned(),
    })
}

/// `work` asked on `here`, as it is to be placed: where `here` is a worker
/// and the work names no worker of `machines`, it stays on `here`, so an
/// agent on a machine lent for its work runs that work where it was lent,
/// never on the person's own machines, which it was never given. Only a
/// need names another worker here: a preference for one by name only
/// ranks, so it lifts no pin, else work would rather a worker with no
/// room could leave for the person's own machines.
#[must_use]
pub fn asked_on(work: &Work, here: &Machine, machines: &[Machine], guarded: &Guarded) -> Work {
    let mut work = work.clone();
    let is_worker =
        |one: &Machine| (one.declared.as_ref()).is_some_and(|said| said.is_worker(guarded));
    let names_one = names_worker(&work, &lasting_reach(machines, guarded))
        || work.needs.iter().any(|need| {
            machines
                .iter()
                .any(|one| is_worker(one) && *need == Need::Machine(one.name.clone()))
        });
    if is_worker(here) && !names_one {
        work.needs.push(Need::Machine(here.name.clone()));
    }
    work
}

fn judge(
    work: &Work,
    machine: &Machine,
    load: Load,
    now: jiff::Timestamp,
    weights: &Weights,
) -> Judged {
    let mut hard = Vec::new();
    match machine.state {
        Readiness::Ready => {}
        Readiness::Unreachable => hard.push(Because::Unreachable),
        // No more reached than one lost, but said as stopped, so a start
        // refused there isn't read as a machine out of reach.
        Readiness::Stopped => {
            let since = machine.stopped.as_ref().map(|stopped| stopped.since);
            let since = since.and_then(|at| jiff::Timestamp::from_second(at).ok());
            hard.push(Because::Stopped(since));
        }
    }
    if let Some(leaves) = machine.declared.as_ref().and_then(|said| said.leaves_at) {
        // Work lasting longer than time can say outlasts every machine
        // that leaves.
        let ends = work
            .lasts
            .map_or(Some(now), |lasts| now.checked_add(lasts).ok());
        if ends.is_none_or(|ends| leaves <= ends) {
            hard.push(Because::LeavesFirst(leaves));
        }
    }
    let away = machine.state != Readiness::Ready;
    // Whether it has what is asked with its cores free of the runs
    // placed there that its room doesn't yet show, as well as of those
    // it shows. That only ranks it: its room may show such a run
    // already, so a run its room's own word fits is never kept from it.
    let free = |need: &Need| match need {
        Need::Cores(asked) => cores_free(machine, asked.get(), load.cores, now),
        Need::Memory(asked) => memory_free(machine, asked.get(), load.memory, now),
        _ => is(machine, need, now),
    };
    for need in &work.needs {
        // A machine away is judged for cores, and for memory, by what
        // no return changes alone: what its room last said of them says
        // nothing of them once it is back, and a miss for that would
        // keep work that may wait from waiting for it.
        let has = match need {
            Need::Cores(asked) if away => cores_ever(machine, asked.get()),
            Need::Memory(asked) if away => memory_ever(machine, asked.get()),
            _ => is(machine, need, now),
        };
        match has {
            Some(true) => {}
            Some(false) => hard.push(Because::Lacks(need.clone())),
            None => hard.push(Because::Unknown(need.clone())),
        }
    }
    let mut rather_not = Vec::new();
    for taint in taints(machine) {
        if work.tolerating(&taint.key) {
            continue;
        }
        match taint.effect {
            Effect::Never => hard.push(Because::Refuses(taint)),
            Effect::PreferNot => rather_not.push(taint),
        }
    }
    let is_over =
        |taint: &&Taint| [MEMORY_PRESSURE, CPU_PRESSURE, KEPT_LIVELY].contains(&taint.key.as_str());
    // Over is read from the room even where it is unheard, and harmlessly:
    // a machine unheard ranks with those over either way.
    let over = rather_not.iter().any(|taint| is_over(&taint));
    let lately = heard(machine, now);
    // A room unheard says nothing of its processors now, so it neither
    // ranks the machine saturated nor is given as why it was passed.
    if !lately {
        rather_not.retain(|taint| taint.key != CPU_SATURATED);
    }
    let is_saturated = |taint: &&Taint| taint.key == CPU_SATURATED;
    // Saturation ranks a machine rather than costing it a taint's weight,
    // as being over does. Its processor pressure still weighs in its
    // headroom, so of two saturated machines the less pressed goes first.
    let weighed = rather_not
        .iter()
        .filter(|taint| !is_over(taint) && !is_saturated(taint))
        .map(|taint| costs(machine, taint, weights))
        .sum();
    let saturated = rather_not.iter().any(|taint| is_saturated(&taint));
    let kept = match machine
        .declared
        .as_ref()
        .and_then(|said| said.kept_lively.as_ref())
    {
        Some(_) if work.tolerating(KEPT_LIVELY) => Kept::Not,
        Some(_) if rather_not.iter().any(|taint| taint.key == KEPT_LIVELY) => Kept::Past,
        Some(_) => Kept::Within,
        None => Kept::Not,
    };
    Judged {
        name: machine.name.clone(),
        hard,
        rather_not,
        // A need of cores or of memory is a preference too, and the
        // first: for a machine with them free of the runs counted there
        // as well.
        preferred: (work.needs.iter())
            .filter(|need| names_cores(need) || names_memory(need))
            .chain(&work.prefers)
            .map(|need| free(need) == Some(true))
            .collect(),
        headroom: headroom(machine, load, weighed, lately, weights),
        over,
        unheard: !lately,
        saturated,
        kept,
        scarcest: {
            let (cpu, memory) = spare(machine, lately);
            cpu.min(memory)
        },
        unshown: load.placed,
    }
}

/// Whether `machine` is what `need` asks as of `now`, or unknown.
fn is(machine: &Machine, need: &Need, now: jiff::Timestamp) -> Option<bool> {
    match need {
        Need::Machine(name) => Some(&machine.name == name),
        Need::System(system) => machine.system.as_ref().map(|its| its == system),
        Need::Arch(arch) => Some(&machine.arch == arch),
        Need::Reach(network) => reaches(machine.declared.as_ref(), &machine.reached, network),
        Need::Accelerator(kind) => machine
            .accelerators
            .as_ref()
            .map(|all| all.iter().any(|one| one.kind == *kind)),
        Need::Tool(tool) => machine.kit.as_ref().map(|kit| kit.holds(tool)),
        Need::Cloud => machine
            .declared
            .as_ref()
            .map(|declared| declared.costs_money),
        Need::Trees => machine
            .declared
            .as_ref()
            .map(|declared| declared.trees.is_some()),
        Need::Cores(asked) => cores_free(machine, asked.get(), 0, now),
        Need::Memory(asked) => memory_free(machine, asked.get(), 0, now),
        Need::Other(name) => Some(&machine.name != name),
    }
}

/// Whether `machine` has `asked` of its cores free as of `now`, or
/// unknown where what is taken of them is ([`cores_taken`]). That is
/// the rule by which a machine's own queue turns a run away, with the
/// cores busy where the queue reads its load, each counted whole, so a
/// run sent by this is seldom turned away there, and the queue's word
/// is still the last.
///
/// Taken besides are `placed`, the cores of the runs placed there that
/// its room doesn't yet show ([`Starts::ran`]): none where a need is
/// judged, which a machine's own word alone refuses, and those counted
/// where a machine is ranked ([`judge`]). Its room may already show a
/// run still counted, which is then counted twice, so the count only
/// ever sends a run elsewhere first and never keeps one from a machine.
fn cores_free(machine: &Machine, asked: u32, placed: u32, now: jiff::Timestamp) -> Option<bool> {
    let (cores, taken) = cores_taken(machine, now)?;
    Some(taken + f64::from(placed) + f64::from(asked) <= f64::from(cores))
}

/// Whether `need` is of cores.
fn names_cores(need: &Need) -> bool {
    matches!(need, Need::Cores(_))
}

/// The cores work on `machine` may use and how many of them are taken
/// as of `now`, or unknown: where it says neither the cores work there
/// may use nor those it has, where its room, said within
/// [`ROOM_HEARD_WITHIN`], says no heavy runs in hand, or where some of
/// those runs said no cores and nothing covers them. One count, for
/// placing a run that names its cores and for weighing whether the
/// machines that cost money pack ([`crate::balance`]), so the two agree
/// on which machines may take a run; which of them a run is sent to
/// first also minds the runs just placed ([`cores_free`]).
///
/// Its cores are those it declares work may use, as [`headroom`] counts
/// them, else those it shows ([`cores_of`]). Taken are the greater of
/// the cores its runs in hand said, running and waiting, and the cores
/// busy now ([`busy_cores`]), never their sum: a run in hand isn't
/// counted twice, while work nobody said still counts.
///
/// A run running that said no cores is covered by the cores busy, which
/// may all be its own, so there the two are summed, and it is unknown
/// where the cores busy are unsaid. A run waiting uses nothing yet, so
/// one that said none, or whose cores its harness doesn't say, is
/// covered by nothing.
pub(crate) fn cores_taken(machine: &Machine, now: jiff::Timestamp) -> Option<(u32, f64)> {
    let cores = cores_of(machine)?;
    let in_hand = machine
        .room
        .as_ref()?
        .in_hand
        .filter(|_| heard(machine, now))?;
    let waiting = match in_hand.waiting_cores {
        Some(waiting) if waiting.unsaid == 0 => waiting.said,
        None if in_hand.waiting == 0 => 0,
        _ => return None,
    };
    let busy = busy_cores(machine, now);
    let said = f64::from(in_hand.cores.said) + f64::from(waiting);
    let taken = if in_hand.cores.unsaid > 0 {
        said + busy?
    } else {
        said.max(busy.unwrap_or(0.0))
    };
    Some((cores, taken))
}

/// The cores work on `machine` may use: those it declares, else those
/// it shows.
fn cores_of(machine: &Machine) -> Option<u32> {
    let declared = machine.declared.as_ref().and_then(|said| said.cores);
    declared.or(machine.cpu.cores)
}

/// Whether `machine`, away now, could have `asked` of its cores free
/// once it is back: unknown where it says no cores or its room last
/// said no runs in hand, as it then never may, whatever count is asked;
/// not where it has fewer in all; and otherwise it could, whatever its
/// room last said of them.
fn cores_ever(machine: &Machine, asked: u32) -> Option<bool> {
    let cores = cores_of(machine)?;
    machine.room.as_ref()?.in_hand?;
    Some(asked <= cores)
}

/// Whether `machine`, short of `asked` cores free as of `now` or unable
/// to say, may have them free at a later asking: it has as many in
/// all, of those work there may use, and its room, heard lately, says
/// its runs in hand, so what takes its cores is runs that end, whether
/// or not the cores they take can be counted ([`cores_taken`]). Not
/// one unheard, nor one whose room says no runs in hand, which never
/// says its cores free.
pub(crate) fn cores_free_later(machine: &Machine, asked: u32, now: jiff::Timestamp) -> bool {
    heard(machine, now) && cores_ever(machine, asked) == Some(true)
}

/// How many of `machine`'s cores are busy as of `now`, counted whole as
/// a queue counts its load, so part of a busy core takes none: the share
/// busy of those it shows, one below none read as none busy, since a
/// share is a peer's word and less than none would give back cores its
/// runs said. None where it says no share, or one that is
/// no number, where it shows no cores, or where the share was measured
/// longer from now than a room is heard within ([`ROOM_HEARD_WITHIN`]),
/// either way, or at no time it says. None too of a machine that
/// declares its cores: it is given a share of its host, its busy share
/// is of the processors that host lists ([`crate::busy`]), and it says
/// only the cores it is given, so the share is of a count nobody says.
fn busy_cores(machine: &Machine, now: jiff::Timestamp) -> Option<f64> {
    let declares = |said: &Declared| said.cores.is_some();
    if machine.declared.as_ref().is_some_and(declares) {
        return None;
    }
    let measured = machine.measured_at.parse::<jiff::Timestamp>().ok()?;
    if now.duration_since(measured).abs() > ROOM_HEARD_WITHIN {
        return None;
    }
    let busy = machine.cpu.busy.filter(|busy| busy.is_finite())?;
    Some((busy * f64::from(machine.cpu.cores?)).floor().max(0.0))
}

/// Whether `need` is of memory.
fn names_memory(need: &Need) -> bool {
    matches!(need, Need::Memory(_))
}

/// Whether `machine` has `asked` GiB of its memory free as of `now`, or
/// unknown where what is held of it is ([`memory_held`]): held, asked
/// and `placed` together are within what it may give
/// ([`memory_given`]). That is the rule by which a machine's own queue
/// turns away a run that says its memory, so a run sent by this is
/// seldom turned away there, and the queue's word is still the last.
///
/// Held besides are `placed`, the GiB of the runs placed there that its
/// room doesn't yet show ([`Starts::holds`]): none where a need is
/// judged and those counted where a machine is ranked, as its cores
/// are ([`cores_free`]), so the count only ever sends a run elsewhere
/// first and never keeps one from a machine.
fn memory_free(machine: &Machine, asked: u32, placed: u32, now: jiff::Timestamp) -> Option<bool> {
    let (memory, held) = memory_held(machine, now)?;
    let named = bytes(asked).saturating_add(bytes(placed));
    Some(held.saturating_add(named) <= memory_given(memory))
}

/// As many GiB, in bytes.
fn bytes(gib: u32) -> u64 {
    u64::from(gib) << 30
}

/// What a machine of `memory` bytes may give the runs that say theirs:
/// all but a fifth, which its queue keeps back for what nobody says.
fn memory_given(memory: u64) -> u64 {
    memory - memory / 5
}

/// The memory `machine` has and how much of it is held as of `now`, in
/// bytes, or unknown: where it says no memory, or where its room, said
/// within [`ROOM_HEARD_WITHIN`], says no heavy runs in hand.
///
/// Held is the greater of what its runs in hand said, running and
/// waiting, and what the room uses now, never their sum: a run in hand
/// isn't counted twice, while what nobody said still counts. A run
/// that said none, and every run of a harness that says no memory,
/// adds nothing to what was said: running, it shows in what the room
/// uses, and the fifth kept back ([`memory_given`]) is for what it and
/// everything else nobody says have yet to take. So a room's queue
/// counts it too, and the two agree.
fn memory_held(machine: &Machine, now: jiff::Timestamp) -> Option<(u64, u64)> {
    let memory = machine.memory?;
    let room = machine.room.as_ref()?;
    let in_hand = room.in_hand.filter(|_| heard(machine, now))?;
    let said = |runs: Option<crate::room::Memory>| runs.map_or(0, |runs| runs.said);
    let said = said(in_hand.memory).saturating_add(said(in_hand.waiting_memory));
    let uses = memory.saturating_sub(room.memory_available);
    Some((memory, said.max(uses)))
}

/// Whether `machine`, away now, could have `asked` GiB of its memory
/// free once it is back: unknown where it says no memory or its room
/// last said no runs in hand, as it then never may; not where it gives
/// less in all ([`memory_given`]); and otherwise it could, whatever
/// its room last said held.
fn memory_ever(machine: &Machine, asked: u32) -> Option<bool> {
    let memory = machine.memory?;
    machine.room.as_ref()?.in_hand?;
    Some(bytes(asked) <= memory_given(memory))
}

/// Whether `machine`, short of `asked` GiB of memory free as of `now`
/// or unable to say, may have them free at a later asking, as
/// [`cores_free_later`] is of its cores: it gives as much in all, and
/// its room, heard lately, says its runs in hand, so what holds its
/// memory may be runs that end.
pub(crate) fn memory_free_later(machine: &Machine, asked: u32, now: jiff::Timestamp) -> bool {
    heard(machine, now) && memory_ever(machine, asked) == Some(true)
}

/// Whether a machine `declared` so reaches `network`: always, as its
/// configuration declares; now, as the probe its configuration names last
/// answered by `reached`; or unknown, while that probe hasn't been heard or
/// nothing is declared.
fn reaches(
    declared: Option<&Declared>,
    reached: &BTreeMap<String, bool>,
    network: &str,
) -> Option<bool> {
    let declared = declared?;
    if declared.reach.iter().any(|always| always == network) {
        return Some(true);
    }
    if declared.probes.contains_key(network) {
        return reached.get(network).copied();
    }
    Some(false)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::BTreeMap;

    use crate::declared::{Declared, Probe};
    use crate::facts::{self, Accelerator, Power, Sources};
    use crate::room::{Pressure, Room, Takes};

    /// Half a minute after each machine here says its room.
    fn now() -> jiff::Timestamp {
        "2026-10-29T06:00:30Z".parse().expect("a time")
    }

    /// Places `work` among `machines` that carry nothing beyond what they
    /// say of themselves, half a minute after they said their room.
    fn place(work: &Work, machines: &[Machine]) -> Placement {
        place_at(work, machines, &Loads::new(), now(), &mut first)
    }

    /// Of the machines near the best, the best.
    fn first(_: usize) -> usize {
        0
    }

    /// A decision as a node that guards no network makes it
    /// ([`super::decide_at`]).
    fn decide_at(
        work: &Work,
        machines: &[Machine],
        loads: &Loads,
        unheard: (&[Miss], &Kits),
        now: jiff::Timestamp,
        pick: &mut dyn FnMut(usize) -> usize,
        weights: &Weights,
    ) -> Decision {
        let guarded = Guarded::of(&[]);
        super::decide_at(
            work,
            machines,
            loads,
            unheard,
            now,
            pick,
            (weights, &guarded),
        )
    }

    #[test]
    fn a_decision_says_how_each_machine_was_judged_and_its_chance() {
        let realm = [
            machine("kestrel", "linux", 32, &[]),
            machine("skiff", "linux", 32, &[]),
            pressed(machine("tern", "linux", 32, &[]), 75.0),
            machine("osprey", "macos", 32, &[]),
        ];
        let work = needing(vec![Need::System("linux".to_owned())]);
        let decision = decide_at(
            &work,
            &realm,
            &Loads::new(),
            (&[], &Kits::default()),
            now(),
            &mut first,
            &Weights::STARTING,
        );
        assert_eq!(placed(&decision.placement), Some("kestrel"));
        let judged: Vec<(&str, bool, f64)> = decision
            .judged
            .iter()
            .map(|one| (one.machine.as_str(), one.qualifies, one.chance))
            .collect();
        assert_eq!(
            judged,
            [
                ("kestrel", true, 0.5),
                ("skiff", true, 0.5),
                ("tern", true, 0.0),
                ("osprey", false, 0.0),
            ],
            "the two alike share the draw; one far behind and one not Linux have none"
        );
        let headroom = |name: &str| {
            decision
                .judged
                .iter()
                .find(|one| one.machine == name)
                .map(|one| one.headroom)
        };
        assert!(
            headroom("tern") < headroom("kestrel"),
            "a machine waiting on its processors has less headroom"
        );
    }

    #[test]
    fn a_set_of_weights_decides_as_its_weights_say() {
        // Kestrel's processor is 0.6 free and it carries nothing; skiff's is
        // all free and it carries four starts on its eight cores.
        let realm = [
            pressed(machine("kestrel", "linux", 32, &[]), 40.0),
            machine("skiff", "linux", 32, &[]),
        ];
        let loads = Loads::from([(
            "skiff".to_owned(),
            Load {
                sessions: 0,
                placed: 4,
                cores: 0,
                memory: 0,
            },
        )]);
        let work = needing(Vec::new());
        let starting = decide_as(
            &work,
            &realm,
            &loads,
            &[],
            now(),
            &Weights::STARTING,
            &Guarded::of(&[]),
        );
        assert_eq!(placed(&starting.placement), Some("skiff"));
        assert_eq!(starting.weights, Weights::STARTING);
        let heavier = Weights {
            session: 1.0,
            ..Weights::STARTING
        };
        let decided = decide_as(
            &work,
            &realm,
            &loads,
            &[],
            now(),
            &heavier,
            &Guarded::of(&[]),
        );
        assert_eq!(
            placed(&decided.placement),
            Some("kestrel"),
            "starts costing twice as much outweigh the busier processor"
        );
        assert_eq!(decided.weights, heavier, "a decision says what weighed it");
    }

    #[test]
    fn a_running_session_weighs_less_than_a_start_its_room_doesnt_show() {
        let kestrel = machine("kestrel", "linux", 32, &[]);
        let weighed = |load| headroom(&kestrel, load, 0.0, true, &Weights::STARTING);
        let costs = |load| weighed(Load::default()) - weighed(load);
        let running = costs(Load {
            sessions: 8,
            placed: 0,
            cores: 0,
            memory: 0,
        });
        assert!(
            (running - RUNNING_WEIGHT).abs() < 1e-9,
            "a session running on each of its eight cores costs the running weight: {running}"
        );
        let started = costs(Load {
            sessions: 0,
            placed: 8,
            cores: 0,
            memory: 0,
        });
        assert!(
            (started - SESSION_WEIGHT).abs() < 1e-9,
            "a start on each costs the session weight, as its room shows none of it: {started}"
        );
        assert!(
            running < started,
            "a running session costs less than a start: {running} against {started}"
        );
    }

    #[test]
    fn a_cool_machine_running_many_sessions_is_chosen_over_a_pressed_one() {
        // Many sessions in a turn, mostly waiting on a model, on a machine
        // whose processors are cool, against few on one that is pressed.
        let mut cool = pressed(machine("kestrel", "linux", 32, &[]), 10.0);
        cool.cpu.cores = Some(16);
        let hot = pressed(machine("osprey", "linux", 32, &[]), 70.0);
        let loads = Loads::from([
            (
                "kestrel".to_owned(),
                Load {
                    sessions: 48,
                    placed: 0,
                    cores: 0,
                    memory: 0,
                },
            ),
            (
                "osprey".to_owned(),
                Load {
                    sessions: 10,
                    placed: 0,
                    cores: 0,
                    memory: 0,
                },
            ),
        ]);
        let decide = |weights: &Weights| {
            let decided = decide_at(
                &needing(Vec::new()),
                &[cool.clone(), hot.clone()],
                &loads,
                (&[], &Kits::default()),
                now(),
                &mut first,
                weights,
            );
            placed(&decided.placement).map(str::to_owned)
        };
        assert_eq!(
            decide(&Weights::STARTING).as_deref(),
            Some("kestrel"),
            "what the sessions use already shows in its room"
        );
        assert_eq!(
            decide(&Weights::before_said()).as_deref(),
            Some("osprey"),
            "weighed as starts, they counted twice and sent the work to the pressed one"
        );
    }

    #[test]
    fn a_declared_fence_is_read_off_the_wire_and_none_can_be_declared() {
        let work: Work = serde_json::from_value(serde_json::json!({
            "needs": [], "fence": {"kind": "fence", "from": "spawn"},
        }))
        .expect("work");
        assert_eq!(
            work.fence,
            Some(DeclaredFence {
                kind: FenceKind::Fence,
                from: FenceFrom::Spawn,
            })
        );
        let unsaid: Work = serde_json::from_value(serde_json::json!({"needs": []})).expect("work");
        assert_eq!(unsaid.fence, None, "an older asker's work declares nothing");
        assert!(
            serde_json::to_value(&unsaid)
                .expect("said")
                .get("fence")
                .is_none(),
            "and says nothing of it to an older node"
        );
        // No start declares itself unfenced, nor in a fence this build
        // doesn't know, so each is passed over, judged as an older node
        // judges it, rather than refusing the start.
        let read = |fence: serde_json::Value| -> Option<DeclaredFence> {
            let work: Work =
                serde_json::from_value(serde_json::json!({"needs": [], "fence": fence}))
                    .expect("the work still reads");
            work.fence
        };
        for fence in [
            serde_json::json!({"kind": "none", "from": "quest"}),
            serde_json::json!({"kind": "sealed", "from": "spawn"}),
        ] {
            assert_eq!(read(fence.clone()), None, "{fence} is passed over");
        }
        // A source this build doesn't know moves nothing, so a strict
        // kind it names still raises, as it does with its source left
        // out, null or not a word.
        for fence in [
            serde_json::json!({"kind": "strict", "from": "orchestrator"}),
            serde_json::json!({"kind": "strict"}),
            serde_json::json!({"kind": "strict", "from": null}),
            serde_json::json!({"kind": "strict", "from": 5}),
        ] {
            assert_eq!(
                read(fence.clone()),
                Some(DeclaredFence {
                    kind: FenceKind::Strict,
                    from: FenceFrom::Unknown,
                }),
                "{fence} still raises"
            );
        }
    }

    #[test]
    fn weights_kept_before_running_was_said_weigh_a_running_session_as_a_start() {
        let kept: Weights = serde_json::from_str(r#"{"session": 0.5}"#).expect("weights");
        assert_eq!(kept.running, None, "a record's weights without it say none");
        let kestrel = machine("kestrel", "linux", 32, &[]);
        let weighed = |load| headroom(&kestrel, load, 0.0, true, &kept);
        let running = weighed(Load::default())
            - weighed(Load {
                sessions: 8,
                placed: 0,
                cores: 0,
                memory: 0,
            });
        assert!(
            (running - SESSION_WEIGHT).abs() < 1e-9,
            "and weigh each session running as a start, as placing did then: {running}"
        );
        let unsaid = serde_json::json!({"placement": {"refused": {"misses": []}}, "judged": []});
        let decision: Decision = serde_json::from_value(unsaid).expect("a decision");
        assert_eq!(
            decision.weights.running, None,
            "as does a decision kept before any weights were said"
        );
        assert_eq!(
            Weights::read(r#"{"session": 1.0}"#).map(|read| read.running),
            Ok(Some(RUNNING_WEIGHT)),
            "weights a replay reads take the starting one for it where left out"
        );
        assert_eq!(
            Weights::read(r#"{"running": 0.3}"#).map(|read| read.running),
            Ok(Some(0.3)),
            "and keep the one they name"
        );
        assert_eq!(
            Weights::read(r#"{"running": null}"#),
            Err("running is null, not a number".to_owned()),
            "a replay can't ask for the weighing of before by saying none"
        );
    }

    #[test]
    fn weights_read_as_json_start_from_the_starting_ones() {
        let read: Weights = serde_json::from_str(r#"{"session": 1.0}"#).expect("weights");
        assert_eq!(
            read,
            Weights {
                session: 1.0,
                running: None,
                keeps: None,
                ..Weights::STARTING
            }
        );
        let kept = serde_json::json!({"placement": {"refused": {"misses": []}}, "judged": []});
        let decision: Result<Decision, _> = serde_json::from_value(kept);
        assert!(
            decision.is_ok_and(|decision| decision.weights
                == Weights {
                    running: None,
                    keeps: None,
                    ..Weights::STARTING
                }),
            "a decision kept before weights were said was weighed by the starting ones of then"
        );
    }

    #[test]
    fn weights_read_refuse_what_isnt_a_weight_by_name() {
        assert_eq!(
            Weights::read(r#"{"session": 1.0}"#),
            Ok(Weights {
                session: 1.0,
                ..Weights::STARTING
            })
        );
        let misspelt = Weights::read(r#"{"sesion": 1.0}"#).expect_err("a misspelt weight");
        assert!(
            misspelt.contains("sesion") && misspelt.contains("session"),
            "names what was said and what the weights are: {misspelt}"
        );
        let worded = Weights::read(r#"{"cpu": "high"}"#).expect_err("a word for a weight");
        assert!(worded.contains("cpu"), "names the weight: {worded}");
        let listed = Weights::read("[1.0]").expect_err("a list");
        assert!(listed.contains("object"), "says what weights are: {listed}");
        for (said, why) in [
            (r#"{"cpu": null}"#, "null for a weight"),
            (r#"{"cpu": true}"#, "true for a weight"),
            (r#"{"near_best": -0.05}"#, "a weight below zero"),
            (r#"{"cpu": 1.0, "cpu": 2.0}"#, "a weight said twice"),
        ] {
            let refused = Weights::read(said).expect_err(why);
            let named = if said.contains("near_best") {
                "near_best"
            } else {
                "cpu"
            };
            assert!(
                refused.contains(named),
                "{why} is refused by name: {refused}"
            );
        }
        let escaped = Weights::read("{\"\\u001b[2J\": 1.0}").expect_err("an escape");
        assert!(
            !escaped.contains('\u{1b}'),
            "a name is said quoted: {escaped}"
        );
    }

    #[test]
    fn weights_read_take_nothing_said_and_whole_numbers_as_weights() {
        assert_eq!(Weights::read("{}"), Ok(Weights::STARTING));
        assert_eq!(
            Weights::read(r#"{"cpu": 2, "near_best": 0}"#),
            Ok(Weights {
                cpu: 2.0,
                near_best: 0.0,
                ..Weights::STARTING
            })
        );
    }

    #[test]
    fn a_kept_decision_still_reads_a_weight_it_doesnt_know() {
        let kept = serde_json::json!({
            "placement": {"refused": {"misses": []}},
            "judged": [],
            "weights": {"session": 1.0, "one_from_later": 3.0},
        });
        let decision: Result<Decision, _> = serde_json::from_value(kept);
        assert!(
            decision.is_ok_and(|decision| decision.weights.session > 0.9),
            "a record kept by a later node is read leniently"
        );
    }

    #[test]
    fn work_goes_at_random_to_one_of_the_machines_near_the_best() {
        let realm = [
            machine("skiff", "linux", 31, &[]),
            machine("kestrel", "linux", 32, &[]),
            machine("tern", "linux", 20, &[]),
            over(machine("osprey", "linux", 32, &[]), &[Limit::Cpu]),
        ];
        let mut near = Vec::new();
        for chosen in 0..2 {
            let placement = place_at(
                &needing(Vec::new()),
                &realm,
                &Loads::new(),
                now(),
                &mut |many| {
                    near.push(many);
                    chosen
                },
            );
            assert_eq!(
                placed(&placement),
                Some(["kestrel", "skiff"][chosen]),
                "the best first, then the next"
            );
        }
        assert_eq!(
            near,
            [2, 2],
            "kestrel and skiff are within the band, but neither tern, further off, nor osprey, over"
        );
    }

    /// A machine as it might say itself: `system` on `x86_64` with eight
    /// cores, plugged in, idle, with `free` GiB of its 64 and half its
    /// disk free, and reaching `reach`.
    pub(crate) fn machine(name: &str, system: &str, free: u64, reach: &[&str]) -> Machine {
        Machine {
            system: Some(system.to_owned()),
            arch: "x86_64".to_owned(),
            cpu: facts::Cpu {
                model: None,
                cores: Some(8),
                busy: None,
            },
            memory: Some(64 << 30),
            disk: Some(1 << 40),
            disk_free: Some(1 << 39),
            disk_band: None,
            accelerators: Some(Vec::new()),
            power: Some(Power {
                on_battery: false,
                charge: None,
            }),
            room: Some(Room {
                said_at: "2026-10-29T06:00:00Z".to_owned(),
                memory_available: free << 30,
                pressure: Pressure {
                    cpu: 0.0,
                    memory: 0.0,
                    io: 0.0,
                },
                takes: Takes {
                    builds: 1,
                    vm_tests: 1,
                },
                over: Some(Vec::new()),
                saturated: None,
                cpu_minute: None,
                memory_full_minute: None,
                io_full_minute: None,
                in_hand: None,
                lent: None,
                store_main_age: None,
                lacks: None,
                lacks_unsaid: None,
            }),
            declared: Some(Declared {
                reach: reach.iter().map(|&one| one.to_owned()).collect(),
                ..Declared::default()
            }),
            ..facts::measure(name, &Sources::nowhere())
        }
    }

    fn placed(placement: &Placement) -> Option<&str> {
        match placement {
            Placement::Placed { machine, .. } => Some(machine),
            _ => None,
        }
    }

    /// A small machine made from an offer, as `machine` says it, holding
    /// `most` sessions at most by its own word where given.
    fn capped(name: &str, most: Option<u32>) -> Machine {
        let mut one = machine(name, "NixOS", 12, &["cloud"]);
        if let Some(declared) = one.declared.as_mut() {
            declared.sessions_at_most = most;
        }
        one
    }

    #[test]
    fn a_machine_holding_its_most_sessions_is_refused_for_it() {
        let machines = [capped("wren", Some(1)), capped("tern", Some(2))];
        let holding = BTreeMap::from([("wren".to_owned(), 1), ("tern".to_owned(), 1)]);
        assert_eq!(
            full(&machines, &holding, &Loads::new(), &BTreeMap::new()),
            vec![Miss {
                machine: "wren".to_owned(),
                because: vec![Because::Full(1)],
            }],
            "wren holds its one, while tern has room for a second"
        );
        let refused = full(&machines, &holding, &Loads::new(), &BTreeMap::new());
        let work = needing(vec![Need::Reach("cloud".to_owned())]);
        let decision =
            decide_refusing(&work, &machines, &Loads::new(), &refused, &Guarded::of(&[]));
        assert_eq!(
            placed(&decision.placement),
            Some("tern"),
            "the start goes where there is room"
        );
        let both = BTreeMap::from([("wren".to_owned(), 1), ("tern".to_owned(), 2)]);
        let refused = full(&machines, &both, &Loads::new(), &BTreeMap::new());
        assert!(
            matches!(
                decide_refusing(&work, &machines, &Loads::new(), &refused, &Guarded::of(&[]))
                    .placement,
                Placement::Refused { .. }
            ),
            "with both full it goes nowhere, so a machine is made for it"
        );
    }

    #[test]
    fn a_start_placed_and_not_yet_shown_counts_toward_a_machines_most() {
        let machines = [capped("wren", Some(1))];
        let loads = Loads::from([(
            "wren".to_owned(),
            Load {
                sessions: 0,
                placed: 1,
                cores: 0,
                memory: 0,
            },
        )]);
        assert_eq!(
            full(&machines, &BTreeMap::new(), &loads, &BTreeMap::new()).len(),
            1,
            "a burst of starts doesn't all land before the first shows"
        );
    }

    // KP0L6A (2026-11-23): S99IA2's second cloud slot was placed on a VM
    // promised one session, eight minutes after the first, whose fenced
    // pi said nothing of itself.
    #[test]
    fn a_session_its_node_holds_fills_a_machine_though_nothing_says_it_is_one() {
        let mut wren = capped("wren", None);
        wren.holds = Some(1);
        let promised = BTreeMap::from([("wren".to_owned(), 1)]);
        assert_eq!(
            full(&[wren.clone()], &BTreeMap::new(), &Loads::new(), &promised),
            vec![Miss {
                machine: "wren".to_owned(),
                because: vec![Because::Full(1)],
            }],
            "the one its node holds fills it, long after its start is forgotten"
        );
        let mut roomy = capped("wren", Some(2));
        roomy.holds = Some(1);
        let holding = BTreeMap::from([("wren".to_owned(), 1)]);
        assert!(
            full(&[roomy], &holding, &Loads::new(), &BTreeMap::new()).is_empty(),
            "a held session that says it is one is counted once, not twice"
        );
        wren.holds = None;
        assert!(
            full(&[wren], &BTreeMap::new(), &Loads::new(), &promised).is_empty(),
            "a node too old to say counts only the sessions known, as before"
        );
    }

    #[test]
    fn a_machine_kept_for_its_person_is_full_one_short_of_its_most() {
        let machines = [capped("wren", None), capped("tern", None)];
        let promised = BTreeMap::from([("wren".to_owned(), 4), ("tern".to_owned(), 4)]);
        let holding = BTreeMap::from([("wren".to_owned(), 3), ("tern".to_owned(), 3)]);
        let keeping = BTreeSet::from(["wren".to_owned()]);
        assert_eq!(
            full_keeping(&machines, &holding, &Loads::new(), &promised, &keeping),
            vec![Miss {
                machine: "wren".to_owned(),
                because: vec![Because::Full(3)],
            }],
            "its last is kept, though a machine not kept takes its fourth"
        );
        assert!(
            full(&machines, &holding, &Loads::new(), &promised).is_empty(),
            "and for its person, it takes the fourth"
        );
    }

    #[test]
    fn an_offers_promised_most_caps_a_machine_saying_none_of_its_own() {
        let machines = [capped("wren", None), capped("tern", Some(3))];
        let holding = BTreeMap::from([("wren".to_owned(), 1), ("tern".to_owned(), 1)]);
        let promised = BTreeMap::from([("wren".to_owned(), 1), ("tern".to_owned(), 1)]);
        assert_eq!(
            full(&machines, &holding, &Loads::new(), &promised),
            vec![Miss {
                machine: "wren".to_owned(),
                because: vec![Because::Full(1)],
            }],
            "wren is capped by its offer, and tern's own word comes before its offer's"
        );
        assert!(
            full(&machines, &holding, &Loads::new(), &BTreeMap::new()).is_empty(),
            "a machine nothing caps takes any number, as before"
        );
    }

    pub(crate) fn needing(needs: Vec<Need>) -> Work {
        Work {
            needs,
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        }
    }

    #[test]
    fn work_goes_to_a_machine_that_is_what_it_needs() {
        let realm = [
            machine("skiff", "linux", 8, &["home", "internet", "work-services"]),
            machine("tern", "linux", 12, &["home", "internet"]),
            machine("kestrel", "macos", 30, &["home", "internet"]),
        ];
        let placement = place(
            &needing(vec![Need::Reach("work-services".to_owned())]),
            &realm,
        );
        assert_eq!(placed(&placement), Some("skiff"), "only skiff reaches it");
        let Placement::Placed { passed, .. } = placement else {
            unreachable!()
        };
        assert!(
            passed
                .iter()
                .all(|miss| miss.because
                    == [Because::Lacks(Need::Reach("work-services".to_owned()))]),
            "each other machine lacks it: {passed:?}"
        );
        assert_eq!(
            placed(&place(
                &needing(vec![Need::System("linux".to_owned())]),
                &realm
            )),
            Some("tern"),
            "of those that qualify, the one with the most memory free"
        );
        let mut work = needing(vec![Need::System("linux".to_owned())]);
        work.prefers = vec![Need::Reach("work-services".to_owned())];
        assert_eq!(
            placed(&place(&work, &realm)),
            Some("skiff"),
            "a preference met outranks memory free"
        );
    }

    #[test]
    fn a_machine_on_its_battery_below_the_mark_takes_no_new_work() {
        let mut kestrel = machine("kestrel", "macos", 30, &["home"]);
        kestrel.power = Some(Power {
            on_battery: true,
            charge: Some(awake::LOW_CHARGE - 1),
        });
        let realm = [kestrel.clone()];
        let only_it = needing(vec![Need::System("macos".to_owned())]);
        assert_eq!(
            placed(&place(&only_it, &realm)),
            None,
            "not even what only it can take"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates = vec![LOW_BATTERY.to_owned(), ON_BATTERY.to_owned()];
        assert_eq!(
            placed(&place(&tolerant, &realm)),
            Some("kestrel"),
            "unless the work doesn't mind"
        );
        kestrel.power = Some(Power {
            on_battery: true,
            charge: Some(awake::LOW_CHARGE),
        });
        assert_eq!(
            placed(&place(&only_it, &[kestrel])),
            Some("kestrel"),
            "at the mark it still takes work"
        );
    }

    #[test]
    fn a_machine_that_would_rather_not_takes_work_only_when_none_else_will() {
        let mut kestrel = machine("kestrel", "macos", 30, &["home"]);
        kestrel.power = Some(Power {
            on_battery: true,
            charge: Some(40),
        });
        let mut skiff = machine("skiff", "linux", 2, &["home"]);
        let realm = [kestrel.clone(), skiff.clone()];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &realm)),
            Some("skiff"),
            "a machine on its battery goes after one plugged in"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates = vec![ON_BATTERY.to_owned()];
        assert_eq!(
            placed(&place(&tolerant, &realm)),
            Some("kestrel"),
            "unless the work doesn't mind"
        );
        assert_eq!(
            placed(&place(
                &needing(vec![Need::System("macos".to_owned())]),
                &realm
            )),
            Some("kestrel"),
            "and it still takes what only it can"
        );

        skiff.room.as_mut().expect("a room").over = Some(vec![Limit::Memory]);
        kestrel.power = None;
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[skiff.clone(), kestrel])),
            Some("kestrel"),
            "a machine past its queue's memory limit goes after one that isn't"
        );

        skiff.declared.as_mut().expect("declared").taints = vec![Taint {
            key: "fleets".to_owned(),
            effect: Effect::Never,
            why: "no fleets here".to_owned(),
        }];
        let only = [skiff];
        assert!(
            matches!(
                place(&needing(Vec::new()), &only),
                Placement::Refused { .. }
            ),
            "a taint that refuses keeps work off even the only machine"
        );
        let mut fleet = needing(Vec::new());
        fleet.tolerates = vec!["fleets".to_owned()];
        assert_eq!(
            placed(&place(&fleet, &only)),
            Some("skiff"),
            "unless the work tolerates it"
        );
    }

    #[test]
    fn a_machine_whose_disk_is_filling_goes_after_one_with_room() {
        let mut skiff = machine("skiff", "linux", 30, &[]);
        let mut tern = machine("tern", "linux", 2, &[]);
        skiff.disk_band = Some(Band::NearlyFull);
        tern.disk_band = Some(Band::Healthy);
        let realm = [skiff.clone(), tern.clone()];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &realm)),
            Some("tern"),
            "a disk past healthy weighs against its machine, though it has more memory free"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates = vec!["disk-filling".to_owned()];
        assert_eq!(
            placed(&place(&tolerant, &realm)),
            Some("skiff"),
            "unless the work doesn't mind"
        );
        let mut before = needing(Vec::new());
        before.tolerates = vec!["disk-pressure".to_owned()];
        assert_eq!(
            placed(&place(&before, &realm)),
            Some("skiff"),
            "nor does work minding it by the name it had before"
        );
        skiff.disk_band = None;
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[skiff, tern])),
            Some("skiff"),
            "a disk no guard bands is no reason to pass a machine by"
        );
    }

    #[test]
    fn a_machine_whose_room_lacks_what_a_session_needs_takes_no_work() {
        let lacking = |names: &[&str]| {
            let mut skiff = machine("skiff", "linux", 30, &[]);
            skiff.room.as_mut().expect("a room").lacks =
                Some(names.iter().map(|&name| name.to_owned()).collect());
            skiff
        };
        let lacks = |machine: &Machine| {
            taints(machine)
                .into_iter()
                .filter(|taint| taint.key.starts_with(LACKS))
                .collect::<Vec<_>>()
        };
        let refuses = |name: &str| Taint {
            key: format!("lacks-{name}"),
            effect: Effect::Never,
            why: format!(
                "its room says a session there would lack {name} and 1 more, each by \
                 its own key; no run is kept off"
            ),
        };
        let skiff = lacking(&["tool-gateway", "delta"]);
        assert_eq!(
            lacks(&skiff),
            vec![refuses("tool-gateway"), refuses("delta")],
            "it refuses once for each thing it lacks, by the name its room said, and \
             each says it is one of several, since a row of `machines` names the first"
        );
        assert_eq!(
            lacks(&lacking(&["github"])),
            vec![Taint {
                key: "lacks-github".to_owned(),
                effect: Effect::Never,
                why: "its room says a session there would lack github (key \
                      lacks-github); no run is kept off"
                    .to_owned(),
            }],
            "one thing lacked is said alone, its key named and nothing urged: an agent \
             told to tolerate the key would land a session that fails"
        );
        let lone = [skiff.clone()];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &lone)),
            None,
            "a session started there would fail in its first minute, so it waits instead"
        );
        let crowded = machine("tern", "linux", 2, &[]);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[skiff, crowded])),
            Some("tern"),
            "and goes to a machine that lacks nothing, however little room that has"
        );
        let tolerating = |keys: &[&str]| {
            let mut work = needing(Vec::new());
            work.tolerates = keys.iter().map(|&key| key.to_owned()).collect();
            work
        };
        assert_eq!(
            placed(&place(&tolerating(&["lacks-tool-gateway"]), &lone)),
            None,
            "work that needs none of one thing is still kept off by the other"
        );
        assert_eq!(
            placed(&place(
                &tolerating(&["lacks-tool-gateway", "lacks-delta"]),
                &lone
            )),
            Some("skiff"),
            "and lands where it needs none of what the room lacks, as a build does a token"
        );
        let fed = lacking(&[]);
        let mut silent = fed.clone();
        silent.room.as_mut().expect("a room").lacks = None;
        for (machine, said) in [(fed, "lacks nothing"), (silent, "says none of it")] {
            assert_eq!(
                lacks(&machine),
                Vec::new(),
                "a room that {said} refuses nothing"
            );
            assert_eq!(
                placed(&place(&needing(Vec::new()), &[machine])),
                Some("skiff"),
                "so a room that {said} takes work"
            );
        }
    }

    // The last hole in placement's order of work (2026-12-11): a room
    // whose node is told of a queue's record that says nothing was
    // placed on as a room that lacks nothing, so a start naming no
    // machine could land on a room no keeper had yet said a word of.
    #[test]
    fn a_room_whose_lacks_go_unsaid_takes_a_start_only_where_no_other_will() {
        // As a node hears it of another: by the room's own words.
        let unsaid = |mut one: Machine, word: &str| {
            let room = one.room.as_ref().expect("a room");
            let mut said = serde_json::to_value(room).expect("a room says itself");
            said["lacks_unsaid"] = serde_json::json!(word);
            one.room = Some(serde_json::from_value(said).expect("a room still"));
            one
        };
        let minds = |machine: &Machine| {
            taints(machine)
                .into_iter()
                .filter(|taint| taint.key == "room-unsaid")
                .collect::<Vec<_>>()
        };
        let word = "its queue's record isn't there";
        let skiff = unsaid(machine("skiff", "linux", 30, &[]), word);
        assert_eq!(
            minds(&skiff),
            vec![Taint {
                key: "room-unsaid".to_owned(),
                effect: Effect::PreferNot,
                why: format!("its room doesn't say what a session there would lack ({word})"),
            }],
            "it would rather not, and says why in the room's own word"
        );
        assert!(
            taints(&skiff)
                .iter()
                .all(|taint| taint.effect != Effect::Never),
            "and nothing of it refuses: a keeper broken on every room costs no start"
        );
        let lone = [skiff.clone()];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &lone)),
            Some("skiff"),
            "so a start lands there where no other machine will take it, and waits \
             for nothing"
        );
        let realm = [skiff.clone(), machine("tern", "linux", 2, &[])];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &realm)),
            Some("tern"),
            "and goes to a room that says what it lacks, however little room that has"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates = vec!["room-unsaid".to_owned()];
        assert_eq!(
            placed(&place(&tolerant, &realm)),
            Some("skiff"),
            "unless the work doesn't mind"
        );
        let met = as_a_run_meets(&realm);
        assert!(
            met.iter().all(|one| minds(one).is_empty()),
            "a run starts no session, so it meets no room that minds for one"
        );
        let (loads, kits) = (Loads::new(), Kits::default());
        let run = decide_run_as_of(
            &needing(Vec::new()),
            &realm,
            &loads,
            &[],
            &kits,
            now(),
            &Guarded::of(&[]),
        );
        assert_eq!(
            placed(&run.placement),
            Some("skiff"),
            "and lands where the most room is"
        );
        for state in [Readiness::Stopped, Readiness::Unreachable] {
            let mut away = skiff.clone();
            away.state = state;
            assert_eq!(
                minds(&away),
                Vec::new(),
                "a machine away says nothing of its room now, as with what it lacks"
            );
        }
        let mut silent = machine("skiff", "linux", 30, &[]);
        silent.room.as_mut().expect("a room").lacks = None;
        assert_eq!(
            minds(&silent),
            Vec::new(),
            "a room that only leaves out what it lacks, as an older harness's does, \
             minds nothing"
        );
    }

    // What shows a refusal keeps a hundred and twenty characters of
    // its why (`balance::MOST_WHY_CHARS`): cut sooner, a row said a
    // room refuses and never that a run still goes there.
    #[test]
    fn what_a_room_lacks_is_said_in_a_why_a_row_keeps_whole() {
        let longest = |named: &[String]| {
            let mut skiff = machine("skiff", "linux", 30, &[]);
            skiff.room.as_mut().expect("a room").lacks = Some(named.to_vec());
            (taints(&skiff).into_iter())
                .filter(|taint| taint.key.starts_with(LACKS))
                .map(|taint| taint.why.chars().count())
                .max()
        };
        let eight: Vec<String> = (0..8).map(|at| format!("{at}{}", "x".repeat(23))).collect();
        let most = crate::balance::MOST_WHY_CHARS;
        // A fixture that laid no taint would say none, which is under
        // any bound.
        assert!(
            longest(&eight).is_some_and(|longest| longest <= most),
            "eight names of twenty-four letters each say a why kept whole: {:?}",
            longest(&eight)
        );
        assert_eq!(
            longest(&["x".repeat(23)]),
            Some(most),
            "and one name of twenty-three letters does alone, to the letter"
        );
        assert_eq!(
            longest(&["x".repeat(24)]),
            Some(most + 2),
            "one of twenty-four is cut, by its last two letters"
        );
    }

    // Our council on what a room lacks (2026-12-07): a start a room was
    // woken for waited for the room to be handed what it lacks though
    // something no feed mends refused it too, so it waited a quarter of
    // an hour for a refusal that was certain.
    #[test]
    fn only_what_a_room_lacks_alone_is_worth_a_starts_wait() {
        let mut skiff = machine("skiff", "linux", 30, &[]);
        skiff.room.as_mut().expect("a room").lacks = Some(vec!["delta".to_owned()]);
        let work = needing(vec![Need::Machine("skiff".to_owned())]);
        let misses = |work: &Work, skiff: &Machine| match place(work, std::slice::from_ref(skiff)) {
            Placement::Pending { misses } | Placement::Refused { misses } => misses,
            Placement::Placed { .. } => Vec::new(),
        };
        let alone = |work: &Work, skiff: &Machine| {
            kept_off_by_its_lacks_alone(work, skiff, &misses(work, skiff))
        };
        assert!(
            alone(&work, &skiff),
            "a room that lacks a thing, and refuses for nothing else, is worth waiting for"
        );
        let mut tolerant = work.clone();
        tolerant.tolerates = vec!["lacks-delta".to_owned()];
        assert!(
            !alone(&tolerant, &skiff),
            "work that tolerates the lack is kept off by nothing"
        );
        let mut needy = work.clone();
        needy.needs.push(Need::Tool("a-tool-it-hasnt".to_owned()));
        assert!(
            !alone(&needy, &skiff),
            "a need the room doesn't meet is mended by no feed"
        );
        let declares = |key: &str| {
            let mut skiff = skiff.clone();
            skiff.declared.as_mut().expect("declared").taints = vec![Taint {
                key: key.to_owned(),
                effect: Effect::Never,
                why: "its own word".to_owned(),
            }];
            skiff
        };
        assert!(
            !alone(&work, &declares(CORDONED)),
            "nor is a taint it declares beside the lack"
        );
        assert!(
            !alone(&work, &declares("lacks-delta")),
            "nor one it declares under the room's own key: by source, never by key"
        );
        let mut fed = skiff.clone();
        fed.room.as_mut().expect("a room").lacks = Some(Vec::new());
        assert!(
            !alone(&work, &fed),
            "and a room that lacks nothing keeps nothing off"
        );
    }

    // Our council on the wait to be fed (2026-12-07): it is asked of
    // what the placer said of that machine, and nothing held that.
    // Where the placer said nothing of it, or spoke of another alone,
    // nothing shows its lack is what keeps the work off, so no wait is
    // worth it.
    #[test]
    fn a_room_the_placer_said_nothing_of_is_worth_no_wait() {
        let mut skiff = machine("skiff", "linux", 30, &[]);
        skiff.room.as_mut().expect("a room").lacks = Some(vec!["delta".to_owned()]);
        let work = needing(vec![Need::Machine("skiff".to_owned())]);
        assert!(
            !kept_off_by_its_lacks_alone(&work, &skiff, &[]),
            "no miss says its lack keeps the work off"
        );
        let mut osprey = skiff.clone();
        osprey.name = "osprey".to_owned();
        let there = needing(vec![Need::Machine("osprey".to_owned())]);
        let (Placement::Pending { misses } | Placement::Refused { misses }) =
            place(&there, std::slice::from_ref(&osprey))
        else {
            panic!("a room that lacks a thing takes no start");
        };
        assert!(
            kept_off_by_its_lacks_alone(&there, &osprey, &misses)
                && !kept_off_by_its_lacks_alone(&work, &skiff, &misses),
            "what is said of another machine says nothing of this one: {misses:?}"
        );
    }

    // A run starts no session, and every run the node asks of a room
    // beside names no toleration (one that did is refused), so ten
    // rooms that lost a token would otherwise go dark for builds.
    #[test]
    fn a_run_is_kept_off_no_room_by_what_a_session_there_would_lack() {
        type Decides =
            fn(&Work, &[Machine], &Loads, &[Miss], &Kits, jiff::Timestamp, &Guarded) -> Decision;
        let mut skiff = machine("skiff", "linux", 30, &[]);
        skiff.room.as_mut().expect("a room").lacks =
            Some(vec!["tool-gateway".to_owned(), "delta".to_owned()]);
        let work = needing(Vec::new());
        let decide = |decide: Decides, realm: &[Machine]| {
            let decision = decide(
                &work,
                realm,
                &Loads::new(),
                &[],
                &Kits::default(),
                now(),
                &Guarded::of(&[]),
            );
            placed(&decision.placement).map(str::to_owned)
        };
        let lone = [skiff.clone()];
        assert_eq!(
            decide(decide_newest_as_of, &lone),
            None,
            "a start is kept off a room that lacks what its session needs"
        );
        assert_eq!(
            decide(decide_run_as_of, &lone).as_deref(),
            Some("skiff"),
            "a run that tolerates nothing lands there all the same"
        );
        skiff.declared.as_mut().expect("declared").taints = vec![Taint {
            key: CORDONED.to_owned(),
            effect: Effect::Never,
            why: "being drained".to_owned(),
        }];
        assert_eq!(
            decide(decide_run_as_of, &[skiff]),
            None,
            "what refuses for another reason keeps a run off as it did"
        );
    }

    // What is set aside for a run is what a room said, at its source,
    // and never a key: lifted by the key, one room's word that it lacks
    // `delta` let every run past a `lacks-delta` another machine
    // declares, or is given by the taints file, for a reason of its own.
    #[test]
    fn a_run_is_kept_off_by_a_taint_a_machine_declares_under_a_rooms_key() {
        let mut skiff = machine("skiff", "linux", 30, &[]);
        skiff.room.as_mut().expect("a room").lacks = Some(vec!["delta".to_owned()]);
        let declares = |mut one: Machine| {
            one.declared.as_mut().expect("declared").taints = vec![Taint {
                key: "lacks-delta".to_owned(),
                effect: Effect::Never,
                why: "its keeper keeps Delta's work off it".to_owned(),
            }];
            one
        };
        let tern = declares(machine("tern", "linux", 12, &[]));
        let run = |needs: Vec<Need>, realm: &[Machine]| {
            let (loads, kits) = (Loads::new(), Kits::default());
            let decision = decide_run_as_of(
                &needing(needs),
                realm,
                &loads,
                &[],
                &kits,
                now(),
                &Guarded::of(&[]),
            );
            placed(&decision.placement).map(str::to_owned)
        };
        let both = [skiff.clone(), tern];
        assert_eq!(
            run(vec![Need::Machine("tern".to_owned())], &both),
            None,
            "a run is kept off the machine that declares the taint, whatever skiff's room says"
        );
        assert_eq!(
            run(Vec::new(), &both).as_deref(),
            Some("skiff"),
            "and goes to the room whose own word was all that refused"
        );
        assert_eq!(
            run(Vec::new(), &[declares(skiff)]),
            None,
            "a room that says it lacks a thing and declares the same key refuses a run by \
             what it declares"
        );
    }

    // A room that lost its token, idled and was stopped was otherwise
    // never started again, and a restart is what gives the token back.
    #[test]
    fn what_a_room_away_last_said_it_lacks_is_no_reason_to_pass_it_by() {
        let lacking = |state: Readiness| {
            let mut tern = machine("tern", "linux", 12, &[]);
            tern.room.as_mut().expect("a room").lacks = Some(vec!["delta".to_owned()]);
            tern.state = state;
            tern
        };
        for state in [Readiness::Stopped, Readiness::Unreachable] {
            let keys: Vec<String> = (taints(&lacking(state)).into_iter())
                .map(|taint| taint.key)
                .collect();
            assert_eq!(
                keys,
                Vec::<String>::new(),
                "{state:?}: what it lacked says nothing of it once it is back"
            );
        }
        let work = Work {
            may_wait: true,
            ..needing(Vec::new())
        };
        let Placement::Pending { misses } = place(&work, &[lacking(Readiness::Unreachable)]) else {
            panic!("work that may wait waits for a room out of reach, whatever it last lacked")
        };
        assert_eq!(
            misses,
            [Miss {
                machine: "tern".to_owned(),
                because: vec![Because::Unreachable],
            }],
            "and its being away is the whole of why not now"
        );
        let Placement::Refused { misses } = place(&work, &[lacking(Readiness::Stopped)]) else {
            panic!("work isn't placed on a stopped machine")
        };
        assert_eq!(
            misses,
            [Miss {
                machine: "tern".to_owned(),
                because: vec![Because::Stopped(None)],
            }],
            "a stopped room is missed for being stopped alone, so it may be started again"
        );
    }

    #[test]
    fn a_disk_past_healthy_is_said_as_full_as_its_guard_says() {
        let mut skiff = machine("skiff", "linux", 30, &[]);
        for (band, said) in [
            (Band::Filling, "filling"),
            (Band::NearlyFull, "nearly full"),
            (Band::CriticallyFull, "critically full"),
        ] {
            skiff.disk_band = Some(band);
            let why = taints(&skiff)
                .into_iter()
                .find(|taint| taint.key == "disk-filling")
                .map(|taint| taint.why);
            assert_eq!(
                why.as_deref(),
                Some(format!("its disk guard says its disk is {said}").as_str()),
                "a disk {said} is said as {said}"
            );
        }
    }

    #[test]
    fn a_machine_whose_disk_is_critically_full_takes_no_work() {
        let mut skiff = machine("skiff", "linux", 30, &[]);
        skiff.disk_band = Some(Band::CriticallyFull);
        let lone = [skiff.clone()];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &lone)),
            None,
            "work started on a full disk fails to write, so it waits instead"
        );
        let mut filling = needing(Vec::new());
        filling.tolerates = vec![DISK_FILLING.to_owned()];
        assert_eq!(
            placed(&place(&filling, &lone)),
            None,
            "minding no filling disk isn't minding no full one"
        );
        filling.tolerates = vec!["disk-pressure".to_owned()];
        assert_eq!(
            placed(&place(&filling, &lone)),
            None,
            "nor is it by the filling disk's key before"
        );
        let mut full = needing(Vec::new());
        full.tolerates = vec![DISK_FILLING.to_owned(), DISK_FULL.to_owned()];
        assert_eq!(
            placed(&place(&full, &lone)),
            Some("skiff"),
            "unless the work says it minds neither"
        );
        skiff.disk_band = Some(Band::NearlyFull);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[skiff])),
            Some("skiff"),
            "a disk nearly full only weighs against its machine"
        );
    }

    /// `machine` working as hard as `cpu` percent of the last ten seconds
    /// waited on a processor, as its queue says.
    pub(crate) fn pressed(mut machine: Machine, cpu: f64) -> Machine {
        machine.room.as_mut().expect("a room").pressure.cpu = cpu;
        machine
    }

    /// `machine` past each of `limits`, as its queue says.
    fn over(mut machine: Machine, limits: &[Limit]) -> Machine {
        machine.room.as_mut().expect("a room").over = Some(limits.to_vec());
        machine
    }

    #[test]
    fn a_saturated_machine_is_never_chosen_while_another_is_not() {
        let kestrel = pressed(machine("kestrel", "macos", 60, &[]), 85.0);
        let osprey = pressed(machine("osprey", "linux", 8, &[]), 40.0);
        let decision = decide_at(
            &needing(Vec::new()),
            &[kestrel.clone(), osprey.clone()],
            &Loads::new(),
            (&[], &Kits::default()),
            now(),
            &mut first,
            &Weights::STARTING,
        );
        let chances: Vec<(&str, bool, f64)> = decision
            .judged
            .iter()
            .map(|one| (one.machine.as_str(), one.saturated, one.chance))
            .collect();
        assert_eq!(
            chances,
            [("kestrel", true, 0.0), ("osprey", false, 1.0)],
            "a saturated machine is never drawn beside one that isn't, however near its room"
        );
        let Placement::Placed {
            machine: chosen,
            passed,
        } = decision.placement
        else {
            panic!("one takes it");
        };
        assert_eq!(
            chosen, "osprey",
            "however much memory a machine has, processors saturated send work elsewhere"
        );
        assert_eq!(
            said(&passed),
            "kestrel would rather not: its processors are saturated, at pressure 85",
            "and it says why"
        );
        let busier = pressed(osprey.clone(), 90.0);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[kestrel.clone(), busier])),
            Some("kestrel"),
            "every machine saturated, the work still goes to the one with most room"
        );
        let at_the_line = pressed(osprey.clone(), SATURATED_PRESSURE);
        assert_eq!(
            placed(&place(
                &needing(Vec::new()),
                &[kestrel.clone(), at_the_line]
            )),
            Some("kestrel"),
            "a machine at the line itself is saturated"
        );
        let over_only = over(osprey.clone(), &[Limit::Cpu]);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[kestrel.clone(), over_only])),
            Some("osprey"),
            "a machine only over goes before one saturated"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates.push(CPU_SATURATED.to_owned());
        assert_eq!(
            placed(&place(&tolerant, &[kestrel, osprey])),
            Some("kestrel"),
            "work that minds no saturation weighs it as any other room"
        );
    }

    /// `machine` carrying a taint by `key` that only prefers not, as its
    /// own word.
    fn rather_not_by(mut machine: Machine, key: &str) -> Machine {
        let declared = machine.declared.as_mut().expect("declared");
        declared.taints.push(Taint {
            key: key.to_owned(),
            effect: Effect::PreferNot,
            why: "it is to be emptied".to_owned(),
        });
        machine
    }

    /// `machine` saying of itself that it is cordoned, by the word a
    /// start spells to tolerate it.
    fn cordoned(machine: Machine) -> Machine {
        rather_not_by(machine, "cordoned")
    }

    /// Osprey idle, and tern heard with room but loaded within it: at
    /// processor pressure 70 with 4 GiB of its 64 available.
    fn idle_and_loaded() -> (Machine, Machine) {
        let osprey = machine("osprey", "linux", 60, &[]);
        (osprey, pressed(machine("tern", "linux", 4, &[]), 70.0))
    }

    /// How `work` is decided among `machines`, the best of those near
    /// the best chosen, half a minute after they said their room.
    fn decided(work: &Work, machines: &[Machine]) -> Decision {
        let kits = (&[][..], &Kits::default());
        let loads = Loads::new();
        decide_at(
            work,
            machines,
            &loads,
            kits,
            now(),
            &mut first,
            &Weights::STARTING,
        )
    }

    // Our council 000075 (2026-12-06) and KP0L6A's ruling on it
    // (8d2c67f6): a taint that would rather not cost one unit of
    // headroom, so the machine a packer cordons, the emptiest, outscored
    // a neighbour at half load and kept drawing the work it was to shed.
    #[test]
    fn a_cordoned_machine_takes_no_work_while_another_as_good_stands() {
        let (osprey, tern) = idle_and_loaded();
        let realm = [cordoned(osprey.clone()), tern.clone()];
        let decision = decided(&needing(Vec::new()), &realm);
        let judged: Vec<(&str, bool, f64)> = decision
            .judged
            .iter()
            .map(|one| (one.machine.as_str(), one.cordoned, one.chance))
            .collect();
        assert_eq!(
            judged,
            [("osprey", true, 0.0), ("tern", false, 1.0)],
            "one cordoned is never drawn beside one heard with room and as good in all \
             else, however idle it is and however loaded the other within its room"
        );
        let Placement::Placed {
            machine: chosen,
            passed,
        } = &decision.placement
        else {
            panic!("one takes it");
        };
        assert_eq!(chosen, "tern", "so new work leaves it to empty");
        assert_eq!(
            said(passed),
            "osprey would rather not: it is to be emptied",
            "and it says why"
        );
        let kept = serde_json::to_value(&decision.judged).expect("it serializes");
        assert_eq!(
            (kept[0].get("cordoned"), kept[1].get("cordoned")),
            (Some(&serde_json::json!(true)), None),
            "the record says which machine was, and nothing of one that wasn't"
        );

        let plain = decided(&needing(Vec::new()), &[osprey, tern]);
        let cost = plain.judged[0].headroom - decision.judged[0].headroom;
        assert!(
            (cost - RATHER_NOT_WEIGHT).abs() < 1e-9,
            "it still costs a taint's weight of headroom, for a reader of headroom alone: {cost}"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates.push("cordoned".to_owned());
        assert_eq!(
            placed(&place(&tolerant, &realm)),
            Some("osprey"),
            "work that tolerates the key weighs it as any machine, and it has the most room"
        );
    }

    // KP0L6A chose where it goes (8d2c67f6): a cordon lets a room empty
    // and never makes work worse off, so it sends none to a machine the
    // person works at, past its room or silent while the cordoned one
    // stands fine.
    #[test]
    fn a_cordoned_machine_takes_work_before_one_lively_over_saturated_or_unheard() {
        let (osprey, tern) = idle_and_loaded();
        let osprey = cordoned(osprey);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[osprey.clone(), tern])),
            Some("tern"),
            "it goes after one heard with room"
        );
        let roomy = || machine("tern", "linux", 62, &[]);
        let mut silent = roomy();
        silent.room.as_mut().expect("a room").said_at = "2026-10-29T05:00:00Z".to_owned();
        for (other, how) in [
            (lively(roomy(), 80, None), "kept lively within its ceiling"),
            (
                over(roomy(), &[Limit::Memory]),
                "over a limit of its queue's",
            ),
            (pressed(roomy(), 85.0), "saturated"),
            (silent, "unheard"),
        ] {
            assert_eq!(
                placed(&place(&needing(Vec::new()), &[osprey.clone(), other])),
                Some("osprey"),
                "and before one {how}, whatever room that one has"
            );
        }
        let (_, loaded) = idle_and_loaded();
        let both_over = [
            over(osprey, &[Limit::Memory]),
            over(loaded, &[Limit::Memory]),
        ];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &both_over)),
            Some("tern"),
            "ranked with others for what else is so of it, it goes after those of them not \
             cordoned, though it has the more headroom"
        );
    }

    // Our council 000076 (2026-12-06): a cordon ordered ahead of all else
    // sent a run to cores just claimed while the cordoned machine's stood
    // free, work past what it prefers and cloud work to an older kit.
    // Each leaves the work worse placed, so a cordon orders only machines
    // alike in all placement orders ahead of headroom.
    #[test]
    fn a_cordon_yields_to_cores_free_to_what_work_prefers_and_to_a_newer_kit() {
        let (_, loaded) = idle_and_loaded();
        let osprey = machine("osprey", "linux", 60, &["work"]);
        let realm = [
            cordoned(with_runs(osprey, 2, None, None)),
            with_runs(loaded, 2, None, None),
        ];
        let mut starts = Starts::default();
        starts.ran("tern", 4, now());
        let claimed = starts.loads(&realm, std::iter::empty(), now());
        let went = |work: &Work, loads: &Loads| {
            let kits = (&[][..], &Kits::default());
            let run = Weights::for_a_run();
            let decision = decide_at(work, &realm, loads, kits, now(), &mut first, &run);
            placed(&decision.placement).map(str::to_owned)
        };
        let run = needing(vec![cores(3)]);
        assert_eq!(
            (went(&run, &Loads::new()), went(&run, &claimed)),
            (Some("tern".to_owned()), Some("osprey".to_owned())),
            "a run both have the cores for leaves the cordoned one alone, and one whose cores \
             a run just placed on the other takes goes where they are free"
        );
        let preferring = Work {
            prefers: vec![Need::Reach("work".to_owned())],
            ..needing(Vec::new())
        };
        assert_eq!(
            went(&preferring, &Loads::new()).as_deref(),
            Some("osprey"),
            "work preferring what only the cordoned machine has still goes to it"
        );

        let realm = [
            cordoned(carrying("osprey", 30, "/nix/store/bbbb-kit-2")),
            carrying("tern", 4, "/nix/store/aaaa-kit-1"),
        ];
        let mut kits = Kits::default();
        let kept = (
            kits.hear(&realm[1..], "2026-12-01T00:00:00Z".parse().expect("a time")),
            kits.hear(&realm, "2026-12-03T00:00:00Z".parse().expect("a time")),
        );
        assert!(kept.0.is_none() && kept.1.is_none(), "no file keeps them");
        assert_eq!(
            among_kits(&needing(vec![Need::Cloud]), &realm, &kits),
            ["osprey"],
            "cloud work goes to the newest kit's machine alone, cordoned or not"
        );
    }

    // KP0L6A's second bound on a cordon (5b717606): it never causes a
    // make. A machine is made only for work no machine takes, and a
    // start is asked of the cloud instead only where it is placed past a
    // machine's room, so work only the cordoned machine fits must be
    // placed on it, neither pending nor refused nor past its room.
    #[test]
    fn work_only_a_cordoned_machine_fits_still_goes_to_it_and_none_is_made() {
        let (osprey, tern) = idle_and_loaded();
        let osprey = cordoned(osprey);
        let both = [osprey.clone(), tern.clone()];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &both)),
            Some("tern"),
            "work both fit leaves the cordoned one alone"
        );
        let mut refusing = tern;
        refusing.declared.as_mut().expect("declared").taints = vec![Taint {
            key: "fleets".to_owned(),
            effect: Effect::Never,
            why: "no fleets here".to_owned(),
        }];
        for (needs, realm, how) in [
            (
                vec![Need::Machine("osprey".to_owned())],
                &both[..],
                "naming it",
            ),
            (Vec::new(), &both[..1], "with no other machine"),
            (
                Vec::new(),
                &[osprey.clone(), refusing][..],
                "the other refuses",
            ),
        ] {
            let decision = decided(&needing(needs), realm);
            assert_eq!(
                placed(&decision.placement),
                Some("osprey"),
                "work {how} is placed on it, so none is made: {:?}",
                decision.placement
            );
            assert!(
                !placed_past_room(&decision),
                "work {how} isn't placed past its room, so no start goes to the cloud instead"
            );
        }
        let mut refusing = machine("osprey", "linux", 60, &[]);
        refusing.declared.as_mut().expect("declared").taints = vec![Taint {
            key: "cordoned".to_owned(),
            effect: Effect::Never,
            why: "it is to be emptied".to_owned(),
        }];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[refusing])),
            None,
            "said as `never` the key refuses as any taint does: only `prefer_not` orders"
        );
    }

    // Only the key `cordoned` orders machines. Ordering them by any taint
    // that would rather not fails this: such a taint by another key
    // weighs as before, one unit of headroom, and its machine goes
    // before one cordoned, which yields to nothing but what the next
    // test names.
    #[test]
    fn a_taint_that_would_rather_not_by_another_key_still_only_weighs() {
        let (osprey, tern) = idle_and_loaded();
        assert_eq!(
            placed(&place(
                &needing(Vec::new()),
                &[cordoned(osprey.clone()), tern.clone()]
            )),
            Some("tern"),
            "cordoned, idle osprey is passed for loaded tern"
        );
        let minding = rather_not_by(osprey.clone(), "fleets-later");
        let decision = decided(&needing(Vec::new()), &[minding, tern.clone()]);
        assert_eq!(
            placed(&decision.placement),
            Some("osprey"),
            "by another key, idle osprey still takes the work despite its taint"
        );
        assert!(!decision.judged[0].cordoned, "and is recorded as no cordon");
        let mut unplugged = tern.clone();
        unplugged.power = Some(Power {
            on_battery: true,
            charge: None,
        });
        let decision = decided(&needing(Vec::new()), &[cordoned(osprey.clone()), unplugged]);
        assert_eq!(
            (placed(&decision.placement), decision.judged[0].chance),
            (Some("tern"), 0.0),
            "one that would rather not by another key, as on its battery, goes before one \
             cordoned: {}",
            said(match &decision.placement {
                Placement::Placed { passed, .. } => passed,
                _ => &[],
            })
        );
        let plain = decided(&needing(Vec::new()), &[osprey, tern]);
        let cost = plain.judged[0].headroom - decision.judged[0].headroom;
        assert!(
            (cost - RATHER_NOT_WEIGHT).abs() < 1e-9,
            "the taint costs it a taint's weight of headroom, as before: {cost}"
        );
    }

    /// `machine` kept lively at processor pressure `cpu` at most, with
    /// `memory_available` bytes kept available where given.
    fn lively(mut machine: Machine, cpu: u32, memory_available: Option<u64>) -> Machine {
        machine.declared.as_mut().expect("declared").kept_lively = Some(Lively {
            cpu,
            memory_available,
            memory_full: None,
            io_full: None,
            io_full_from: Vec::new(),
            misshapen: Vec::new(),
        });
        machine
    }

    #[test]
    fn a_machine_kept_lively_takes_work_only_after_every_other_heard_with_room() {
        // The one kept lively has far the most room, and is still passed.
        let kestrel = lively(pressed(machine("kestrel", "linux", 60, &[]), 5.0), 28, None);
        let osprey = pressed(machine("osprey", "macos", 8, &[]), 40.0);
        let mut agents = needing(Vec::new());
        agents.fence = Some(DeclaredFence {
            kind: FenceKind::Fence,
            from: FenceFrom::Spawn,
        });
        for work in [needing(Vec::new()), agents] {
            let decision = decide_as(
                &work,
                &[kestrel.clone(), osprey.clone()],
                &Loads::new(),
                &[],
                now(),
                &Weights::STARTING,
                &Guarded::of(&[]),
            );
            assert_eq!(
                placed(&decision.placement),
                Some("osprey"),
                "another machine with room goes first, for the person's work and an agent's"
            );
            let lively: Vec<(&str, bool, bool)> = decision
                .judged
                .iter()
                .map(|one| (one.machine.as_str(), one.kept_lively, one.over))
                .collect();
            assert_eq!(
                lively,
                [("kestrel", true, false), ("osprey", false, false)],
                "and its record says which was kept lively, within its ceiling"
            );
        }
        let decision = judged_now(
            &needing(Vec::new()),
            &[kestrel.clone(), over(osprey.clone(), &[Limit::Memory])],
        );
        assert_eq!(
            placed(&decision.placement),
            Some("kestrel"),
            "but one kept lively within its ceiling goes before one over a limit, swamped"
        );
        let small = lively(pressed(machine("wren", "linux", 2, &[]), 27.0), 28, None);
        let decision = judged_now(
            &needing(Vec::new()),
            &[small, over(osprey.clone(), &[Limit::Cpu])],
        );
        assert_eq!(
            placed(&decision.placement),
            Some("wren"),
            "by its rank, not its room, and before one over only its queue's processor limit"
        );
        assert!(
            placed_past_room(&decision),
            "and counts as past room, so the person's start goes to the cloud before it"
        );
        let decision = judged_now(
            &needing(Vec::new()),
            &[
                over(kestrel.clone(), &[Limit::Memory]),
                over(osprey.clone(), &[Limit::Memory]),
            ],
        );
        assert_eq!(
            placed(&decision.placement),
            Some("osprey"),
            "both over a limit, the one not kept lively goes first"
        );
        let saturated = pressed(osprey.clone(), 90.0);
        let decision = judged_now(&needing(Vec::new()), &[kestrel.clone(), saturated]);
        assert_eq!(
            placed(&decision.placement),
            Some("kestrel"),
            "but one kept lively within its ceiling goes before one saturated"
        );
        assert!(
            placed_past_room(&decision),
            "and counts as past room, so the person's start still goes to the cloud first"
        );
        let mut unheard = osprey.clone();
        unheard.room.as_mut().expect("a room").said_at = "2026-10-29T05:50:00Z".to_owned();
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[kestrel.clone(), unheard])),
            Some("kestrel"),
            "and before one unheard, whose room shows nothing"
        );
        let wren = lively(pressed(machine("wren", "linux", 60, &[]), 10.0), 28, None);
        let tern = pressed(machine("tern", "macos", 8, &[]), 60.0);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[wren, tern, kestrel])),
            Some("tern"),
            "of two kept lively and one not, the one not goes first however pressed"
        );
    }

    #[test]
    fn a_machine_kept_lively_past_its_ceiling_goes_after_every_heard_but_never_refuses() {
        let kestrel = lively(
            pressed(machine("kestrel", "linux", 60, &[]), 30.0),
            28,
            None,
        );
        let osprey = pressed(machine("osprey", "macos", 8, &[]), 90.0);
        let decision = decide_as(
            &needing(Vec::new()),
            &[kestrel.clone(), osprey],
            &Loads::new(),
            &[],
            now(),
            &Weights::STARTING,
            &Guarded::of(&[]),
        );
        let Placement::Placed {
            machine: chosen,
            passed,
        } = &decision.placement
        else {
            panic!("one takes it");
        };
        assert_eq!(
            chosen, "osprey",
            "past its ceiling, it goes after one saturated"
        );
        assert_eq!(
            said(passed),
            "kestrel would rather not: it is kept lively, at processor pressure 28 at most, \
             and is at 30 over ten seconds",
            "and says why"
        );
        let alone = decide_as(
            &needing(Vec::new()),
            std::slice::from_ref(&kestrel),
            &Loads::new(),
            &[],
            now(),
            &Weights::STARTING,
            &Guarded::of(&[]),
        );
        assert_eq!(
            placed(&alone.placement),
            Some("kestrel"),
            "where nothing else takes it, it still does, rather than the start failing"
        );
        assert!(
            placed_past_room(&alone),
            "and is past its room, so the person's start may go to the cloud"
        );
        let short = lively(
            pressed(machine("kestrel", "linux", 12, &[]), 5.0),
            28,
            Some(16 << 30),
        );
        let decision = decide_as(
            &needing(Vec::new()),
            &[short],
            &Loads::new(),
            &[],
            now(),
            &Weights::STARTING,
            &Guarded::of(&[]),
        );
        assert!(
            placed_past_room(&decision),
            "with less memory available than it keeps, it is past its ceiling too"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates.push(KEPT_LIVELY.to_owned());
        let decision = decide_as(
            &tolerant,
            std::slice::from_ref(&kestrel),
            &Loads::new(),
            &[],
            now(),
            &Weights::STARTING,
            &Guarded::of(&[]),
        );
        assert!(
            !placed_past_room(&decision),
            "work tolerating its ceiling counts it within its room"
        );
    }

    #[test]
    fn a_machine_kept_lively_is_judged_by_its_ceiling_and_tolerated_as_any() {
        let saturated = pressed(machine("osprey", "macos", 8, &[]), 90.0);
        let chosen_of = |one: Machine, other: &Machine, work: &Work| {
            let decision = judged_now(work, &[one, other.clone()]);
            (
                placed(&decision.placement).map(str::to_owned),
                said_of(&decision),
            )
        };
        let at = |cpu: f64| lively(pressed(machine("kestrel", "linux", 60, &[]), cpu), 28, None);
        let anything = needing(Vec::new());
        for (kestrel, why) in [
            (at(28.0), "at its ceiling it is within it"),
            (
                over(at(5.0), &[Limit::Cpu]),
                "over its queue's limit, within its ceiling",
            ),
        ] {
            let (chosen, _) = chosen_of(kestrel, &saturated, &anything);
            assert_eq!(
                chosen.as_deref(),
                Some("kestrel"),
                "{why}, before one saturated"
            );
        }
        let mut unheard = pressed(machine("osprey", "macos", 8, &[]), 40.0);
        unheard.room.as_mut().expect("a room").said_at = "2026-10-29T05:50:00Z".to_owned();
        let (chosen, _) = chosen_of(at(30.0), &unheard, &anything);
        assert_eq!(
            chosen.as_deref(),
            Some("kestrel"),
            "past its ceiling, it still goes before one unheard"
        );
        let keeping = |free| {
            lively(
                pressed(machine("kestrel", "linux", free, &[]), 5.0),
                28,
                Some(16 << 30),
            )
        };
        let (chosen, _) = chosen_of(keeping(20), &saturated, &anything);
        assert_eq!(
            chosen.as_deref(),
            Some("kestrel"),
            "with more memory available than it keeps, it is within its ceiling"
        );
        let osprey = pressed(machine("osprey", "macos", 8, &[]), 40.0);
        assert_eq!(
            chosen_of(keeping(12), &osprey, &anything),
            (
                Some("osprey".to_owned()),
                "kestrel would rather not: it is kept lively, with 16384 MiB available at \
                 least, and has 12288"
                    .to_owned()
            ),
            "with less, it is past it, and says why"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates.push(KEPT_LIVELY.to_owned());
        let decision = judged_now(&tolerant, &[at(30.0), osprey]);
        assert_eq!(
            placed(&decision.placement),
            Some("kestrel"),
            "work tolerating its ceiling ranks it as any machine, roomiest first"
        );
        assert!(
            decision.judged.iter().all(|one| !one.kept_lively),
            "and records it as not kept lively"
        );
    }

    #[test]
    fn a_machine_kept_lively_is_judged_by_its_minute_where_its_node_says_one() {
        let saturated = pressed(machine("osprey", "macos", 8, &[]), 90.0);
        let anything = needing(Vec::new());
        let over_a_minute = |seconds: f64, minute: f64| {
            let mut kestrel = lively(
                pressed(machine("kestrel", "linux", 60, &[]), seconds),
                28,
                None,
            );
            kestrel.room.as_mut().expect("a room").cpu_minute = Some(minute);
            judged_now(&anything, &[kestrel, saturated.clone()])
        };
        let burst = over_a_minute(60.0, 20.0);
        assert_eq!(
            placed(&burst.placement),
            Some("kestrel"),
            "a burst of seconds over the ceiling, within it over a minute, is within it"
        );
        let steady = over_a_minute(5.0, 29.4);
        assert_eq!(
            placed(&steady.placement),
            Some("osprey"),
            "a minute past the ceiling is past it, however calm the last seconds"
        );
        assert_eq!(
            said_of(&steady),
            "kestrel would rather not: it is kept lively, at processor pressure 28 at most, \
             and is at 30 over a minute",
            "and says which it read"
        );
        assert_eq!(
            placed(&over_a_minute(60.0, 28.0).placement),
            Some("kestrel"),
            "a minute at the ceiling itself is within it"
        );
    }

    #[test]
    fn a_machine_kept_lively_is_past_its_ceiling_once_memory_stalls_all_its_work() {
        let saturated = pressed(machine("osprey", "macos", 8, &[]), 90.0);
        let anything = needing(Vec::new());
        let stalled = |most: Option<u32>, full: Option<f64>| {
            let mut kestrel = lively(pressed(machine("kestrel", "linux", 60, &[]), 5.0), 28, None);
            kestrel
                .declared
                .as_mut()
                .and_then(|said| said.kept_lively.as_mut())
                .expect("kept lively")
                .memory_full = most;
            kestrel.room.as_mut().expect("a room").memory_full_minute = full;
            judged_now(&anything, &[kestrel, saturated.clone()])
        };
        let past = stalled(Some(3), Some(3.04));
        assert_eq!(
            placed(&past.placement),
            Some("osprey"),
            "a minute past its memory ceiling is past it, however light its processors"
        );
        assert_eq!(
            said_of(&past),
            "kestrel would rather not: it is kept lively, at memory pressure 3 at most, \
             and is at 3.1 over a minute",
            "and says which it read"
        );
        assert_eq!(
            said_of(&stalled(Some(1), Some(1.1))),
            "kestrel would rather not: it is kept lively, at memory pressure 1 at most, \
             and is at 1.1 over a minute",
            "a tenth the kernel said reads as itself, never a tenth high"
        );
        for (most, full, why) in [
            (
                Some(3),
                Some(3.0),
                "a minute at the ceiling itself is within it",
            ),
            (
                Some(3),
                None,
                "a room saying no minute, as an older node's, is within it",
            ),
            (
                None,
                Some(40.0),
                "a machine holding to no memory ceiling is never past one",
            ),
        ] {
            assert_eq!(
                placed(&stalled(most, full).placement),
                Some("kestrel"),
                "{why}"
            );
        }
    }

    #[test]
    fn a_machine_kept_lively_is_past_its_ceiling_once_its_disks_stall_all_its_work() {
        let saturated = pressed(machine("osprey", "macos", 8, &[]), 90.0);
        let anything = needing(Vec::new());
        let stalled = |most: Option<u32>, full: Option<f64>| {
            let mut kestrel = lively(pressed(machine("kestrel", "linux", 60, &[]), 5.0), 28, None);
            kestrel
                .declared
                .as_mut()
                .and_then(|said| said.kept_lively.as_mut())
                .expect("kept lively")
                .io_full = most;
            let room = kestrel.room.as_mut().expect("a room");
            room.io_full_minute = full;
            // Memory stalls past where a memory ceiling would sit, which
            // a ceiling naming only the disks never reads.
            room.memory_full_minute = Some(40.0);
            judged_now(&anything, &[kestrel, saturated.clone()])
        };
        let past = stalled(Some(1), Some(8.64));
        assert_eq!(
            placed(&past.placement),
            Some("osprey"),
            "a minute past its disk ceiling is past it, however light its processors"
        );
        assert_eq!(
            said_of(&past),
            "kestrel would rather not: it is kept lively, at disk pressure 1 at most, \
             and is at 8.7 over a minute",
            "and says which it read"
        );
        for (most, full, why) in [
            (
                Some(1),
                Some(1.0),
                "a minute at the ceiling itself is within it",
            ),
            (
                Some(1),
                None,
                "a room saying no minute, as an older node's or a Mac's, is within it",
            ),
            (
                None,
                Some(40.0),
                "a machine holding to no disk ceiling is never past one",
            ),
        ] {
            assert_eq!(
                placed(&stalled(most, full).placement),
                Some("kestrel"),
                "{why}"
            );
        }
    }

    // A memory ceiling read as strictly as it can be, every byte, is said in
    // a reason as that, never as a count of MiB no machine has.
    #[test]
    fn a_ceiling_held_to_every_byte_says_so_in_its_reason() {
        let room = machine("kestrel", "linux", 8, &[]).room.expect("a room");
        let why = past_lively(
            &Lively {
                cpu: 100,
                memory_available: Some(u64::MAX),
                memory_full: None,
                io_full: None,
                io_full_from: Vec::new(),
                misshapen: Vec::new(),
            },
            &room,
        )
        .expect("past it");
        assert!(
            why.contains("every byte") && !why.contains(&(u64::MAX >> 20).to_string()),
            "{why}"
        );
    }

    // Read part by part, a misshapen part holds a machine to no less than
    // the figure it says, or than the one meant where it says none, and
    // keeps the rest of its ceiling: whatever its room, it is past
    // wherever the ceiling it meant would be.
    #[test]
    fn a_misshapen_part_of_a_ceiling_never_loosens_it() {
        use serde_json::json;
        let well = json!({"cpu": 28, "memory_available": 8_000_000_000_u64,
            "memory_full": 3, "io_full": 1});
        let read = |said: serde_json::Value| {
            let (lively, said) = crate::declared::ceiling_read(&said.to_string());
            (lively.expect("kept lively"), said)
        };
        let (meant, _) = read(well.clone());
        // The ceiling with `part` holding nothing, so what the rest holds.
        let without = |lively: &Lively, part: &str| {
            let mut lively = lively.clone();
            match part {
                "cpu" => lively.cpu = u32::MAX,
                "memory_available" => lively.memory_available = None,
                "memory_full" => lively.memory_full = None,
                _ => lively.io_full = None,
            }
            lively
        };
        // Whether `room`, with `available` bytes free, is past `most` of
        // `part` read as the number it is, a percent under none held at
        // none, the most any ceiling can hold.
        let passes = |part: &str, most: f64, room: &Room, available: f64| match part {
            "cpu" => room.cpu_minute.unwrap_or(room.pressure.cpu) > most.max(0.0),
            "memory_available" => available < most,
            "memory_full" => room
                .memory_full_minute
                .is_some_and(|full| full > most.max(0.0)),
            _ => room.io_full_minute.is_some_and(|full| full > most.max(0.0)),
        };
        let mut rooms = Vec::new();
        for cpu in [0.0, 10.0, 28.4, 28.6, 100.0] {
            for memory in [None, Some(0.0), Some(0.4), Some(3.4), Some(3.6), Some(10.0)] {
                for io in [None, Some(0.0), Some(0.6), Some(1.4), Some(10.0)] {
                    for (bytes, available) in [(0, 0.0), (29, 29.0), (8 * 10_u64.pow(9), 8e9)] {
                        let mut room = machine("kestrel", "linux", 8, &[]).room.expect("a room");
                        room.cpu_minute = Some(cpu);
                        room.memory_full_minute = memory;
                        room.io_full_minute = io;
                        room.memory_available = bytes;
                        rooms.push((room, available));
                    }
                }
            }
        }
        for (part, figure) in [
            ("cpu", 28.0),
            ("memory_available", 8e9),
            ("memory_full", 3.0),
            ("io_full", 1.0),
        ] {
            for misshapen in [
                json!(28.5),
                json!(0.5),
                json!(3.5),
                json!(-1),
                json!(-0.5),
                json!(1e30),
                json!(100.5),
                json!(280.5),
                json!("28"),
                json!(true),
                json!([28]),
                json!({"most": 28}),
            ] {
                let mut said = well.clone();
                said[part] = misshapen.clone();
                let (lively, said) = read(said);
                assert!(
                    said.len() == 1 && said[0].contains(&format!("ceiling's {part} ")),
                    "a {part} of {misshapen} is said on the log by name: {said:?}"
                );
                assert_eq!(
                    without(&lively, part),
                    without(&meant, part),
                    "a {part} of {misshapen} keeps the rest of the ceiling"
                );
                // A percent past 100 turns its part off, and no machine
                // has fewer bytes than none, so either holds no less than
                // the figure meant.
                let most = misshapen
                    .as_f64()
                    .filter(|most| {
                        if part == "memory_available" {
                            *most >= 0.0
                        } else {
                            *most <= 100.0
                        }
                    })
                    .unwrap_or(figure);
                for (room, available) in &rooms {
                    let ought = past_lively(&without(&meant, part), room).is_some()
                        || passes(part, most, room, *available);
                    assert!(
                        !ought || past_lively(&lively, room).is_some(),
                        "a {part} of {misshapen} holds {room:?} no less"
                    );
                }
            }
        }
    }

    #[test]
    fn a_room_made_for_agents_takes_work_naming_no_worker_ahead_of_a_machine_kept_lively() {
        let kestrel = lively(
            pressed(machine("kestrel", "linux", 60, &[]), 20.0),
            28,
            None,
        );
        let mut wren = machine("wren", "linux", 30, &[]);
        wren.declared.as_mut().expect("declared").costs_money = true;
        let anything = needing(Vec::new());
        let chosen_of = |wren: &Machine| {
            placed(&judged_now(&anything, &[kestrel.clone(), wren.clone()]).placement)
                .map(str::to_owned)
        };
        assert_eq!(
            chosen_of(&wren).as_deref(),
            Some("kestrel"),
            "a machine that costs money, not made for agents, takes none of it"
        );
        wren.held_for = HeldFor::Agents;
        assert_eq!(
            chosen_of(&wren).as_deref(),
            Some("wren"),
            "a room made for agents takes it, ahead of a machine kept lively"
        );
        assert_eq!(
            placed(&judged_now(&needing(vec![Need::Cloud]), &[kestrel.clone(), wren]).placement),
            Some("wren"),
            "and is in the cloud still"
        );
    }

    /// How `work` is decided among `machines`, as the tests' clock says now.
    fn judged_now(work: &Work, machines: &[Machine]) -> Decision {
        decide_as(
            work,
            machines,
            &Loads::new(),
            &[],
            now(),
            &Weights::STARTING,
            &Guarded::of(&[]),
        )
    }

    /// Why each machine `decision` passed was passed, as [`said`] says it.
    fn said_of(decision: &Decision) -> String {
        match &decision.placement {
            Placement::Placed { passed, .. } => said(passed),
            Placement::Pending { misses } | Placement::Refused { misses } => said(misses),
        }
    }

    #[test]
    fn saturation_holds_through_the_band_between_its_lines() {
        let band = Saturation::default();
        let judged: Vec<bool> = [84.0, 85.0, 80.0, 75.0, 74.0, 84.0, 85.0]
            .into_iter()
            .map(|cpu| band.judge(cpu))
            .collect();
        assert_eq!(
            judged,
            [false, true, true, true, false, false, true],
            "saturated at 85 or more, and saturated still until under 75"
        );
        assert!(
            band.judge(f64::NAN),
            "a pressure that is no number changes nothing"
        );
    }

    #[test]
    fn a_node_says_its_verdict_in_its_room_unless_its_host_did() {
        let room = |cpu: f64, saturated: Option<bool>| {
            let mut machine = pressed(machine("kestrel", "macos", 60, &[]), cpu);
            let mut room = machine.room.take().expect("a room");
            room.saturated = saturated;
            room
        };
        let band = Saturation::default();
        let mut hot = room(90.0, None);
        band.say(Some(&mut hot));
        assert_eq!(hot.saturated, Some(true), "its own room says its verdict");
        let mut eased = room(80.0, None);
        band.say(Some(&mut eased));
        assert_eq!(eased.saturated, Some(true), "and holds it through the band");
        let mut hosts = room(80.0, Some(false));
        band.say(Some(&mut hosts));
        assert_eq!(
            hosts.saturated,
            Some(false),
            "a host's verdict told to a machine within it stands"
        );
        let mut own = room(80.0, None);
        band.say(Some(&mut own));
        assert_eq!(
            own.saturated,
            Some(false),
            "and forgets its own, so its own after the host's isn't judged by one from before"
        );
        band.say(Some(&mut room(90.0, Some(true))));
        let mut quiet = room(80.0, None);
        band.say(Some(&mut quiet));
        assert_eq!(
            quiet.saturated,
            Some(false),
            "nor takes the host's verdict for its own once the host goes quiet"
        );
        band.say(Some(&mut room(90.0, None)));
        band.say(None);
        let mut after = room(80.0, None);
        band.say(Some(&mut after));
        assert_eq!(
            after.saturated,
            Some(false),
            "a measure with no room forgets the verdict, so one after a \
             silence isn't judged by one from before it"
        );
    }

    #[test]
    fn a_room_says_whether_it_is_saturated_over_its_pressure() {
        let unjudged = pressed(machine("kestrel", "macos", 60, &[]), 78.0);
        let osprey = pressed(machine("osprey", "linux", 8, &[]), 40.0);
        assert_eq!(
            placed(&place(
                &needing(Vec::new()),
                &[unjudged.clone(), osprey.clone()]
            )),
            Some("kestrel"),
            "under the line, a room that says nothing isn't saturated"
        );
        let mut held = unjudged;
        held.room.as_mut().expect("a room").saturated = Some(true);
        let Placement::Placed {
            machine: chosen,
            passed,
        } = place(&needing(Vec::new()), &[held.clone(), osprey.clone()])
        else {
            panic!("one takes it");
        };
        assert_eq!(
            chosen, "osprey",
            "a machine its node still judges saturated goes after, under where it saturates"
        );
        assert_eq!(
            said(&passed),
            "kestrel would rather not: its processors are saturated still, at pressure 78, \
             until it falls under 75",
            "and it says why"
        );
        let mut hot = pressed(machine("kestrel", "macos", 60, &[]), 85.0);
        hot.room.as_mut().expect("a room").saturated = Some(true);
        let Placement::Placed { passed, .. } = place(&needing(Vec::new()), &[hot, osprey.clone()])
        else {
            panic!("one takes it");
        };
        assert_eq!(
            said(&passed),
            "kestrel would rather not: its processors are saturated, at pressure 85",
            "from where it saturates, it is saturated, not still"
        );
        let mut eased = pressed(machine("kestrel", "macos", 60, &[]), 85.0);
        eased.room.as_mut().expect("a room").saturated = Some(false);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[eased, osprey.clone()])),
            Some("kestrel"),
            "a room its node says isn't saturated isn't, whatever its pressure"
        );
        let unsaid = pressed(machine("kestrel", "macos", 60, &[]), 82.0);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[unsaid, osprey])),
            Some("osprey"),
            "a room from a node too old to say is judged by the line"
        );
    }

    #[test]
    fn a_machine_unheard_goes_after_one_heard_saturated() {
        let kestrel = pressed(machine("kestrel", "macos", 60, &[]), 90.0);
        let mut osprey = machine("osprey", "linux", 60, &[]);
        osprey.room = None;
        let Placement::Placed {
            machine: chosen,
            passed,
        } = place(&needing(Vec::new()), &[kestrel.clone(), osprey])
        else {
            panic!("one takes it");
        };
        assert_eq!(
            chosen, "kestrel",
            "a room saturated but heard says more than one never said"
        );
        assert_eq!(passed[0].because, [Because::Unheard], "osprey says why");

        let tern = pressed(machine("tern", "linux", 2, &[]), 75.0);
        let mut ahead = kestrel.clone();
        ahead.room.as_mut().expect("a room").said_at = "2026-10-29T06:10:30Z".to_owned();
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[ahead, tern.clone()])),
            Some("tern"),
            "a room dated ten minutes ahead is no more heard than one ten behind"
        );
        let mut stale = kestrel;
        stale.room.as_mut().expect("a room").said_at = "2026-10-29T05:50:00Z".to_owned();
        let decision = decide_at(
            &needing(Vec::new()),
            &[stale, tern],
            &Loads::new(),
            (&[], &Kits::default()),
            now(),
            &mut first,
            &Weights::STARTING,
        );
        assert_eq!(placed(&decision.placement), Some("tern"));
        assert!(
            !decision.judged[0].saturated,
            "a room said ten minutes ago says nothing of its processors now"
        );
        let Placement::Placed { passed, .. } = decision.placement else {
            panic!("tern takes it");
        };
        assert_eq!(
            passed[0].because,
            [Because::Unheard],
            "and is passed for being unheard, not for an old pressure"
        );
    }

    #[test]
    fn a_machine_over_a_limit_is_never_chosen_while_another_is_not() {
        let kestrel = over(
            pressed(machine("kestrel", "macos", 60, &[]), 75.0),
            &[Limit::Cpu],
        );
        let mut skiff = machine("skiff", "linux", 2, &[]);
        skiff.disk_band = Some(Band::Filling);
        skiff.power = Some(Power {
            on_battery: true,
            charge: Some(60),
        });
        let realm = [kestrel.clone(), skiff];
        let Placement::Placed {
            machine: chosen,
            passed,
        } = place(&needing(Vec::new()), &realm)
        else {
            panic!("skiff takes it")
        };
        assert_eq!(
            chosen, "skiff",
            "a disk filling and a battery weigh less than a processor over its queue's limit"
        );
        assert!(
            passed[0]
                .because
                .iter()
                .any(|why| matches!(why, Because::RatherNot(taint) if taint.key == CPU_PRESSURE)),
            "kestrel says it is over: {passed:?}"
        );

        let osprey = over(machine("osprey", "linux", 1, &[]), &[Limit::Memory]);
        assert_eq!(
            placed(&place(
                &needing(Vec::new()),
                &[osprey.clone(), kestrel.clone()]
            )),
            Some("kestrel"),
            "of machines all over, the one with the most headroom"
        );
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates = vec![CPU_PRESSURE.to_owned()];
        assert_eq!(
            placed(&place(&tolerant, &[osprey, kestrel])),
            Some("kestrel"),
            "and work that doesn't mind a pressed processor sees no limit there"
        );
    }

    #[test]
    fn a_machine_whose_room_is_unheard_goes_after_one_heard_lately() {
        let mut kestrel = machine("kestrel", "linux", 60, &[]);
        kestrel.room.as_mut().expect("a room").said_at = "2026-10-29T05:50:00Z".to_owned();
        let tern = pressed(machine("tern", "linux", 2, &[]), 75.0);
        let Placement::Placed {
            machine: chosen,
            passed,
        } = place(&needing(Vec::new()), &[kestrel.clone(), tern.clone()])
        else {
            panic!("tern takes it")
        };
        assert_eq!(
            chosen, "tern",
            "a room said ten minutes ago earns nothing, however roomy"
        );
        assert_eq!(passed[0].because, [Because::Unheard], "kestrel says why");
        kestrel.room = None;
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[kestrel, tern])),
            Some("tern"),
            "and nor does a room never said"
        );
    }

    #[test]
    fn machines_are_ranked_by_their_headroom() {
        // The name that settles a tie would choose kestrel each time.
        let idle = || machine("skiff", "linux", 32, &[]);
        let busy = pressed(machine("kestrel", "linux", 32, &[]), 70.0);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[busy, idle()])),
            Some("skiff"),
            "the processor less pressed"
        );
        let mut full = machine("kestrel", "linux", 32, &[]);
        full.disk_free = Some(1 << 36);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[full, idle()])),
            Some("skiff"),
            "the disk more free"
        );
        // Crowding kestrel, so the tie its name settles can't pass for it.
        let crowded = machine("kestrel", "linux", 32, &[]);
        let loads = Loads::from([(
            "kestrel".to_owned(),
            Load {
                sessions: 8,
                placed: 0,
                cores: 0,
                memory: 0,
            },
        )]);
        assert_eq!(
            placed(&place_at(
                &needing(Vec::new()),
                &[crowded, idle()],
                &loads,
                now(),
                &mut first
            )),
            Some("skiff"),
            "the fewer sessions"
        );

        let mut filling = machine("tern", "linux", 56, &[]);
        filling.disk_band = Some(Band::Filling);
        let healthy = pressed(machine("osprey", "linux", 4, &[]), 75.0);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[healthy, filling])),
            Some("tern"),
            "a disk filling is only a weight, outweighed by a machine idle beside one busy"
        );
    }

    #[test]
    fn of_machines_unpressed_the_one_whose_cores_are_less_busy_goes_first() {
        // Neither waits on its processors, so pressure can't tell them
        // apart; kestrel would win the tie by name.
        let mut busy = machine("kestrel", "linux", 32, &[]);
        busy.cpu.busy = Some(0.9);
        let mut quiet = machine("skiff", "linux", 32, &[]);
        quiet.cpu.busy = Some(0.1);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[busy.clone(), quiet])),
            Some("skiff"),
            "a tenth busy has more room than nine tenths"
        );
        // Pressed short of saturated, so the two rank in one tier and
        // only their headroom tells them apart.
        busy.cpu.busy = Some(0.5);
        let pressed_quiet = pressed(machine("skiff", "linux", 32, &[]), 79.0);
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[busy, pressed_quiet])),
            Some("kestrel"),
            "a machine saying no use but waiting on every core has none to spare"
        );
    }

    #[test]
    fn a_processor_reading_not_a_number_counts_as_unknown() {
        // A share that isn't a number would be kept as null in the
        // placements log and never read back, and would rank by nothing.
        let mut odd = machine("kestrel", "linux", 32, &[]);
        odd.cpu.busy = Some(f64::NAN);
        let mut pressed_odd = pressed(machine("skiff", "linux", 32, &[]), f64::NAN);
        pressed_odd.cpu.busy = None;
        let unknown = pressed(machine("tern", "linux", 32, &[]), f64::INFINITY);
        let decision = decide_at(
            &needing(Vec::new()),
            &[odd, pressed_odd, unknown],
            &Loads::new(),
            (&[], &Kits::default()),
            now(),
            &mut first,
            &Weights::STARTING,
        );
        assert!(
            decision
                .judged
                .iter()
                .all(|judged| judged.headroom.is_finite()),
            "every headroom a number: {:?}",
            decision.judged
        );
        assert!(
            placed(&decision.placement).is_some(),
            "and the work still placed: {:?}",
            decision.placement
        );
    }

    #[test]
    fn a_disk_weighs_by_how_full_it_is() {
        let mut tern = machine("tern", "linux", 32, &[]);
        let osprey = pressed(machine("osprey", "linux", 32, &[]), 40.0);
        tern.disk_band = Some(Band::Filling);
        assert_eq!(
            placed(&place(
                &needing(Vec::new()),
                &[osprey.clone(), tern.clone()]
            )),
            Some("tern"),
            "a disk filling costs little, outweighed by a processor far less pressed"
        );
        tern.disk_band = Some(Band::NearlyFull);
        assert_eq!(
            placed(&place(
                &needing(Vec::new()),
                &[osprey.clone(), tern.clone()]
            )),
            Some("osprey"),
            "a disk nearly full costs as any taint that would rather not"
        );
    }

    #[test]
    fn a_burst_spreads_across_machines_alike() {
        let realm = [
            machine("kestrel", "linux", 32, &[]),
            machine("skiff", "linux", 32, &[]),
            over(machine("osprey", "linux", 60, &[]), &[Limit::Cpu]),
        ];
        let mut starts = Starts::default();
        let mut landed = BTreeMap::<String, u32>::new();
        let mut at = now();
        for _ in 0..10 {
            let loads = starts.loads(&realm, std::iter::empty(), at);
            let chosen = placed(&place_at(
                &needing(Vec::new()),
                &realm,
                &loads,
                at,
                &mut first,
            ))
            .expect("placed")
            .to_owned();
            starts.placed(&chosen, at);
            *landed.entry(chosen).or_default() += 1;
            at += jiff::SignedDuration::from_secs(1);
        }
        assert_eq!(
            landed,
            BTreeMap::from([("kestrel".to_owned(), 5), ("skiff".to_owned(), 5)]),
            "each start counts against its machine, and none goes to one over"
        );
    }

    /// A room made for agents that costs money, as [`machine`] says one,
    /// with `free` GiB of its 64: 1.25 of headroom and a 64th more for
    /// each GiB free.
    fn rented(name: &str, free: u64) -> Machine {
        let mut one = machine(name, "linux", free, &[]);
        one.declared.as_mut().expect("declared").costs_money = true;
        one.held_for = HeldFor::Agents;
        one
    }

    /// Which of `machines` takes work that needs nothing where the draw
    /// names the one `chosen` among those it may fall on, tightest or best
    /// first, and how many those are.
    fn taken(machines: &[Machine], chosen: usize) -> (String, usize) {
        let mut near = 0;
        let placement = place_at(
            &needing(Vec::new()),
            machines,
            &Loads::new(),
            now(),
            &mut |many| {
                near = many;
                chosen
            },
        );
        (placed(&placement).expect("placed").to_owned(), near)
    }

    #[test]
    fn work_goes_to_the_tightest_paid_machine_that_keeps_its_room() {
        let wren = rented("wren", 48);
        let tern = rented("tern", 16);
        let skiff = pressed(rented("skiff", 8), 50.0);
        let realm = [wren.clone(), tern.clone(), skiff.clone()];
        assert_eq!(
            taken(&realm, 0),
            ("tern".to_owned(), 1),
            "tern alone: wren has more room than it need keep, and skiff keeps too little"
        );
        let realm = [
            wren.clone(),
            rented("kestrel", 18),
            tern.clone(),
            skiff.clone(),
        ];
        assert_eq!(
            (taken(&realm, 0), taken(&realm, 1)),
            (("tern".to_owned(), 2), ("kestrel".to_owned(), 2)),
            "the tightest first, sharing the draw with one within the band above it"
        );
        let osprey = pressed(rented("osprey", 2), 50.0);
        assert_eq!(
            taken(&[osprey, skiff], 0),
            ("skiff".to_owned(), 1),
            "where none keeps its room, the one with the most takes it, as before"
        );
        let past = over(tern.clone(), &[Limit::Cpu]);
        assert_eq!(
            taken(&[wren.clone(), past.clone()], 0),
            ("wren".to_owned(), 1),
            "a machine over a limit ranks after wren, so the draw never reaches it, as before"
        );
        let waiting = pressed(rented("kestrel", 60), 85.0);
        assert_eq!(
            taken(&[wren.clone(), waiting], 0),
            ("wren".to_owned(), 1),
            "nor one saturated, whatever its headroom reads"
        );
        let own = machine("kestrel", "linux", 16, &[]);
        assert_eq!(
            taken(&[own, wren.clone(), rented("tern", 20)], 0),
            ("tern".to_owned(), 1),
            "one of the person's own far under the best is never the tightest taken, \
             though it is tighter than tern"
        );
        assert_eq!(
            taken(&[over(wren.clone(), &[Limit::Cpu]), past], 0),
            ("wren".to_owned(), 1),
            "and where every one is over, the one with the most takes it, as before"
        );
        let own = machine("kestrel", "linux", 60, &[]);
        assert_eq!(
            taken(&[own, wren, tern], 0),
            ("kestrel".to_owned(), 1),
            "where one of the person's own has the most room, it takes it, as before"
        );
    }

    #[test]
    fn a_burst_fills_the_tightest_paid_machine_only_to_what_it_keeps() {
        // Three starts of a 16th each bring tern from 1.125 to under the
        // 1.0 it keeps; wren, at 2.0, keeps its room through the rest.
        let realm = [rented("wren", 48), pressed(rented("tern", 24), 50.0)];
        let mut starts = Starts::default();
        let mut landed = Vec::new();
        let mut at = now();
        for _ in 0..10 {
            let loads = starts.loads(&realm, std::iter::empty(), at);
            let chosen = placed(&place_at(
                &needing(Vec::new()),
                &realm,
                &loads,
                at,
                &mut first,
            ))
            .expect("placed")
            .to_owned();
            starts.placed(&chosen, at);
            landed.push(chosen);
            at += jiff::SignedDuration::from_secs(1);
        }
        assert_eq!(
            landed.concat(),
            "tern".repeat(3) + &"wren".repeat(7),
            "each start counts before the next is placed, so the tightest fills to within \
             a start of what it keeps and the rest go where room is still kept"
        );
    }

    #[test]
    fn weights_kept_before_keeps_was_said_take_the_machine_with_the_most_room() {
        let kept: Weights = serde_json::from_str(r#"{"session": 0.5}"#).expect("weights");
        assert_eq!(kept.keeps, None, "a record's weights without it say none");
        let realm = [rented("wren", 48), rented("tern", 16)];
        let chosen = |weights: &Weights| {
            let work = needing(Vec::new());
            let decision = decide_as(
                &work,
                &realm,
                &Loads::new(),
                &[],
                now(),
                weights,
                &Guarded::of(&[]),
            );
            placed(&decision.placement).map(str::to_owned)
        };
        assert_eq!(
            chosen(&kept).as_deref(),
            Some("wren"),
            "and take the machine with the most room, as placing did then"
        );
        assert_eq!(
            chosen(&Weights::STARTING).as_deref(),
            Some("tern"),
            "where the starting weights take the tightest that keeps its room"
        );
        let asking = Weights {
            keeps: Some(1.6),
            ..Weights::STARTING
        };
        assert_eq!(
            chosen(&asking).as_deref(),
            Some("wren"),
            "and weights that ask more kept pass over a machine keeping less"
        );
        let unsaid = serde_json::json!({"placement": {"refused": {"misses": []}}, "judged": []});
        let decision: Decision = serde_json::from_value(unsaid).expect("a decision");
        assert_eq!(
            decision.weights.keeps, None,
            "as does a decision kept before any weights were said"
        );
        assert_eq!(
            Weights::read(r#"{"session": 1.0}"#).map(|read| read.keeps),
            Ok(Some(KEEPS_WEIGHT)),
            "weights a replay reads take the starting one for it where left out"
        );
        assert_eq!(
            Weights::read(r#"{"keeps": 0.5}"#).map(|read| read.keeps),
            Ok(Some(0.5)),
            "and keep the one they name"
        );
        assert_eq!(
            Weights::read(r#"{"keeps": null}"#),
            Err("keeps is null, not a number".to_owned()),
            "a replay can't ask for the placing of before by saying none"
        );
    }

    /// Which of `machines` may take `work` as `weights` weigh it, given
    /// the `kits` heard: each with a chance of it, in the order given.
    fn drawn(work: &Work, machines: &[Machine], kits: &Kits, weights: &Weights) -> Vec<String> {
        let decision = decide_at(
            work,
            machines,
            &Loads::new(),
            (&[][..], kits),
            now(),
            &mut first,
            weights,
        );
        decision
            .judged
            .into_iter()
            .filter(|one| one.chance > 0.0)
            .map(|one| one.machine)
            .collect()
    }

    // The rooms a packer cordons are rooms to fill, which take work
    // tightest first already, so an idle one tainted drew none while a
    // tighter still packed. It drew all of it once the tighter kept too
    // little to be filled further, which is when a room is to empty.
    #[test]
    fn a_cordoned_room_to_fill_is_passed_for_one_too_full_to_pack() {
        let wren = cordoned(rented("wren", 60));
        let full = pressed(rented("tern", 4), 70.0);
        assert_eq!(
            taken(&[wren.clone(), full.clone()], 0),
            ("tern".to_owned(), 1),
            "a room heard with room takes it, though it keeps too little to be the tightest"
        );
        let packing = pressed(rented("tern", 16), 50.0);
        let decision = decided(&needing(Vec::new()), &[wren.clone(), packing]);
        let filled: Vec<(&str, f64, bool)> = decision
            .judged
            .iter()
            .map(|one| (one.machine.as_str(), one.chance, one.filled))
            .collect();
        assert_eq!(
            filled,
            [("wren", 0.0, false), ("tern", 1.0, false)],
            "one that still packs takes it for the cordon, no roomier room passed to fill it"
        );
        assert_eq!(
            taken(&[wren, cordoned(full)], 0),
            ("wren".to_owned(), 1),
            "with every room cordoned, the roomiest takes it as rooms that don't pack do"
        );
    }

    #[test]
    fn only_a_paid_machine_with_room_of_each_kind_is_the_tightest() {
        let wren = rented("wren", 48);
        assert_eq!(
            taken(&[wren.clone(), rented("kestrel", 20), rented("tern", 0)], 0),
            ("kestrel".to_owned(), 1),
            "kestrel, the tightest with memory to spare: tern's idle processors and free \
             disk read as 1.25 of headroom over no memory at all"
        );
        assert_eq!(
            taken(&[wren.clone(), rented("tern", 0)], 0),
            ("wren".to_owned(), 1),
            "and beside only one short of memory, the one with the most room, as before"
        );
        assert_eq!(
            (
                taken(&[wren.clone(), rented("tern", 16)], 0),
                taken(&[wren.clone(), rented("tern", 15)], 0)
            ),
            (("tern".to_owned(), 1), ("wren".to_owned(), 1)),
            "a quarter of its memory available is enough, and a GiB under it is not"
        );
        let busy = |cpu: f64| pressed(rented("tern", 60), cpu);
        assert_eq!(
            (
                taken(&[wren.clone(), busy(75.0)], 0),
                taken(&[wren.clone(), busy(76.0)], 0)
            ),
            (("tern".to_owned(), 1), ("wren".to_owned(), 1)),
            "nor is one with under a quarter of its processors idle, saturated or not"
        );
        assert_eq!(
            taken(&[wren.clone(), pressed(rented("tern", 16), 50.0)], 0),
            ("tern".to_owned(), 1),
            "one reading exactly the headroom it keeps, 1.0 here, is taken"
        );
        assert_eq!(
            taken(&[pressed(wren, 85.0), pressed(rented("tern", 40), 85.0)], 0),
            ("wren".to_owned(), 1),
            "and where every one is saturated, the one with the most room takes it, as before"
        );
    }

    #[test]
    fn a_paid_machine_that_would_rather_not_is_never_the_tightest() {
        let tern = rented("tern", 60);
        let mut wren = rented("wren", 60);
        wren.disk_band = Some(Band::NearlyFull);
        assert_eq!(
            taken(&[tern.clone(), wren.clone(), rented("kestrel", 30)], 0),
            ("kestrel".to_owned(), 1),
            "kestrel, the tightest that minds nothing: what wren's nearly full disk costs \
             its headroom is no room filled"
        );
        assert_eq!(
            taken(&[tern, wren.clone()], 0),
            ("tern".to_owned(), 1),
            "and beside only one that would rather not, the one with the most room, as before"
        );
        let mut skiff = rented("skiff", 30);
        skiff.disk_band = Some(Band::Filling);
        assert_eq!(
            taken(&[wren, skiff], 0),
            ("skiff".to_owned(), 1),
            "as where each would rather not"
        );
    }

    // Hindsight read every start onto the tightest machine as a herd
    // or a regret, since nothing kept said the roomier one was passed
    // on purpose.
    #[test]
    fn a_decision_says_which_machines_it_filled() {
        let decided = |machines: &[Machine], weights: &Weights| {
            decide_at(
                &needing(Vec::new()),
                machines,
                &Loads::new(),
                (&[][..], &Kits::default()),
                now(),
                &mut first,
                weights,
            )
        };
        let filled_by = |machines: &[Machine], weights: &Weights| -> Vec<(String, bool)> {
            decided(machines, weights)
                .judged
                .into_iter()
                .map(|one| (one.machine, one.filled))
                .collect()
        };
        let filled = |machines: &[Machine]| filled_by(machines, &Weights::STARTING);
        let none = |names: &[&str]| -> Vec<(String, bool)> {
            names.iter().map(|&name| (name.to_owned(), false)).collect()
        };
        assert_eq!(
            filled(&[rented("wren", 48), rented("tern", 16)]),
            [("wren".to_owned(), false), ("tern".to_owned(), true)],
            "tern is the tightest that keeps enough, and wren is passed for it"
        );
        assert_eq!(
            filled(&[
                machine("kestrel", "linux", 47, &[]),
                rented("wren", 48),
                rented("tern", 16),
            ]),
            [
                ("kestrel".to_owned(), false),
                ("wren".to_owned(), false),
                ("tern".to_owned(), false),
            ],
            "with one of the person's own near the best the draw is the old one, \
             so nothing is filled"
        );
        // A machine is filled only where a roomier one was passed for
        // it: the tightest set being the draw of before passes none.
        assert_eq!(
            filled(&[machine("kestrel", "linux", 16, &[]), rented("wren", 48)]),
            none(&["kestrel", "wren"]),
            "wren alone is near the best and has the most room, so none was passed"
        );
        assert_eq!(
            filled(&[rented("wren", 48), rented("tern", 47)]),
            none(&["wren", "tern"]),
            "two alike within the band share the draw as before"
        );
        assert_eq!(
            filled(&[rented("wren", 48), pressed(rented("skiff", 8), 50.0)]),
            none(&["wren", "skiff"]),
            "skiff keeps too little to be filled, and wren is the roomiest"
        );
        assert_eq!(
            filled(&[
                pressed(rented("osprey", 2), 50.0),
                pressed(rented("skiff", 8), 50.0),
            ]),
            none(&["osprey", "skiff"]),
            "where none keeps its room the draw is the old one"
        );
        assert_eq!(
            filled_by(
                &[rented("wren", 48), rented("tern", 16)],
                &Weights::for_a_run()
            ),
            none(&["wren", "tern"]),
            "a run fills nothing"
        );
        let kept = serde_json::to_value(
            &decided(
                &[rented("wren", 48), rented("tern", 16)],
                &Weights::STARTING,
            )
            .judged[1],
        )
        .expect("a judgement is kept");
        assert_eq!(
            kept.get("filled"),
            Some(&serde_json::Value::Bool(true)),
            "a machine filled says so in the line kept: {kept}"
        );
        let alone = [machine("kestrel", "linux", 47, &[])];
        let kept = serde_json::to_value(&decided(&alone, &Weights::STARTING).judged[0])
            .expect("a judgement is kept");
        assert_eq!(
            kept.get("filled"),
            None,
            "a machine not filled keeps the line it kept before: {kept}"
        );
    }

    #[test]
    fn a_machine_of_the_person_s_own_near_the_best_keeps_its_share() {
        let among = |free: u64| {
            [
                machine("kestrel", "linux", free, &[]),
                rented("wren", 48),
                rented("tern", 16),
            ]
        };
        assert_eq!(
            taken(&among(40), 0),
            ("tern".to_owned(), 1),
            "too far under wren, the best, to be drawn before, kestrel is passed still, \
             and the machines that cost money fill tightest first"
        );
        assert_eq!(
            (taken(&among(47), 0), taken(&among(47), 1)),
            (("wren".to_owned(), 2), ("kestrel".to_owned(), 2)),
            "just under the best it shares the draw with it, as before, and none goes to \
             tern for being tighter"
        );
        assert_eq!(
            (taken(&among(49), 0), taken(&among(49), 1)),
            (("kestrel".to_owned(), 2), ("wren".to_owned(), 2)),
            "as it does just over it"
        );
    }

    /// Where each of `many` starts a second apart from `from` lands.
    fn burst(
        realm: &[Machine],
        starts: &mut Starts,
        from: jiff::Timestamp,
        many: i64,
    ) -> Vec<String> {
        (0..many)
            .map(|second| {
                let at = from + jiff::SignedDuration::from_secs(second);
                let loads = starts.loads(realm, std::iter::empty(), at);
                let placement = place_at(&needing(Vec::new()), realm, &loads, at, &mut first);
                let chosen = placed(&placement).expect("placed").to_owned();
                starts.placed(&chosen, at);
                chosen
            })
            .collect()
    }

    /// A room as [`rented`] says one, of 96 cores: a start costs it under
    /// a hundredth of headroom, so what it keeps would let a hundred land
    /// before its room says the first.
    fn large(name: &str, free: u64) -> Machine {
        let mut one = rented(name, free);
        one.cpu.cores = Some(96);
        one
    }

    // A room's clock a minute ahead of the placing node's showed every
    // start the instant it was placed, so nothing moved a burst on.
    #[test]
    fn a_room_dated_ahead_still_carries_the_starts_it_has_not_shown() {
        let ahead = |mut one: Machine| {
            one.room.as_mut().expect("a room").said_at = "2026-10-29T06:02:30Z".to_owned();
            one
        };
        let realm = [ahead(large("wren", 48)), ahead(large("tern", 24))];
        assert_eq!(
            burst(&realm, &mut Starts::default(), now(), 10).concat(),
            "tern".repeat(4) + &"wren".repeat(6),
            "a start shows no sooner than half a minute after it was placed, whatever \
             time its room says it is"
        );
    }

    // The person's own machine in the cloud costs money too, and is
    // never emptied and let go: as the tightest it took every start,
    // slowing under the person while rooms stood idle.
    #[test]
    fn only_a_room_held_for_agents_is_filled() {
        let own = |name: &str, free: u64| {
            let mut one = rented(name, free);
            one.held_for = HeldFor::AsBooked;
            one
        };
        let among = |machines: &[Machine]| {
            drawn(
                &needing(vec![Need::Cloud]),
                machines,
                &Kits::default(),
                &Weights::STARTING,
            )
        };
        assert_eq!(
            among(&[own("kestrel", 16), rented("wren", 48), rented("tern", 20)]),
            ["tern"],
            "kestrel, the person's own, is tighter than tern and is no room to fill"
        );
        let mut free = machine("kestrel", "linux", 16, &[]);
        free.held_for = HeldFor::Agents;
        assert_eq!(
            drawn(
                &needing(Vec::new()),
                &[free, rented("wren", 48), rented("tern", 20)],
                &Kits::default(),
                &Weights::STARTING,
            ),
            ["tern"],
            "nor is a room held for agents that costs nothing, which nothing lets go"
        );
        assert_eq!(
            among(&[own("kestrel", 47), rented("wren", 48), rented("tern", 16)]),
            ["kestrel", "wren"],
            "near the best, it shares the draw as before, and none goes to tern"
        );
        assert_eq!(
            among(&[own("kestrel", 48), own("tern", 16)]),
            ["kestrel"],
            "and where no machine is a room, the one with the most takes it, as before"
        );
    }

    // A run is no start kept, so nothing counts it against a machine
    // until its room shows it: a burst of twenty all went to the room
    // with the least room.
    #[test]
    fn a_run_goes_where_the_most_room_is_and_fills_nothing() {
        let fresh = |mut one: Machine| {
            one.room.as_mut().expect("a room").said_at = jiff::Timestamp::now().to_string();
            one
        };
        let realm = [fresh(rented("wren", 48)), fresh(rented("tern", 16))];
        let work = needing(Vec::new());
        let start = decide_newest(
            &work,
            &realm,
            &Loads::new(),
            &[],
            &Kits::default(),
            &Guarded::of(&[]),
        );
        assert_eq!(
            placed(&start.placement),
            Some("tern"),
            "a start fills the tightest room"
        );
        let now = jiff::Timestamp::now();
        let run = decide_run_as_of(
            &work,
            &realm,
            &Loads::new(),
            &[],
            &Kits::default(),
            now,
            &Guarded::of(&[]),
        );
        assert_eq!(
            (placed(&run.placement), run.weights.keeps),
            (Some("wren"), None),
            "a run goes to the room with the most, and its record says it kept to nothing"
        );
    }

    #[test]
    fn a_burst_moves_on_from_a_paid_machine_after_four_starts_it_has_not_shown() {
        let mut realm = [large("wren", 48), large("tern", 24), large("kestrel", 36)];
        let mut starts = Starts::default();
        assert_eq!(
            burst(&realm, &mut starts, now(), 10).concat(),
            "tern".repeat(4) + &"kestrel".repeat(4) + &"wren".repeat(2),
            "four to the tightest, four to the next tightest, which isn't the one with \
             the most room, and then to the one left"
        );
        realm[1].room.as_mut().expect("a room").said_at = "2026-10-29T06:01:15Z".to_owned();
        let later = "2026-10-29T06:01:20Z".parse().expect("a time");
        assert_eq!(
            burst(&realm, &mut starts, later, 1),
            ["tern"],
            "its room said since shows them, so it is the tightest again"
        );
    }

    #[test]
    fn packing_stays_among_the_newest_kit_and_the_most_preferences() {
        let realm = [
            carrying("kestrel", 40, "/nix/store/bbbb-kit-2"),
            carrying("tern", 30, "/nix/store/bbbb-kit-2"),
            carrying("osprey", 20, "/nix/store/aaaa-kit-1"),
        ]
        .map(|mut one| {
            one.held_for = HeldFor::Agents;
            one
        });
        let mut kits = Kits::default();
        let at = |when: &str| when.parse::<jiff::Timestamp>().expect("a time");
        let kept = (
            kits.hear(&realm[2..], at("2026-12-01T00:00:00Z")),
            kits.hear(&realm, at("2026-12-03T00:00:00Z")),
        );
        assert!(
            kept.0.is_none() && kept.1.is_none(),
            "kits with no file keep none"
        );
        assert_eq!(
            drawn(
                &needing(vec![Need::Cloud]),
                &realm,
                &kits,
                &Weights::STARTING
            ),
            ["tern"],
            "the tightest of the newest kit's machines alone, though osprey, on an older \
             kit, is tighter still"
        );
        let mut far = rented("wren", 48);
        far.arch = "aarch64".to_owned();
        let near = [far, rented("kestrel", 40), rented("tern", 16)];
        let mut work = needing(Vec::new());
        assert_eq!(
            drawn(&work, &near, &Kits::default(), &Weights::STARTING),
            ["tern"],
            "work preferring nothing fills the tightest"
        );
        work.prefers = vec![Need::Arch("aarch64".to_owned())];
        assert_eq!(
            drawn(&work, &near, &Kits::default(), &Weights::STARTING),
            ["wren"],
            "and work preferring what wren alone is goes there, though two are tighter"
        );
    }

    #[test]
    fn the_band_above_the_tightest_is_the_weights_own() {
        let realm = [
            rented("wren", 48),
            rented("kestrel", 20),
            rented("tern", 16),
        ];
        let work = needing(Vec::new());
        assert_eq!(
            drawn(&work, &realm, &Kits::default(), &Weights::STARTING),
            ["tern"],
            "kestrel, a 16th of headroom above tern, is outside the starting band"
        );
        let wider = Weights {
            near_best: 0.1,
            ..Weights::STARTING
        };
        assert_eq!(
            drawn(&work, &realm, &Kits::default(), &wider),
            ["kestrel", "tern"],
            "and inside a band of a tenth, so weights that widen it share the draw"
        );
    }

    #[test]
    fn a_start_its_machine_refused_counts_there_no_longer() {
        // Kestrel's room shows the first start, not the second.
        let mut kestrel = machine("kestrel", "linux", 32, &[]);
        kestrel.room.as_mut().expect("a room").said_at = "2026-10-29T06:00:40Z".to_owned();
        let skiff = machine("skiff", "linux", 32, &[]);
        let first: jiff::Timestamp = "2026-10-29T06:00:05Z".parse().expect("a time");
        let second = first + jiff::SignedDuration::from_secs(45);
        let mut starts = Starts::default();
        starts.placed("kestrel", first);
        starts.placed("kestrel", second);
        starts.placed("skiff", first);
        starts.unplaced("kestrel", first);
        starts.unplaced("tern", first);
        starts.unplaced("skiff", second);
        let later = second + jiff::SignedDuration::from_secs(10);
        let loads = starts.loads(&[kestrel, skiff], [], later);
        assert_eq!(
            loads["kestrel"].placed, 1,
            "the refused start is forgotten, the one its room doesn't show still counts"
        );
        assert_eq!(
            loads["skiff"].placed, 1,
            "a start never placed at that time forgets nothing"
        );
    }

    #[test]
    fn a_start_counts_until_its_machine_says_its_room_after_it() {
        let mut kestrel = machine("kestrel", "linux", 32, &[]);
        let at: jiff::Timestamp = "2026-10-29T06:00:05Z".parse().expect("a time");
        let mut starts = Starts::default();
        starts.placed("kestrel", at);
        let sessions = ["kestrel", "kestrel", "skiff"];
        let later = at + jiff::SignedDuration::from_secs(40);
        assert_eq!(
            starts.loads(std::slice::from_ref(&kestrel), sessions, later)["kestrel"],
            Load {
                sessions: 2,
                placed: 1,
                cores: 0,
                memory: 0,
            },
            "a start its room doesn't yet show counts beside its sessions"
        );
        kestrel.room.as_mut().expect("a room").said_at = "2026-10-29T06:00:09Z".to_owned();
        assert_eq!(
            starts.loads(std::slice::from_ref(&kestrel), sessions, later)["kestrel"].placed,
            1,
            "a room said seconds after it is too soon to show a session begun"
        );
        kestrel.room.as_mut().expect("a room").said_at = "2026-10-29T06:00:35Z".to_owned();
        assert_eq!(
            starts.loads(std::slice::from_ref(&kestrel), sessions, later)["kestrel"].placed,
            0,
            "and no longer once its room is said long enough after it"
        );
        kestrel.room.as_mut().expect("a room").said_at = "2026-10-29T06:00:00Z".to_owned();
        assert_eq!(
            starts.loads(std::slice::from_ref(&kestrel), sessions, later)["kestrel"].placed,
            0,
            "nor comes back, as it is forgotten"
        );
        starts.placed("kestrel", at);
        assert_eq!(
            starts.loads(
                std::slice::from_ref(&kestrel),
                std::iter::empty(),
                at + STARTS_COUNT_FOR
            )["kestrel"]
                .placed,
            0,
            "nor past its time, said after or not"
        );
    }

    #[test]
    fn work_waits_for_a_machine_out_of_reach_only_when_it_may() {
        let mut tern = machine("tern", "linux", 12, &["home"]);
        tern.state = Readiness::Unreachable;
        let realm = [machine("skiff", "linux", 8, &["home"]), tern];
        let mut work = needing(vec![Need::Machine("tern".to_owned())]);
        assert!(
            matches!(place(&work, &realm), Placement::Refused { .. }),
            "work that may not wait is refused"
        );
        work.may_wait = true;
        let Placement::Pending { misses } = place(&work, &realm) else {
            panic!("work that may wait waits for tern")
        };
        assert_eq!(
            misses,
            [
                Miss {
                    machine: "skiff".to_owned(),
                    because: vec![Because::Lacks(Need::Machine("tern".to_owned()))],
                },
                Miss {
                    machine: "tern".to_owned(),
                    because: vec![Because::Unreachable],
                },
            ],
            "each machine says why not now"
        );
    }

    #[test]
    fn work_never_goes_to_a_machine_said_stopped() {
        let mut tern = machine("tern", "linux", 12, &["home"]);
        tern.state = Readiness::Stopped;
        tern.stopped = Some(facts::Stopped {
            since: 1_796_180_000,
            said: 1_796_180_000,
            by: "TERMINATED".to_owned(),
        });
        let realm = [tern];
        // Work that may wait waits only for a machine a dial may mend,
        // which a stopped one isn't.
        let work = Work {
            may_wait: true,
            ..needing(Vec::new())
        };
        let Placement::Refused { misses } = place(&work, &realm) else {
            panic!("work isn't placed on a stopped machine, nor waits for one")
        };
        let since = jiff::Timestamp::from_second(1_796_180_000).expect("a time");
        assert_eq!(
            misses,
            [Miss {
                machine: "tern".to_owned(),
                because: vec![Because::Stopped(Some(since))],
            }],
            "no link reaches a stopped machine, and it is said stopped, since when"
        );
        assert_eq!(
            said(&misses),
            format!("tern is stopped, since {since}"),
            "in words, rather than as out of reach"
        );
    }

    #[test]
    fn work_never_goes_to_a_machine_that_leaves_before_it_ends() {
        let now = now();
        let mut sandbox = machine("sandbox", "linux", 30, &[]);
        let leaves = now + jiff::SignedDuration::from_mins(40);
        sandbox.declared.as_mut().expect("declared").leaves_at = Some(leaves);
        let realm = [machine("skiff", "linux", 8, &[]), sandbox];
        let mut work = needing(vec![Need::Machine("sandbox".to_owned())]);
        assert_eq!(
            placed(&place_at(&work, &realm, &Loads::new(), now, &mut first)),
            Some("sandbox"),
            "work that says nothing of how long it runs may go where it names"
        );

        work.needs = Vec::new();
        work.lasts = Some(jiff::SignedDuration::from_hours(1));
        let Placement::Placed { machine, passed } =
            place_at(&work, &realm, &Loads::new(), now, &mut first)
        else {
            panic!("work that outlasts the sandbox goes elsewhere")
        };
        assert_eq!(machine, "skiff", "to the machine that stays");
        assert_eq!(
            passed,
            [Miss {
                machine: "sandbox".to_owned(),
                because: vec![Because::LeavesFirst(leaves), worker_refuses()],
            }],
            "saying when the sandbox leaves"
        );

        work.lasts = None;
        work.needs = vec![Need::Machine("sandbox".to_owned())];
        work.may_wait = true;
        assert!(
            matches!(
                place_at(&work, &realm, &Loads::new(), leaves, &mut first),
                Placement::Refused { .. }
            ),
            "once it has left, nothing goes there, and nothing waits for it"
        );
    }

    #[test]
    fn a_machine_refused_still_counts_where_the_persons_machines_reach() {
        let mut cloud = machine("cloud", "linux", 60, &["home", "internet"]);
        cloud.declared.as_mut().expect("declared").costs_money = true;
        let realm = [
            machine("kestrel", "linux", 2, &["internet"]),
            machine("osprey", "linux", 60, &["home", "internet"]),
            cloud,
        ];
        let looser = Miss {
            machine: "osprey".to_owned(),
            because: vec![Because::Refuses(Taint {
                key: LOOSER_GROUND.to_owned(),
                effect: Effect::Never,
                why: "its ground is looser".to_owned(),
            })],
        };
        let mut tolerant = needing(vec![Need::Reach("home".to_owned())]);
        tolerant.tolerates.push(LOOSER_GROUND.to_owned());
        let Placement::Refused { misses } = decide_refusing(
            &tolerant,
            &realm,
            &Loads::new(),
            &[looser],
            &Guarded::of(&[]),
        )
        .placement
        else {
            panic!("nowhere takes it");
        };
        let said = said(&misses);
        assert!(
            said.contains("osprey refuses: its ground is looser"),
            "the refused machine says why, whatever the work tolerates: {said}"
        );
        assert!(
            said.contains("cloud refuses"),
            "and a worker still refuses work for a network the person's refused machine \
             reaches: {said}"
        );
    }

    #[test]
    fn work_goes_to_a_worker_only_where_it_names_the_worker() {
        let mut cloud = machine("cloud", "linux", 60, &["estuary", "internet"]);
        cloud.declared.as_mut().expect("declared").costs_money = true;
        let mut lent = machine("lent", "linux", 60, &["lent-net", "internet"]);
        let later = now() + jiff::SignedDuration::from_hours(8);
        lent.declared.as_mut().expect("declared").leaves_at = Some(later);
        let realm = [
            machine("skiff", "linux", 2, &["home", "internet"]),
            cloud,
            lent,
        ];
        let Placement::Placed {
            machine: chosen,
            passed,
        } = place(&needing(Vec::new()), &realm)
        else {
            panic!("work naming nothing goes to the person's own machine")
        };
        assert_eq!(
            chosen, "skiff",
            "never to a worker, however much room it has"
        );
        assert_eq!(
            passed,
            [
                Miss {
                    machine: "cloud".to_owned(),
                    because: vec![worker_refuses()],
                },
                Miss {
                    machine: "lent".to_owned(),
                    because: vec![worker_refuses()],
                },
            ],
            "each worker says it takes only work that names it"
        );
        let internet = needing(vec![Need::Reach("internet".to_owned())]);
        assert_eq!(
            placed(&place(&internet, &realm)),
            Some("skiff"),
            "a network the person's own machines reach doesn't name a worker"
        );
        for (need, worker) in [
            (Need::Machine("cloud".to_owned()), "cloud"),
            (Need::Reach("estuary".to_owned()), "cloud"),
            (Need::Reach("lent-net".to_owned()), "lent"),
        ] {
            assert_eq!(
                placed(&place(&needing(vec![need.clone()]), &realm)),
                Some(worker),
                "work needing {need} names {worker}"
            );
        }
        let mut tolerant = needing(Vec::new());
        tolerant.tolerates = vec![WORKER.to_owned()];
        assert_eq!(
            placed(&place(&tolerant, &realm)),
            Some("skiff"),
            "tolerating isn't naming"
        );
        // A network the person's own machines reach now and then is theirs
        // too, whether or not its probe answers this minute.
        let mut laptop = machine("kestrel", "macos", 30, &[]);
        let declared = laptop.declared.as_mut().expect("declared");
        declared.probes.insert(
            "lent-net".to_owned(),
            Probe::Connect("192.0.2.1:22".to_owned()),
        );
        let with_laptop = [realm[0].clone(), realm[1].clone(), realm[2].clone(), laptop];
        assert!(
            matches!(
                place(
                    &needing(vec![Need::Reach("lent-net".to_owned())]),
                    &with_laptop
                ),
                Placement::Refused { .. }
            ),
            "a network a laptop probes for doesn't name the worker that reaches it"
        );
        // A machine that declares nothing is taken as one of the person's
        // own, as every machine was before workers were told apart.
        let mut quiet = machine("osprey", "linux", 90, &[]);
        quiet.declared = None;
        let with_quiet = [realm[0].clone(), quiet];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &with_quiet)),
            Some("osprey"),
            "a machine that says nothing of itself isn't told a worker"
        );
        let workers_only = [realm[1].clone(), realm[2].clone()];
        assert!(
            matches!(
                place(&needing(Vec::new()), &workers_only),
                Placement::Refused { .. }
            ),
            "where only workers are left, work naming none goes nowhere"
        );
    }

    #[test]
    fn work_that_would_rather_a_worker_by_name_names_it() {
        let mut cloud = machine("cloud", "linux", 60, &["internet"]);
        cloud.declared.as_mut().expect("declared").costs_money = true;
        let mut lent = machine("lent", "linux", 60, &["internet"]);
        let later = now() + jiff::SignedDuration::from_hours(8);
        lent.declared.as_mut().expect("declared").leaves_at = Some(later);
        let workers = [cloud, lent];
        // Whoever may say it would rather a machine may say it needs it.
        let mut rather = needing(Vec::new());
        rather.prefers = vec![Need::Machine("lent".to_owned()), Need::Cloud];
        assert_eq!(
            placed(&place(&rather, &workers)),
            Some("lent"),
            "work that would rather a worker by name names it"
        );
        rather.prefers = vec![Need::Cloud];
        assert!(
            matches!(place(&rather, &workers), Placement::Refused { .. }),
            "while rather the cloud names none"
        );
        rather.prefers = vec![Need::Machine("tern".to_owned())];
        assert!(
            matches!(place(&rather, &workers), Placement::Refused { .. }),
            "nor does rather another machine by name"
        );
    }

    #[test]
    fn work_asked_on_a_worker_stays_there_unless_it_names_another() {
        let mut cloud = machine("cloud", "linux", 2, &["estuary", "internet"]);
        cloud.declared.as_mut().expect("declared").costs_money = true;
        let mut lent = machine("lent", "linux", 60, &["lent-net"]);
        lent.declared.as_mut().expect("declared").costs_money = true;
        let realm = [
            cloud.clone(),
            machine("skiff", "linux", 60, &["home", "internet"]),
            lent,
        ];
        for need in [Vec::new(), vec![Need::Reach("internet".to_owned())]] {
            let work = asked_on(&needing(need.clone()), &cloud, &realm, &Guarded::of(&[]));
            assert_eq!(
                placed(&place(&work, &realm)),
                Some("cloud"),
                "work needing {need:?} asked on a worker runs there, never on the person's own"
            );
        }
        let elsewhere = asked_on(
            &needing(vec![Need::Reach("lent-net".to_owned())]),
            &cloud,
            &realm,
            &Guarded::of(&[]),
        );
        assert_eq!(
            placed(&place(&elsewhere, &realm)),
            Some("lent"),
            "unless it names another worker"
        );
        let mut rather = needing(Vec::new());
        rather.prefers = vec![Need::Machine("lent".to_owned())];
        // A preference only ranks, so it never lifts the pin: else work an
        // agent was lent a worker for could leave it for the person's own
        // machines whenever the worker it would rather has no room.
        assert_eq!(
            placed(&place(
                &asked_on(&rather, &cloud, &realm, &Guarded::of(&[])),
                &realm
            )),
            Some("cloud"),
            "while would rather another by name stays"
        );
        let at_home = needing(Vec::new());
        assert_eq!(
            asked_on(&at_home, &realm[1], &realm, &Guarded::of(&[])),
            at_home,
            "work asked on the person's own machine is placed as asked"
        );
    }

    // Work placed past every heard machine's room is placed where a
    // machine made for it would have more; not where one has room, nor
    // where nothing heard says.
    #[test]
    fn work_is_placed_past_room_only_where_every_heard_machine_is_past_it() {
        let work = needing(Vec::new());
        let decided = |machines: &[Machine]| {
            decide_as(
                &work,
                machines,
                &Loads::new(),
                &[],
                now(),
                &Weights::STARTING,
                &Guarded::of(&[]),
            )
        };
        let past = |machines: &[Machine]| placed_past_room(&decided(machines));
        let room = |machines: &[Machine]| placed_with_room(&decided(machines));
        let mut over = pressed(machine("kestrel", "linux", 60, &[]), 20.0);
        over.room.as_mut().expect("a room").over = Some(vec![Limit::Cpu]);
        let saturated = pressed(machine("osprey", "linux", 60, &[]), 95.0);
        let roomy = pressed(machine("tern", "linux", 60, &[]), 20.0);
        assert!(past(&[over.clone()]), "over its room");
        assert!(past(std::slice::from_ref(&saturated)), "saturated");
        assert!(past(&[over.clone(), saturated]), "both past it");
        assert!(!past(&[over.clone(), roomy.clone()]), "one has room");
        assert!(room(&[over.clone(), roomy]), "and takes it");
        // Silent, under another name, and not over, so only its silence
        // keeps it from reading as room.
        let mut unheard = pressed(machine("wren", "linux", 60, &[]), 20.0);
        unheard.room.as_mut().expect("a room").said_at = "2026-10-28T06:00:00Z".to_owned();
        assert!(
            !past(std::slice::from_ref(&unheard)),
            "nothing heard lately says so"
        );
        assert!(
            !room(std::slice::from_ref(&unheard)),
            "nor that it has room"
        );
        assert!(
            past(&[over.clone(), unheard.clone()]),
            "one heard past its room goes before one silent"
        );
        assert!(
            !room(&[over.clone(), unheard]),
            "and silence never reads as room"
        );
        assert!(!room(&[over]), "over its room");
        assert!(!past(&[]) && !room(&[]), "placed nowhere");
    }

    #[test]
    fn a_machine_is_made_only_for_work_that_names_a_worker() {
        let offers = [offer("open", "0.0", None, &["estuary"])];
        let realm = [machine("skiff", "linux", 0, &["home", "internet"])];
        let Err(misses) = to_make(
            &needing(Vec::new()),
            false,
            &offers,
            &realm,
            &Guarded::of(&[]),
        ) else {
            panic!("work naming nothing has no worker made for it")
        };
        assert_eq!(misses[0].because, [worker_refuses()], "saying why");
        assert!(
            to_make(
                &needing(vec![Need::Reach("internet".to_owned())]),
                false,
                &offers,
                &realm,
                &Guarded::of(&[])
            )
            .is_err(),
            "nor for work needing what the person's own machines reach"
        );
        assert_eq!(
            to_make(
                &needing(vec![Need::Reach("estuary".to_owned())]),
                false,
                &offers,
                &realm,
                &Guarded::of(&[])
            )
            .map(|chosen| chosen.shape.as_str()),
            Ok("open"),
            "but for work needing a network only workers reach"
        );
    }

    /// An offer of `shape` on `linux` and `x86_64`, reaching `reach`, at `hourly`
    /// US dollars and living `lasts` seconds.
    fn offer(shape: &str, hourly: &str, lasts: Option<u64>, reach: &[&str]) -> Offer {
        let declared = machine(shape, "linux", 0, reach).declared;
        Offer {
            provider: "lender".to_owned(),
            shape: shape.to_owned(),
            facts: crate::offer::Shape {
                system: Some("linux".to_owned()),
                arch: Some("x86_64".to_owned()),
                declared,
                ..crate::offer::Shape::default()
            },
            costs: crate::offer::Costs {
                hourly: hourly.to_owned(),
                currency: "USD".to_owned(),
            },
            lasts,
        }
    }

    #[test]
    fn the_cheapest_offer_that_would_take_the_work_is_made() {
        let offers = [
            offer("large", "10.0", Some(7200), &["work"]),
            offer("small", "9.50", Some(3600), &["work"]),
            offer("open", "0.001", None, &[]),
        ];
        let mut work = needing(vec![Need::Reach("work".to_owned())]);
        assert_eq!(
            to_make(&work, false, &offers, &[], &Guarded::of(&[]))
                .map(|chosen| chosen.shape.as_str()),
            Ok("small"),
            "of the two that reach what it needs, the cheaper, by amount and not by how it is written"
        );

        work.lasts = Some(jiff::SignedDuration::from_hours(2));
        assert_eq!(
            to_make(&work, false, &offers, &[], &Guarded::of(&[]))
                .map(|chosen| chosen.shape.as_str()),
            Ok("large"),
            "not one that would end before the work does, and one living exactly as long will do"
        );

        work.needs.push(Need::Accelerator(AcceleratorKind::Gpu));
        work.needs.push(Need::Machine("skiff".to_owned()));
        let Err(misses) = to_make(&work, false, &offers, &[], &Guarded::of(&[])) else {
            panic!("no offer promises a gpu, and none is a machine already named");
        };
        assert_eq!(
            said(&misses[..2]),
            "large from lender hasn't said a gpu, isn't skiff; small from lender \
             would live only 1h, ending before the work, hasn't said a gpu, isn't skiff",
            "each offer says why not, a fact it doesn't promise meeting no need"
        );
    }

    #[test]
    fn work_needing_the_cloud_goes_only_to_a_machine_that_costs_money() {
        let mut made = machine("wren", "linux", 4, &["work"]);
        made.declared.as_mut().expect("declared").costs_money = true;
        let realm = [machine("skiff", "linux", 30, &["work"]), made];
        let cloud = needing(vec![Need::Cloud]);
        let Placement::Placed { machine, passed } = place(&cloud, &realm) else {
            panic!("a machine that costs money is in the cloud")
        };
        assert_eq!(
            machine, "wren",
            "to the one that costs money, though skiff has more room"
        );
        assert_eq!(
            said(&passed),
            "skiff isn't a cloud machine",
            "the person's own machine isn't the cloud"
        );

        assert_eq!(
            placed(&place(&needing(Vec::new()), &realm)),
            Some("skiff"),
            "work that says nothing still never goes to one that costs money"
        );
    }

    /// A cloud machine with `free` room carrying the kit at `path`.
    fn carrying(name: &str, free: u64, path: &str) -> Machine {
        let mut one = machine(name, "linux", free, &["work"]);
        one.declared.as_mut().expect("declared").costs_money = true;
        one.kit = Some(facts::Kit {
            path: path.to_owned(),
            tools: vec!["pi".to_owned()],
            refused: None,
            made: None,
        });
        one
    }

    /// Which of `machines` may take `work`, given the `kits` heard: each
    /// with a chance of it, as the node places.
    fn among_kits(work: &Work, machines: &[Machine], kits: &Kits) -> Vec<String> {
        let kits = (&[][..], kits);
        let decision = decide_at(
            work,
            machines,
            &Loads::new(),
            kits,
            now(),
            &mut first,
            &Weights::STARTING,
        );
        decision
            .judged
            .into_iter()
            .filter(|one| one.chance > 0.0)
            .map(|one| one.machine)
            .collect()
    }

    #[test]
    fn a_cloud_need_goes_first_to_the_kit_first_heard_latest() {
        let realm = [
            carrying("kestrel", 30, "/nix/store/aaaa-kit-1"),
            carrying("osprey", 4, "/nix/store/bbbb-kit-2"),
        ];
        let cloud = needing(vec![Need::Cloud]);
        assert_eq!(
            among_kits(&cloud, &realm, &Kits::default()),
            ["kestrel"],
            "with no kit heard, the one with more room"
        );
        let mut kits = Kits::default();
        let kept = (
            kits.hear(&realm[..1], "2026-12-01T00:00:00Z".parse().expect("a time")),
            kits.hear(&realm, "2026-12-03T00:00:00Z".parse().expect("a time")),
        );
        assert!(
            kept.0.is_none() && kept.1.is_none(),
            "kits with no file keep none"
        );
        assert_eq!(
            among_kits(&cloud, &realm, &kits),
            ["osprey"],
            "the newest kit alone, though kestrel has more room"
        );
        let own = realm.map(|mut one| {
            one.declared.as_mut().expect("declared").costs_money = false;
            one
        });
        assert_eq!(
            among_kits(&needing(Vec::new()), &own, &kits),
            ["kestrel"],
            "work needing no cloud machine weighs no kit"
        );
    }

    // A packer's pass must know which kit is the newest, and only this
    // node's hearing says: a reader of it, with no judgement of its own.
    #[test]
    fn a_kit_says_when_this_node_first_heard_it() {
        let realm = [
            carrying("kestrel", 30, "/nix/store/aaaa-kit-1"),
            carrying("osprey", 4, "/nix/store/bbbb-kit-2"),
        ];
        let first: jiff::Timestamp = "2026-12-01T00:00:00Z".parse().expect("a time");
        let later: jiff::Timestamp = "2026-12-03T00:00:00Z".parse().expect("a time");
        let mut kits = Kits::default();
        let _ = (kits.hear(&realm[..1], first), kits.hear(&realm, later));
        let kit = |of: usize| realm[of].kit.as_ref().expect("a kit");
        assert_eq!(
            (kits.heard(kit(0)), kits.heard(kit(1))),
            (Some(first), Some(later)),
            "each as first heard, however often it is heard again"
        );
        assert_eq!(
            Kits::default().heard(kit(0)),
            None,
            "one never heard is of no time"
        );
        let mut refused = kit(0).clone();
        refused.refused = Some("it isn't this node's".to_owned());
        assert_eq!(
            kits.heard(&refused),
            None,
            "nor is one refused, which placement ranks below one never heard"
        );
    }

    #[test]
    fn a_cloud_need_goes_to_a_refused_kit_last() {
        let mut refused = carrying("kestrel", 30, "/srv/kit");
        refused.kit.as_mut().expect("a kit").refused = Some("it isn't in the store".to_owned());
        let realm = [refused, carrying("osprey", 4, "/nix/store/aaaa-kit-1")];
        assert_eq!(
            among_kits(&needing(vec![Need::Cloud]), &realm, &Kits::default()),
            ["osprey"],
            "a kit never heard alone, ahead of one refused with more room"
        );
    }

    /// A room to fill with `free` room carrying the kit at `path`.
    fn room_carrying(name: &str, free: u64, path: &str) -> Machine {
        let mut one = carrying(name, free, path);
        one.held_for = HeldFor::Agents;
        one
    }

    /// The kits heard where those of `older` were heard on the first of
    /// December and those of `all` not heard by then two days on.
    fn heard_in_turn(older: &[Machine], all: &[Machine]) -> Kits {
        let at = |when: &str| when.parse::<jiff::Timestamp>().expect("a time");
        let mut kits = Kits::default();
        let kept = (
            kits.hear(older, at("2026-12-01T00:00:00Z")),
            kits.hear(all, at("2026-12-03T00:00:00Z")),
        );
        assert!(
            kept.0.is_none() && kept.1.is_none(),
            "kits with no file keep none"
        );
        kits
    }

    // A room lost and made again on an older image carries that image's
    // kit, which this node heard before the newer one: the kit is as old
    // as it was, though its machine was first seen today.
    #[test]
    fn a_room_made_again_on_an_older_kit_is_no_newer_for_it() {
        let (older, newer) = ("/nix/store/aaaa-kit-1", "/nix/store/bbbb-kit-2");
        let before = [
            room_carrying("osprey", 30, older),
            room_carrying("tern", 20, newer),
        ];
        let mut kits = heard_in_turn(&before[..1], &before);
        let realm = [room_carrying("wren", 40, older), before[1].clone()];
        let kept = kits.hear(&realm, "2026-12-05T00:00:00Z".parse().expect("a time"));
        assert!(kept.is_none(), "a kit heard before is not heard anew");
        assert_eq!(
            drawn(
                &needing(vec![Need::Cloud]),
                &realm,
                &kits,
                &Weights::STARTING
            ),
            ["tern"],
            "the newer kit's room, though wren was made after it and has more room"
        );
    }

    /// As [`room_carrying`], its kit saying it was made `made` seconds
    /// into 1970's count, as a record heard from its node says it.
    fn room_made(name: &str, free: u64, path: &str, made: i64) -> Machine {
        let mut one = room_carrying(name, free, path);
        let mut said = serde_json::to_value(one.kit.as_ref().expect("a kit")).expect("said");
        said["made"] = serde_json::json!(made);
        one.kit = Some(serde_json::from_value(said).expect("a kit is heard"));
        one
    }

    /// A second two days before these tests' now, and the same second
    /// of the day after it.
    const EARLIER: i64 = 1_793_080_830;
    const LATER: i64 = EARLIER + 86_400;

    // A kit of older sources that this node first heard after a newer
    // one was weighed as the newer (said beside `Kits` on 10 December
    // 2026), and a session sent to its room. A kit that says when it
    // was made is weighed by that, whenever each was heard.
    #[test]
    fn a_kit_made_later_is_the_newer_though_it_was_heard_first() {
        let realm = [
            room_made("osprey", 30, "/nix/store/aaaa-kit-1", LATER),
            room_made("tern", 40, "/nix/store/bbbb-kit-2", EARLIER),
        ];
        let kits = heard_in_turn(&realm[..1], &realm);
        for work in [needing(vec![Need::Cloud]), needing(Vec::new())] {
            assert_eq!(
                drawn(&work, &realm, &kits, &Weights::STARTING),
                ["osprey"],
                "the room whose kit was made later, though tern's was heard after it"
            );
        }
        assert_eq!(
            drawn(
                &needing(vec![Need::Cloud]),
                &realm,
                &Kits::default(),
                &Weights::STARTING
            ),
            ["osprey"],
            "and where this node has heard neither, as past the most it keeps"
        );
    }

    // Whoever builds a kit comes to say when it was made at some
    // change of theirs, so a kit that says it was built after every
    // one that doesn't, whenever this node heard either.
    #[test]
    fn a_kit_that_says_when_it_was_made_is_newer_than_one_that_says_nothing() {
        let realm = [
            room_made("osprey", 30, "/nix/store/aaaa-kit-1", EARLIER),
            room_carrying("tern", 40, "/nix/store/bbbb-kit-2"),
        ];
        let kits = heard_in_turn(&realm[..1], &realm);
        assert_eq!(
            drawn(
                &needing(vec![Need::Cloud]),
                &realm,
                &kits,
                &Weights::STARTING
            ),
            ["osprey"],
            "the room whose kit says it, though tern's was heard after it"
        );
    }

    // Nothing bounds behind what a kit says of when it was made, so a
    // builder that lays the same count in every kit, as a build's
    // fixed clock is, told none of them apart: the tightest room took
    // a session whichever kit it carried (said on 11 December 2026).
    // Kits made alike are told apart by when each was first heard, as
    // kits that say nothing are.
    #[test]
    fn kits_made_alike_are_told_apart_by_when_each_was_first_heard() {
        let realm = [
            room_made("osprey", 30, "/nix/store/aaaa-kit-1", EARLIER),
            room_made("tern", 40, "/nix/store/bbbb-kit-2", EARLIER),
        ];
        let kits = heard_in_turn(&realm[..1], &realm);
        assert_eq!(
            drawn(
                &needing(vec![Need::Cloud]),
                &realm,
                &kits,
                &Weights::STARTING
            ),
            ["tern"],
            "the room whose kit was heard later, though osprey is the tighter"
        );
        let later = [
            room_made("osprey", 40, "/nix/store/aaaa-kit-1", EARLIER),
            room_made("tern", 30, "/nix/store/bbbb-kit-2", EARLIER - 1),
        ];
        assert_eq!(
            drawn(
                &needing(vec![Need::Cloud]),
                &later,
                &kits,
                &Weights::STARTING
            ),
            ["osprey"],
            "and one made a second later is the newer, whenever each was heard"
        );
    }

    // Sources are made before their kit is heard, so a kit dated past
    // the day after now says a clock was wrong where it was built, and
    // one believed would be the newest for good.
    #[test]
    fn a_kit_dated_past_tomorrow_is_read_as_one_that_says_nothing() {
        let today = now().as_second();
        let realm = [
            room_made("osprey", 30, "/nix/store/aaaa-kit-1", today - 3_600),
            room_made("tern", 40, "/nix/store/bbbb-kit-2", today + 86_400 + 60),
        ];
        let kits = heard_in_turn(&realm[..1], &realm);
        assert_eq!(
            drawn(
                &needing(vec![Need::Cloud]),
                &realm,
                &kits,
                &Weights::STARTING
            ),
            ["osprey"],
            "the room whose kit's date can be so, though tern's says a later one"
        );
    }

    // A lent build says its cores and no more, and the rooms kept for
    // builds are made on whichever image they were: a run goes where the
    // most room is, whatever kit is there.
    #[test]
    fn a_run_that_needs_no_cloud_machine_weighs_no_kit() {
        let realm = [
            room_carrying("osprey", 48, "/nix/store/aaaa-kit-1"),
            room_carrying("tern", 30, "/nix/store/bbbb-kit-2"),
        ];
        let kits = heard_in_turn(&realm[..1], &realm);
        assert_eq!(
            drawn(&needing(Vec::new()), &realm, &kits, &Weights::for_a_run()),
            ["osprey"],
            "the room with the most, though its kit is the older"
        );
    }

    // The person's sprout that named no machine landed on a room of an
    // older image and failed there (10 December): only work needing a
    // cloud machine weighed a kit, and a start that says nothing needs
    // none.
    #[test]
    fn a_start_that_needs_nothing_fills_the_newest_kits_rooms_alone() {
        let realm = [
            room_carrying("osprey", 20, "/nix/store/aaaa-kit-1"),
            room_carrying("tern", 30, "/nix/store/bbbb-kit-2"),
            room_carrying("kestrel", 40, "/nix/store/bbbb-kit-2"),
        ];
        let plain = needing(Vec::new());
        assert_eq!(
            drawn(&plain, &realm, &Kits::default(), &Weights::STARTING),
            ["osprey"],
            "with no kit heard, the tightest room"
        );
        let kits = heard_in_turn(&realm[..1], &realm);
        assert_eq!(
            drawn(&plain, &realm, &kits, &Weights::STARTING),
            ["tern"],
            "the tightest of the newest kit's rooms, though osprey, on an older kit, \
             is tighter still"
        );
        assert_eq!(
            drawn(&plain, &realm[..1], &kits, &Weights::STARTING),
            ["osprey"],
            "and an older kit's room where no newer one is, so a start is never \
             refused for its kit"
        );
    }

    /// `one` as a node hears it of another once its room says `word`
    /// for why it says none of what a session there would lack: by the
    /// room's own words.
    fn saying_none(mut one: Machine, word: &str) -> Machine {
        let room = one.room.as_ref().expect("a room");
        let mut said = serde_json::to_value(room).expect("a room says itself");
        said["lacks_unsaid"] = serde_json::json!(word);
        one.room = Some(serde_json::from_value(said).expect("a room still"));
        assert!(
            taints(&one).iter().any(|taint| taint.key == ROOM_UNSAID),
            "{} minds for its room's word",
            one.name
        );
        one
    }

    // A room whose lacks go unsaid would rather not take a start, and
    // that weighs as every such word does: in its headroom, which
    // orders machines only after their kit and what the work prefers.
    // The landing of the word (2026-12-11) said it takes a start only
    // where no other machine will, which holds among machines alike in
    // those and no further: these cases say how far.
    #[test]
    fn a_room_whose_lacks_go_unsaid_is_passed_only_for_machines_alike_before_headroom() {
        let word = "its queue's record isn't there";
        let (older, newer) = ("/nix/store/aaaa-kit-1", "/nix/store/bbbb-kit-2");
        let plain = needing(Vec::new());
        let starting = Weights::STARTING;
        let realm = [
            saying_none(room_carrying("osprey", 20, newer), word),
            room_carrying("tern", 30, newer),
            room_carrying("kestrel", 40, newer),
        ];
        assert_eq!(
            drawn(&plain, &realm, &Kits::default(), &starting),
            ["tern"],
            "of rooms to fill alike, the tightest that minds nothing is filled, though \
             the room that says the word is tighter still"
        );
        let all: Vec<Machine> = (realm.iter().cloned())
            .map(|one| saying_none(one, word))
            .collect();
        assert_eq!(
            drawn(&plain, &all, &Kits::default(), &starting),
            ["kestrel"],
            "where every room says it none is the tightest filled, so the start goes \
             where the most room is, and waits for nothing"
        );
        let kits_apart = [
            room_carrying("osprey", 40, older),
            saying_none(room_carrying("tern", 30, newer), word),
        ];
        let kits = heard_in_turn(&kits_apart[..1], &kits_apart);
        assert_eq!(
            drawn(&plain, &kits_apart, &kits, &starting),
            ["tern"],
            "a room of the newest kit that says the word goes before an older kit's \
             room that minds nothing, however much room that has"
        );
        let own = [
            saying_none(machine("skiff", "linux", 30, &["work"]), word),
            machine("wren", "linux", 40, &[]),
        ];
        let preferring = Work {
            prefers: vec![Need::Reach("work".to_owned())],
            ..needing(Vec::new())
        };
        assert_eq!(
            (
                drawn(&plain, &own, &Kits::default(), &starting),
                drawn(&preferring, &own, &Kits::default(), &starting)
            ),
            (vec!["wren".to_owned()], vec!["skiff".to_owned()]),
            "of the person's own machines the one that says the word is passed for one \
             alike, and still takes work preferring what it alone has"
        );
    }

    // The word beside another a machine would rather not take work
    // by: each costs the same of its headroom, so one word is no worse
    // than another and two are worse than either.
    #[test]
    fn a_room_whose_lacks_go_unsaid_weighs_as_any_other_word_it_would_rather_not() {
        let word = "its queue's record isn't there";
        let on_battery = |mut one: Machine| {
            one.power = Some(Power {
                on_battery: true,
                charge: Some(90),
            });
            one
        };
        let plain = needing(Vec::new());
        let went = |realm: &[Machine]| placed(&place(&plain, realm)).map(str::to_owned);
        let unsaid = saying_none(machine("skiff", "linux", 30, &[]), word);
        let unplugged = on_battery(machine("kestrel", "linux", 30, &[]));
        let roomier = on_battery(machine("kestrel", "linux", 50, &[]));
        let both = on_battery(saying_none(machine("osprey", "linux", 60, &[]), word));
        assert_eq!(
            went(&[unsaid.clone(), unplugged]).as_deref(),
            Some("kestrel"),
            "alike in room, one on its battery and one that says the word are told \
             apart by name alone"
        );
        assert_eq!(
            went(&[unsaid.clone(), roomier]).as_deref(),
            Some("kestrel"),
            "and by their room where that differs, the word costing no more than a \
             battery does"
        );
        assert_eq!(
            went(&[both.clone(), unsaid]).as_deref(),
            Some("skiff"),
            "a machine that minds for both goes after one that minds for either, \
             though it has twice the room"
        );
        assert_eq!(
            went(&[both]).as_deref(),
            Some("osprey"),
            "and takes the start where no other machine will"
        );
    }

    // A machine that is no room to fill carries no kit a room's is
    // weighed against: it stands among the newest kit's rooms as it
    // stood among all, and an older kit's room, however roomy, moves
    // nothing between them.
    #[test]
    fn an_older_kits_room_moves_nothing_among_the_rest() {
        let own = machine("skiff", "linux", 30, &[]);
        let newest = room_carrying("tern", 28, "/nix/store/bbbb-kit-2");
        let older = room_carrying("osprey", 48, "/nix/store/aaaa-kit-1");
        let kits = heard_in_turn(
            std::slice::from_ref(&older),
            &[older.clone(), newest.clone()],
        );
        let plain = needing(Vec::new());
        let without = drawn(
            &plain,
            &[own.clone(), newest.clone()],
            &kits,
            &Weights::STARTING,
        );
        assert!(
            without.contains(&"skiff".to_owned()),
            "the person's own machine, with the most room, has its share: {without:?}"
        );
        assert_eq!(
            drawn(&plain, &[own, newest, older], &kits, &Weights::STARTING),
            without,
            "as it does beside an older kit's room with more room than both"
        );
    }

    // What a machine that is no room to fill is weighed as is the
    // newest of the rooms that could take the work beside it: a newer
    // kit's room that takes none of it lifts that machine over no room
    // that does.
    #[test]
    fn a_newer_kits_room_that_takes_no_such_work_lifts_no_machine() {
        let own = machine("skiff", "linux", 30, &[]);
        let older = room_carrying("osprey", 28, "/nix/store/aaaa-kit-1");
        let mut newest = room_carrying("tern", 29, "/nix/store/bbbb-kit-2");
        newest.system = Some("darwin".to_owned());
        let kits = heard_in_turn(
            std::slice::from_ref(&older),
            &[older.clone(), newest.clone()],
        );
        assert_eq!(
            drawn(
                &needing(vec![Need::System("linux".to_owned())]),
                &[own, older, newest],
                &kits,
                &Weights::STARTING,
            ),
            ["skiff", "osprey"],
            "the person's own machine and the older kit's room, as with no \
             newer kit's room there"
        );
    }

    // Nor does a newer kit's room that meets fewer of the work's
    // preferences, which ranks after both whatever its kit.
    #[test]
    fn a_newer_kits_room_less_preferred_lifts_no_machine() {
        let own = machine("skiff", "linux", 30, &["home"]);
        let mut older = room_carrying("osprey", 28, "/nix/store/aaaa-kit-1");
        older.declared.as_mut().expect("declared").reach = vec!["home".to_owned()];
        let newest = room_carrying("tern", 29, "/nix/store/bbbb-kit-2");
        let kits = heard_in_turn(
            std::slice::from_ref(&older),
            &[older.clone(), newest.clone()],
        );
        let mut work = needing(Vec::new());
        work.prefers = vec![Need::Reach("home".to_owned())];
        assert_eq!(
            drawn(&work, &[own, older, newest], &kits, &Weights::STARTING),
            ["skiff", "osprey"],
            "the two that reach home, as with no newer kit's room there"
        );
    }

    #[test]
    fn the_kits_heard_are_kept_past_a_restart_each_as_first_heard() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("kits-heard.tsv");
        let (old, new) = (
            carrying("kestrel", 30, "/nix/store/aaaa-kit-1"),
            carrying("osprey", 4, "/nix/store/bbbb-kit-2"),
        );
        let mut refused = carrying("tern", 4, "/srv/kit");
        refused.kit.as_mut().expect("a kit").refused = Some("it isn't in the store".to_owned());
        let at = |when: &str| when.parse::<jiff::Timestamp>().expect("a time");
        let hear = |machines: &[Machine], when: &str| {
            if let Some(unkept) = Kits::at(file.clone()).hear(machines, at(when)) {
                unkept.keep();
            }
        };
        hear(std::slice::from_ref(&old), "2026-12-01T00:00:00Z");
        hear(&[old.clone(), new.clone()], "2026-12-03T00:00:00Z");
        // A write cut short leaves a line torn, which is never read.
        let mut torn = std::fs::OpenOptions::new()
            .append(true)
            .open(&file)
            .expect("kept");
        std::io::Write::write_all(&mut torn, b"2026-12-03T01:00:00Z\t/nix/st").expect("torn");
        hear(&[new, old, refused], "2026-12-04T00:00:00Z");
        hear(
            &[carrying("skiff", 4, "/nix/store/cccc-kit-3")],
            "2026-12-05T00:00:00Z",
        );
        let lines = std::fs::read_to_string(&file).expect("kept");
        assert_eq!(
            lines.lines().filter(|line| line.contains("-kit-")).count(),
            3,
            "each kit kept once, a refused one never: {lines}"
        );
        assert_eq!(
            Kits::at(file).heard,
            BTreeMap::from([
                (
                    "/nix/store/aaaa-kit-1".to_owned(),
                    at("2026-12-01T00:00:00Z")
                ),
                (
                    "/nix/store/bbbb-kit-2".to_owned(),
                    at("2026-12-03T00:00:00Z")
                ),
                (
                    "/nix/store/cccc-kit-3".to_owned(),
                    at("2026-12-05T00:00:00Z")
                ),
            ]),
            "each kit as first heard, whichever node read the file, a torn line none"
        );
    }

    #[test]
    fn work_needing_the_cloud_is_made_a_machine_naming_no_network() {
        let offers = [offer("large", "1.16", Some(43_200), &["work"])];
        let mut work = needing(vec![Need::Cloud]);
        assert_eq!(
            to_make(&work, false, &offers, &[], &Guarded::of(&[]))
                .map(|chosen| chosen.shape.as_str()),
            Ok("large"),
            "whatever a provider makes is in the cloud, and the need names it"
        );

        work.lasts = Some(jiff::SignedDuration::from_hours(12));
        assert_eq!(
            to_make(&work, false, &offers, &[], &Guarded::of(&[]))
                .map(|chosen| chosen.shape.as_str()),
            Ok("large"),
            "one that lives exactly as long as the work will do"
        );
    }

    #[test]
    fn what_a_machine_never_said_meets_no_need() {
        let mut quiet = machine("osprey", "macos", 16, &[]);
        quiet.declared = None;
        quiet.accelerators = None;
        let Placement::Refused { misses } = place(
            &needing(vec![
                Need::Reach("home".to_owned()),
                Need::Accelerator(AcceleratorKind::Npu),
            ]),
            &[quiet],
        ) else {
            panic!("nothing known meets a need")
        };
        assert_eq!(
            misses[0].because,
            [
                Because::Unknown(Need::Reach("home".to_owned())),
                Because::Unknown(Need::Accelerator(AcceleratorKind::Npu)),
            ],
            "unknown, not lacking"
        );

        let mut npu = machine("skiff", "linux", 8, &[]);
        npu.accelerators = Some(vec![Accelerator {
            kind: AcceleratorKind::Npu,
            driver: "intel_vpu".to_owned(),
        }]);
        assert_eq!(
            placed(&place(
                &needing(vec![Need::Accelerator(AcceleratorKind::Npu)]),
                &[npu]
            )),
            Some("skiff"),
            "an accelerator it lists meets the need"
        );
    }

    #[test]
    fn a_tool_is_met_only_where_the_realms_kit_holds_it() {
        let kit = |tools: &[&str]| facts::Kit {
            path: "/nix/store/kit".to_owned(),
            tools: tools.iter().map(|&tool| tool.to_owned()).collect(),
            refused: None,
            made: None,
        };
        let mut carrying = machine("kestrel", "linux", 8, &[]);
        // Out of order, as a record read from the wire may be.
        carrying.kit = Some(kit(&["git", "gh", "gcloud"]));
        let mut lacking = machine("osprey", "linux", 32, &[]);
        lacking.kit = Some(kit(&["gh", "git"]));
        let unsaid = machine("tern", "linux", 32, &[]);
        let gcloud = || needing(vec![Need::Tool("gcloud".to_owned())]);
        let Placement::Placed { machine, passed } =
            place(&gcloud(), &[lacking.clone(), unsaid.clone(), carrying])
        else {
            panic!("the machine whose kit holds it takes it")
        };
        assert_eq!(machine, "kestrel", "for all it has less room");
        assert_eq!(
            passed,
            [
                Miss {
                    machine: "osprey".to_owned(),
                    because: vec![Because::Lacks(Need::Tool("gcloud".to_owned()))],
                },
                Miss {
                    machine: "tern".to_owned(),
                    because: vec![Because::Unknown(Need::Tool("gcloud".to_owned()))],
                },
            ],
            "a kit without it lacks it, and no kit hasn't said"
        );
        assert_eq!(
            Because::Lacks(Need::Tool("gcloud".to_owned())).to_string(),
            "lacks tool gcloud",
            "a miss says it in words"
        );
        assert_eq!(
            serde_json::to_value(Need::Tool("gcloud".to_owned())).expect("a need says itself"),
            serde_json::json!({"tool": "gcloud"}),
            "as PROTOCOL.md says it"
        );
    }

    /// `machine` whose room says its runs in hand said `said` cores and
    /// those waiting `waiting`, with its cores `busy` where given.
    pub(crate) fn with_runs(
        mut machine: Machine,
        said: u32,
        waiting: Option<u32>,
        busy: Option<f64>,
    ) -> Machine {
        use crate::room::{Cores, InHand};
        machine.room.as_mut().expect("a room").in_hand = Some(InHand {
            running: 1,
            waiting: u32::from(waiting.is_some()),
            cores: Cores { said, unsaid: 0 },
            waiting_cores: waiting.map(|said| Cores { said, unsaid: 0 }),
            turned_away: None,
            memory: None,
            waiting_memory: None,
        });
        machine.cpu.busy = busy;
        // Measured as its room was said.
        machine.measured_at = "2026-10-29T06:00:00Z".to_owned();
        machine
    }

    /// As many cores free as a run names, as a need.
    fn cores(asked: u32) -> Need {
        Need::Cores(std::num::NonZeroU32::new(asked).expect("more than none"))
    }

    #[test]
    fn a_run_that_needs_cores_goes_where_a_room_says_they_are_free() {
        // Each of eight cores. The fullest has the most memory free, so
        // nothing but its cores passes it over.
        let full = with_runs(machine("kestrel", "linux", 60, &[]), 6, None, None);
        let fits = with_runs(machine("osprey", "linux", 8, &[]), 2, Some(2), None);
        let unsaid = machine("tern", "linux", 32, &[]);
        let realm = [full.clone(), unsaid.clone(), fits.clone()];
        let Placement::Placed { machine, passed } = place(&needing(vec![cores(4)]), &realm) else {
            panic!("the room with four cores free takes it")
        };
        assert_eq!(
            machine, "osprey",
            "two said and two waiting of eight leave four"
        );
        assert_eq!(
            passed,
            [
                Miss {
                    machine: "kestrel".to_owned(),
                    because: vec![Because::Lacks(cores(4))],
                },
                Miss {
                    machine: "tern".to_owned(),
                    because: vec![Because::Unknown(cores(4))],
                },
            ],
            "six of eight said leave two, and a room that says no runs in hand hasn't said"
        );
        assert_eq!(
            placed(&place(&needing(vec![cores(5)]), &realm)),
            None,
            "a run past every room's cores goes nowhere: its asker is told, and none is tried"
        );
        let preferring = |asked: u32| Work {
            prefers: vec![cores(asked)],
            ..needing(Vec::new())
        };
        assert_eq!(
            placed(&place(
                &needing(Vec::new()),
                &[unsaid.clone(), fits.clone()]
            )),
            Some("tern"),
            "with no cores named the roomier machine takes it"
        );
        assert_eq!(
            placed(&place(&preferring(4), &[unsaid.clone(), fits])),
            Some("osprey"),
            "preferred, a room known to fit goes ahead of one that hasn't said"
        );
        assert_eq!(
            placed(&place(&preferring(4), &[full, unsaid])),
            Some("kestrel"),
            "where none is known to fit, one known to lack them and one that hasn't said rank \
             alike and the roomier takes it, as with no cores named: its own queue decides"
        );
    }

    /// Why `machine` alone is missed by work needing `asked` cores as of
    /// `now`, or none where the work is placed on it.
    fn because(machine: &Machine, asked: u32, now: jiff::Timestamp) -> Option<Vec<Because>> {
        let work = needing(vec![cores(asked)]);
        let machines = std::slice::from_ref(machine);
        match place_at(&work, machines, &Loads::new(), now, &mut first) {
            Placement::Placed { .. } => None,
            Placement::Pending { misses } | Placement::Refused { misses } => {
                Some(misses[0].because.clone())
            }
        }
    }

    // KP0L6A dd2d2378: placing judges as of the moment it is handed,
    // so a node that hands the one clock it reads says of a refusal
    // what was so as its machines were judged, and no other.
    #[test]
    fn a_run_and_a_start_are_judged_as_of_the_moment_handed() {
        type Decides =
            fn(&Work, &[Machine], &Loads, &[Miss], &Kits, jiff::Timestamp, &Guarded) -> Decision;
        let osprey = [with_runs(machine("osprey", "linux", 8, &[]), 2, None, None)];
        let work = needing(vec![cores(7)]);
        let late = now() + ROOM_HEARD_WITHIN + jiff::SignedDuration::from_mins(1);
        let both: [Decides; 2] = [decide_run_as_of, decide_newest_as_of];
        for decide in both {
            let why = |at: jiff::Timestamp| {
                let decided = decide(
                    &work,
                    &osprey,
                    &Loads::new(),
                    &[],
                    &Kits::default(),
                    at,
                    &Guarded::of(&[]),
                );
                match decided.placement {
                    Placement::Placed { machine, .. } => panic!("{machine} takes it"),
                    Placement::Pending { misses } | Placement::Refused { misses } => {
                        misses[0].because.clone()
                    }
                }
            };
            assert_eq!(
                why(now()),
                vec![Because::Lacks(cores(7))],
                "heard, two of its eight are taken"
            );
            assert_eq!(
                why(late),
                vec![Because::Unknown(cores(7))],
                "unheard by then, nothing says what is taken"
            );
        }
    }

    // KP0L6A dd2d2378: cores a room heard lately can't count are taken
    // by runs that end, as those it counts are.
    #[test]
    fn cores_come_free_later_where_a_room_heard_says_its_runs_in_hand() {
        use crate::room::Cores;
        let osprey = || machine("osprey", "linux", 8, &[]);
        let counted = with_runs(osprey(), 2, None, None);
        assert!(
            cores_free_later(&counted, 7, now()),
            "two of its eight are taken by runs that end"
        );
        assert!(!cores_free_later(&counted, 9, now()), "it has eight in all");
        let mut uncounted = with_runs(osprey(), 2, Some(0), None);
        let room = uncounted.room.as_mut().expect("a room");
        let in_hand = room.in_hand.as_mut().expect("its runs in hand");
        in_hand.waiting_cores = Some(Cores { said: 0, unsaid: 1 });
        assert_eq!(
            because(&uncounted, 7, now()),
            Some(vec![Because::Unknown(cores(7))]),
            "a run waiting that said no cores leaves those taken uncounted"
        );
        assert!(
            cores_free_later(&uncounted, 7, now()),
            "and it ends, as the runs counted do"
        );
        let late = now() + ROOM_HEARD_WITHIN + jiff::SignedDuration::from_mins(1);
        assert!(
            !cores_free_later(&counted, 7, late),
            "unheard by then, nothing says its runs end"
        );
        assert!(
            !cores_free_later(&osprey(), 7, now()),
            "one whose room says no runs in hand never says them free"
        );
        let mut given_four = counted;
        given_four.declared.as_mut().expect("declared").cores = Some(4);
        assert!(cores_free_later(&given_four, 4, now()));
        assert!(
            !cores_free_later(&given_four, 6, now()),
            "it shows eight, but work there may never use six"
        );
    }

    #[test]
    fn cores_free_are_those_neither_said_by_its_runs_nor_busy_now() {
        let kestrel = || machine("kestrel", "linux", 60, &[]);
        let quiet = with_runs(kestrel(), 0, None, Some(0.75));
        assert_eq!(
            because(&quiet, 2, now()),
            None,
            "six of eight busy leave two, whatever its runs said"
        );
        assert_eq!(
            because(&quiet, 3, now()),
            Some(vec![Because::Lacks(cores(3))]),
            "work nobody said still takes the cores it is busy on"
        );
        let said = with_runs(kestrel(), 6, None, Some(0.25));
        assert_eq!(
            because(&said, 3, now()),
            Some(vec![Because::Lacks(cores(3))]),
            "cores its runs said are taken though they sit idle now"
        );
        assert_eq!(
            because(&with_runs(kestrel(), 4, None, Some(0.5)), 4, now()),
            None,
            "the greater of the two, not their sum: a run in hand isn't counted twice"
        );
        assert_eq!(
            because(&with_runs(kestrel(), 4, None, Some(f64::NAN)), 4, now()),
            None,
            "a busy share that is no number counts for nothing"
        );
        assert_eq!(
            because(
                &with_runs(kestrel(), u32::MAX, Some(u32::MAX), None),
                1,
                now()
            ),
            Some(vec![Because::Lacks(cores(1))]),
            "sums past any count are still more than its cores"
        );
        assert_eq!(
            because(&with_runs(kestrel(), 0, None, None), 8, now()),
            None,
            "an idle room takes a run asking every core"
        );
        assert_eq!(
            because(&with_runs(kestrel(), 0, None, Some(0.01)), 8, now()),
            None,
            "as does one a hundredth busy: busy cores are counted whole, as its queue counts them"
        );
        let stirring = with_runs(kestrel(), 0, None, Some(0.26));
        assert_eq!(
            (because(&stirring, 6, now()), because(&stirring, 7, now())),
            (None, Some(vec![Because::Lacks(cores(7))])),
            "a little over two of eight busy takes two"
        );

        // The cores work there may use, where the machine shows more.
        let mut given = with_runs(kestrel(), 2, None, None);
        given.declared.as_mut().expect("declared").cores = Some(4);
        assert_eq!(
            (because(&given, 2, now()), because(&given, 3, now())),
            (None, Some(vec![Because::Lacks(cores(3))])),
            "a machine given four of the eight it shows has four, less the two its runs said"
        );
        let mut uncounted = with_runs(kestrel(), 0, None, None);
        uncounted.cpu.cores = None;
        assert_eq!(
            because(&uncounted, 1, now()),
            Some(vec![Because::Unknown(cores(1))]),
            "and a machine that doesn't say how many it has hasn't said"
        );
    }

    // KP0L6A 10ff695c: nothing counted a run just placed against its
    // machine, so every run placed before its room next said its runs
    // in hand read the same cores free, and a burst went to one room.
    #[test]
    fn a_run_placed_takes_its_cores_while_its_room_doesnt_show_it() {
        let kestrel = with_runs(machine("kestrel", "linux", 60, &[]), 2, None, None);
        let realm = [
            kestrel.clone(),
            with_runs(machine("osprey", "linux", 8, &[]), 2, None, None),
        ];
        let none = std::iter::empty;
        let mut starts = Starts::default();
        starts.ran("kestrel", 4, now());
        let loads = starts.loads(&realm, none(), now());
        let carried = Load {
            sessions: 0,
            placed: 0,
            cores: 4,
            memory: 0,
        };
        assert_eq!(loads["kestrel"], carried, "its cores, and no start");
        assert_eq!(loads["osprey"], Load::default(), "on its machine alone");
        let decided = |work: &Work, loads: &Loads| {
            let unheard = (&[][..], &Kits::default());
            let run = Weights::for_a_run();
            decide_at(work, &realm, loads, unheard, now(), &mut first, &run)
        };
        let went = |work: &Work, loads: &Loads| match decided(work, loads).placement {
            Placement::Placed { machine, .. } => machine,
            _ => String::new(),
        };
        let before = Loads::new();
        let needing_cores = |asked| needing(vec![cores(asked)]);
        assert_eq!(
            (
                went(&needing_cores(2), &before),
                went(&needing_cores(2), &loads)
            ),
            ("kestrel".to_owned(), "kestrel".to_owned()),
            "two said and four placed of eight leave two, on the roomier of the two"
        );
        assert_eq!(
            (
                went(&needing_cores(3), &before),
                went(&needing_cores(3), &loads)
            ),
            ("kestrel".to_owned(), "osprey".to_owned()),
            "a run that needs more than they leave goes first where they are free"
        );
        let preferring = Work {
            prefers: vec![cores(3)],
            ..needing(Vec::new())
        };
        assert_eq!(
            (went(&preferring, &before), went(&preferring, &loads)),
            ("kestrel".to_owned(), "osprey".to_owned()),
            "as does one that prefers them"
        );
        let met = |work: &Work, loads: &Loads| {
            let judged = decided(work, loads).judged;
            (judged[0].preferred, judged[1].preferred)
        };
        assert_eq!(
            (
                met(&needing_cores(3), &before),
                met(&needing_cores(3), &loads)
            ),
            ((1, 1), (0, 1)),
            "kept as a preference each machine met, but kestrel once they are counted"
        );
        assert_eq!(
            decided(&needing_cores(3), &before).judged[0]
                .headroom
                .to_bits(),
            decided(&needing_cores(3), &loads).judged[0]
                .headroom
                .to_bits(),
            "and its headroom is weighed the same, by what is busy there"
        );
        let alone = std::slice::from_ref(&kestrel);
        starts.ran("kestrel", 1, now());
        let half = jiff::SignedDuration::from_secs(30);
        let mut shown = kestrel.clone();
        shown.room.as_mut().expect("a room").said_at = (now() + half).to_string();
        let later = now() + half + jiff::SignedDuration::from_secs(1);
        assert_eq!(
            (
                starts.loads(alone, none(), later)["kestrel"].cores,
                starts.loads(&[shown], none(), later)["kestrel"].cores,
                starts.loads(alone, none(), later)["kestrel"].cores,
            ),
            (5, 0, 0),
            "each run placed adds its own, until its room is said half a minute after"
        );
        starts.ran("kestrel", 4, now());
        let most = jiff::SignedDuration::from_mins(5);
        let nearly = now() + most - jiff::SignedDuration::from_secs(1);
        assert_eq!(
            (
                starts.loads(alone, none(), nearly)["kestrel"].cores,
                starts.loads(alone, none(), now() + most)["kestrel"].cores,
            ),
            (4, 0),
            "and for five minutes at most where its room isn't said after"
        );
    }

    // Our council's rounds on the count: held against a need, a run its
    // room already showed was counted twice, so a run that fit was
    // refused, which isn't asked again; and the last of a burst was
    // refused at once where its machine's queue would have turned it
    // away, which is.
    #[test]
    fn a_run_is_never_refused_for_the_cores_counted() {
        let mut kestrel = with_runs(machine("kestrel", "linux", 60, &[]), 8, None, None);
        kestrel.cpu.cores = Some(16);
        let osprey = with_runs(machine("osprey", "linux", 8, &[]), 2, None, None);
        let realm = [kestrel, osprey];
        // The eight kestrel's room says are the eight placed there, so
        // they are counted twice.
        let mut starts = Starts::default();
        starts.ran("kestrel", 8, now());
        let loads = starts.loads(&realm, std::iter::empty(), now());
        let went = |asked, machines: &[Machine]| {
            let work = needing(vec![cores(asked)]);
            match place_at(&work, machines, &loads, now(), &mut first) {
                Placement::Placed { machine, .. } => machine,
                _ => String::new(),
            }
        };
        assert_eq!(
            went(4, &realm),
            "osprey",
            "a run goes first where its cores are free of those counted too"
        );
        assert_eq!(
            went(8, &realm),
            "kestrel",
            "one that only kestrel's room has the cores for goes there all the same"
        );
        assert_eq!(
            went(4, &realm[..1]),
            "kestrel",
            "as does one with nowhere else to go, for its queue to take or turn away"
        );
        assert_eq!(
            went(9, &realm),
            "",
            "and only what a room itself says of its cores refuses a run"
        );
    }

    // Our council's round on the count: a run turned away, or ended, was
    // counted until its room was next said all the same, so its cores
    // read taken with nothing taking them.
    #[test]
    fn a_run_that_ended_is_counted_no_longer() {
        let realm = [
            with_runs(machine("kestrel", "linux", 60, &[]), 2, None, None),
            with_runs(machine("osprey", "linux", 8, &[]), 2, None, None),
        ];
        let mut starts = Starts::default();
        let earlier = now() - jiff::SignedDuration::from_secs(1);
        starts.ran("kestrel", 4, now());
        starts.ran("kestrel", 1, now());
        starts.ran("kestrel", 2, earlier);
        starts.ran("osprey", 2, now());
        let counted = |starts: &mut Starts| {
            let loads = starts.loads(&realm, std::iter::empty(), now());
            (loads["kestrel"].cores, loads["osprey"].cores)
        };
        assert_eq!(
            counted(&mut starts),
            (7, 2),
            "each run placed, on its machine"
        );
        starts.ended("kestrel", earlier);
        assert_eq!(
            counted(&mut starts),
            (5, 2),
            "one ended, the one placed then"
        );
        starts.ended("tern", now());
        starts.ended("osprey", earlier);
        assert_eq!(counted(&mut starts), (5, 2), "and no other in its place");
        // Nothing tells two placed on one machine at one instant apart,
        // so neither is left counted once the other's run has ended.
        starts.ended("kestrel", now());
        assert_eq!(counted(&mut starts), (0, 2), "two placed at once, together");
        starts.ended("kestrel", now());
        assert_eq!(counted(&mut starts), (0, 2), "and none for one ended twice");
    }

    // Our council's round on the count: the first cores named were
    // counted, needed or not, and a preference no machine met was
    // counted against the machine that hadn't the cores.
    #[test]
    fn a_run_is_counted_the_most_cores_it_needs_else_the_most_it_prefers_free() {
        let kestrel = with_runs(machine("kestrel", "linux", 60, &[]), 2, None, None);
        let counted = |needs: &[u32], prefers: &[u32], machine: &Machine, placed: u32| {
            let work = Work {
                prefers: prefers.iter().copied().map(cores).collect(),
                ..needing(needs.iter().copied().map(cores).collect())
            };
            let load = Load {
                sessions: 0,
                placed: 0,
                cores: placed,
                memory: 0,
            };
            cores_counted(&work, machine, load, now())
        };
        assert_eq!(
            (
                counted(&[2, 6, 3], &[], &kestrel, 0),
                counted(&[2], &[4], &kestrel, 0),
                counted(&[6], &[], &kestrel, 4),
                counted(&[], &[], &kestrel, 0),
            ),
            (Some(6), Some(2), Some(6), None),
            "the most it needs, before any it prefers and whatever is counted, and none named none"
        );
        assert_eq!(
            (
                counted(&[], &[3, 6, 5], &kestrel, 0),
                counted(&[], &[3, 7], &kestrel, 0),
                counted(&[], &[7], &kestrel, 0),
            ),
            (Some(6), Some(3), None),
            "else the most it prefers that two said of eight leave free"
        );
        assert_eq!(
            (
                counted(&[], &[2, 3], &kestrel, 4),
                counted(&[], &[3], &kestrel, 4),
            ),
            (Some(2), None),
            "free of the cores already counted there too"
        );
        let unsaid = machine("kestrel", "linux", 60, &[]);
        assert_eq!(
            (
                counted(&[3], &[], &unsaid, 0),
                counted(&[], &[3], &unsaid, 0)
            ),
            (Some(3), None),
            "and on a machine that says no runs in hand, what it needs alone"
        );
    }

    // A record kept before runs were counted says no cores, and one
    // kept since says none where none were placed, so both read alike.
    #[test]
    fn a_load_says_the_cores_placed_only_where_there_are_some() {
        let before = r#"{"sessions":0,"placed":1}"#;
        let read: Load = serde_json::from_str(before).expect("a load kept before");
        let carried = Load {
            sessions: 0,
            placed: 1,
            cores: 0,
            memory: 0,
        };
        assert_eq!(read, carried, "a load kept before runs were counted");
        assert_eq!(
            serde_json::to_string(&read).expect("it is JSON"),
            before,
            "is written as it was"
        );
        let counted = Load {
            cores: 4,
            ..carried
        };
        let said = serde_json::to_string(&counted).expect("it is JSON");
        assert_eq!(said, r#"{"sessions":0,"placed":1,"cores":4}"#);
        let back: Load = serde_json::from_str(&said).expect("a load");
        assert_eq!(back, counted, "and one with cores placed reads back");
    }

    /// `machine` whose room says its runs running said `said` GiB of
    /// memory, `unsaid` of them none, and that none waits.
    fn holding(machine: Machine, said: u64, unsaid: u32) -> Machine {
        use crate::room::Memory;
        let mut machine = with_runs(machine, 0, None, None);
        let room = machine.room.as_mut().expect("a room");
        let in_hand = room.in_hand.as_mut().expect("runs in hand");
        in_hand.memory = Some(Memory {
            said: said << 30,
            unsaid,
        });
        in_hand.waiting_memory = Some(Memory { said: 0, unsaid: 0 });
        machine
    }

    /// As many GiB of memory free as a run names, as a need.
    fn gib(asked: u32) -> Need {
        Need::Memory(std::num::NonZeroU32::new(asked).expect("more than none"))
    }

    /// Why `machine` alone is missed by work needing `asked` GiB of
    /// memory as of `now`, or none where the work is placed on it.
    fn short_of(machine: &Machine, asked: u32, now: jiff::Timestamp) -> Option<Vec<Because>> {
        let work = needing(vec![gib(asked)]);
        let machines = std::slice::from_ref(machine);
        match place_at(&work, machines, &Loads::new(), now, &mut first) {
            Placement::Placed { .. } => None,
            Placement::Pending { misses } | Placement::Refused { misses } => {
                Some(misses[0].because.clone())
            }
        }
    }

    // A run that says the memory it takes was placed by cores alone, so
    // one room took several that each fit and together didn't. Every
    // machine here has 64 GiB, of which a fifth, 12.8, is kept back.
    #[test]
    fn a_run_that_needs_memory_goes_where_a_room_has_it_free() {
        // The one its runs hold most of uses the least, so nothing but
        // what they said passes it over.
        let promised = holding(machine("kestrel", "linux", 60, &[]), 40, 0);
        let fits = holding(machine("osprey", "linux", 40, &[]), 8, 0);
        let unsaid = machine("tern", "linux", 62, &[]);
        let realm = [promised, unsaid.clone(), fits.clone()];
        let Placement::Placed { machine, passed } = place(&needing(vec![gib(12)]), &realm) else {
            panic!("the room with twelve GiB free takes it")
        };
        assert_eq!(
            machine, "osprey",
            "twenty-four used and twelve asked are within what a fifth kept back leaves"
        );
        assert_eq!(
            passed,
            [
                Miss {
                    machine: "kestrel".to_owned(),
                    because: vec![Because::Lacks(gib(12))],
                },
                Miss {
                    machine: "tern".to_owned(),
                    because: vec![Because::Unknown(gib(12))],
                },
            ],
            "forty said and twelve asked pass it, and a room that says no runs in hand hasn't said"
        );
        assert_eq!(
            placed(&place(&needing(vec![gib(28)]), &realm)),
            None,
            "a run past every room's memory goes nowhere: its asker is told, and none is tried"
        );
        let preferring = Work {
            prefers: vec![gib(12)],
            ..needing(Vec::new())
        };
        let two = [unsaid, fits];
        assert_eq!(
            placed(&place(&needing(Vec::new()), &two)),
            Some("tern"),
            "with no memory named the roomier machine takes it"
        );
        assert_eq!(
            placed(&place(&preferring, &two)),
            Some("osprey"),
            "preferred, a room known to fit goes ahead of one that hasn't said"
        );
        assert_eq!(
            Because::Lacks(gib(12)).to_string(),
            "lacks 12 GiB of memory free",
            "a miss says it in words"
        );
        let said = serde_json::json!({"memory": 12});
        assert_eq!(
            serde_json::to_value(gib(12)).expect("a need says itself"),
            said,
            "as PROTOCOL.md says it"
        );
        let read: Need = serde_json::from_value(said).expect("a need");
        assert_eq!(read, gib(12), "and reads back");
    }

    // The rule a machine's own queue turns a run away by: held is the
    // greater of what its runs in hand said and what the room uses now.
    #[test]
    fn memory_free_is_what_neither_its_runs_said_nor_its_room_uses() {
        use crate::room::Memory;
        let kestrel = || machine("kestrel", "linux", 60, &[]);
        let lacks = |asked| Some(vec![Because::Lacks(gib(asked))]);
        let fits_until = |machine: &Machine, most: u32| {
            let within = short_of(machine, most, now());
            let past = short_of(machine, most + 1, now());
            (within, past) == (None, lacks(most + 1))
        };
        let idle = holding(kestrel(), 0, 0);
        assert!(
            fits_until(&idle, 47),
            "four used of sixty-four, and 12.8 kept back, leave forty-seven whole"
        );
        assert!(
            fits_until(&holding(kestrel(), 20, 0), 31),
            "twenty said and four used hold twenty: the greater, never the sum"
        );
        assert!(
            fits_until(&holding(machine("kestrel", "linux", 34, &[]), 20, 0), 21),
            "thirty used, past the twenty said, hold thirty"
        );
        assert!(
            fits_until(&holding(kestrel(), 20, 1), 31),
            "a run that said none adds nothing said: it shows in what the room uses"
        );
        let in_hand = |change: fn(&mut crate::room::InHand)| {
            let mut machine = holding(kestrel(), 20, 0);
            let room = machine.room.as_mut().expect("a room");
            change(room.in_hand.as_mut().expect("runs in hand"));
            machine
        };
        let untold = in_hand(|hand| {
            hand.memory = None;
            hand.waiting_memory = None;
        });
        assert!(
            fits_until(&untold, 47),
            "a harness that says no memory leaves what the room uses to hold it"
        );
        let waited_for = in_hand(|hand| {
            hand.waiting = 1;
            hand.waiting_memory = Some(Memory {
                said: 10 << 30,
                unsaid: 0,
            });
        });
        assert!(
            fits_until(&waited_for, 21),
            "what a run waiting said is held for it beside the twenty"
        );
        let unsaid_waiting = in_hand(|hand| {
            hand.waiting = 1;
            hand.waiting_memory = Some(Memory {
                said: 10 << 30,
                unsaid: 1,
            });
        });
        assert!(
            fits_until(&unsaid_waiting, 21),
            "and one waiting that said none holds nothing yet"
        );
        let vast = in_hand(|hand| {
            let all = Memory {
                said: u64::MAX,
                unsaid: 0,
            };
            hand.waiting = 1;
            hand.memory = Some(all);
            hand.waiting_memory = Some(all);
        });
        assert_eq!(
            (short_of(&vast, 1, now()), short_of(&idle, u32::MAX, now())),
            (lacks(1), lacks(u32::MAX)),
            "sums past any count are still more than its memory, as is a need past any machine"
        );
    }

    // Unknown where cores are: a room that says no runs in hand has
    // said nothing a run's memory can be read of.
    #[test]
    fn memory_is_unknown_where_a_room_doesnt_say_what_holds_it() {
        let kestrel = || machine("kestrel", "linux", 60, &[]);
        let unknown = |asked| Some(vec![Because::Unknown(gib(asked))]);
        assert_eq!(
            short_of(&kestrel(), 1, now()),
            unknown(1),
            "a room that says no runs in hand hasn't said"
        );
        let mut sizeless = holding(kestrel(), 0, 0);
        sizeless.memory = None;
        assert_eq!(
            short_of(&sizeless, 1, now()),
            unknown(1),
            "nor has a machine that doesn't say how much it has"
        );
        let idle = holding(kestrel(), 0, 0);
        let said_at: jiff::Timestamp = "2026-10-29T06:00:00Z".parse().expect("a time");
        let at_the_line = said_at.checked_add(ROOM_HEARD_WITHIN).expect("a time");
        let later = at_the_line
            .checked_add(jiff::SignedDuration::from_secs(1))
            .expect("a later time");
        assert_eq!(
            (short_of(&idle, 1, at_the_line), short_of(&idle, 1, later)),
            (None, unknown(1)),
            "a room said longer ago than it is heard within says nothing of its memory now"
        );
    }

    // A machine away is missed for that, and for memory only where no
    // return could give it: work that may wait still waits for it.
    #[test]
    fn a_machine_away_is_missed_for_memory_it_could_never_hold_and_no_other() {
        let mut away = holding(machine("kestrel", "linux", 60, &[]), 50, 0);
        away.state = Readiness::Unreachable;
        let judged = |asked: u32| {
            let mut waits = needing(vec![gib(asked)]);
            waits.may_wait = true;
            let asleep = std::slice::from_ref(&away);
            place_at(&waits, asleep, &Loads::new(), now(), &mut first)
        };
        let missed = |because: Vec<Because>| {
            vec![Miss {
                machine: "kestrel".to_owned(),
                because,
            }]
        };
        assert_eq!(
            judged(40),
            Placement::Pending {
                misses: missed(vec![Because::Unreachable]),
            },
            "the fifty its room last said held say nothing of it once it is back"
        );
        assert_eq!(
            judged(52),
            Placement::Refused {
                misses: missed(vec![Because::Unreachable, Because::Lacks(gib(52))]),
            },
            "but fifty-two is more than a fifth kept back ever leaves of sixty-four"
        );
    }

    // As its cores are: nothing counted a run just placed against its
    // machine, so a burst naming memory would all read one room free.
    #[test]
    fn a_run_placed_holds_its_memory_while_its_room_doesnt_show_it() {
        let kestrel = holding(machine("kestrel", "linux", 60, &[]), 0, 0);
        let realm = [
            kestrel.clone(),
            holding(machine("osprey", "linux", 40, &[]), 0, 0),
        ];
        let none = std::iter::empty;
        let mut starts = Starts::default();
        starts.holds("kestrel", 30, now());
        let loads = starts.loads(&realm, none(), now());
        let carried = Load {
            sessions: 0,
            placed: 0,
            cores: 0,
            memory: 30,
        };
        assert_eq!(loads["kestrel"], carried, "its memory, and no start");
        assert_eq!(loads["osprey"], Load::default(), "on its machine alone");
        let went = |work: &Work, loads: &Loads| {
            let unheard = (&[][..], &Kits::default());
            let run = Weights::for_a_run();
            match decide_at(work, &realm, loads, unheard, now(), &mut first, &run).placement {
                Placement::Placed { machine, .. } => machine,
                _ => String::new(),
            }
        };
        let before = Loads::new();
        let needing_memory = |asked| needing(vec![gib(asked)]);
        assert_eq!(
            (
                went(&needing_memory(20), &before),
                went(&needing_memory(20), &loads)
            ),
            ("kestrel".to_owned(), "osprey".to_owned()),
            "four used, thirty placed and twenty asked pass what kestrel has, so it goes first \
             where the memory is free of that"
        );
        let preferring = Work {
            prefers: vec![gib(20)],
            ..needing(Vec::new())
        };
        assert_eq!(
            (went(&preferring, &before), went(&preferring, &loads)),
            ("kestrel".to_owned(), "osprey".to_owned()),
            "as does one that prefers it"
        );
        assert_eq!(
            went(&needing_memory(40), &loads),
            "kestrel",
            "one only kestrel's room has the memory for goes there all the same: the count \
             ranks, and only a room's own word refuses"
        );
        let said = serde_json::to_string(&carried).expect("it is JSON");
        assert_eq!(said, r#"{"sessions":0,"placed":0,"memory":30}"#);
        let back: Load = serde_json::from_str(&said).expect("a load");
        assert_eq!(
            back, carried,
            "a load with memory placed says it, and reads back"
        );
        let alone = std::slice::from_ref(&kestrel);
        let held = |starts: &mut Starts, machines: &[Machine], at| {
            starts.loads(machines, std::iter::empty(), at)["kestrel"].memory
        };
        starts.ended("kestrel", now());
        assert_eq!(
            held(&mut starts, alone, now()),
            0,
            "a run that ended holds none"
        );
        starts.holds("kestrel", 8, now());
        starts.holds("kestrel", 4, now());
        let half = jiff::SignedDuration::from_secs(30);
        let mut shown = kestrel.clone();
        shown.room.as_mut().expect("a room").said_at = (now() + half).to_string();
        let later = now() + half + jiff::SignedDuration::from_secs(1);
        assert_eq!(
            (
                held(&mut starts, alone, later),
                held(&mut starts, &[shown], later),
                held(&mut starts, alone, later),
            ),
            (12, 0, 0),
            "each run placed adds its own, until its room is said half a minute after"
        );
    }

    // By the rule its cores are counted by.
    #[test]
    fn a_run_is_counted_the_most_memory_it_needs_else_the_most_it_prefers_free() {
        // Twenty said hold twenty of the fifty-one a fifth kept back
        // leaves, so thirty-one are free.
        let kestrel = holding(machine("kestrel", "linux", 60, &[]), 20, 0);
        let counted = |needs: &[u32], prefers: &[u32], machine: &Machine, placed: u32| {
            let work = Work {
                prefers: prefers.iter().copied().map(gib).collect(),
                ..needing(needs.iter().copied().map(gib).collect())
            };
            let load = Load {
                sessions: 0,
                placed: 0,
                cores: 0,
                memory: placed,
            };
            memory_counted(&work, machine, load, now())
        };
        assert_eq!(
            (
                counted(&[2, 30, 3], &[], &kestrel, 0),
                counted(&[2], &[4], &kestrel, 0),
                counted(&[40], &[], &kestrel, 30),
                counted(&[], &[], &kestrel, 0),
            ),
            (Some(30), Some(2), Some(40), None),
            "the most it needs, before any it prefers and whatever is counted, and none named none"
        );
        assert_eq!(
            (
                counted(&[], &[3, 31, 5], &kestrel, 0),
                counted(&[], &[3, 32], &kestrel, 0),
                counted(&[], &[32], &kestrel, 0),
            ),
            (Some(31), Some(3), None),
            "else the most it prefers that the twenty said leave free"
        );
        assert_eq!(
            (
                counted(&[], &[11, 12], &kestrel, 20),
                counted(&[], &[12], &kestrel, 20),
            ),
            (Some(11), None),
            "free of the memory already counted there too"
        );
        let unsaid = machine("kestrel", "linux", 60, &[]);
        assert_eq!(
            (
                counted(&[3], &[], &unsaid, 0),
                counted(&[], &[3], &unsaid, 0)
            ),
            (Some(3), None),
            "and on a machine that says no runs in hand, what it needs alone"
        );
    }

    // What nobody said is covered only by what is busy now.
    #[test]
    fn cores_no_run_said_are_covered_only_by_those_busy_now() {
        let kestrel = || machine("kestrel", "linux", 60, &[]);
        let unknown = |asked| Some(vec![Because::Unknown(cores(asked))]);
        let in_hand = |change: fn(&mut crate::room::InHand), busy| {
            let mut machine = with_runs(kestrel(), 2, Some(2), busy);
            let room = machine.room.as_mut().expect("a room");
            change(room.in_hand.as_mut().expect("runs in hand"));
            machine
        };
        let one_unsaid = |hand: &mut crate::room::InHand| hand.cores.unsaid = 1;
        assert_eq!(
            because(&in_hand(one_unsaid, None), 1, now()),
            unknown(1),
            "a run that said no cores takes nobody knows how many"
        );
        let covered = in_hand(one_unsaid, Some(0.25));
        assert_eq!(
            (because(&covered, 2, now()), because(&covered, 3, now())),
            (None, Some(vec![Because::Lacks(cores(3))])),
            "unless its cores say how busy they are: the two busy may all be its own, so \
             they count beside the four its other runs said, never within them"
        );
        let mut stale = in_hand(one_unsaid, Some(0.5));
        stale.measured_at = "2026-10-29T05:00:00Z".to_owned();
        assert_eq!(
            because(&stale, 1, now()),
            unknown(1),
            "a share measured too long ago covers nothing"
        );
        let waiting_unsaid = |hand: &mut crate::room::InHand| {
            hand.waiting_cores = Some(crate::room::Cores { said: 2, unsaid: 1 });
        };
        assert_eq!(
            because(&in_hand(waiting_unsaid, Some(0.5)), 1, now()),
            unknown(1),
            "a run waiting uses nothing yet, so nothing covers one that said no cores"
        );
        let waiting_untold = |hand: &mut crate::room::InHand| {
            hand.waiting = 3;
            hand.waiting_cores = None;
        };
        assert_eq!(
            because(&in_hand(waiting_untold, Some(0.5)), 1, now()),
            unknown(1),
            "nor runs waiting whose cores its harness doesn't say"
        );
    }

    // A room's word of its runs holds while the room is heard, and a
    // machine away is missed for being away, whatever its room last said.
    #[test]
    fn cores_are_read_of_a_room_heard_lately_and_never_of_a_machine_away() {
        let kestrel = || machine("kestrel", "linux", 60, &[]);
        let unknown = |asked| Some(vec![Because::Unknown(cores(asked))]);
        let said_at: jiff::Timestamp = "2026-10-29T06:00:00Z".parse().expect("a time");
        let at_the_line = said_at.checked_add(ROOM_HEARD_WITHIN).expect("a time");
        let later = at_the_line
            .checked_add(jiff::SignedDuration::from_secs(1))
            .expect("a later time");
        assert_eq!(
            (
                because(&with_runs(kestrel(), 0, None, None), 1, at_the_line),
                because(&with_runs(kestrel(), 0, None, None), 1, later),
            ),
            (None, unknown(1)),
            "a room said longer ago than it is heard within says nothing of its cores now"
        );

        // A machine away is missed for that alone, whatever its room last
        // said: work that may wait still waits for it.
        let mut away = with_runs(kestrel(), 8, None, None);
        away.state = Readiness::Unreachable;
        let mut waits = needing(vec![cores(4)]);
        waits.may_wait = true;
        for at in [now(), later] {
            let asleep = std::slice::from_ref(&away);
            let Placement::Pending { misses } =
                place_at(&waits, asleep, &Loads::new(), at, &mut first)
            else {
                panic!("work that may wait waits for a machine out of reach")
            };
            assert_eq!(misses[0].because, [Because::Unreachable]);
        }
    }

    // Second round of our council on the need of cores (5 December): a
    // busy share covered a run that said no cores only through the
    // greater of two figures, so it counted for none wherever the runs
    // that said theirs sat idle.
    #[test]
    fn a_run_that_said_no_cores_counts_beside_those_said_never_within_them() {
        let kestrel = || machine("kestrel", "linux", 60, &[]);
        let unsaid = |said: u32, busy: f64| {
            let mut machine = with_runs(kestrel(), said, None, Some(busy));
            let room = machine.room.as_mut().expect("a room");
            room.in_hand.as_mut().expect("runs in hand").cores.unsaid = 1;
            machine
        };
        let idle = unsaid(6, 0.25);
        assert_eq!(
            because(&idle, 1, now()),
            Some(vec![Because::Lacks(cores(1))]),
            "six said and two busy that may all be the unsaid run's leave none of eight"
        );
        let light = unsaid(2, 0.25);
        assert_eq!(
            (because(&light, 4, now()), because(&light, 5, now())),
            (None, Some(vec![Because::Lacks(cores(5))])),
            "two said and two busy leave four"
        );
        assert_eq!(
            because(&with_runs(kestrel(), 6, None, Some(0.25)), 2, now()),
            None,
            "where every run said its cores, the greater of the two still stands"
        );
    }

    // KP0L6A, reading #1051: a share is a peer's word, and one below
    // none took cores back from what its runs said.
    #[test]
    fn a_busy_share_below_none_gives_back_no_cores_its_runs_said() {
        let mut machine = with_runs(machine("kestrel", "linux", 60, &[]), 6, None, Some(-0.5));
        let room = machine.room.as_mut().expect("a room");
        room.in_hand.as_mut().expect("runs in hand").cores.unsaid = 1;
        assert_eq!(
            because(&machine, 3, now()),
            Some(vec![Because::Lacks(cores(3))]),
            "six said of eight leave two, whatever share below none its node says busy"
        );
        assert_eq!(because(&machine, 2, now()), None);
    }

    // The same round: a busy share is of the processors a machine lists,
    // and one given a share of its host says only the cores it is given.
    #[test]
    fn a_machine_given_a_share_of_its_host_counts_no_busy_cores() {
        // As its node says it: the cores it is given, in both places.
        let given = |busy, unsaid: u32| {
            let mut machine = with_runs(machine("kestrel", "linux", 60, &[]), 0, None, busy);
            machine.declared.as_mut().expect("declared").cores = Some(4);
            machine.cpu.cores = Some(4);
            let room = machine.room.as_mut().expect("a room");
            room.in_hand.as_mut().expect("runs in hand").cores.unsaid = unsaid;
            machine
        };
        assert_eq!(
            because(&given(Some(0.5), 0), 4, now()),
            None,
            "a share of the host's processors says nothing of the four it is given"
        );
        assert_eq!(
            because(&given(Some(0.5), 1), 1, now()),
            Some(vec![Because::Unknown(cores(1))]),
            "so it covers no run that said no cores either"
        );
    }

    // The same round: the filter of a share that is no number, counting
    // down rather than to the nearest, and the share's own age were each
    // held by no case.
    #[test]
    fn a_busy_share_counts_whole_cores_and_only_where_it_is_dated() {
        let kestrel = || machine("kestrel", "linux", 60, &[]);
        let unknown = |asked| Some(vec![Because::Unknown(cores(asked))]);
        let unsaid = |busy: f64, measured: &str| {
            let mut machine = with_runs(kestrel(), 0, None, Some(busy));
            let room = machine.room.as_mut().expect("a room");
            room.in_hand.as_mut().expect("runs in hand").cores.unsaid = 1;
            measured.clone_into(&mut machine.measured_at);
            machine
        };
        let said = "2026-10-29T06:00:00Z";
        let nearly_two = with_runs(kestrel(), 0, None, Some(0.24));
        assert_eq!(
            (
                because(&nearly_two, 7, now()),
                because(&nearly_two, 8, now())
            ),
            (None, Some(vec![Because::Lacks(cores(8))])),
            "1.92 cores busy take one: counted down, never to the nearest"
        );
        assert_eq!(
            because(
                &with_runs(kestrel(), 0, None, Some(f64::INFINITY)),
                8,
                now()
            ),
            None,
            "a share past any number counts for nothing"
        );
        for no_number in [f64::NAN, f64::INFINITY] {
            assert_eq!(
                because(&unsaid(no_number, said), 1, now()),
                unknown(1),
                "and covers no run that said no cores"
            );
        }
        assert_eq!(
            because(&unsaid(0.25, ""), 1, now()),
            unknown(1),
            "a share nobody can date covers nothing"
        );
        let measured: jiff::Timestamp = said.parse().expect("a time");
        let within = jiff::SignedDuration::from_secs(30);
        for (at, covers) in [
            (measured.checked_add(within), true),
            (measured.checked_sub(within), true),
            (measured.checked_sub(ROOM_HEARD_WITHIN), true),
            (measured.checked_sub(ROOM_HEARD_WITHIN + within), false),
        ] {
            let at = at.expect("a time");
            // The room is said as it is read, so only the share's age
            // decides.
            let mut machine = unsaid(0.25, said);
            machine.room.as_mut().expect("a room").said_at = at.to_string();
            assert_eq!(
                because(&machine, 1, at).is_none(),
                covers,
                "a share measured {measured}, read at {at}"
            );
        }
    }

    // The same round: a machine away was passed for that alone even for
    // cores no return could give it.
    #[test]
    fn a_machine_away_is_still_missed_for_cores_it_could_never_have() {
        let kestrel = || machine("kestrel", "linux", 60, &[]);
        let mut waits = needing(vec![cores(9)]);
        waits.may_wait = true;
        let judged = |machine: &Machine, work: &Work| {
            place_at(
                work,
                std::slice::from_ref(machine),
                &Loads::new(),
                now(),
                &mut first,
            )
        };
        let mut away = with_runs(kestrel(), 0, None, None);
        away.state = Readiness::Unreachable;
        assert_eq!(
            judged(&away, &waits),
            Placement::Refused {
                misses: vec![Miss {
                    machine: "kestrel".to_owned(),
                    because: vec![Because::Unreachable, Because::Lacks(cores(9))],
                }]
            },
            "nine of a machine's eight are no more there once it is back"
        );
        waits.needs = vec![cores(8)];
        let mut silent = kestrel();
        silent.state = Readiness::Unreachable;
        assert_eq!(
            judged(&silent, &waits),
            Placement::Refused {
                misses: vec![Miss {
                    machine: "kestrel".to_owned(),
                    because: vec![Because::Unreachable, Because::Unknown(cores(8))],
                }]
            },
            "nor does work wait for a machine whose room said no runs in hand"
        );
        waits.needs = vec![cores(9)];
        assert_eq!(
            judged(&silent, &waits),
            Placement::Refused {
                misses: vec![Miss {
                    machine: "kestrel".to_owned(),
                    because: vec![Because::Unreachable, Because::Unknown(cores(9))],
                }]
            },
            "and it hasn't said whatever count is asked, past all its cores too"
        );
        waits.needs = vec![cores(8)];
        let mut stopped = with_runs(kestrel(), 8, None, None);
        stopped.state = Readiness::Stopped;
        assert_eq!(
            judged(&stopped, &waits),
            Placement::Refused {
                misses: vec![Miss {
                    machine: "kestrel".to_owned(),
                    because: vec![Because::Stopped(None)],
                }]
            },
            "a machine stopped is passed for that alone, as one out of reach is"
        );
    }

    #[test]
    fn cores_are_a_need_said_as_a_count_and_met_only_where_work_is_placed() {
        assert_eq!(
            Because::Lacks(cores(12)).to_string(),
            "lacks 12 cores free",
            "a miss says it in words"
        );
        assert_eq!(
            Because::Unknown(cores(12)).to_string(),
            "hasn't said 12 cores free"
        );
        assert_eq!(Because::Lacks(cores(1)).to_string(), "lacks 1 core free");
        assert_eq!(
            serde_json::to_value(cores(12)).expect("a need says itself"),
            serde_json::json!({"cores": 12}),
            "as PROTOCOL.md says it"
        );
        assert_eq!(
            serde_json::from_str::<Need>(r#"{"cores": 12}"#).ok(),
            Some(cores(12)),
            "and is read back"
        );
        for written in [
            r#"{"cores": 0}"#,
            r#"{"cores": -1}"#,
            r#"{"cores": 1.5}"#,
            r#"{"cores": "12"}"#,
            r#"{"cores": 4294967296}"#,
            r#"{"cores": null}"#,
            r#""cores""#,
        ] {
            assert!(
                serde_json::from_str::<Need>(written).is_err(),
                "{written} is no count of cores, and is refused as it is read"
            );
        }
        let work = Work {
            prefers: vec![cores(12)],
            ..needing(vec![cores(12), Need::System("linux".to_owned())])
        };
        let there = work.asked_there();
        assert_eq!(
            (there.needs, there.prefers),
            (vec![Need::System("linux".to_owned())], Vec::new()),
            "the machine chosen is asked none of it: its node may be too old to read it"
        );
        let hard = |has: Option<u32>, asked: u32| {
            let mut offer = offer("small", "0.12", None, &[]);
            offer.facts.cores = has;
            judge_offer(&needing(vec![cores(asked)]), &offer).hard
        };
        assert_eq!(
            (hard(Some(8), 8), hard(None, 1)),
            (
                vec![Because::Unknown(cores(8))],
                vec![Because::Unknown(cores(1))]
            ),
            "no machine is made for cores: one just made says no runs in hand, and so \
             couldn't be shown to have them"
        );
    }

    #[test]
    fn work_asking_another_machine_than_one_is_kept_off_it() {
        let other = |name: &str| Need::Other(name.to_owned());
        // The roomier of the two is the one asked around.
        let realm = [
            machine("tern", "linux", 60, &[]),
            machine("osprey", "linux", 8, &[]),
        ];
        let Placement::Placed { machine, passed } = place(&needing(vec![other("tern")]), &realm)
        else {
            panic!("the machine that isn't the one named takes it")
        };
        assert_eq!(machine, "osprey");
        assert_eq!(
            passed,
            [Miss {
                machine: "tern".to_owned(),
                because: vec![Because::Lacks(other("tern"))],
            }],
            "the one named is passed for being it, however much room it has"
        );
        assert_eq!(
            passed[0].because[0].to_string(),
            "is the machine it asks another than"
        );
        assert_eq!(other("tern").to_string(), "a machine other than tern");
        assert_eq!(
            placed(&place(
                &needing(vec![other("tern"), other("osprey")]),
                &realm
            )),
            None,
            "asked around each in turn, it goes nowhere, and its asker is told"
        );
        assert_eq!(
            serde_json::from_str::<Need>(r#"{"other": "tern"}"#).ok(),
            Some(other("tern")),
            "as it is written on the wire"
        );
        let there = needing(vec![other("tern"), Need::System("linux".to_owned())]).asked_there();
        assert_eq!(
            there.needs,
            [Need::System("linux".to_owned())],
            "met where the work is placed, and never asked of the machine chosen"
        );
        assert_eq!(
            judge_offer(
                &needing(vec![other("tern")]),
                &offer("small", "0.12", None, &[])
            )
            .hard,
            [Because::Unknown(other("tern"))],
            "no machine is made to be another: the word passes over one standing, and \
             is no lever to rent a new one beside it"
        );
    }

    // A machine cutting trees is weighed only where the start is placed,
    // never asked of the machine chosen, whose node may be too old to read
    // it and would drop the link (#774 round 1 F9, F16).
    #[test]
    fn work_asked_of_its_chosen_machine_carries_no_trees() {
        let work: Work = serde_json::from_str(r#"{"needs": ["trees"], "prefers": ["trees"]}"#)
            .expect("work naming trees");
        let there = work.asked_there();
        assert!(there.needs.is_empty(), "needed: {there:?}");
        assert!(there.prefers.is_empty(), "preferred: {there:?}");
    }

    #[test]
    fn work_asked_of_its_chosen_machine_prefers_no_tool_but_still_needs_one() {
        let gcloud = Need::Tool("gcloud".to_owned());
        let linux = Need::System("linux".to_owned());
        let work = Work {
            prefers: vec![gcloud.clone(), linux.clone()],
            ..needing(vec![gcloud.clone()])
        };
        let there = work.asked_there();
        assert_eq!(
            there.prefers,
            [linux],
            "a node too old to read a tool may have been preferred"
        );
        assert_eq!(
            there.needs,
            [gcloud],
            "only a node naming its kit can meet a need for a tool"
        );
    }

    // A probe's name alone is what keeps a network the person's own, so
    // one of a kind a later build knows keeps it.
    #[test]
    fn a_network_probed_in_a_later_builds_way_is_still_the_persons_own() {
        let mut laptop = machine("skiff", "linux", 8, &["internet"]);
        let said = serde_json::json!({
            "reach": [], "outlives": [], "costs_money": false, "taints": [],
            "probes": {"home": {"ping": "192.0.2.1"}},
        });
        let heard: Declared = serde_json::from_value(said).expect("it reads");
        laptop.declared.as_mut().expect("declared").probes = heard.probes;
        assert_eq!(
            lasting_reach(std::slice::from_ref(&laptop), &Guarded::of(&[])),
            BTreeSet::from(["home", "internet"]),
            "so work needing it names no worker"
        );
        laptop.reached.insert("home".to_owned(), true);
        let home = needing(vec![Need::Reach("home".to_owned())]);
        assert_eq!(
            placed(&place(&home, std::slice::from_ref(&laptop))),
            Some("skiff"),
            "and it is met as its machine says it reached it"
        );
    }

    #[test]
    fn a_network_reached_now_and_then_is_met_while_its_probe_answers() {
        let mut laptop = machine("skiff", "linux", 8, &["internet"]);
        if let Some(declared) = laptop.declared.as_mut() {
            declared.probes =
                BTreeMap::from([("home".to_owned(), Probe::Connect("192.0.2.1:53".to_owned()))]);
        }
        let home = || needing(vec![Need::Reach("home".to_owned())]);
        let because = |placement: Placement| match placement {
            Placement::Refused { misses } => misses[0].because.clone(),
            other => panic!("refused, not {other:?}"),
        };
        assert_eq!(
            because(place(&home(), std::slice::from_ref(&laptop))),
            [Because::Unknown(Need::Reach("home".to_owned()))],
            "a probe not yet heard says nothing"
        );
        laptop.reached.insert("home".to_owned(), false);
        assert_eq!(
            because(place(&home(), std::slice::from_ref(&laptop))),
            [Because::Lacks(Need::Reach("home".to_owned()))],
            "a probe that didn't answer lacks it"
        );
        laptop.reached.insert("home".to_owned(), true);
        assert_eq!(
            placed(&place(&home(), std::slice::from_ref(&laptop))),
            Some("skiff"),
            "a probe that answered meets it"
        );
        assert_eq!(
            placed(&place(
                &needing(vec![Need::Reach("internet".to_owned())]),
                &[laptop]
            )),
            Some("skiff"),
            "a network declared outright needs no probe"
        );
    }

    // #774 round 2 F18, F23 and F26: among offers to make, a machine
    // cutting trees is rather had for a zone only at no greater price, so
    // the zone never buys a dearer machine (#775 F2: its preference is no
    // longer one of the work's).
    #[test]
    fn an_offer_cutting_trees_is_made_only_at_no_greater_price() {
        let cutting = |shape: &str, hourly: &str| {
            let mut one = offer(shape, hourly, None, &["work"]);
            one.facts.declared.as_mut().expect("declared").trees = Some(crate::declared::Trees {
                cut: std::path::PathBuf::from("/nix/store/cut/bin/room-world-tree"),
                own: None,
            });
            one
        };
        let work = needing(vec![Need::Reach("work".to_owned())]);
        let dearer = [
            offer("a-plain", "0.50", None, &["work"]),
            cutting("the-cutter", "3.00"),
        ];
        assert_eq!(
            to_make(&work, true, &dearer, &[], &Guarded::of(&[]))
                .map(|chosen| chosen.shape.as_str()),
            Ok("a-plain"),
            "never a dearer machine for its tree"
        );
        let even = [
            offer("a-plain", "0.50", None, &["work"]),
            cutting("the-cutter", "0.50"),
        ];
        assert_eq!(
            to_make(&work, true, &even, &[], &Guarded::of(&[])).map(|chosen| chosen.shape.as_str()),
            Ok("the-cutter"),
            "at the same price, the one cutting its tree"
        );
        // #775 round 2 F1, F7 and F12: only where the node would rather.
        assert_eq!(
            to_make(&work, false, &even, &[], &Guarded::of(&[]))
                .map(|chosen| chosen.shape.as_str()),
            Ok("a-plain"),
            "where the node wouldn't rather one, a cutter is as any other at its price"
        );
        // #775 round 2 F2, F6, F11 and F15: an offer costing nothing is
        // cheaper than any that costs, whatever currency each names.
        let mut paid = offer("a-paid", "0.50", None, &["work"]);
        paid.costs.currency = "EUR".to_owned();
        let free = [paid, offer("the-free", "0", None, &["work"])];
        assert_eq!(
            to_make(&work, false, &free, &[], &Guarded::of(&[]))
                .map(|chosen| chosen.shape.as_str()),
            Ok("the-free"),
            "one costing nothing, though a currency sorting earlier costs"
        );
        let mut paid = cutting("a-cutter", "3.00");
        paid.costs.currency = "EUR".to_owned();
        let free = [paid, offer("the-plain", "0.00", None, &["work"])];
        assert_eq!(
            to_make(&work, true, &free, &[], &Guarded::of(&[])).map(|chosen| chosen.shape.as_str()),
            Ok("the-plain"),
            "nor a cutter that costs for a zone a free machine takes"
        );
        // #787 F1, F6 and F16: between two that cost in different
        // currencies the code decides before the amount, and before a
        // tree the node would rather.
        let mut dearer = offer("the-dearer", "9.00", None, &["work"]);
        dearer.costs.currency = "EUR".to_owned();
        let codes = [cutting("a-cutter", "0.50"), dearer];
        for rather in [false, true] {
            assert_eq!(
                to_make(&work, rather, &codes, &[], &Guarded::of(&[]))
                    .map(|chosen| chosen.shape.as_str()),
                Ok("the-dearer"),
                "the earlier currency's code, though it costs more and the other cuts trees"
            );
        }
    }
}
