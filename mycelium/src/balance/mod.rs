//! How evenly the realm's machines carry its work, as `mycelium balance`
//! says it: each machine's load and whether it is over, how far the loads
//! spread, and the flags that say placement went wrong, read from what
//! every node already holds, so nodes that hold the same say the same.
//!
//! A machine's load is its dominant share, the largest of the memory it
//! uses, the share of its processors it spends and how long its work
//! stalls, each from 0 to 1, as Dominant Resource Fairness weighs a share.
//! Its processors count by how busy its cores are where its node says so,
//! and by pressure where that is more or the node doesn't say, since
//! pressure is zero until every core is busy. [`MEASURES`] names this
//! definition, `balance/2`; `balance/1` counted the processors by pressure
//! alone, and a better one will be a new name, never this one changed.
//!
//! A reading flags, at once, a machine over while another has room (what
//! placement exists to prevent), a machine stranded (one resource spent,
//! the other idle), and facts too old to place by. Over time, a [`Watch`]
//! holds a flag once it is seen in most of the last readings and lets it
//! go only once it is seen in few, so a flag neither flickers nor lingers.
//!
//! Long because a machine's load, the flags read from every load and the
//! watch over them are one reading, and their tests share its fixtures.
//!
//! A reading also says what the machines that cost money carry between
//! them ([`Paid`]), which is no part of a machine's load, so the measures
//! keep their name; a line kept before it was said lacks it. It says
//! too whether those machines could carry their work on one fewer, or
//! want one more ([`Pack`]), which a reading acts on nothing by; a
//! watch holds that verdict too, in the lines it keeps.
//!
//! And each machine that is over says, in its row, the idle session
//! it would move and the machine with room it would move it to
//! ([`WouldMove`]): said only, since nothing carries a session by a
//! reading yet.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::facts::{Machine, Readiness, Stopped};
use crate::kept::line as keep;
use crate::placement;
use crate::record::{Session, State};
use crate::room::Limit;

mod hours;
pub(crate) mod moves;
pub(crate) mod pack;
mod paid;
mod part;
mod shown;
mod would;

pub use hours::{Busiest, Mean, Needed, Stretch, Waited, Weighed, over, stretch_said, within};
pub use moves::WouldMove;
pub use pack::{Emptiest, Lacks, Overhead, Pack, Unsaid, Verdict, VerdictHeld, kept, read_past};
pub use paid::Paid;
pub use shown::said;
pub use would::{Act, Would, at_work};

/// The name of these measures' definitions, said in every reading.
pub const MEASURES: &str = "balance/2";

/// How many characters of why new work is kept off a machine, or
/// refused by it, are kept and drawn at most ([`Load::cordoned`],
/// [`Load::refuses`]): a machine may say it of itself, so it is free
/// text. One cut short is followed by a mark, so a row holds one
/// character more than this at most.
pub const MOST_WHY_CHARS: usize = 120;

/// How many characters of a why are read at most, [`why_kept`]
/// cleaning no more: several times the bound, since what draws
/// nothing spends none of it, and no more, so a why of any length
/// costs a reading no more than a short one.
const MOST_WHY_READ: usize = MOST_WHY_CHARS * 8;

/// `why` as a row keeps it and its sentence draws it: its first
/// [`MOST_WHY_READ`] characters cleaned as any word drawn is, then the
/// first [`MOST_WHY_CHARS`] of those, and where either cut it, ended
/// as a cut is, in no space and no joiner left joining nothing, with
/// `\u{2026}` after it; a cut that leaves nothing is nothing, the mark
/// alone being no why. Cleaned before it is bounded, so what draws
/// nothing spends none of the bound and the row and the sentence cut
/// the same text; one already kept comes back as it is, so the
/// sentence bounds a row another build kept, which may be cut with no
/// mark, and cuts none twice.
pub(crate) fn why_kept(why: &str) -> String {
    let mut read = why.chars();
    let first: String = read.by_ref().take(MOST_WHY_READ).collect();
    let clean = crate::swarm::unmarked(&first);
    let mut kept: String = clean.chars().take(MOST_WHY_CHARS).collect();
    if kept.len() < clean.len() || read.next().is_some() {
        kept = crate::swarm::unmarked_and_ended(&kept);
        if !kept.is_empty() {
            kept.push('\u{2026}');
        }
    }
    kept
}

/// Processor pressure, in percent, at which a machine with half its
/// cores busy is over ([`crate::room::felt`]): the harness queue's own
/// line, past which it starts no build beside a VM test.
pub const OVER_CPU_PRESSURE: f64 = 70.0;

/// Memory pressure, in percent, at which no job starts in the harness
/// queue, so a memory stall of 1.
pub const OVER_MEMORY_PRESSURE: f64 = 10.0;

/// The most a machine with room may stall, 0 to 1.
pub const ROOM_STALL: f64 = 0.25;

/// The most of its processors a machine with room may spend, 0 to 1,
/// and of their cores the machines that cost money may ([`pack`]).
pub const ROOM_PROCESSOR: f64 = 0.5;

/// The most memory a machine with room may use, 0 to 1.
pub const ROOM_MEMORY: f64 = 0.8;

/// Under this share of its memory used, a machine whose processors are
/// over is stranded: the memory can't be used for want of processors.
pub const STRANDED_MEMORY: f64 = 0.5;

/// From this share of its memory used, a machine whose processors idle
/// is stranded the other way: the processors can't be used for want of
/// memory.
pub const FULL_MEMORY: f64 = 0.95;

/// How old a machine's facts may be before placing by them is placing
/// blind: a link says them each minute, and the queue's room behind them
/// is up to 30 seconds older, so two and a half minutes is one missed.
pub const STALE_SECONDS: i64 = 150;

/// The spread of loads, as their standard deviation, past which the realm
/// is out of balance.
pub const IMBALANCE: f64 = 0.2;

/// How many readings a [`Watch`] judges a flag over, and the pack's
/// verdict.
pub const WINDOW: usize = 10;

/// In how many of the last [`WINDOW`] readings a flag must be seen to be
/// held, and the pack's verdict said.
pub const HELD_FROM: usize = 8;

/// In how few of the last [`WINDOW`] readings a held flag must be seen to
/// be let go.
pub const CLEARED_AT: usize = 2;

/// One reading of the realm's balance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// Which definitions these are.
    pub measures: String,
    /// When it was read, as an RFC 3339 time.
    pub at: String,
    /// Each machine, by name.
    pub machines: Vec<Load>,
    /// The standard deviation of the loads of machines that take work,
    /// none while fewer than two have a load known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imbalance: Option<f64>,
    /// What the machines that cost money carry between them, none where
    /// none costs money or in a reading kept before it was said; boxed,
    /// so a reading held in a choice stays the size it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid: Option<Box<Paid>>,
    /// Whether the machines that cost money and take work pack, none
    /// where none does or in a reading kept before it was said.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "part::or_none"
    )]
    pub pack: Option<Box<Pack>>,
    /// What is wrong now.
    pub flags: Vec<Flag>,
    /// What a [`Watch`] holds wrong over the last readings, where one
    /// follows them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Vec<Flag>>,
}

/// Whether runs go still to a machine that refuses, as its row says
/// it. It is said as `true`, and nothing is said of one they don't go
/// to or that refuses nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Runs {
    /// None is said of it, as a row kept before any was says none.
    #[default]
    Unsaid,
    /// They go there still.
    Still,
}

impl Runs {
    /// Whether runs go there still.
    #[must_use]
    pub fn is_still(&self) -> bool {
        *self == Self::Still
    }

    /// Whether nothing is said of it, so its row leaves it out.
    #[must_use]
    pub fn is_unsaid(&self) -> bool {
        *self == Self::Unsaid
    }
}

impl From<bool> for Runs {
    fn from(still: bool) -> Self {
        if still { Self::Still } else { Self::Unsaid }
    }
}

impl From<Runs> for bool {
    fn from(runs: Runs) -> Self {
        runs.is_still()
    }
}

/// One machine's load.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Load {
    /// The machine.
    pub machine: String,
    /// Whether it takes work.
    pub ready: bool,
    /// What its way in said where that says it is stopped, as a cloud
    /// machine someone stopped is, so it is told from one out of
    /// reach: its provider's own words, kept as [`why_kept`] keeps a
    /// why, and empty where it said no more. Never said of one that
    /// holds the node's own off for a while, nor of one whose link
    /// the node let rest ([`Stopped::runs_still`]),
    /// which runs still and reads as out of reach, as the machines
    /// that cost money count it ([`Paid::stopped`]). Left out where it
    /// isn't stopped, so a row kept before it was said reads so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<String>,
    /// The share of its memory in use, 0 to 1, where known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<f64>,
    /// How long its work stalls, 0 to 1: processor pressure over 100 or
    /// memory pressure over the queue's line, whichever is more.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stall: Option<f64>,
    /// How much of its processors are spent, 0 to 1: the more of its
    /// cores' use and its processor pressure over 100, or pressure alone
    /// where its node doesn't say its use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processor: Option<f64>,
    /// Its dominant share: the largest of `memory`, `processor` and
    /// `stall`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load: Option<f64>,
    /// Whether it is over: its room says it is past a limit, or it is
    /// past the ceiling it is kept lively to.
    pub over: bool,
    /// The limits it is past, as its room says them, its own node having
    /// weighed its load; its processor by a pressure at
    /// [`OVER_CPU_PRESSURE`] only where its room says nothing of them. It
    /// is [`over`](Self::over) when this isn't empty or it is past its
    /// [`lively`](Self::lively) ceiling; a reading kept before it was said
    /// has none. Empty says only that no limit is known past.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub past: Vec<Limit>,
    /// Why it is past the ceiling it is kept lively to, where it is:
    /// such a machine is over though its queue names no limit it is past,
    /// since the person at it feels it before the queue does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lively: Option<String>,
    /// Why new work is kept off it while another machine fits as
    /// well: what its first taint by the cordon's key
    /// ([`placement::CORDONED`]) that only prefers not says, as
    /// [`why_kept`] keeps it. A machine says that taint of itself,
    /// among those it declares, or its maker's marks give it on the
    /// node that holds them and no other; the row can't tell the two
    /// apart, and the why is free text of whoever wrote it. So a
    /// node asked may say a cordon another doesn't. One that
    /// refuses, by that key or any
    /// other, isn't said here but in [`Load::refuses`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cordoned: Option<String>,
    /// Why it takes only work that tolerates a key: what its first
    /// taint that refuses (`never`) says, the cordon's key before any
    /// other, as [`why_kept`] keeps it. Read of every taint placement
    /// holds it to ([`placement::taints`]): those its configuration
    /// declares, its maker or the node asked gives it, and its
    /// conditions set. Placement sends such a machine no work that
    /// doesn't tolerate the key, but for the runs
    /// [`takes_runs`](Self::takes_runs) says of, so the sentences
    /// offer it as no place
    /// for new work, though a flag still names it where it has room
    /// beside one that is over: what reads the flags, a carry among
    /// them, tries it and says its refusal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refuses: Option<String>,
    /// The key [`refuses`](Self::refuses) is by, kept as a why is,
    /// being the machine's own word. None in a row kept before it was
    /// said, where it is the cordon's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refuses_by: Option<String>,
    /// Whether runs go there still: all that refuses is what its own
    /// record says a session started there would lack, which keeps no run
    /// off ([`placement::refuses_by_its_lacks_alone`]), so the key
    /// [`refuses_by`](Self::refuses_by) says is one a start, a carry
    /// or an eased session meets and a run never does. Left out where
    /// it refuses nothing or for any other reason too, and in a row
    /// kept before it was said.
    #[serde(default, skip_serializing_if = "Runs::is_unsaid")]
    pub takes_runs: Runs,
    /// Whether it has room for more: not over, stalling under
    /// [`ROOM_STALL`] and using under [`ROOM_MEMORY`] of its memory.
    pub room: bool,
    /// Its sessions running a turn.
    pub busy: usize,
    /// Its sessions waiting for something to do.
    pub idle: usize,
    /// Its busy sessions for each of its cores, where its cores are known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub busy_per_core: Option<f64>,
    /// How old its facts are, in seconds, where they say when.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age: Option<i64>,
    /// What it would give up while it is over, and where to, as this
    /// reading alone tells it ([`WouldMove`]): said, and nothing
    /// carries it. Left out of one that isn't over or takes no work,
    /// and of a row kept before it was said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub would_move: Option<WouldMove>,
}

impl Load {
    /// Whether its facts are no further from now, either way, than
    /// may be placed by ([`STALE_SECONDS`]), as packing reads them;
    /// placement hears a room either way too, by its own three
    /// minutes. Facts that say no time, or one further ahead than
    /// that, are as old as any. The time is the machine's own word,
    /// so this bounds how far from now it says they are and not how
    /// long ago they were measured: facts dated ahead read fresh for
    /// the five minutes around the time they say, whenever that
    /// comes.
    fn fresh(&self) -> bool {
        self.age
            .is_some_and(|age| age.unsigned_abs() <= STALE_SECONDS.unsigned_abs())
    }
}

/// Something wrong with how work is placed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "flag")]
pub enum Flag {
    /// `hot` is over while `cool` has room: what placement is for.
    HotWhileCool {
        /// The machine over.
        hot: String,
        /// A machine with room.
        cool: String,
    },
    /// One of `machine`'s resources is spent while the other idles.
    Stranded {
        /// The machine.
        machine: String,
        /// The resource spent: `processor` or `memory`.
        spent: String,
    },
    /// `machine`'s facts are too old to place by, or say no time
    /// they were measured at or one too far ahead.
    Stale {
        /// The machine.
        machine: String,
    },
    /// The realm's loads spread past [`IMBALANCE`].
    Imbalanced,
}

/// Reads the realm's balance from `machines` and `sessions` as of `now`.
#[must_use]
pub fn read(machines: &[Machine], sessions: &[Session], now: jiff::Timestamp) -> Reading {
    let mut loads: Vec<Load> = machines
        .iter()
        .map(|machine| load(machine, sessions, now))
        .collect();
    moves::say(&mut loads, sessions);
    let known: Vec<f64> = loads
        .iter()
        .filter(|one| one.ready)
        .filter_map(|one| one.load)
        .collect();
    let imbalance = (known.len() >= 2).then(|| deviation(&known));
    let mut flags = Vec::new();
    for hot in loads.iter().filter(|one| one.ready && one.over) {
        for cool in loads.iter().filter(|one| one.ready && one.room) {
            flags.push(Flag::HotWhileCool {
                hot: hot.machine.clone(),
                cool: cool.machine.clone(),
            });
        }
    }
    for one in loads.iter().filter(|one| one.ready) {
        if let Some(spent) = stranded(one, machines) {
            flags.push(Flag::Stranded {
                machine: one.machine.clone(),
                spent: spent.to_owned(),
            });
        }
        if !one.fresh() {
            flags.push(Flag::Stale {
                machine: one.machine.clone(),
            });
        }
    }
    if imbalance.is_some_and(|spread| spread > IMBALANCE) {
        flags.push(Flag::Imbalanced);
    }
    let pack = pack::read(machines, sessions, &loads, now, &[]).map(Box::new);
    Reading {
        measures: MEASURES.to_owned(),
        at: now.to_string(),
        machines: loads,
        imbalance,
        paid: paid::read(machines, sessions, now).map(Box::new),
        pack,
        flags,
        held: None,
    }
}

fn load(machine: &Machine, sessions: &[Session], now: jiff::Timestamp) -> Load {
    let room = machine.room.as_ref();
    let memory = room
        .zip(machine.memory.filter(|&total| total > 0))
        .map(|(room, total)| {
            #[expect(clippy::cast_precision_loss, reason = "bytes well under 2^52")]
            let share = 1.0 - room.memory_available as f64 / total as f64;
            share.clamp(0.0, 1.0)
        });
    let stall = room.map(|room| {
        (room.pressure.cpu / 100.0)
            .max(room.pressure.memory / OVER_MEMORY_PRESSURE)
            .clamp(0.0, 1.0)
    });
    let processor = room.map(|room| {
        let pressed = (room.pressure.cpu / 100.0).clamp(0.0, 1.0);
        machine.cpu.busy.map_or(pressed, |busy| busy.max(pressed))
    });
    let load = [memory, processor, stall]
        .into_iter()
        .flatten()
        .reduce(f64::max);
    // A room is taken at its word of what it is past, and judged by its
    // pressure only where it says nothing of it.
    let past: Vec<Limit> = room.map_or_else(Vec::new, |room| {
        let pressed = (room.pressure.cpu >= OVER_CPU_PRESSURE).then_some(Limit::Cpu);
        (room.over.clone()).unwrap_or_else(|| Vec::from_iter(pressed))
    });
    let lively = machine
        .declared
        .as_ref()
        .and_then(|declared| declared.kept_lively.as_ref())
        .zip(room)
        .and_then(|(lively, room)| placement::past_lively(lively, room));
    let over = !past.is_empty() || lively.is_some();
    let taints = placement::taints(machine);
    let first = |effect: crate::declared::Effect, cordon: bool| {
        taints
            .iter()
            .find(|taint| taint.effect == effect && (!cordon || taint.key == placement::CORDONED))
    };
    let never = crate::declared::Effect::Never;
    let refusal = first(never, true).or_else(|| first(never, false));
    let refuses = refusal.map(|taint| why_kept(&taint.why));
    let refuses_by = refusal.map(|taint| why_kept(&taint.key));
    // One that refuses is said as that, whatever it would rather not:
    // only work that tolerates the key goes there, and the runs kept
    // off by nothing its own record says it lacks.
    let takes_runs = Runs::from(placement::refuses_by_its_lacks_alone(machine));
    let cordoned = first(crate::declared::Effect::PreferNot, true)
        .filter(|_| refusal.is_none())
        .map(|taint| why_kept(&taint.why));
    let has_room = !over
        && stall.is_some_and(|stall| stall < ROOM_STALL)
        && processor.is_some_and(|processor| processor < ROOM_PROCESSOR)
        && memory.is_some_and(|memory| memory < ROOM_MEMORY);
    let count = |state: State| {
        sessions
            .iter()
            .filter(|one| one.machine == machine.name && one.state == state)
            .count()
    };
    let busy = count(State::Busy);
    #[expect(clippy::cast_precision_loss, reason = "session counts are small")]
    let busy_per_core = machine
        .cpu
        .cores
        .filter(|&cores| cores > 0)
        .map(|cores| busy as f64 / f64::from(cores));
    let age = machine
        .measured_at
        .parse::<jiff::Timestamp>()
        .ok()
        .map(|measured| now.duration_since(measured).as_secs());
    let said = machine.stopped.as_ref();
    let stopped = (machine.state == Readiness::Stopped && !said.is_some_and(Stopped::runs_still))
        .then(|| why_kept(said.map_or("", |said| said.by.as_str())));
    Load {
        machine: machine.name.clone(),
        ready: machine.state == Readiness::Ready,
        stopped,
        memory,
        stall,
        processor,
        load,
        over,
        past,
        lively,
        cordoned,
        refuses,
        refuses_by,
        takes_runs,
        room: has_room,
        busy,
        idle: count(State::Idle),
        busy_per_core,
        age,
        would_move: None,
    }
}

/// The resource `one` has spent while the other idles, if any.
fn stranded(one: &Load, machines: &[Machine]) -> Option<&'static str> {
    let memory = one.memory?;
    let cpu = machines
        .iter()
        .find(|machine| machine.name == one.machine)
        .and_then(|machine| machine.room.as_ref())
        .map(|room| room.pressure.cpu)?;
    if one.past.contains(&Limit::Cpu) && memory < STRANDED_MEMORY {
        Some("processor")
    } else if memory >= FULL_MEMORY && one.processor.unwrap_or(cpu / 100.0) < ROOM_STALL {
        Some("memory")
    } else {
        None
    }
}

/// The population standard deviation of `values`.
fn deviation(values: &[f64]) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "a handful of machines")]
    let count = values.len() as f64;
    let mean = values.iter().sum::<f64>() / count;
    (values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / count)
        .sqrt()
}

/// Readings over time, holding each flag seen in most of the last
/// [`WINDOW`] and letting it go once seen in few, and, for a follower
/// ([`follow`]), the pack's verdict said now and in most of them.
#[derive(Debug, Default)]
pub struct Watch {
    seen: VecDeque<Vec<Flag>>,
    held: BTreeSet<Flag>,
    packs: would::Packs,
}

impl Watch {
    /// Takes `reading` in, answering the flags held now. The pack's
    /// verdict is held only through [`Watch::hold`], so a reading taken
    /// in here alone, as a node's own while it eases itself, says none
    /// held in its pack.
    pub fn take(&mut self, reading: &Reading) -> Vec<Flag> {
        self.seen.push_back(reading.flags.clone());
        while self.seen.len() > WINDOW {
            self.seen.pop_front();
        }
        let mut counts: BTreeMap<&Flag, usize> = BTreeMap::new();
        for flags in &self.seen {
            for flag in flags {
                *counts.entry(flag).or_default() += 1;
            }
        }
        self.held = counts
            .into_iter()
            .filter(|(flag, count)| {
                *count >= HELD_FROM || (self.held.contains(*flag) && *count > CLEARED_AT)
            })
            .map(|(flag, _)| flag.clone())
            .collect();
        self.held.iter().cloned().collect()
    }

    /// Takes `reading` in and writes into it what is held now: its
    /// flags ([`Watch::take`]) and, in its pack where it has one, what
    /// is held of the verdict and what the watch would do by it
    /// ([`would::Packs::hold`]), by the time the reading says it was
    /// read at.
    pub fn hold(&mut self, reading: &mut Reading) {
        reading.held = Some(self.take(reading));
        self.packs.hold(reading.pack.as_deref_mut(), &reading.at);
    }
}

/// The file in the balance folder holding the latest reading whole, for a
/// node to serve as a kind of its own.
pub const NOW_FILE: &str = "now.json";

/// Keeps `reading` whole in `folder`'s [`NOW_FILE`], for a node to serve,
/// as [`crate::kept::latest`] keeps any follower's.
///
/// # Errors
///
/// When it can't be written; nothing is left beside it then.
fn keep_latest(folder: &Path, reading: &Reading) -> io::Result<()> {
    crate::kept::latest(folder, NOW_FILE, reading)
}

/// Takes `reading` in for a follower: writes into it what `watch` holds
/// ([`Watch::hold`]), keeps it as a line of `day` ([`keep`]), then whole
/// as the latest ([`keep_latest`]), answering why the latest wasn't kept
/// where it wasn't, since missing it a minute loses nothing the day's
/// line doesn't keep.
///
/// # Errors
///
/// When the day's file can't be written.
pub fn follow(
    watch: &mut Watch,
    folder: &Path,
    reading: &mut Reading,
    day: jiff::civil::Date,
) -> io::Result<Option<io::Error>> {
    watch.hold(reading);
    keep(folder, reading, day)?;
    Ok(keep_latest(folder, reading).err())
}

/// How long a follower rests after a reading that `took` this long, to
/// read again `every` so long after it began: not at all after one
/// that took as long or longer. Resting the whole of `every` each
/// time, a follower of a node slow to answer read less often than each
/// minute, and ten of its readings no longer fit in the ten minutes a
/// verdict is held over ([`pack::Verdicts::take`]).
#[must_use]
pub fn rest(every: std::time::Duration, took: std::time::Duration) -> std::time::Duration {
    every.saturating_sub(took)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declared::Lively;
    use crate::facts::{self, Sources};
    use crate::room::{Pressure, Room, Takes};
    use serde_json::json;
    use std::fs;

    mod own_word;

    const NOW: &str = "2026-11-15T23:39:00Z";

    fn now() -> jiff::Timestamp {
        NOW.parse().expect("a time")
    }

    /// A ready machine of `cores` and `gib` GiB, with `free` GiB available
    /// and processor pressure `cpu`, measured `age` seconds ago.
    fn machine(name: &str, cores: u32, gib: u64, free: u64, cpu: f64, age: i64) -> Machine {
        let mut machine = facts::measure(name, &Sources::nowhere());
        machine.state = Readiness::Ready;
        machine.cpu.cores = Some(cores);
        machine.memory = Some(gib << 30);
        machine.measured_at = (now() - jiff::SignedDuration::from_secs(age)).to_string();
        machine.room = Some(Room {
            said_at: NOW.to_owned(),
            memory_available: free << 30,
            pressure: Pressure {
                cpu,
                memory: 0.0,
                io: 0.0,
            },
            takes: Takes {
                builds: 1,
                vm_tests: 1,
            },
            over: Some(if cpu >= OVER_CPU_PRESSURE {
                vec![Limit::Cpu]
            } else {
                Vec::new()
            }),
            saturated: None,
            cpu_minute: None,
            memory_full_minute: None,
            io_full_minute: None,
            in_hand: None,
            lent: None,
            store_main_age: None,
            lacks: None,
            lacks_unsaid: None,
        });
        machine
    }

    fn session(id: &str, machine: &str, state: &str) -> Session {
        serde_json::from_value(json!({
            "id": id, "address": id, "machine": machine, "groups": [],
            "state": state, "at": NOW,
        }))
        .expect("a session")
    }

    fn of<'a>(reading: &'a Reading, name: &str) -> &'a Load {
        reading
            .machines
            .iter()
            .find(|one| one.machine == name)
            .expect("the machine")
    }

    #[test]
    fn a_load_says_each_limit_it_is_past_once_and_an_older_one_parses() {
        let past = |over: Option<Vec<Limit>>| {
            let mut one = machine("osprey", 12, 48, 41, 86.0, 40);
            one.room.as_mut().expect("a room").over = over;
            let load = load(&one, &[], now());
            assert_eq!(
                load.over,
                !load.past.is_empty(),
                "over exactly when past a limit"
            );
            load.past
        };
        assert_eq!(
            past(Some(vec![Limit::Memory, Limit::Cpu])),
            [Limit::Memory, Limit::Cpu],
            "the queue's limits, the processor not said twice"
        );
        assert_eq!(
            past(None),
            [Limit::Cpu],
            "a queue too old to say leaves the processor's pressure"
        );
        let calm = load(&machine("kestrel", 16, 64, 21, 4.6, 20), &[], now());
        let line = serde_json::to_value(&calm).expect("a load");
        assert!(line.get("past").is_none(), "none past is left out");
        let mut older =
            serde_json::to_value(load(&machine("osprey", 12, 48, 41, 86.0, 40), &[], now()))
                .expect("a load");
        older.as_object_mut().expect("an object").remove("past");
        let older: Load = serde_json::from_value(older).expect("an older line parses");
        assert!(
            older.over && older.past.is_empty(),
            "kept before it was said"
        );
    }

    #[test]
    fn a_machine_past_the_ceiling_it_is_kept_lively_to_is_over_while_another_has_room() {
        let lively = |name: &str, cpu: f64| {
            let mut one = machine(name, 16, 64, 40, cpu, 20);
            one.declared
                .get_or_insert_with(Default::default)
                .kept_lively = Some(Lively {
                cpu: 30,
                memory_available: None,
                memory_full: None,
                io_full: None,
                io_full_from: Vec::new(),
                misshapen: Vec::new(),
            });
            one
        };
        let realm = [
            machine("kestrel", 16, 64, 40, 4.6, 20),
            lively("tern", 45.0),
            lively("wren", 20.0),
        ];
        let reading = read(&realm, &[], now());
        let tern = of(&reading, "tern");
        assert!(
            tern.over && !tern.room,
            "pressure 45 is past a lively ceiling of 30, though under the queue's line"
        );
        assert!(
            tern.lively
                .as_deref()
                .is_some_and(|why| why.contains("processor pressure 30 at most")),
            "it says the ceiling it is past: {:?}",
            tern.lively
        );
        assert!(tern.past.is_empty(), "its queue names no limit it is past");
        assert!(
            reading.flags.contains(&Flag::HotWhileCool {
                hot: "tern".to_owned(),
                cool: "kestrel".to_owned(),
            }),
            "so it is over while another has room: {:?}",
            reading.flags
        );
        let wren = of(&reading, "wren");
        assert!(
            !wren.over && wren.lively.is_none(),
            "pressure 20 is within its ceiling"
        );
    }

    // KP0L6A's third condition for the packer's loop switching on at
    // home (2026-12-07): the balance says which machine new work is
    // kept off and why. The row says it of a taint by the cordon's
    // key that only prefers not, here one each machine says of
    // itself, and of no other.
    #[test]
    fn only_a_taint_by_the_cordons_key_that_prefers_not_is_said_as_a_cordon() {
        use crate::declared::{Effect, Taint};
        let tainted = |name: &str, key: &str, effect: Effect| {
            let mut one = machine(name, 16, 64, 40, 4.6, 20);
            one.declared.get_or_insert_with(Default::default).taints = vec![Taint {
                key: key.to_owned(),
                effect,
                why: format!("it would rather not, by {key}"),
            }];
            one
        };
        let realm = [
            machine("kestrel", 16, 64, 40, 4.6, 20),
            tainted("osprey", "fleets", Effect::PreferNot),
            tainted("tern", placement::CORDONED, Effect::PreferNot),
            // Said as `never` the key refuses as any taint does, which
            // is the machine's own word and no cordon.
            tainted("wren", placement::CORDONED, Effect::Never),
        ];
        let said = serde_json::to_value(read(&realm, &[], now())).expect("a reading");
        let row = |name: &str| {
            let rows = said["machines"].as_array().expect("its rows");
            let named = |row: &&serde_json::Value| row["machine"] == name;
            rows.iter()
                .find(named)
                .expect("the machine")
                .get("cordoned")
        };
        assert_eq!(
            row("tern"),
            Some(&json!("it would rather not, by cordoned")),
            "the machine cordoned says why, as the taint does"
        );
        for other in ["kestrel", "osprey", "wren"] {
            assert_eq!(row(other), None, "{other} says nothing of a cordon");
        }
    }

    // Council 000119: the row can't tell a node's cordon from a
    // machine's own word by the cordon's key, and placement orders
    // both alike, so both are said and the why tells them apart. With
    // other taints beside it, or two by the key, the first by the key
    // that prefers not is the one said.
    #[test]
    fn a_machine_that_prefers_not_by_the_cordons_key_in_its_own_word_is_said_too() {
        use crate::declared::{Effect, Taint};
        let taint = |key: &str, effect: Effect, why: &str| Taint {
            key: key.to_owned(),
            effect,
            why: why.to_owned(),
        };
        let mut own = machine("tern", 16, 64, 40, 4.6, 20);
        own.declared.get_or_insert_with(Default::default).taints = vec![
            taint("fleets", Effect::PreferNot, "no fleets here"),
            taint(
                placement::CORDONED,
                Effect::PreferNot,
                "its person is at it",
            ),
            taint(placement::CORDONED, Effect::PreferNot, "a second word"),
        ];
        let reading = read(&[own], &[], now());
        assert_eq!(
            of(&reading, "tern").cordoned.as_deref(),
            Some("its person is at it"),
            "the first by the key that prefers not, among its other taints"
        );
    }

    // Council 000119: the why is a machine's own free text where it
    // says the taint of itself, so the row keeps a bounded part of it.
    #[test]
    fn a_cordons_why_is_kept_at_a_hundred_and_twenty_characters_and_a_mark_at_most() {
        use crate::declared::{Effect, Taint};
        let kept = |why: String| {
            let mut one = machine("tern", 16, 64, 40, 4.6, 20);
            one.declared.get_or_insert_with(Default::default).taints = vec![Taint {
                key: placement::CORDONED.to_owned(),
                effect: Effect::PreferNot,
                why,
            }];
            let reading = read(&[one], &[], now());
            of(&reading, "tern").cordoned.clone()
        };
        // Counted in characters, so none is cut through.
        let most = "\u{e9}".repeat(120);
        assert_eq!(
            kept("\u{e9}".repeat(121)),
            Some(format!("{most}\u{2026}")),
            "one past is cut, and says so"
        );
        assert_eq!(kept(most.clone()), Some(most), "one at the bound is whole");
        // Council 000120: cleaned before it is counted, so what draws
        // nothing spends none of the bound, and a cut ends in no space.
        let unseen = format!("{}its person is at it", "\u{fdd0}".repeat(200));
        assert_eq!(kept(unseen), Some("its person is at it".to_owned()));
        let long = format!("{} {}", "a".repeat(119), "b".repeat(10));
        assert_eq!(
            kept(long),
            Some(format!("{}\u{2026}", "a".repeat(119))),
            "a cut that falls after a space ends before it"
        );
        // One already kept comes back as it is, so a row is cut once.
        let once = kept("x".repeat(500)).expect("a why");
        assert_eq!(kept(once.clone()), Some(once));
        // Council 000121: so does one whose cut was ended short of the
        // bound, and a cut ends in no joiner left joining nothing.
        let long = format!("{} {}", "a".repeat(119), "b".repeat(10));
        let ended = kept(long).expect("a why");
        assert_eq!(kept(ended.clone()), Some(ended));
        let joined = format!("{}\u{200d}{}", "\u{e9}".repeat(119), "\u{e9}".repeat(10));
        let unjoined = format!("{}\u{2026}", "\u{e9}".repeat(119));
        assert_eq!(kept(joined), Some(unjoined.clone()), "a joiner at the cut");
        assert_eq!(kept(unjoined.clone()), Some(unjoined));
        // Council 000121: a cut that leaves nothing says nothing, the
        // mark alone being no why, and only the why's first part is
        // cleaned, so a long one costs a reading no more than a short.
        assert_eq!(kept("\u{17d2}".repeat(121)), Some(String::new()));
        let buried = format!("{}its person is at it", "\u{fdd0}".repeat(5000));
        assert_eq!(kept(buried), Some(String::new()));
    }

    // Our council on what a room lacks (2026-12-07): a room that says
    // a session there would lack a thing refuses sessions and takes
    // runs, and its row said neither: the why was cut before it said
    // no run is kept off, and nothing told a reader of the row that
    // runs still go there.
    #[test]
    fn a_worker_machine_that_lacks_a_thing_keeps_its_why_whole_and_says_it_takes_runs() {
        use crate::declared::{Effect, Taint};
        let lacking = |names: &[&str]| {
            let mut own = machine("tern", 16, 64, 40, 4.6, 20);
            own.room.as_mut().expect("a room").lacks =
                Some(names.iter().map(|&name| name.to_owned()).collect());
            own
        };
        let row = |own: Machine| {
            serde_json::to_value(of(&read(&[own], &[], now()), "tern")).expect("a row")
        };
        let said = row(lacking(&["atoll"]));
        assert_eq!(
            (&said["refuses"], &said["refuses_by"], &said["takes_runs"]),
            (
                &json!(
                    "its own record says a session there would lack atoll (key lacks-atoll); \
                     no run is kept off"
                ),
                &json!("lacks-atoll"),
                &json!(true)
            ),
            "the why is kept whole, and the row says runs still go there"
        );
        let longest: Vec<String> = (0..8).map(|at| format!("{at}{}", "x".repeat(23))).collect();
        let longest: Vec<&str> = longest.iter().map(String::as_str).collect();
        let said = row(lacking(&longest));
        assert!(
            said["refuses"]
                .as_str()
                .is_some_and(|why| why.ends_with("no run is kept off")),
            "eight names of twenty-four letters are kept whole too: {said}"
        );
        // One that refuses for another reason too takes no run.
        let taint = |key: &str| Taint {
            key: key.to_owned(),
            effect: Effect::Never,
            why: "its keeper keeps work off it".to_owned(),
        };
        let mut held = lacking(&["atoll"]);
        held.declared.get_or_insert_with(Default::default).taints = vec![taint("key-held")];
        let said = row(held);
        assert_eq!(
            (&said["refuses_by"], said.get("takes_runs")),
            (&json!("key-held"), None),
            "a refusal of another source keeps runs off, so the row says none go there"
        );
        // Nor one that declares a room's key itself, which is no
        // room's word: what is set aside for a run is by its source.
        let mut declares = machine("tern", 16, 64, 40, 4.6, 20);
        declares
            .declared
            .get_or_insert_with(Default::default)
            .taints = vec![taint("lacks-atoll")];
        let said = row(declares);
        assert_eq!(
            (&said["refuses_by"], said.get("takes_runs")),
            (&json!("lacks-atoll"), None),
            "a taint declared under a room's key keeps runs off as any does"
        );
        assert!(
            row(machine("tern", 16, 64, 40, 4.6, 20))
                .get("takes_runs")
                .is_none(),
            "and a machine that refuses nothing says none of it"
        );
    }

    // What a row says of runs is what one read back says: a row kept
    // and read again, as a replay reads a ledger's, loses neither that
    // runs go there still nor that none was said to.
    #[test]
    fn a_row_read_back_says_of_runs_what_it_said() {
        let mut own = machine("tern", 16, 64, 40, 4.6, 20);
        own.room.as_mut().expect("a room").lacks = Some(vec!["atoll".to_owned()]);
        let reading = read(&[own, machine("gull", 16, 64, 40, 4.6, 20)], &[], now());
        let kept = serde_json::to_string(&reading).expect("a reading kept");
        let back: Reading = serde_json::from_str(&kept).expect("a reading read back");
        assert_eq!(back, reading, "the reading read back is the reading kept");
        let said = |name: &str| serde_json::to_value(of(&back, name)).expect("a row");
        assert_eq!(
            (
                said("tern").get("takes_runs"),
                said("gull").get("takes_runs")
            ),
            (Some(&json!(true)), None),
            "runs still go to the room that lacks a thing, and the other says none of it"
        );
        // A row kept before any said it reads as one that says none.
        let mut older = serde_json::to_value(of(&back, "tern")).expect("a row");
        older
            .as_object_mut()
            .expect("a row's parts")
            .remove("takes_runs");
        let older: Load = serde_json::from_value(older).expect("an older row read");
        assert_eq!(
            serde_json::to_value(&older)
                .expect("a row")
                .get("takes_runs"),
            None,
            "a row with no word of runs says none when it is said again"
        );
    }

    // Council 000120: a machine that refuses by the cordon's key takes
    // no new work at all, whatever else it says by the key, so saying
    // it merely kept off while another fits would understate it.
    #[test]
    fn a_machine_that_refuses_by_the_cordons_key_isnt_said_as_kept_off() {
        use crate::declared::{Effect, Taint};
        let taint = |effect: Effect, why: &str| Taint {
            key: placement::CORDONED.to_owned(),
            effect,
            why: why.to_owned(),
        };
        for taints in [
            vec![
                taint(Effect::PreferNot, "its person is at it"),
                taint(Effect::Never, "never by the key"),
            ],
            vec![
                taint(Effect::Never, "never by the key"),
                taint(Effect::PreferNot, "its person is at it"),
            ],
        ] {
            let mut own = machine("tern", 16, 64, 40, 4.6, 20);
            own.declared.get_or_insert_with(Default::default).taints = taints;
            let reading = read(&[own], &[], now());
            assert_eq!(of(&reading, "tern").cordoned, None);
            assert_eq!(refuses(&reading), "never by the key");
        }
    }

    // Council 000124: a machine kept off by the cordon's key that
    // also refuses by another says the refusal alone, by its key: it
    // takes no new work, so saying it kept off while another fits
    // would understate it. The case that held `cordoned` beside
    // another key's refusal was taken away and none said the new way.
    #[test]
    fn a_cordoned_machine_that_refuses_by_another_key_says_the_refusal_alone() {
        use crate::declared::{Effect, Taint};
        let taint = |key: &str, effect: Effect, why: &str| Taint {
            key: key.to_owned(),
            effect,
            why: why.to_owned(),
        };
        let mut own = machine("tern", 16, 64, 40, 4.6, 20);
        own.declared.get_or_insert_with(Default::default).taints = vec![
            taint(
                placement::CORDONED,
                Effect::PreferNot,
                "its person is at it",
            ),
            taint("key-held", Effect::Never, "it holds a key"),
        ];
        let reading = read(&[own], &[], now());
        let tern = of(&reading, "tern");
        assert_eq!(tern.cordoned, None);
        assert_eq!(
            (tern.refuses.as_deref(), tern.refuses_by.as_deref()),
            (Some("it holds a key"), Some("key-held"))
        );
    }

    /// What the row of tern in `reading` says of why it refuses, as a
    /// line kept of it holds it: null where it says none.
    fn refuses(reading: &Reading) -> serde_json::Value {
        let row = serde_json::to_value(of(reading, "tern")).expect("a row");
        row.get("refuses").cloned().unwrap_or_default()
    }

    // Council 000121: with the row silent, the sentences said new work
    // leans to the one machine that takes none of it, so the row says
    // that it refuses, and why, by whatever key it does.
    #[test]
    fn a_machine_that_refuses_by_any_key_keeps_its_why_as_a_cordons_is() {
        use crate::declared::{Effect, Taint};
        let row = |key: &str, effect: Effect| {
            let mut own = machine("tern", 16, 64, 40, 4.6, 20);
            own.declared.get_or_insert_with(Default::default).taints = vec![Taint {
                key: key.to_owned(),
                effect,
                why: format!("{}\u{1b}[31m{}", "x".repeat(100), "y".repeat(100)),
            }];
            refuses(&read(&[own], &[], now()))
        };
        // Cleaned, the escape is a space, which spends one of the bound.
        let kept = format!("{} [31m{}\u{2026}", "x".repeat(100), "y".repeat(15));
        assert_eq!(
            row(placement::CORDONED, Effect::Never),
            kept,
            "kept as a cordon's why is"
        );
        assert!(row(placement::CORDONED, Effect::PreferNot).is_null());
        assert_eq!(
            row("fleets", Effect::Never),
            kept,
            "and so is a refusal by any other key"
        );
    }

    // WCJQSG's look at home (2026-12-07): balance named machines
    // that refuse as places for new work. Placement refuses by a
    // `never` of any key the work doesn't tolerate, so balance reads
    // every one. Its room is a fact of its load still, so the flag
    // names it for what reads the flags, a carry among them, which
    // quotes its refusal; what a person is shown leaves it out.
    #[test]
    fn a_machine_that_refuses_by_any_key_says_which_and_keeps_its_flag() {
        use crate::declared::{Effect, Taint};
        let taint = |key: &str, effect: Effect, why: &str| Taint {
            key: key.to_owned(),
            effect,
            why: why.to_owned(),
        };
        let tainted = |taints: Vec<Taint>| {
            let mut one = machine("tern", 16, 64, 40, 4.6, 20);
            one.declared.get_or_insert_with(Default::default).taints = taints;
            one
        };
        // What tern's row says of its refusal and by which key, and
        // the machines said to have room beside one that is over.
        let row = |tern: Machine| {
            let hot = machine("kestrel", 12, 48, 41, 86.0, 20);
            let cool = machine("osprey", 16, 64, 40, 4.6, 20);
            let reading = read(&[hot, tern, cool], &[], now());
            let cools: Vec<String> = reading
                .flags
                .iter()
                .filter_map(|flag| match flag {
                    Flag::HotWhileCool { cool, .. } => Some(cool.clone()),
                    _ => None,
                })
                .collect();
            let tern = of(&reading, "tern");
            assert!(tern.room, "its room is its own to say");
            let row = serde_json::to_value(tern).expect("a row");
            let said = |field: &str| row.get(field).cloned().unwrap_or_default();
            (said("refuses"), said("refuses_by"), cools)
        };
        // One that says none is a cool one beside the other.
        let (refuses, by, cools) = row(tainted(vec![]));
        assert!(refuses.is_null() && by.is_null(), "{refuses} {by}");
        assert_eq!(cools, ["tern", "osprey"]);
        // Its first refusal is the one said, whatever it would rather
        // not, and it is flagged as it was.
        let (refuses, by, cools) = row(tainted(vec![
            taint("fleets", Effect::PreferNot, "it would rather not"),
            taint("key-held", Effect::Never, "a key is on its disk"),
            taint("stepping", Effect::Never, "not yet keyed"),
        ]));
        assert_eq!(refuses, "a key is on its disk");
        assert_eq!(by, "key-held");
        assert_eq!(cools, ["tern", "osprey"]);
        // The cordon's key goes before any other, as it was said.
        let (refuses, by, _) = row(tainted(vec![
            taint("key-held", Effect::Never, "it holds a key"),
            taint(placement::CORDONED, Effect::Never, "being emptied"),
        ]));
        assert_eq!(refuses, "being emptied");
        assert_eq!(by, placement::CORDONED);
        // A refusal its conditions set is one too.
        let mut full = tainted(vec![]);
        full.disk_band = Some(crate::disk::Band::CriticallyFull);
        let (_, by, cools) = row(full);
        assert_eq!(by, placement::DISK_FULL);
        assert_eq!(cools, ["tern", "osprey"]);
        // A key is a machine's own word, so it is kept as a why is.
        let odd = format!("a\u{1b}b{}", "k".repeat(200));
        let (_, by, _) = row(tainted(vec![taint(&odd, Effect::Never, "")]));
        assert_eq!(by, format!("a b{}\u{2026}", "k".repeat(117)));
        // A row kept before the key was said parses, its key unsaid.
        let held = tainted(vec![taint("key-held", Effect::Never, "it holds a key")]);
        let mut older =
            serde_json::to_value(of(&read(&[held], &[], now()), "tern")).expect("a row");
        older
            .as_object_mut()
            .expect("an object")
            .remove("refuses_by");
        let older: Load = serde_json::from_value(older).expect("an older row parses");
        assert_eq!(older.refuses.as_deref(), Some("it holds a key"));
    }

    #[test]
    fn a_load_is_over_exactly_when_past_a_limit_or_its_lively_ceiling() {
        let lively = |mut one: Machine| {
            one.declared
                .get_or_insert_with(Default::default)
                .kept_lively = Some(Lively {
                cpu: 30,
                memory_available: None,
                memory_full: None,
                io_full: None,
                io_full_from: Vec::new(),
                misshapen: Vec::new(),
            });
            one
        };
        // What each is past, a limit of its queue's and its ceiling, and
        // whether it is over for it. One past both is over by its queue,
        // its ceiling said beside it.
        let loads = [
            (machine("osprey", 12, 48, 41, 86.0, 40), (true, false), true),
            (
                lively(machine("tern", 16, 64, 40, 45.0, 20)),
                (false, true),
                true,
            ),
            (
                lively(machine("skiff", 12, 48, 41, 86.0, 40)),
                (true, true),
                true,
            ),
            (
                machine("kestrel", 16, 64, 40, 4.6, 20),
                (false, false),
                false,
            ),
        ];
        for (one, past, over) in loads {
            let load = load(&one, &[], now());
            assert_eq!(
                (!load.past.is_empty(), load.lively.is_some()),
                past,
                "{} is past what it is: {load:?}",
                load.machine
            );
            assert_eq!(
                load.over, over,
                "{} is over exactly when past a limit or its ceiling",
                load.machine
            );
        }
    }

    #[test]
    fn a_machine_over_while_another_has_room_is_flagged() {
        // As on 15 November at 18:39: one machine stalled on its
        // processors, the other with every core to spare.
        let realm = [
            machine("kestrel", 16, 64, 21, 4.6, 20),
            machine("osprey", 12, 48, 41, 86.0, 40),
        ];
        let reading = read(&realm, &[], now());
        assert!(of(&reading, "osprey").over, "processor pressure 86 is over");
        assert!(
            of(&reading, "kestrel").room,
            "pressure 4.6 and a third free is room"
        );
        assert_eq!(
            reading.flags,
            [
                Flag::HotWhileCool {
                    hot: "osprey".to_owned(),
                    cool: "kestrel".to_owned(),
                },
                Flag::Stranded {
                    machine: "osprey".to_owned(),
                    spent: "processor".to_owned(),
                },
            ],
            "over while another has room, and stalled with its memory free"
        );
        assert_eq!(
            reading.measures, MEASURES,
            "a reading names its definitions"
        );
    }

    #[test]
    fn load_is_the_dominant_share_and_imbalance_its_spread() {
        let realm = [
            machine("kestrel", 16, 64, 16, 10.0, 0),
            machine("osprey", 12, 48, 36, 50.0, 0),
        ];
        let reading = read(&realm, &[], now());
        let kestrel = of(&reading, "kestrel");
        let osprey = of(&reading, "osprey");
        assert_eq!(kestrel.memory, Some(0.75), "48 of 64 GiB in use");
        assert_eq!(
            kestrel.load,
            Some(0.75),
            "memory dominates a light processor"
        );
        assert_eq!(
            osprey.load,
            Some(0.5),
            "pressure 50 dominates a quarter of memory"
        );
        assert_eq!(
            reading.imbalance,
            Some(0.125),
            "half the gap between 0.75 and 0.5"
        );
        assert!(
            !reading.flags.contains(&Flag::Imbalanced),
            "0.125 is within the line"
        );
        let wide = [
            machine("kestrel", 16, 64, 60, 0.0, 0),
            machine("osprey", 12, 48, 40, 90.0, 0),
        ];
        assert!(
            read(&wide, &[], now()).flags.contains(&Flag::Imbalanced),
            "0.9 against 0.06 is out of balance"
        );
    }

    #[test]
    fn cores_busy_but_not_waited_on_are_a_load() {
        // Pressure stays near zero until every core is busy, so a
        // machine nine tenths busy read as idle under balance/1.
        let mut kestrel = machine("kestrel", 16, 64, 60, 2.0, 0);
        kestrel.cpu.busy = Some(0.9);
        let mut skiff = machine("skiff", 12, 48, 44, 40.0, 0);
        skiff.cpu.busy = Some(0.1);
        let reading = read(&[kestrel, skiff], &[], now());
        let kestrel = of(&reading, "kestrel");
        assert_eq!(kestrel.processor, Some(0.9), "its cores' use");
        assert_eq!(kestrel.load, Some(0.9), "the processor dominates");
        assert!(!kestrel.room, "nine tenths busy has no room");
        assert_eq!(
            of(&reading, "skiff").processor,
            Some(0.4),
            "pressure past its use still counts"
        );
        let unsaid = machine("kestrel", 16, 64, 60, 30.0, 0);
        assert_eq!(
            of(&read(&[unsaid], &[], now()), "kestrel").processor,
            Some(0.3),
            "a node not saying its use counts by pressure"
        );
    }

    #[test]
    fn sessions_count_by_machine_and_by_core() {
        let realm = [machine("kestrel", 16, 64, 40, 0.0, 0)];
        let sessions = [
            session("a", "kestrel", "busy"),
            session("b", "kestrel", "busy"),
            session("c", "kestrel", "idle"),
            session("d", "kestrel", "ended"),
            session("e", "osprey", "busy"),
        ];
        let kestrel = read(&realm, &sessions, now()).machines.remove(0);
        assert_eq!(
            (kestrel.busy, kestrel.idle),
            (2, 1),
            "ended and elsewhere don't count"
        );
        assert_eq!(
            kestrel.busy_per_core,
            Some(0.125),
            "two busy on sixteen cores"
        );
    }

    #[test]
    fn stranded_and_stale_machines_are_flagged() {
        let realm = [
            machine("kestrel", 16, 64, 50, 80.0, 0),
            machine("osprey", 12, 48, 30, 0.0, 400),
        ];
        let flags = read(&realm, &[], now()).flags;
        assert!(
            flags.contains(&Flag::Stranded {
                machine: "kestrel".to_owned(),
                spent: "processor".to_owned(),
            }),
            "every core stalled with most memory free: {flags:?}"
        );
        assert!(
            flags.contains(&Flag::Stale {
                machine: "osprey".to_owned(),
            }),
            "facts four minutes old: {flags:?}"
        );
    }

    #[test]
    fn a_machine_out_of_reach_neither_has_room_nor_counts() {
        let mut gone = machine("osprey", 12, 48, 40, 0.0, 30);
        gone.state = Readiness::Unreachable;
        let realm = [machine("kestrel", 16, 64, 10, 90.0, 0), gone];
        let reading = read(&realm, &[], now());
        assert!(
            reading
                .flags
                .iter()
                .all(|flag| !matches!(flag, Flag::HotWhileCool { .. })),
            "no room out of reach"
        );
        assert_eq!(reading.imbalance, None, "one machine has no spread");
    }

    // A machine its way in says is stopped says so in its row, so it
    // is told from one out of reach; one that holds the node off for a
    // while runs still, so it reads as out of reach, as the machines
    // that cost money count it.
    #[test]
    fn a_machine_its_way_in_says_is_stopped_says_so_in_its_row() {
        use crate::facts::Stopped;
        let standing = |state: Readiness, by: Option<&str>| {
            let mut one = machine("osprey", 12, 48, 40, 0.0, 30);
            one.state = state;
            one.stopped = by.map(|by| Stopped {
                since: 1,
                said: 2,
                by: by.to_owned(),
            });
            let reading = read(&[machine("kestrel", 16, 64, 40, 4.0, 0), one], &[], now());
            let osprey = of(&reading, "osprey");
            assert_eq!(osprey.ready, state == Readiness::Ready, "{state:?}");
            let row = serde_json::to_value(osprey).expect("a row");
            row.get("stopped").cloned().unwrap_or_default()
        };
        assert_eq!(
            standing(Readiness::Stopped, Some("TERMINATED")),
            "TERMINATED"
        );
        assert_eq!(standing(Readiness::Stopped, None), "");
        // Its provider's words are kept as a why is: cleaned and cut.
        let long = format!("TERMI\u{1b}[31mNATED {}", "x".repeat(MOST_WHY_CHARS));
        let kept = standing(Readiness::Stopped, Some(&long));
        let kept = kept.as_str().expect("words");
        assert!(
            kept.starts_with("TERMI [31mNATED x") && kept.ends_with('\u{2026}'),
            "{kept}"
        );
        assert_eq!(kept.chars().count(), MOST_WHY_CHARS + 1);
        let holding = format!(
            "osprey holds kestrel off {}",
            crate::link::membership::HOLD_OFF
        );
        for (state, by) in [
            (Readiness::Stopped, Some(holding.as_str())),
            (Readiness::Unreachable, None),
            (Readiness::Unreachable, Some("TERMINATED")),
            (Readiness::Ready, None),
        ] {
            assert!(standing(state, by).is_null(), "{state:?} {by:?}");
        }
        // A row kept before it was said reads as not stopped.
        let mut older = serde_json::to_value(Load::default()).expect("a row");
        assert!(older.get("stopped").is_none(), "{older}");
        older["machine"] = "osprey".into();
        let older: Load = serde_json::from_value(older).expect("an older row");
        assert_eq!((older.machine.as_str(), &older.stopped), ("osprey", &None));
    }

    // The row's word and the head's count are one rule written twice,
    // in a row's load and in what the machines that cost money carry:
    // read of the same machines, the two agree.
    #[test]
    fn the_rows_that_stand_stopped_are_those_the_head_counts_stopped() {
        use crate::facts::Stopped;
        let paid = |name: &str, state: Readiness, by: Option<&str>| {
            let mut one = machine(name, 12, 48, 40, 0.0, 30);
            let declared = one.declared.get_or_insert_with(Default::default);
            declared.costs_money = true;
            one.state = state;
            one.stopped = by.map(|by| Stopped {
                since: 1,
                said: 2,
                by: by.to_owned(),
            });
            one
        };
        let holding = format!(
            "skiff holds kestrel off {}",
            crate::link::membership::HOLD_OFF
        );
        let realm = [
            paid("kestrel", Readiness::Ready, None),
            paid("osprey", Readiness::Stopped, Some("TERMINATED")),
            paid("skiff", Readiness::Stopped, Some(&holding)),
            paid("tern", Readiness::Stopped, None),
            paid("wren", Readiness::Unreachable, None),
        ];
        let reading = read(&realm, &[], now());
        let mut stopped: Vec<&str> = (reading.machines.iter())
            .filter(|one| one.stopped.is_some())
            .map(|one| one.machine.as_str())
            .collect();
        stopped.sort_unstable();
        assert_eq!(stopped, ["osprey", "tern"]);
        let head = reading.paid.as_ref().expect("machines that cost money");
        assert_eq!(head.stopped, stopped.len(), "{head:?}");
    }

    #[test]
    fn a_watch_holds_a_flag_seen_mostly_and_lets_it_go_once_rare() {
        let hot = [
            machine("kestrel", 16, 64, 40, 0.0, 0),
            machine("osprey", 12, 48, 40, 90.0, 0),
        ];
        let calm = [
            machine("kestrel", 16, 64, 40, 0.0, 0),
            machine("osprey", 12, 48, 40, 10.0, 0),
        ];
        let flag = Flag::HotWhileCool {
            hot: "osprey".to_owned(),
            cool: "kestrel".to_owned(),
        };
        let mut watch = Watch::default();
        let mut held = Vec::new();
        for _ in 0..HELD_FROM - 1 {
            held = watch.take(&read(&hot, &[], now()));
        }
        assert!(held.is_empty(), "not yet seen in most readings");
        held = watch.take(&read(&hot, &[], now()));
        assert!(held.contains(&flag), "held once seen in {HELD_FROM}");
        for _ in 0..WINDOW - CLEARED_AT - 1 {
            held = watch.take(&read(&calm, &[], now()));
        }
        assert!(
            held.contains(&flag),
            "still held while seen in more than {CLEARED_AT}"
        );
        held = watch.take(&read(&calm, &[], now()));
        assert!(held.is_empty(), "let go once seen in only {CLEARED_AT}");
    }

    #[test]
    fn each_reading_is_a_line_of_its_day_and_the_latest_whole() {
        let folder = tempfile::tempdir().expect("a folder");
        let day: jiff::civil::Date = "2026-11-16".parse().expect("a day");
        let first = read(&[machine("kestrel", 16, 64, 40, 0.0, 0)], &[], now());
        let mut second = read(&[machine("osprey", 12, 48, 40, 90.0, 0)], &[], now());
        second.held = Some(vec![Flag::Imbalanced]);
        for reading in [&first, &second] {
            keep(folder.path(), reading, day).expect("a line is kept");
            keep_latest(folder.path(), reading).expect("the latest is kept");
        }
        let lines =
            fs::read_to_string(folder.path().join("2026-11-16.jsonl")).expect("the day's file");
        let kept: Vec<Reading> = lines
            .lines()
            .map(|line| serde_json::from_str(line).expect("a reading a line"))
            .collect();
        assert_eq!(
            kept,
            [first, second.clone()],
            "each reading a line, in order"
        );
        let latest: Reading =
            serde_json::from_slice(&fs::read(folder.path().join(NOW_FILE)).expect("the latest"))
                .expect("the latest is a reading");
        assert_eq!(latest, second, "the latest is the last kept, whole");
        let mut names: Vec<String> = fs::read_dir(folder.path())
            .expect("the folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        assert_eq!(
            names,
            ["2026-11-16.jsonl", NOW_FILE],
            "nothing half-written left"
        );
    }

    // A watch holds the pack's verdict over ten minutes, so a follower
    // whose reading took seconds read each minute and those seconds:
    // ten readings no longer fit in ten minutes, and on a node slow
    // to answer, when one more is likeliest, none was ever held.
    #[test]
    fn a_follower_reads_again_a_minute_after_it_began() {
        use std::time::Duration;
        let (minute, seconds) = (Duration::from_secs(60), Duration::from_secs);
        assert_eq!(
            (rest(minute, seconds(7)), rest(minute, Duration::ZERO)),
            (seconds(53), minute),
            "it rests the minute less what the reading took"
        );
        assert_eq!(
            (rest(minute, minute), rest(minute, seconds(75))),
            (Duration::ZERO, Duration::ZERO),
            "and not at all after one that took the minute or longer"
        );
    }

    #[test]
    fn a_link_where_the_latest_is_staged_is_never_written_through() {
        let folder = tempfile::tempdir().expect("a folder");
        let elsewhere = folder.path().join("elsewhere");
        fs::write(&elsewhere, "untouched").expect("a file elsewhere");
        let staged = folder
            .path()
            .join(format!("{NOW_FILE}.{}.new", std::process::id()));
        std::os::unix::fs::symlink(&elsewhere, &staged).expect("a link");
        let reading = read(&[machine("kestrel", 16, 64, 40, 0.0, 0)], &[], now());
        keep_latest(folder.path(), &reading).expect_err("refused");
        assert_eq!(
            fs::read_to_string(&elsewhere).expect("the file elsewhere"),
            "untouched"
        );
        assert!(!folder.path().join(NOW_FILE).exists(), "nothing renamed");
    }

    /// What the row of `name` in `reading` says it would move, as a
    /// line kept of it holds it: null where it says nothing of one.
    fn would_move(reading: &Reading, name: &str) -> serde_json::Value {
        let row = serde_json::to_value(of(reading, name)).expect("a row");
        row.get("would_move").cloned().unwrap_or_default()
    }

    /// A session of `machine` waiting since `since`, a time of the
    /// reading's day, or saying no time where that is empty.
    fn waiting(id: &str, machine: &str, since: &str) -> Session {
        let mut one = session(id, machine, "idle");
        if !since.is_empty() {
            one.since = Some(format!("2026-11-15T{since}:00Z"));
        }
        one
    }

    /// Osprey, over, beside kestrel, which has room.
    fn osprey_over() -> [Machine; 2] {
        [
            machine("osprey", 12, 48, 41, 86.0, 40),
            machine("kestrel", 16, 64, 40, 4.6, 20),
        ]
    }

    // Joel, 8 December 2026: "do we not have cloud rebalancing working
    // yet?" A reading said which machine was over and which had room,
    // and named nothing that would go from the one to the other.
    #[test]
    fn a_machine_over_says_the_idle_session_it_would_move_and_where() {
        let sessions = [
            session("A", "osprey", "busy"),
            waiting("B", "osprey", "23:10"),
            waiting("C", "osprey", "22:50"),
            waiting("D", "kestrel", "20:00"),
        ];
        let reading = read(&osprey_over(), &sessions, now());
        assert_eq!(
            would_move(&reading, "osprey"),
            json!({"session": "C", "to": "kestrel"}),
            "its session longest idle, to the machine with room"
        );
        assert_eq!(
            would_move(&reading, "kestrel"),
            serde_json::Value::Null,
            "one that isn't over says nothing of it"
        );
        let kept = serde_json::to_string(&reading).expect("a line");
        let again: Reading = serde_json::from_str(&kept).expect("it reads back");
        assert_eq!(again, reading, "and a line kept of it reads back as it was");
    }

    // A presence may say who leads its session. What a reading says
    // it would move reads no such word: the session idle longest
    // goes, whoever says it leads them.
    #[test]
    fn the_session_it_would_move_is_idle_longest_whoever_says_it_leads_them() {
        let waits = [
            waiting("B", "osprey", "23:10"),
            waiting("C", "osprey", "22:50"),
        ];
        let mut lane = session("L", "kestrel", "busy");
        lane.orchestrated_by = Some("c".to_owned());
        let sessions = [waits.as_slice(), std::slice::from_ref(&lane)].concat();
        assert_eq!(
            would_move(&read(&osprey_over(), &sessions, now()), "osprey"),
            json!({"session": "C", "to": "kestrel"}),
            "C waited longest, and a lane's word that C leads it keeps it nowhere"
        );
    }

    #[test]
    fn the_session_it_would_move_is_idle_and_leads_no_other() {
        let moved =
            |sessions: &[Session]| would_move(&read(&osprey_over(), sessions, now()), "osprey");
        let waits = [
            waiting("B", "osprey", "23:10"),
            waiting("C", "osprey", "22:50"),
        ];
        let mut lane = session("L", "kestrel", "busy");
        lane.orchestrated_by = Some("c".to_owned());
        let led = |lane: &Session| [waits.as_slice(), std::slice::from_ref(lane)].concat();
        assert_eq!(
            moved(&led(&lane)),
            json!({"session": "B", "to": "kestrel"}),
            "C leads a lane that runs, so it stays"
        );
        lane.state = State::Ended;
        assert_eq!(
            moved(&led(&lane)),
            json!({"session": "C", "to": "kestrel"}),
            "a lane that has ended is led by nobody"
        );
        let mut own = waiting("C", "osprey", "22:50");
        own.orchestrated_by = Some("C".to_owned());
        assert_eq!(
            moved(&[waiting("B", "osprey", "23:10"), own]),
            json!({"session": "C", "to": "kestrel"}),
            "and one naming itself leads nobody"
        );
        assert_eq!(
            moved(&[waiting("B", "osprey", ""), waiting("C", "osprey", "23:30")]),
            json!({"session": "C", "to": "kestrel"}),
            "one that says no time waits behind one that says its own"
        );
        assert_eq!(
            moved(&[waiting("C", "osprey", ""), waiting("B", "osprey", "")]),
            json!({"session": "B", "to": "kestrel"}),
            "and those that say none go by address"
        );
        assert_eq!(
            moved(&[
                session("A", "osprey", "busy"),
                session("E", "osprey", "ended"),
                waiting("D", "kestrel", "20:00"),
            ]),
            json!({"to": "kestrel"}),
            "none in a turn, none ended and none of another machine"
        );
    }

    #[test]
    fn the_session_it_would_move_is_idle_longest() {
        let moved =
            |sessions: &[Session]| would_move(&read(&osprey_over(), sessions, now()), "osprey");
        assert_eq!(
            moved(&[waiting("B", "osprey", ""), waiting("C", "osprey", "23:30")]),
            json!({"session": "C", "to": "kestrel"}),
            "one that says no time waits behind one that says its own"
        );
        assert_eq!(
            moved(&[waiting("C", "osprey", ""), waiting("B", "osprey", "")]),
            json!({"session": "B", "to": "kestrel"}),
            "and those that say none go by address"
        );
        assert_eq!(
            moved(&[
                session("A", "osprey", "busy"),
                session("E", "osprey", "ended"),
                waiting("D", "kestrel", "20:00"),
            ]),
            json!({"to": "kestrel"}),
            "none in a turn, none ended and none of another machine"
        );
    }

    #[test]
    fn it_would_move_only_to_a_machine_with_room_that_takes_any_work() {
        use crate::declared::{Effect, Taint};
        let tainted = |name: &str, effect: Effect| {
            let mut one = machine(name, 16, 64, 40, 4.6, 20);
            one.declared.get_or_insert_with(Default::default).taints = vec![Taint {
                key: placement::CORDONED.to_owned(),
                effect,
                why: "its person is at it".to_owned(),
            }];
            one
        };
        let to = |others: Vec<Machine>| {
            let mut realm = vec![machine("osprey", 12, 48, 41, 86.0, 40)];
            realm.extend(others);
            let sessions = [waiting("C", "osprey", "22:50")];
            would_move(&read(&realm, &sessions, now()), "osprey")
        };
        let stale = machine("skiff", 16, 64, 40, 4.6, STALE_SECONDS + 1);
        let mut away = machine("wren", 16, 64, 40, 4.6, 20);
        away.state = Readiness::Unreachable;
        let full = machine("tern", 16, 64, 4, 4.6, 20);
        assert_eq!(
            to(vec![tainted("kestrel", Effect::Never), stale, away, full]),
            json!({"session": "C"}),
            "none that refuses, has old facts, is out of reach or has no room"
        );
        let heavier = || machine("tern", 16, 64, 30, 20.0, 20);
        assert_eq!(
            to(vec![tainted("kestrel", Effect::PreferNot), heavier()]),
            json!({"session": "C", "to": "tern"}),
            "one new work is kept off comes after one it isn't, however light"
        );
        assert_eq!(
            to(vec![tainted("kestrel", Effect::PreferNot)]),
            json!({"session": "C", "to": "kestrel"}),
            "and is said where no other has room"
        );
        assert_eq!(
            to(vec![heavier(), machine("kestrel", 16, 64, 40, 4.6, 20)]),
            json!({"session": "C", "to": "kestrel"}),
            "the lightest of those with room"
        );
        // Our council (8 December 2026): the lighter was the first by
        // name in every case, so the load could go unread.
        assert_eq!(
            to(vec![
                machine("kestrel", 16, 64, 30, 20.0, 20),
                machine("tern", 16, 64, 40, 4.6, 20),
            ]),
            json!({"session": "C", "to": "tern"}),
            "and by its load, not its name"
        );
    }

    #[test]
    fn machines_over_together_would_move_to_different_machines_while_they_last() {
        let realm = [
            machine("osprey", 12, 48, 41, 86.0, 40),
            machine("skiff", 12, 48, 41, 90.0, 40),
            machine("tern", 16, 64, 30, 20.0, 20),
            machine("kestrel", 16, 64, 40, 4.6, 20),
            machine("wren", 12, 48, 41, 88.0, 40),
        ];
        let sessions = [
            waiting("C", "osprey", "22:50"),
            waiting("S", "skiff", "22:50"),
            waiting("W", "wren", "22:50"),
        ];
        let reading = read(&realm, &sessions, now());
        assert_eq!(
            ["osprey", "skiff", "wren"].map(|name| would_move(&reading, name)),
            [
                json!({"session": "C", "to": "kestrel"}),
                json!({"session": "S", "to": "tern"}),
                json!({"session": "W", "to": "kestrel"}),
            ],
            "each the next of those with room, lightest first, and round again"
        );
    }

    // Our council (8 December 2026): memory alone decided every case
    // of "the lightest", so reading it for the load passed, and no two
    // machines with room weighed the same, so the name that settles
    // such a pair alike on every node went unread.
    #[test]
    fn the_lightest_with_room_is_told_by_its_whole_load_then_by_its_name() {
        let to = |others: [Machine; 2]| {
            let mut realm = vec![machine("osprey", 12, 48, 41, 86.0, 40)];
            realm.extend(others);
            let sessions = [waiting("C", "osprey", "22:50")];
            would_move(&read(&realm, &sessions, now()), "osprey")
        };
        assert_eq!(
            to([
                machine("kestrel", 16, 64, 60, 20.0, 20),
                machine("tern", 16, 64, 56, 4.6, 20),
            ]),
            json!({"session": "C", "to": "tern"}),
            "kestrel has more memory free, and its processor is the busier"
        );
        assert_eq!(
            to([
                machine("tern", 16, 64, 40, 4.6, 20),
                machine("kestrel", 16, 64, 40, 4.6, 20),
            ]),
            json!({"session": "C", "to": "kestrel"}),
            "two that weigh the same go by name, whichever row stands first"
        );
    }

    /// A ready machine with room that new work is kept off while
    /// another fits as well, `free` GiB of its sixty-four available.
    fn kept_off(name: &str, free: u64) -> Machine {
        use crate::declared::{Effect, Taint};
        let mut one = machine(name, 16, 64, free, 4.6, 20);
        one.declared.get_or_insert_with(Default::default).taints = vec![Taint {
            key: placement::CORDONED.to_owned(),
            effect: Effect::PreferNot,
            why: "its person is at it".to_owned(),
        }];
        one
    }

    // Our council on what a machine over would move (8 December 2026):
    // the turn went by the order the rows stand in, and each node
    // reads its own machine first, so two nodes named different
    // machines for the same facts.
    #[test]
    fn machines_over_take_their_turns_by_name_whatever_order_the_rows_stand_in() {
        let realm = [
            machine("osprey", 12, 48, 41, 86.0, 40),
            machine("skiff", 12, 48, 41, 90.0, 40),
            machine("kestrel", 16, 64, 40, 4.6, 20),
            machine("tern", 16, 64, 30, 20.0, 20),
        ];
        // Osprey is first by its name alone: skiff's session has the
        // earlier address, and the older test has the heavier first.
        let sessions = [
            waiting("T", "osprey", "22:50"),
            waiting("S", "skiff", "22:50"),
        ];
        for first in 0..realm.len() {
            let mut rows = realm.to_vec();
            rows.rotate_left(first);
            let reading = read(&rows, &sessions, now());
            assert_eq!(
                ["osprey", "skiff"].map(|name| would_move(&reading, name)),
                [
                    json!({"session": "T", "to": "kestrel"}),
                    json!({"session": "S", "to": "tern"}),
                ],
                "read with {} first",
                rows[0].name
            );
        }
    }

    // And the same council: a machine over with no session to move
    // took the lightest machine for nothing, and the one session that
    // would move was pointed at a heavier one.
    #[test]
    fn a_machine_over_with_nothing_to_move_spends_no_turn() {
        let realm = [
            machine("osprey", 12, 48, 41, 86.0, 40),
            machine("skiff", 12, 48, 41, 90.0, 40),
            machine("kestrel", 16, 64, 40, 4.6, 20),
            machine("tern", 16, 64, 30, 20.0, 20),
        ];
        let sessions = [
            session("A", "osprey", "busy"),
            waiting("S", "skiff", "22:50"),
        ];
        let reading = read(&realm, &sessions, now());
        assert_eq!(
            ["osprey", "skiff"].map(|name| would_move(&reading, name)),
            [
                json!({"to": "kestrel"}),
                json!({"session": "S", "to": "kestrel"}),
            ],
            "the lightest goes to the one session that would move"
        );
        // Our council on that (8 December 2026): it named the lightest
        // only where it stood before every machine that names a
        // session, and the next in turn after one.
        let sessions = [
            waiting("C", "osprey", "22:50"),
            session("B", "skiff", "busy"),
        ];
        let reading = read(&realm, &sessions, now());
        assert_eq!(
            ["osprey", "skiff"].map(|name| would_move(&reading, name)),
            [
                json!({"session": "C", "to": "kestrel"}),
                json!({"to": "kestrel"}),
            ],
            "and names the lightest wherever its name stands"
        );
    }

    // And the same: with more machines over than machines with room
    // that new work isn't kept off, the turn came round to one it is
    // kept off while another still had room.
    #[test]
    fn a_turn_comes_to_no_machine_new_work_is_kept_off_while_another_has_room() {
        let over = [
            machine("osprey", 12, 48, 41, 86.0, 40),
            machine("skiff", 12, 48, 41, 90.0, 40),
        ];
        let sessions = [
            waiting("C", "osprey", "22:50"),
            waiting("S", "skiff", "22:50"),
        ];
        let said = |others: [Machine; 2]| {
            let realm = [over.as_slice(), others.as_slice()].concat();
            let reading = read(&realm, &sessions, now());
            ["osprey", "skiff"].map(|name| would_move(&reading, name))
        };
        assert_eq!(
            said([
                machine("kestrel", 16, 64, 30, 20.0, 20),
                kept_off("tern", 50)
            ]),
            [
                json!({"session": "C", "to": "kestrel"}),
                json!({"session": "S", "to": "kestrel"}),
            ],
            "both to the one it isn't kept off, however light the other"
        );
        assert_eq!(
            said([kept_off("kestrel", 30), kept_off("tern", 50)]),
            [
                json!({"session": "C", "to": "tern"}),
                json!({"session": "S", "to": "kestrel"}),
            ],
            "and in turn among those it is kept off where no other has room"
        );
    }

    /// A time `seconds` ahead of the reading's, as a machine says one.
    fn ahead(seconds: i64) -> String {
        (now() + jiff::SignedDuration::from_secs(seconds)).to_string()
    }

    // Our council on the turns by name (8 December 2026): a machine
    // that said no time it measured at, or a time ahead, counted as
    // fresh for good, and so stayed every node's lightest target
    // however long ago it said so. Packing refuses both.
    #[test]
    fn it_would_move_to_no_machine_that_says_no_time_or_one_too_far_ahead() {
        let to = |measured_at: String| {
            let mut kestrel = machine("kestrel", 16, 64, 40, 4.6, 20);
            kestrel.measured_at = measured_at;
            let realm = [machine("osprey", 12, 48, 41, 86.0, 40), kestrel];
            let sessions = [waiting("C", "osprey", "22:50")];
            would_move(&read(&realm, &sessions, now()), "osprey")
        };
        assert_eq!(
            to("lately".to_owned()),
            json!({"session": "C"}),
            "one that says no time it reads is as old as any"
        );
        assert_eq!(
            to(ahead(STALE_SECONDS + 1)),
            json!({"session": "C"}),
            "one dated further ahead than may be placed by is no newer"
        );
        assert_eq!(
            to(ahead(STALE_SECONDS)),
            json!({"session": "C", "to": "kestrel"}),
            "as far ahead as may be placed by, it still is"
        );
    }

    // Our council on that (8 December 2026): the row was still flagged
    // as having room and never as stale, and the flags are what a
    // node reads before it carries a session to a machine.
    #[test]
    fn a_machine_that_says_no_time_or_one_too_far_ahead_is_flagged_stale() {
        let stale = |measured_at: String| {
            let mut kestrel = machine("kestrel", 16, 64, 40, 4.6, 20);
            kestrel.measured_at = measured_at;
            let realm = [machine("osprey", 12, 48, 41, 86.0, 40), kestrel];
            let flags = read(&realm, &[], now()).flags;
            flags.contains(&Flag::Stale {
                machine: "kestrel".to_owned(),
            })
        };
        assert!(stale("lately".to_owned()), "no time it reads");
        assert!(stale(String::new()), "no time at all");
        assert!(stale(ahead(STALE_SECONDS + 1)), "too far ahead");
        assert!(!stale(ahead(STALE_SECONDS)), "as far ahead as may be");
        assert!(!stale(ahead(-STALE_SECONDS)), "as far behind as may be");
        assert!(
            stale(ahead(-STALE_SECONDS - 1)),
            "too far behind, as before"
        );
    }

    // Our council on the turns by name (8 December 2026): no case put
    // a machine with nothing to move between two that name a session.
    #[test]
    fn a_turn_carries_across_a_machine_with_nothing_to_move() {
        let realm = [
            machine("osprey", 12, 48, 41, 86.0, 40),
            machine("skiff", 12, 48, 41, 90.0, 40),
            machine("wren", 12, 48, 41, 88.0, 40),
            machine("kestrel", 16, 64, 40, 4.6, 20),
            machine("tern", 16, 64, 30, 20.0, 20),
        ];
        let sessions = [
            waiting("C", "osprey", "22:50"),
            session("B", "skiff", "busy"),
            waiting("W", "wren", "22:50"),
        ];
        let reading = read(&realm, &sessions, now());
        assert_eq!(
            ["osprey", "skiff", "wren"].map(|name| would_move(&reading, name)),
            [
                json!({"session": "C", "to": "kestrel"}),
                json!({"to": "kestrel"}),
                json!({"session": "W", "to": "tern"}),
            ],
            "the one after it takes the second turn, not the third or the first"
        );
    }

    // And the same council: the case named for the whole load passed
    // with the processor read alone. This one fails with it.
    #[test]
    fn the_lightest_with_room_weighs_its_memory_beside_its_processor() {
        let realm = [
            machine("osprey", 12, 48, 41, 86.0, 40),
            machine("kestrel", 16, 64, 40, 4.6, 20),
            machine("tern", 16, 64, 60, 20.0, 20),
        ];
        let sessions = [waiting("C", "osprey", "22:50")];
        assert_eq!(
            would_move(&read(&realm, &sessions, now()), "osprey"),
            json!({"session": "C", "to": "tern"}),
            "kestrel's processor is the quieter, and more of its memory is used"
        );
    }

    // Our council on the sentence of a move with nowhere to go
    // (8 December 2026): every case of it wrote what would move by
    // hand, so none showed the sentence and the target reading one
    // answer of a realm as it is read.
    #[test]
    fn the_sentence_of_a_move_reads_the_reading_its_target_was_named_from() {
        let drawn = |age: i64| {
            let realm = [
                machine("osprey", 12, 48, 41, 86.0, 40),
                machine("kestrel", 16, 64, 40, 4.6, age),
            ];
            let sessions = [waiting("C", "osprey", "22:50")];
            let reading = read(&realm, &sessions, now());
            let shown = said(&reading, "work", crate::swarm::WHOLE, false);
            (would_move(&reading, "osprey"), shown)
        };
        let (would, shown) = drawn(STALE_SECONDS + 1);
        assert_eq!(would, json!({"session": "C"}));
        assert!(
            shown.contains(
                "would move: C, idle on osprey, but it would go to no machine with room: \
                 kestrel says no fresh facts\n"
            ),
            "{shown}"
        );
        let (would, shown) = drawn(20);
        assert_eq!(would, json!({"session": "C", "to": "kestrel"}));
        assert!(
            shown.contains("would move: C, idle on osprey, to kestrel, which has room;"),
            "{shown}"
        );
    }

    // Our council on the sentence of a move with nowhere to go
    // (8 December 2026): the one case that drew the target and the
    // sentence from a realm as it is read held old facts alone.
    #[test]
    fn the_sentence_of_a_move_says_a_machine_that_refuses_as_its_reading_does() {
        use crate::declared::{Effect, Taint};
        let mut kestrel = machine("kestrel", 16, 64, 40, 4.6, 20);
        kestrel.declared.get_or_insert_with(Default::default).taints = vec![Taint {
            key: "stepping".to_owned(),
            effect: Effect::Never,
            why: "not yet keyed".to_owned(),
        }];
        let realm = [machine("osprey", 12, 48, 41, 86.0, 40), kestrel];
        let sessions = [waiting("C", "osprey", "22:50")];
        let reading = read(&realm, &sessions, now());
        assert_eq!(would_move(&reading, "osprey"), json!({"session": "C"}));
        let shown = said(&reading, "work", crate::swarm::WHOLE, false);
        assert!(
            shown.contains(
                "would move: C, idle on osprey, but it would go to no machine with room: \
                 kestrel takes of sessions only those that tolerate what it refuses by\n"
            ),
            "{shown}"
        );
    }
}
