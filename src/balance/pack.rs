//! Whether the realm's machines that cost money could carry their work
//! on one fewer, or want one more, said in every reading of its balance
//! beside what they carry ([`super::Paid`]). A reading acts on
//! nothing. A verdict is of its minute alone, so a follower's watch
//! says which is held over the last ([`Verdicts`]), in the lines
//! `balance --follow` keeps, and a packer's pass cordons the machine
//! one fewer is held of ([`act`]). A node's own reading as it eases
//! itself carries the part too, made before it marks the machines it
//! hasn't heard again as out of reach, so the two may differ and the
//! lines kept are the ones to read.
//!
//! Long because its tests, two thirds of it, each set out the figures
//! of a few machines beside the verdict they should give.
//!
//! It weighs the machines that cost money, take work and don't refuse it
//! ([`Pack::refusing`]), but for one that runs within another: its cores
//! and memory are its host's, and its host is weighed where it costs
//! money. Their cores, and those taken of them, are counted as a run that
//! names its cores is placed ([`placement::cores_taken`]), so what is
//! weighed here and where a run goes never disagree, each machine's held
//! between none and all of its cores, since one machine's word is summed
//! with the others'; their memory is what each has and what its room says
//! is in use. The overhead is how many cores are kept free between them:
//! the cores of the largest machine weighed, until a realm declares the
//! number, and [`Pack::overhead_by`] says which.
//!
//! They want one more where fewer cores than the overhead are free
//! between them, or where none of them has room by the reading's own
//! lines; so one machine alone wants another as soon as a core of it is
//! taken. Otherwise they pack on one fewer where there are two or more
//! and, with the emptiest gone, one of the rest has room, the cores
//! taken and the overhead the rest would keep, the cores of the largest
//! of them, still fit in their cores, and the memory in use in
//! [`ROOM_MEMORY`] of theirs. The emptiest is the one holding the
//! fewest sessions, then with the fewest cores taken, then first by
//! name, among those that may be drained ([`kept`]), and only it is
//! tried. Otherwise, or with every one kept, they stay as they are.
//!
//! Never a guess: while any machine weighed doesn't say its figures
//! now, it is named with what it lacks ([`Lacks`]) and counted as no
//! room and no load. Those that say ([`Pack::saying`]) are summed
//! among themselves and only one fewer is said of them, the silent
//! never the one to go and the cores of the largest of the rest or
//! of the silent kept free: a cordon only orders a machine after its
//! equals for new work, and that the rest carry what it holds is
//! shown on figures that are said. One more and as they are aren't
//! said of a part, since a silent machine may hold the cores the
//! rest are short of or all the room there is; then the reading sums
//! nothing and says no verdict, as where one shows no cores. It says
//! where the part lacks the overhead among themselves
//! ([`Pack::short`]), which spares one fewer in a watch as a said
//! one more does. And a part is said only past machines heard this
//! minute: one whose facts are stale or that says no room may be
//! down, its work about to land on the rest, so nothing is said
//! beside it.

use std::collections::VecDeque;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{HELD_FROM, Load, MEASURES, NOW_FILE, ROOM_MEMORY, Reading, STALE_SECONDS, WINDOW};
use crate::facts::{Machine, Readiness};
use crate::node::demand::names_a_machine;
use crate::placement;
use crate::record::{Session, State};

/// Whether the machines that cost money and take work pack. Each part
/// reads as none where a line doesn't say it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pack {
    /// How many machines are weighed: those that cost money and take
    /// work, but for one that runs within another.
    pub machines: usize,
    /// Their names, in order. What a watch holds of the verdict, it
    /// holds of those of these that say their figures
    /// ([`Pack::saying`]).
    pub weighed: Vec<String>,
    /// Those kept by their own word, in order, weighed or refusing:
    /// never the one to go.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub kept: Vec<String>,
    /// The machines that cost money and are ready but refuse work, in
    /// order: by a taint that says never, as their rows say
    /// ([`Load::refuses`]). Placement sends them no work that doesn't
    /// tolerate the key, so none is weighed: it isn't counted among
    /// the machines, lends no room or cores, lacks nothing that
    /// stops a verdict, and is never the one to go. One that takes
    /// runs still ([`Load::takes_runs`]) is named here as any is: the
    /// pack weighs where the sessions of a machine to go would land,
    /// and none lands where a session would lack what it needs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refusing: Vec<String>,
    /// How many of them have room by the reading's own lines.
    pub roomy: usize,
    /// The cores kept free between them, none where one of them shows
    /// no cores, since it may be the largest.
    pub overhead_cores: Option<u32>,
    /// Where that number is from.
    pub overhead_by: Overhead,
    /// Those that don't say their figures now, each with what it lacks:
    /// while there are any, what is below is of the rest alone and
    /// said only where those fit on one fewer and each of these is
    /// heard this minute, its facts fresh and a room said.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unsaid: Vec<Unsaid>,
    /// That those that say lack the overhead among themselves while
    /// another, heard this minute, doesn't say its figures. No verdict
    /// is said of it, since the silent one may hold the cores, and a
    /// watch spares one fewer on it as on a said one more
    /// ([`Verdicts::take`]).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub short: bool,
    /// The cores work may use on all of them.
    pub cores: Option<u32>,
    /// How many of those are taken, in whole cores.
    pub cores_taken: Option<f64>,
    /// The memory of all of them, in bytes.
    pub memory: Option<u64>,
    /// How much of it is in use, in bytes.
    pub memory_used: Option<u64>,
    /// The one that would go first, where there are two or more and
    /// any may be drained.
    pub emptiest: Option<Emptiest>,
    /// What this minute says of them.
    pub verdict: Option<Verdict>,
    /// What a follower's watch holds of the verdict over the last
    /// readings ([`VerdictHeld`]): none where no watch that holds one
    /// looked, as in a reading that isn't followed, or where this
    /// build can't read what one said.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "or_none")]
    pub held: Option<VerdictHeld>,
}

impl Pack {
    /// The machines its sums, its emptiest and its verdict are of, in
    /// order: those weighed that say their figures.
    #[must_use]
    pub fn saying(&self) -> Vec<String> {
        let silent = |name: &&String| self.unsaid.iter().any(|one| one.machine == **name);
        let saying = self.weighed.iter().filter(|name| !silent(name));
        saying.cloned().collect()
    }
}

/// What a watch holds of the verdict, said in every line a follower
/// keeps: so whatever acts on it moves on no one minute's word, and
/// tells a watch that holds nothing from no watch at all. One with a
/// part this build doesn't know isn't read, so reads as none held: a
/// later build may have said more of what it holds than this one
/// would act on rightly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerdictHeld {
    /// The verdict held, none where none is: the one its reading says
    /// ([`Verdicts::take`]).
    pub verdict: Option<Verdict>,
    /// The machine that would go first, where one fewer is held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// In how many of the last readings its reading's verdict was said
    /// as it says it: none where it says none.
    pub readings: usize,
    /// How many readings this watch has taken since its count began,
    /// said only where one fewer isn't held for nothing but those
    /// being fewer than [`WINDOW`]: a watch new to its run names no
    /// machine ([`Verdicts::take`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<usize>,
}

/// How far back the last readings go, in seconds, and no further: ten
/// minutes, so ten readings of a follower that reads each minute and
/// never an eleventh.
const LAST_SECONDS: i64 = 600;

/// What a reading said of the pack: its verdict, of which machines
/// weighed and which of them saying their figures, and, where it is
/// one fewer, the machine that would go first.
type Said = (Verdict, [Vec<String>; 2], Option<String>);

/// What each of the last [`WINDOW`] readings said of the pack, with
/// when it was read, which machines it kept and whether its part was
/// short ([`Pack::short`]): none said where it said no verdict, which
/// tells what it kept and whether it was short no less. With them,
/// how many readings were taken since the count last began.
#[derive(Debug, Default)]
pub struct Verdicts {
    last: VecDeque<(jiff::Timestamp, Option<Said>, Vec<String>, bool)>,
    taken: usize,
}

impl Verdicts {
    /// Takes in what a reading's `pack` says, read `at`, answering what
    /// is held now: the verdict it says, where at least [`HELD_FROM`]
    /// of the last [`WINDOW`] readings, this one among them and none
    /// from ten minutes before it or more, said the same of the same
    /// machines and, where it is one fewer, named the same machine to
    /// go first. So a verdict is held with at most two of its ten
    /// minutes unread, and never on what was said of other machines
    /// weighed or of others of them saying ([`Pack::saying`]), as
    /// before one was made or let go, silent or not, or a silent one
    /// spoke. One fewer isn't held while any of them said one more,
    /// was of a part short of the overhead ([`Pack::short`]) or kept
    /// the machine it names, said a verdict or not, and one more is
    /// held whatever they said: the two are opposite, and a machine
    /// drained in error is the dearer. A reading that says no
    /// verdict, as one with a machine unsaid whose others don't fit
    /// on one fewer or with no machine that costs money, counts for
    /// none, so nothing is held on a guess. The times are the
    /// follower's clock's, so one read at no time it says, or before
    /// the reading it follows, as by a clock set back, is of no minute
    /// these can be counted beside: the count begins again with it.
    /// One fewer isn't held either until [`WINDOW`] readings were
    /// taken since the count began: a follower started again has none
    /// of the readings its last run took, any of which may have kept
    /// the machine, so it names none until every reading it would
    /// look back over is its own. The count begins again as well
    /// wherever fewer than [`HELD_FROM`] readings are left to look
    /// back over, as with a node that didn't answer: by four
    /// readings missed of the last ten, together or apart, and by
    /// three where the reading ten back falls outside the ten
    /// minutes, which the second it was read at decides. Nothing is
    /// held on so few, and the watch knows no more of the minutes it
    /// missed than one started again does, so a watch that keeps
    /// missing one reading in four names no machine. A line that
    /// holds one off for that alone says how many were taken
    /// ([`VerdictHeld::taken`]).
    /// Nothing lingers as a flag does: a verdict the newest reading
    /// doesn't say isn't held, so this says when to begin, never
    /// whether to go on.
    pub fn take(&mut self, pack: Option<&Pack>, at: Option<jiff::Timestamp>) -> VerdictHeld {
        let Some(at) = at else {
            self.last.clear();
            return VerdictHeld {
                verdict: None,
                machine: None,
                readings: 0,
                taken: None,
            };
        };
        let said = pack.and_then(|pack| {
            let verdict = pack.verdict?;
            let goes = pack.emptiest.as_ref().map(|one| one.machine.clone());
            let goes = goes.filter(|_| verdict == Verdict::OneFewer);
            Some((verdict, [pack.weighed.clone(), pack.saying()], goes))
        });
        let kept = pack.map(|pack| pack.kept.clone()).unwrap_or_default();
        let short = pack.is_some_and(|pack| pack.short);
        if self.last.back().is_some_and(|(last, ..)| at < *last) {
            self.last.clear();
        }
        self.last.push_back((at, said.clone(), kept, short));
        self.taken = self.taken.saturating_add(1);
        self.last
            .retain(|(then, ..)| at.duration_since(*then).as_secs() < LAST_SECONDS);
        while self.last.len() > WINDOW {
            self.last.pop_front();
        }
        if self.last.len() < HELD_FROM {
            // Too few are left to look back over to hold anything on:
            // the count is of those, however many were taken before.
            self.taken = self.last.len();
        }
        let last = || self.last.iter().map(|(_, one, ..)| one.as_ref());
        let readings = said
            .as_ref()
            .map_or(0, |said| last().filter(|one| *one == Some(said)).count());
        let wanted_more = last().any(|one| matches!(one, Some((Verdict::OneMore, ..))))
            || self.last.iter().any(|(.., short)| *short);
        let kept_then =
            |goes: &String| (self.last.iter()).any(|(_, _, kept, _)| kept.contains(goes));
        let held = said.filter(|(verdict, _, goes)| {
            let spared = wanted_more || goes.as_ref().is_some_and(kept_then);
            readings >= HELD_FROM && !(*verdict == Verdict::OneFewer && spared)
        });
        // A watch new to its run names no machine: readings it never
        // took may have kept the one it would name.
        let one_fewer = |(verdict, ..): &Said| *verdict == Verdict::OneFewer;
        let off = self.taken < WINDOW && held.as_ref().is_some_and(one_fewer);
        let held = held.filter(|_| !off);
        let (verdict, machine) =
            held.map_or((None, None), |(verdict, _, goes)| (Some(verdict), goes));
        VerdictHeld {
            verdict,
            machine,
            readings,
            taken: off.then_some(self.taken),
        }
    }
}

/// Where the overhead's number is from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Overhead {
    /// The cores of the largest machine weighed: one machine's worth
    /// kept free, where the realm declares no number.
    #[default]
    Largest,
}

/// A machine that doesn't say its figures now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsaid {
    /// The machine.
    pub machine: String,
    /// Each thing it lacks, never none, in the order [`Lacks`] lists
    /// them.
    pub lacks: Vec<Lacks>,
}

/// A thing a machine weighed must say and doesn't. Facts and a room
/// come again within minutes from a machine that is up; the rest stay
/// lacking until its node, or what its node reads, says them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lacks {
    /// Facts measured at a time it says, no further from now, either
    /// way, than may be placed by ([`STALE_SECONDS`]).
    FreshFacts,
    /// How busy its cores are, which only a machine that declares its
    /// cores need not say.
    BusyShare,
    /// The cores work may use on it.
    Cores,
    /// What its runs in hand take of its cores, as placement counts it
    /// ([`placement::cores_taken`]): its room says no runs in hand, as
    /// with no queue's record read there or a node too old to pass them
    /// on; or wasn't said lately; or a run in hand said no cores that
    /// nothing covers. Said only of a machine that says its cores.
    RunsInHand,
    /// How much memory it has.
    Memory,
    /// A room, which says how much of its memory is free.
    Room,
}

/// The machine that would be drained first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Emptiest {
    /// The machine.
    pub machine: String,
    /// The sessions it holds, which would move.
    pub sessions: usize,
    /// The cores work may use on it.
    pub cores: u32,
    /// How many of those are taken, in whole cores.
    pub cores_taken: f64,
}

/// What one minute says of the machines weighed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Their work fits on one fewer with the overhead kept.
    OneFewer,
    /// The overhead isn't free between them, or none has room.
    OneMore,
    /// Neither: they stay as they are.
    AsIs,
}

/// A part of a reading as a line kept says it, the pack or what is
/// held in it, or none where this build can't read it, as with a word
/// a later build wrote: it spoils its own part, never what is beside
/// it in the line.
pub(super) fn or_none<'de, D, Part>(said: D) -> Result<Option<Part>, D::Error>
where
    D: serde::Deserializer<'de>,
    Part: serde::de::DeserializeOwned,
{
    let part = serde_json::Value::deserialize(said)?;
    Ok(serde_json::from_value(part).ok())
}

/// What one machine weighed says now.
struct Weighed<'a> {
    machine: &'a Machine,
    cores: u32,
    taken: f64,
    memory: u64,
    used: u64,
    sessions: usize,
    roomy: bool,
}

/// Whether `machines` that cost money and take work pack as of `now`,
/// with the `sessions` the mesh knows and the `loads` this reading made
/// of them, or nothing where none that is ready costs money. One whose
/// row says it refuses is named and not weighed; where each does, the
/// pack is of none weighed and names them, so a reading says why it
/// holds no verdict.
pub(super) fn read(
    machines: &[Machine],
    sessions: &[Session],
    loads: &[Load],
    now: jiff::Timestamp,
) -> Option<Pack> {
    let counts = |machine: &&Machine| {
        let costs = |declared: &crate::declared::Declared| {
            declared.costs_money && declared.within.is_none()
        };
        machine.state == Readiness::Ready && machine.declared.as_ref().is_some_and(costs)
    };
    let load_of = |machine: &Machine| loads.iter().find(|load| load.machine == machine.name);
    let refuses = |machine: &Machine| load_of(machine).is_some_and(|load| load.refuses.is_some());
    let (apart, counted): (Vec<&Machine>, Vec<&Machine>) =
        (machines.iter().filter(counts)).partition(|one| refuses(one));
    if counted.is_empty() && apart.is_empty() {
        return None;
    }
    let names = |those: &mut dyn Iterator<Item = &&Machine>| {
        let mut names: Vec<String> = those.map(|one| one.name.clone()).collect();
        names.sort();
        names
    };
    let roomy = |machine: &Machine| load_of(machine).is_some_and(|load| load.room);
    let shown: Option<Vec<u32>> = counted.iter().map(|one| cores_of(one)).collect();
    let largest = shown.and_then(|cores| cores.into_iter().max());
    let mut pack = Pack {
        machines: counted.len(),
        weighed: names(&mut counted.iter()),
        kept: names(&mut counted.iter().chain(&apart).filter(|one| kept(one))),
        refusing: names(&mut apart.iter()),
        roomy: counted.iter().filter(|one| roomy(one)).count(),
        overhead_cores: largest,
        ..Pack::default()
    };
    let mut weighed = Vec::new();
    // The cores of the largest that doesn't say its figures, and
    // whether one of them isn't heard this minute, its facts stale
    // or no room said, as of a machine that may be down.
    let (mut silent, mut unheard) = (0, false);
    for machine in counted {
        match weigh(machine, sessions, roomy(machine), now) {
            Ok(one) => weighed.push(one),
            Err(lacks) => {
                silent = silent.max(cores_of(machine).unwrap_or(0));
                unheard |= lacks.contains(&Lacks::FreshFacts) || lacks.contains(&Lacks::Room);
                pack.unsaid.push(Unsaid {
                    machine: machine.name.clone(),
                    lacks,
                });
            }
        }
    }
    if let Some(overhead) = pack.overhead_cores.filter(|_| !unheard) {
        judge(&mut pack, &weighed, overhead, silent);
    }
    Some(pack)
}

/// Says in `pack` the sums, the emptiest and the verdict of the
/// `weighed`, those that say their figures, with `overhead` cores
/// kept free. Where none is unsaid that is every verdict. Of a part
/// it is one fewer alone, where those that say would carry their
/// work with the emptiest of them gone and the cores of the largest
/// of the rest or of the unsaid, the `silent`, still free; any other
/// verdict would be a guess at what the unsaid hold, so nothing is
/// said but whether those that say lack the overhead among
/// themselves ([`Pack::short`]).
fn judge(pack: &mut Pack, weighed: &[Weighed], overhead: u32, silent: u32) {
    let sum = |of: fn(&Weighed) -> u64| {
        weighed
            .iter()
            .fold(0_u64, |sum, one| sum.saturating_add(of(one)))
    };
    let cores = u32::try_from(sum(|one| u64::from(one.cores))).unwrap_or(u32::MAX);
    let taken: f64 = weighed.iter().map(|one| one.taken).sum();
    let (memory, used) = (sum(|one| one.memory), sum(|one| one.used));
    let emptiest = emptiest(weighed, &pack.kept);
    let fits = |gone: &Weighed| {
        let rest = || weighed.iter().filter(|one| !std::ptr::eq(*one, gone));
        let kept_free = rest().map(|one| one.cores).max().unwrap_or(0);
        let kept_free = kept_free.max(silent);
        rest().any(|one| one.roomy)
            && taken + f64::from(kept_free) <= f64::from(cores.saturating_sub(gone.cores))
            && within(used, memory.saturating_sub(gone.memory))
    };
    let short = f64::from(cores) - taken < f64::from(overhead);
    let wants_more = short || pack.roomy == 0;
    let verdict = if wants_more {
        Verdict::OneMore
    } else if emptiest.is_some_and(fits) {
        Verdict::OneFewer
    } else {
        Verdict::AsIs
    };
    if !pack.unsaid.is_empty() && verdict != Verdict::OneFewer {
        pack.short = short;
        return;
    }
    pack.verdict = Some(verdict);
    pack.cores = Some(cores);
    pack.cores_taken = Some(taken);
    pack.memory = Some(memory);
    pack.memory_used = Some(used);
    pack.emptiest = emptiest.map(|one| Emptiest {
        machine: one.machine.name.clone(),
        sessions: one.sessions,
        cores: one.cores,
        cores_taken: one.taken,
    });
}

/// Whether `machine` is kept: never software's to drain or stop, by
/// what it declares ([`crate::declared::Declared::kept`]). This is the
/// one place that reads it: a kept machine is weighed as any other
/// that doesn't refuse, named as kept whether it does or not, and
/// never the one to go. Its own word alone keeps it: a machine that
/// runs within it isn't weighed, and that one's word, which lapses
/// with its node and which any machine could say of another, keeps no
/// host.
fn kept(machine: &Machine) -> bool {
    let declared = machine.declared.as_ref();
    declared.is_some_and(|said| said.kept == crate::declared::Kept::Yes)
}

/// The cores work on `machine` may use, as placement counts them: those
/// it declares, else those it shows.
fn cores_of(machine: &Machine) -> Option<u32> {
    let declared = machine.declared.as_ref().and_then(|said| said.cores);
    declared.or(machine.cpu.cores)
}

/// What `machine` says now, with whether it is `roomy`, or each thing
/// it lacks where it doesn't say all of it: facts measured at a time it
/// says, no further from now than may be placed by ([`STALE_SECONDS`]);
/// how busy its cores are, unless it declares its cores, when its runs
/// in hand alone count; its cores and what is taken of them
/// ([`placement::cores_taken`]), held between none and all of them;
/// its memory; and a room saying how much of it is free.
fn weigh<'a>(
    machine: &'a Machine,
    sessions: &[Session],
    roomy: bool,
    now: jiff::Timestamp,
) -> Result<Weighed<'a>, Vec<Lacks>> {
    let measured = machine.measured_at.parse::<jiff::Timestamp>().ok();
    let fresh = measured.is_some_and(|at| now.duration_since(at).as_secs().abs() <= STALE_SECONDS);
    let declares = machine.declared.as_ref().and_then(|said| said.cores);
    let busy = declares.is_some() || machine.cpu.busy.is_some_and(f64::is_finite);
    let cores = cores_of(machine);
    let taken = placement::cores_taken(machine, now);
    let memory = machine.memory.filter(|&memory| memory > 0);
    let free = machine.room.as_ref().map(|room| room.memory_available);
    let lacks: Vec<Lacks> = [
        (!fresh).then_some(Lacks::FreshFacts),
        (!busy).then_some(Lacks::BusyShare),
        cores.is_none().then_some(Lacks::Cores),
        (cores.is_some() && taken.is_none()).then_some(Lacks::RunsInHand),
        memory.is_none().then_some(Lacks::Memory),
        free.is_none().then_some(Lacks::Room),
    ]
    .into_iter()
    .flatten()
    .collect();
    let (Some((cores, taken)), Some(memory), Some(free), true) =
        (taken, memory, free, lacks.is_empty())
    else {
        return Err(lacks);
    };
    let known = sessions
        .iter()
        .filter(|one| one.machine == machine.name)
        .filter(|one| matches!(one.state, State::Busy | State::Idle))
        .count();
    // The more of what its node counts and what the mesh knows, as the
    // sessions the machines that cost money hold are summed.
    let held = machine
        .holds
        .map_or(0, |holds| usize::try_from(holds).unwrap_or(usize::MAX));
    Ok(Weighed {
        machine,
        cores,
        taken: taken.clamp(0.0, f64::from(cores)),
        memory,
        used: memory.saturating_sub(free),
        sessions: known.max(held),
        roomy,
    })
}

/// The one of `weighed` that would go first, where there are two or
/// more and any may be drained, as none named in `kept` may.
fn emptiest<'a, 'b>(weighed: &'b [Weighed<'a>], kept: &[String]) -> Option<&'b Weighed<'a>> {
    if weighed.len() < 2 {
        return None;
    }
    weighed
        .iter()
        .filter(|one| !kept.contains(&one.machine.name))
        .min_by(|one, other| {
            one.sessions
                .cmp(&other.sessions)
                .then(one.taken.total_cmp(&other.taken))
                .then_with(|| one.machine.name.cmp(&other.machine.name))
        })
}

/// Whether `used` bytes fit in the share of `memory` a machine with
/// room may use, each weighed in mebibytes, which a double holds whole.
fn within(used: u64, memory: u64) -> bool {
    let mebibytes = |bytes: u64| f64::from(u32::try_from(bytes >> 20).unwrap_or(u32::MAX));
    mebibytes(used) <= ROOM_MEMORY * mebibytes(memory)
}

/// The file a packer's loop keeps for the node that reads it, the
/// loop's own: the one machine new work is kept off while another
/// takes it, and when that was written, so a reader may give it
/// nothing once its loop has stopped writing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cordon {
    /// Which shape this is ([`Cordon::V`]).
    pub v: u32,
    /// When it was written, as an RFC 3339 time.
    pub at: String,
    /// The machine cordoned, or none where the cordon is lifted.
    pub cordoned: Vec<String>,
    /// The machine a lifted one last cordoned, which alone may be
    /// cordoned again within a window of the lift.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifted: Option<String>,
}

/// A cordon file as a pass finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// No file is there: no loop wrote one yet.
    None,
    /// Something is there that isn't a loop's of this build: it can't
    /// be read, is too large, of another shape or of no time.
    Unread,
    /// The loop's own, as it last wrote it.
    Kept(Cordon),
}

impl Cordon {
    /// The shape this build writes and reads.
    pub const V: u32 = 1;

    /// The most bytes of a file read as one: a name and a time are far
    /// fewer.
    const MOST_BYTES: u64 = 4096;

    /// One written `now`, cordoning `machine`: what a pass keeps while
    /// its cordon stands.
    pub fn of(machine: &str, now: jiff::Timestamp) -> Self {
        Self {
            v: Self::V,
            at: now.to_string(),
            cordoned: vec![machine.to_owned()],
            lifted: None,
        }
    }

    /// One written `now` that lifts the cordon `last` was under, or
    /// that cordons none where none was: what a pass keeps as its
    /// cordon lifts.
    pub fn lifting(last: Option<&str>, now: jiff::Timestamp) -> Self {
        Self {
            v: Self::V,
            at: now.to_string(),
            cordoned: Vec::new(),
            lifted: last.map(str::to_owned),
        }
    }

    /// Whether `file` lies in a folder a loop may keep it in: one of
    /// this account's own that no other may write, since whoever can
    /// write there can say what is cordoned, or leave there what a
    /// pass can't read or replace.
    ///
    /// # Errors
    ///
    /// Saying what its folder is instead.
    pub fn owned(file: &Path) -> Result<(), String> {
        use std::os::unix::fs::MetadataExt as _;
        let folder = match file.parent() {
            Some(folder) if !folder.as_os_str().is_empty() => folder,
            _ => Path::new("."),
        };
        let about = fs::metadata(folder).map_err(|error| format!("its folder: {error}"))?;
        if !about.is_dir() {
            return Err("its folder is a file".to_owned());
        }
        if about.uid() != rustix::process::geteuid().as_raw() {
            return Err("its folder is another account's".to_owned());
        }
        if about.mode() & 0o022 != 0 {
            return Err("its folder may be written by its group or anyone".to_owned());
        }
        Ok(())
    }

    /// What `file` holds. Only one of this shape, naming one machine
    /// at most and written at a time it says, is a loop's own.
    #[must_use]
    pub fn read(file: &Path) -> Standing {
        let mut said = Vec::new();
        let most = Self::MOST_BYTES + 1;
        let read = fs::File::open(file).and_then(|kept| kept.take(most).read_to_end(&mut said));
        let whole = match read {
            Ok(bytes) => u64::try_from(bytes).is_ok_and(|bytes| bytes < most),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Standing::None,
            Err(_) => false,
        };
        let own = |kept: &Self| {
            let timed = kept.at.parse::<jiff::Timestamp>().is_ok();
            whole && kept.v == Self::V && kept.cordoned.len() <= 1 && timed
        };
        let kept = serde_json::from_slice::<Self>(&said).ok().filter(own);
        kept.map_or(Standing::Unread, Standing::Kept)
    }

    /// Keeps it as `file`: written to a file of this process's own
    /// beside it, made new so no link there is followed and writable
    /// by its owner alone, synced, then renamed into place, so a
    /// reader never sees half of one. The folder must be the loop's
    /// own alone to write ([`Cordon::owned`]).
    ///
    /// # Errors
    ///
    /// When it can't be written; nothing is left beside it then.
    pub fn keep(&self, file: &Path) -> io::Result<()> {
        use std::os::unix::fs::OpenOptionsExt as _;
        let mut whole = serde_json::to_vec(self).map_err(io::Error::other)?;
        whole.push(b'\n');
        let mut writing = file.as_os_str().to_owned();
        writing.push(format!(".{}.new", std::process::id()));
        let written = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o644)
            .open(&writing)
            .and_then(|mut staged| {
                staged.write_all(&whole)?;
                staged.sync_all()
            })
            .and_then(|()| fs::rename(&writing, file));
        if written.is_err() {
            // Best effort: what is left is only a staging file, and the
            // error that made it is the one worth saying.
            let _ = fs::remove_file(&writing);
        }
        written
    }
}

/// What a cordon can keep off the machine it names. Placement orders
/// one cordoned only after its equals, so a cordon bites for nothing
/// where no other machine is as good. Each is judged by the others
/// alone: where the machine named has no core free or no room now,
/// the cordon bites once it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Bites {
    /// Work that needs a cloud machine, which goes to the newest kit
    /// first: the machine carries the newest kit weighed, and another
    /// weighed with room carries it too.
    Cloud,
    /// A run that names its cores, which goes where they are free:
    /// another machine weighed with room has a core free.
    Runs,
}

/// Why a pass cordons a machine, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The watch holds one fewer of it, and a cordon bites.
    Held,
    /// No latest reading is kept that this build reads: none, one that
    /// isn't a reading, or one under other measures.
    NoReading,
    /// The latest reading is of no time it says, or of one more than
    /// [`FRESH_SECONDS`] from now: its follower stopped.
    OldReading,
    /// The watch holds no verdict, or not one fewer.
    NoneHeld,
    /// The machine named is kept by its own word, in that reading or
    /// as the node says it now.
    Kept,
    /// The node's machines now lack the machine named.
    Absent,
    /// The machine named has a name the node reading the file would
    /// refuse ([`names_a_machine`]), so no file names it.
    NameRefused,
    /// The machine named carries no kit this node heard and takes:
    /// none, a refused one or one never heard. Nothing is cordoned
    /// there, whatever a cordon might bite for.
    KitUnheard,
    /// A cordon on the machine named would bite for nothing.
    NoBite,
    /// The file cordons another machine, so that is lifted and none
    /// is cordoned until a window has passed.
    Another,
    /// Another machine's cordon stood or was lifted within the last
    /// window, and at most one machine is cordoned a window.
    Lately,
    /// The file isn't a loop's of this build, so it is replaced by a
    /// lifted one and none is cordoned until a window has passed.
    Unread,
}

/// What the node says now of a machine a reading weighs, as a packer
/// needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stands {
    /// The machine.
    pub machine: String,
    /// When this node first heard the kit it carries: none where it
    /// carries none, a refused one or one never heard.
    pub kit: Option<jiff::Timestamp>,
    /// Whether it is ready now and has room by the reading's own lines.
    pub roomy: bool,
    /// Whether a core of it is free, as placement counts those taken.
    pub core_free: bool,
    /// Whether it is kept by its own word.
    pub kept: bool,
}

/// What the node says now of each machine `reading` weighs, among
/// `machines` as of `now`, by the `kits` the node heard as its file
/// keeps them. A kit the node holds in memory alone reads as never
/// heard, which cordons nothing.
#[must_use]
pub fn stands(
    reading: &Reading,
    machines: &[Machine],
    kits: &placement::Kits,
    now: jiff::Timestamp,
) -> Vec<Stands> {
    let weighed = reading.pack.as_ref().map(|pack| pack.weighed.as_slice());
    let weighed = |machine: &&Machine| weighed.is_some_and(|all| all.contains(&machine.name));
    let stood = |machine: &Machine| {
        let roomy = |load: &Load| load.machine == machine.name && load.room;
        let free = |(cores, taken): (u32, f64)| f64::from(cores) - taken >= 1.0;
        Stands {
            machine: machine.name.clone(),
            kit: machine.kit.as_ref().and_then(|kit| kits.heard(kit)),
            roomy: machine.state == Readiness::Ready && reading.machines.iter().any(roomy),
            core_free: placement::cores_taken(machine, now).is_some_and(free),
            kept: kept(machine),
        }
    };
    machines.iter().filter(weighed).map(stood).collect()
}

/// How a machine named stands beside the others weighed, which says
/// what a cordon on it bites for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Beside {
    /// Whether it carries the newest kit of those weighed.
    pub newest_kit: bool,
    /// How many others with room carry its kit.
    pub on_its_kit: usize,
    /// How many others with room have a core free.
    pub with_a_core_free: usize,
}

/// What a pass decides, said as a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Act {
    /// When it was decided, as an RFC 3339 time.
    pub at: String,
    /// The machine cordoned from now, or none.
    pub cordoned: Option<String>,
    /// Why that one, or none.
    pub why: Why,
    /// What the cordon bites for, where one is laid.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bites: Vec<Bites>,
    /// How the machine the watch names stands beside the others,
    /// where the node said enough of it to tell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beside: Option<Beside>,
    /// When the reading acted on was read, where there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
    /// What the watch holds in that reading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held: Option<VerdictHeld>,
    /// Why the file wasn't kept, where it was to be and wasn't: what
    /// stood stands, and this pass changed nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unkept: Option<String>,
    /// The file to keep, or none where what stands is left as it is.
    #[serde(skip)]
    pub file: Option<Cordon>,
}

/// How far from now, in seconds, the reading a pass acts on may be:
/// two of a follower's minutes, as whatever acts on a verdict held is
/// told to begin.
pub const FRESH_SECONDS: i64 = 120;

/// How far ahead of now, in seconds, a file's time may be and still
/// be the loop's own: a clock's slip, not one set back.
const AHEAD_SECONDS: i64 = 30;

/// The machine `latest` holds one fewer of as of `now`, with its
/// pack, or why it names none to a pass.
fn named(latest: Option<&Reading>, now: jiff::Timestamp) -> Result<(&Pack, &str), Why> {
    let ours = |reading: &&Reading| reading.measures == MEASURES;
    let reading = latest.filter(ours).ok_or(Why::NoReading)?;
    let read = reading.at.parse::<jiff::Timestamp>().ok();
    if read.is_none_or(|at| now.duration_since(at).as_secs().abs() > FRESH_SECONDS) {
        return Err(Why::OldReading);
    }
    let pack = reading.pack.as_deref().ok_or(Why::NoneHeld)?;
    let one_fewer = |held: &&VerdictHeld| held.verdict == Some(Verdict::OneFewer);
    let held = pack.held.as_ref().filter(one_fewer);
    let named = held.and_then(|held| held.machine.as_deref());
    let named = named.ok_or(Why::NoneHeld)?;
    if !names_a_machine(named) {
        return Err(Why::NameRefused);
    }
    if pack.kept.iter().any(|kept| kept == named) {
        return Err(Why::Kept);
    }
    Ok((pack, named))
}

/// A machine a cordon is wanted on, what it bites for there, and how
/// the machine stands beside the others.
struct Wanted {
    machine: String,
    bites: Vec<Bites>,
    beside: Beside,
}

/// Why no cordon is wanted, and how the machine named stands beside
/// the others where that much was said of it.
type Unwanted = (Why, Option<Beside>);

/// The machine a cordon is wanted on by `latest` and what the node
/// says in `stands`, or why none is.
fn wanted(
    latest: Option<&Reading>,
    stands: &[Stands],
    now: jiff::Timestamp,
) -> Result<Wanted, Unwanted> {
    let (pack, named) = named(latest, now).map_err(|why| (why, None))?;
    let weighed = |one: &&Stands| pack.weighed.contains(&one.machine);
    // The others a cordon bites for are those the verdict was said
    // of: a silent one was counted as no room there, so is none here.
    let saying = pack.saying();
    let says = |one: &&Stands| saying.contains(&one.machine);
    let it = stands
        .iter()
        .filter(weighed)
        .find(|one| one.machine == named);
    let it = it.ok_or((Why::Absent, None))?;
    if it.kept {
        return Err((Why::Kept, None));
    }
    let kit = it.kit.ok_or((Why::KitUnheard, None))?;
    let others = || {
        let other = |one: &&Stands| one.machine != named && one.roomy;
        stands.iter().filter(says).filter(other)
    };
    let newest = stands
        .iter()
        .filter(weighed)
        .filter_map(|one| one.kit)
        .max();
    let beside = Beside {
        newest_kit: newest == Some(kit),
        on_its_kit: others().filter(|one| one.kit == Some(kit)).count(),
        with_a_core_free: others().filter(|one| one.core_free).count(),
    };
    let cloud = beside.newest_kit && beside.on_its_kit > 0;
    let runs = beside.with_a_core_free > 0;
    let bites = [cloud.then_some(Bites::Cloud), runs.then_some(Bites::Runs)];
    let bites: Vec<Bites> = bites.into_iter().flatten().collect();
    if bites.is_empty() {
        return Err((Why::NoBite, Some(beside)));
    }
    Ok(Wanted {
        machine: named.to_owned(),
        bites,
        beside,
    })
}

/// What a packer's pass does as of `now`: which machine its file
/// cordons from here, why, and the file to keep where that changes or
/// is said again. It acts on the `latest` reading a follower kept, on
/// what the node says of the machines it weighs (`stands`) and on the
/// file as it stands (`standing`), and holds nothing between passes.
///
/// A machine is cordoned only while the watch holds one fewer of it
/// in a reading no more than [`FRESH_SECONDS`] from now, it isn't
/// kept, and a cordon bites for something ([`Bites`]); the file is
/// written again each pass it stands, so a reader may tell a loop
/// that stopped by its file's age. It is lifted, by a file naming
/// none, the pass any of that stops.
///
/// At most one machine is cordoned a window, told by the file alone:
/// one that named another machine, or lifted another, within the last
/// ten minutes by its own time lets no other be named, and a lifted
/// one is left as it is until then, so its time stays the time of the
/// lift. The machine a file lifted may be named again at once, so a
/// minute that lifts it costs it that minute. A cordon a window old
/// lapsed when it was last kept, so where none is wanted its lift
/// keeps that time and begins no window. A file that
/// isn't a loop's own, or says a time ahead of now, is replaced by a
/// lifted one, which says the machine a file ahead of now named, and
/// a window is waited from there.
#[must_use]
pub fn act(
    latest: Option<&Reading>,
    stands: &[Stands],
    standing: &Standing,
    now: jiff::Timestamp,
) -> Act {
    let age = |at: jiff::Timestamp| now.duration_since(at).as_secs();
    let written = |kept: &Cordon| {
        let at = kept.at.parse::<jiff::Timestamp>().ok()?;
        (age(at) >= -AHEAD_SECONDS).then_some(at)
    };
    let own = match standing {
        Standing::Kept(kept) => written(kept).map(|at| (kept, at)),
        Standing::None | Standing::Unread => None,
    };
    let unread = own.is_none() && *standing != Standing::None;
    let stood = own.and_then(|(kept, _)| kept.cordoned.first().map(String::as_str));
    let last = stood.or_else(|| own.and_then(|(kept, _)| kept.lifted.as_deref()));
    let lately = own.is_some_and(|(_, at)| age(at) < LAST_SECONDS);
    // What a file ahead of now names: no time to count from, but still
    // the one machine that was cordoned.
    let ahead = match standing {
        Standing::Kept(kept) if own.is_none() => kept.cordoned.first().or(kept.lifted.as_ref()),
        _ => None,
    };
    let lifted = || Cordon::lifting(stood.or(ahead.map(String::as_str)), now);
    let wanted = wanted(latest, stands, now);
    let (cordoned, why, bites, beside, file) = match wanted {
        Ok(wanted) if unread => {
            let beside = Some(wanted.beside);
            (None, Why::Unread, Vec::new(), beside, Some(lifted()))
        }
        Ok(wanted) if last == Some(wanted.machine.as_str()) || !lately => {
            let file = Cordon::of(&wanted.machine, now);
            let Wanted {
                machine,
                bites,
                beside,
            } = wanted;
            (Some(machine), Why::Held, bites, Some(beside), Some(file))
        }
        Ok(wanted) if stood.is_some() => {
            let beside = Some(wanted.beside);
            (None, Why::Another, Vec::new(), beside, Some(lifted()))
        }
        Ok(wanted) => (None, Why::Lately, Vec::new(), Some(wanted.beside), None),
        Err((why, beside)) => {
            // A cordon a window old lapsed when it was last kept, so
            // its lift keeps that time and begins no window.
            let lapsed = own.filter(|_| stood.is_some() && !lately);
            let file = match lapsed {
                Some((_, at)) => Some(Cordon::lifting(stood, at)),
                None => (unread || stood.is_some()).then(lifted),
            };
            (None, why, Vec::new(), beside, file)
        }
    };
    Act {
        at: now.to_string(),
        cordoned,
        why,
        bites,
        beside,
        reading: latest.map(|reading| reading.at.clone()),
        held: latest
            .and_then(|reading| reading.pack.as_ref())
            .and_then(|pack| pack.held.clone()),
        unkept: None,
        file,
    }
}

/// One pass of a packer's loop, as of `now`: what [`act`] decides on
/// the latest reading a follower kept in `balance`, on what the node
/// says of its `machines` and the `kits` it heard, and on `file` as
/// it stands, with the file kept where the pass says to. The node is
/// asked only where the reading names a machine to cordon: a loop
/// whose follower stopped lifts its cordon whether or not the node
/// answers. A file that can't be kept is said in what it answers.
///
/// # Errors
///
/// When the node is asked and doesn't answer: nothing is decided and
/// the file is left as it stood, to lapse by its age.
pub fn pass(
    balance: &Path,
    kits: &placement::Kits,
    machines: &mut dyn FnMut() -> io::Result<Vec<Machine>>,
    file: &Path,
    now: jiff::Timestamp,
) -> io::Result<Act> {
    let latest = fs::read(balance.join(NOW_FILE)).ok();
    let latest = latest.and_then(|whole| serde_json::from_slice::<Reading>(&whole).ok());
    let stands = match latest.as_ref() {
        Some(reading) if named(latest.as_ref(), now).is_ok() => {
            stands(reading, &machines()?, kits, now)
        }
        _ => Vec::new(),
    };
    let mut act = act(latest.as_ref(), &stands, &Cordon::read(file), now);
    let kept = act.file.as_ref().map(|keep| keep.keep(file));
    act.unkept = kept.and_then(Result::err).map(|error| error.to_string());
    Ok(act)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{
        Beside, Bites, Cordon, FRESH_SECONDS, LAST_SECONDS, Standing, Stands, Why, act, pass,
        stands,
    };
    use crate::balance::{HELD_FROM, Reading, WINDOW, Watch, follow, read};
    use crate::declared::Kept;
    use crate::facts::{self, Machine, Readiness, Sources};
    use crate::placement;
    use crate::record::Session;
    use crate::room::{Cores, InHand, Pressure, Room, Takes};

    const NOW: &str = "2026-11-15T23:39:00Z";
    const GIB: u64 = 1 << 30;

    fn now() -> jiff::Timestamp {
        NOW.parse().expect("a time")
    }

    /// A machine that costs money and takes work, of 96 cores and 384
    /// GiB, saying now that its runs in hand `said` this many cores,
    /// that `busy` of its cores are, that `used` GiB of its memory are
    /// and that it `holds` this many sessions.
    fn machine(name: &str, said: u32, busy: f64, used: u64, holds: u32) -> Machine {
        let mut machine = facts::measure(name, &Sources::nowhere());
        machine.state = Readiness::Ready;
        machine.measured_at = NOW.to_owned();
        machine.cpu.cores = Some(96);
        machine.cpu.busy = Some(busy);
        machine.memory = Some(384 * GIB);
        machine.holds = Some(holds);
        machine
            .declared
            .get_or_insert_with(Default::default)
            .costs_money = true;
        machine.room = Some(Room {
            said_at: NOW.to_owned(),
            memory_available: (384 - used) * GIB,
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
            in_hand: Some(InHand {
                running: u32::from(said > 0),
                waiting: 0,
                cores: Cores { said, unsaid: 0 },
                waiting_cores: None,
                turned_away: None,
                memory: None,
                waiting_memory: None,
            }),
            lent: None,
            store_main_age: None,
            lacks: None,
            lacks_unsaid: None,
        });
        machine
    }

    /// `machine` with `cores` and as many GiB of memory, `used` of them.
    fn sized(mut machine: Machine, cores: u32, used: u64) -> Machine {
        let memory = u64::from(cores) * GIB;
        machine.cpu.cores = Some(cores);
        machine.memory = Some(memory);
        machine.room.as_mut().expect("a room").memory_available = memory - used * GIB;
        machine
    }

    /// `machine` under pressure, so over a limit and with no room.
    fn pressed(mut machine: Machine) -> Machine {
        machine.room.as_mut().expect("a room").pressure.cpu = 80.0;
        machine
    }

    fn pack(machines: &[Machine]) -> Value {
        let no_sessions: [Session; 0] = [];
        serde_json::to_value(read(machines, &no_sessions, now())).expect("a reading")["pack"]
            .clone()
    }

    fn verdict(machines: &[Machine]) -> Value {
        pack(machines)["verdict"].clone()
    }

    #[test]
    fn a_reading_says_the_paid_machines_pack_on_one_fewer_with_its_figures() {
        let machines = [
            machine("osprey", 12, 0.125, 100, 3),
            machine("skiff", 0, 0.0, 40, 1),
            // Half its cores busy, past the thirty its runs said.
            machine("tern", 30, 0.5, 120, 5),
        ];
        assert_eq!(
            pack(&machines),
            json!({
                "machines": 3, "weighed": ["osprey", "skiff", "tern"], "roomy": 3,
                "overhead_cores": 96, "overhead_by": "largest",
                "cores": 288, "cores_taken": 60.0,
                "memory": 1152 * GIB, "memory_used": 260 * GIB,
                "emptiest": {
                    "machine": "skiff", "sessions": 1, "cores": 96, "cores_taken": 0.0,
                },
                "verdict": "one_fewer",
            }),
            "sixty cores taken and ninety-six kept free fit in the two that would be left"
        );
        let line = serde_json::to_value(read(&machines, &[], now())).expect("a reading");
        let kept: Reading = serde_json::from_value(line.clone()).expect("a line kept with it");
        assert_eq!(
            serde_json::to_value(kept).expect("a reading"),
            line,
            "a line kept with it said reads back saying the same"
        );
        let mut free = machines.clone();
        for machine in &mut free {
            machine.declared = None;
        }
        assert_eq!(
            pack(&free),
            Value::Null,
            "a realm paying for no machine weighs none"
        );
        let mut older = line;
        older.as_object_mut().expect("a line").remove("pack");
        let older: Reading = serde_json::from_value(older).expect("a line kept before it");
        assert_eq!(older.pack, None, "a line kept before it was said says none");
    }

    #[test]
    fn they_want_one_more_where_the_overhead_isnt_free_or_none_has_room() {
        let pressed = [
            machine("osprey", 60, 0.25, 100, 3),
            machine("skiff", 48, 0.25, 100, 3),
        ];
        assert_eq!(
            (verdict(&pressed), pack(&pressed)["cores_taken"].clone()),
            (json!("one_more"), json!(108.0)),
            "eighty-four cores free between them is less than the ninety-six kept"
        );
        // Cores to spare, and each past the memory a machine with room uses.
        let full = [
            machine("osprey", 0, 0.0, 340, 3),
            machine("skiff", 0, 0.0, 340, 3),
            machine("tern", 0, 0.0, 340, 3),
        ];
        assert_eq!(
            (verdict(&full), pack(&full)["roomy"].clone()),
            (json!("one_more"), json!(0)),
            "none of them has room, whatever cores are free"
        );
        assert_eq!(
            verdict(&[machine("osprey", 12, 0.0, 40, 1)]),
            json!("one_more"),
            "one machine with a run in hand keeps no machine's worth free"
        );
    }

    #[test]
    fn they_stay_as_they_are_between_the_two() {
        let two = [
            machine("osprey", 12, 0.0, 40, 1),
            machine("skiff", 0, 0.0, 40, 1),
        ];
        assert_eq!(
            verdict(&two),
            json!("as_is"),
            "the twelve taken and the ninety-six kept don't fit in the one left"
        );
        // Idle cores, and memory in use that two of them couldn't hold
        // within what a machine with room uses.
        let heavy = [
            machine("osprey", 0, 0.0, 250, 1),
            machine("skiff", 0, 0.0, 250, 1),
            machine("tern", 0, 0.0, 250, 1),
        ];
        assert_eq!(
            (verdict(&heavy), pack(&heavy)["roomy"].clone()),
            (json!("as_is"), json!(3)),
            "memory keeps a machine as cores do"
        );
        let one = [machine("osprey", 0, 0.0, 40, 1)];
        assert_eq!(
            (verdict(&one), pack(&one)["emptiest"].clone()),
            (json!("as_is"), Value::Null),
            "one idle machine is the overhead itself, and has no emptiest to go"
        );
    }

    #[test]
    fn fewer_than_two_saying_their_figures_leave_no_verdict() {
        let mut silent = machine("skiff", 0, 0.0, 40, 1);
        silent.cpu.busy = None;
        let mut no_runs = machine("tern", 0, 0.0, 40, 1);
        no_runs.room.as_mut().expect("a room").in_hand = None;
        let mut old = machine("wren", 0, 0.0, 40, 1);
        old.measured_at = "2026-11-15T23:36:00Z".to_owned();
        let mut no_memory = machine("kestrel", 0, 0.0, 40, 1);
        no_memory.memory = None;
        let machines = [
            machine("osprey", 0, 0.0, 40, 1),
            silent,
            no_runs,
            old,
            no_memory,
        ];
        assert_eq!(
            pack(&machines),
            json!({
                "machines": 5, "roomy": 4,
                "weighed": ["kestrel", "osprey", "skiff", "tern", "wren"],
                "overhead_cores": 96, "overhead_by": "largest",
                "unsaid": [
                    {"machine": "skiff", "lacks": ["busy_share"]},
                    {"machine": "tern", "lacks": ["runs_in_hand"]},
                    {"machine": "wren", "lacks": ["fresh_facts"]},
                    {"machine": "kestrel", "lacks": ["memory"]},
                ],
                "cores": null, "cores_taken": null,
                "memory": null, "memory_used": null,
                "emptiest": null, "verdict": null,
            }),
            "each that doesn't say how busy its cores are, its runs in hand, facts new \
             enough to place by or its memory is named, and nothing is summed over the \
             one that says, which alone packs on none fewer"
        );
        // A machine given a share of its host says only its runs in hand.
        let mut shared = machine("skiff", 4, 0.9, 40, 1);
        shared.cpu.busy = None;
        shared.declared.as_mut().expect("what it declares").cores = Some(8);
        let both = [machine("osprey", 0, 0.0, 40, 1), shared];
        assert_eq!(
            (
                pack(&both)["cores"].clone(),
                pack(&both)["cores_taken"].clone()
            ),
            (json!(104), json!(4.0)),
            "one that declares its cores is weighed by those and what its runs said"
        );
    }

    /// `machine` saying no runs in hand, so unsaid.
    fn silent(mut machine: Machine) -> Machine {
        machine.room.as_mut().expect("a room").in_hand = None;
        machine
    }

    // Wanting one more and staying as they are are of every machine
    // weighed: a silent one may hold the cores the rest are short of,
    // or none, so neither is said of a part.
    #[test]
    fn neither_one_more_nor_as_is_is_said_while_a_machine_is_silent() {
        let wanting = wanting_more("osprey");
        let staying = [
            machine("osprey", 30, 0.3125, 40, 1),
            machine("skiff", 30, 0.3125, 40, 1),
        ];
        assert_eq!(
            (verdict(&wanting), verdict(&staying)),
            (json!("one_more"), json!("as_is")),
            "what each pair says alone"
        );
        for pair in [wanting.to_vec(), staying.to_vec()] {
            let mut machines = pair;
            machines.push(silent(machine("tern", 0, 0.0, 40, 0)));
            let said = pack(&machines);
            assert_eq!(
                (&said["verdict"], &said["cores"], &said["emptiest"]),
                (&Value::Null, &Value::Null, &Value::Null),
                "no verdict of a part but one fewer, and no sums: {said}"
            );
            assert_eq!(said["unsaid"][0]["machine"], "tern", "{said}");
        }
    }

    // A silent machine that shows no cores may be the largest, so
    // the overhead the rest would keep free is unknown: two that say
    // and would fit on one say no verdict beside it.
    #[test]
    fn nothing_is_said_of_those_that_say_while_a_silent_one_shows_no_cores() {
        let mut coreless = silent(machine("tern", 0, 0.0, 40, 0));
        coreless.cpu.cores = None;
        let said = pack(&[
            machine("osprey", 0, 0.0, 40, 3),
            machine("skiff", 0, 0.0, 40, 1),
            coreless,
        ]);
        assert_eq!(
            (&said["overhead_cores"], &said["verdict"], &said["cores"]),
            (&Value::Null, &Value::Null, &Value::Null),
            "{said}"
        );
    }

    // The rest keep free the cores of the largest machine, and a
    // silent one may be it: two that say and would fit on one beside
    // a silent one their own size don't beside one twice it.
    #[test]
    fn a_silent_machine_larger_than_the_rest_has_its_cores_kept_free_among_them() {
        let said = pack(&[
            machine("osprey", 0, 0.0, 40, 3),
            machine("skiff", 0, 0.0, 40, 1),
            sized(silent(machine("kestrel", 0, 0.0, 40, 0)), 192, 40),
        ]);
        assert_eq!(
            (&said["overhead_cores"], &said["verdict"], &said["cores"]),
            (&json!(192), &Value::Null, &Value::Null),
            "{said}"
        );
    }

    /// Three machines, osprey and skiff idle and skiff holding the
    /// fewest sessions, tern with runs in hand: all three fit on two,
    /// and so do the first two on one.
    fn idle_pair_and_tern() -> [Machine; 3] {
        [
            machine("osprey", 0, 0.0, 40, 3),
            machine("skiff", 0, 0.0, 40, 1),
            machine("tern", 30, 0.3125, 120, 5),
        ]
    }

    // A verdict is held of the machines it was said of. One said
    // while a machine was silent was said of the rest, so readings
    // from before that machine spoke count for none of the same.
    #[test]
    fn readings_from_before_a_silent_machine_spoke_count_for_none_of_the_same() {
        let whole = idle_pair_and_tern();
        let [osprey, skiff, tern] = idle_pair_and_tern();
        let part = [osprey, skiff, silent(tern)];
        assert_eq!(pack(&whole)["emptiest"]["machine"], "skiff");
        let mut followed = Followed::seasoned();
        followed.held_after(HELD_FROM / 2, &part);
        assert_eq!(
            followed.held_after(HELD_FROM / 2, &whole),
            unheld(HELD_FROM / 2),
            "eight readings name skiff, and only those of all three count as the same"
        );
    }

    // Joel, 5 December 2026: "We need to get way better at
    // bin-packing these machines". One room of thirty-one saying no
    // runs in hand left home no verdict for any of them (7 December
    // 2026: twenty were silent, each for a keeper a start had ended
    // or a link's end from an old image). Those that say are weighed
    // among themselves, a silent one counted as no room and no load
    // and never the one to go.
    #[test]
    fn those_that_say_pack_on_one_fewer_though_another_is_silent() {
        let machines = [
            machine("osprey", 0, 0.0, 40, 3),
            machine("skiff", 0, 0.0, 40, 1),
            silent(machine("kestrel", 0, 0.0, 40, 0)),
        ];
        assert_eq!(
            pack(&machines),
            json!({
                "machines": 3, "roomy": 3,
                "weighed": ["kestrel", "osprey", "skiff"],
                "overhead_cores": 96, "overhead_by": "largest",
                "unsaid": [{"machine": "kestrel", "lacks": ["runs_in_hand"]}],
                "cores": 192, "cores_taken": 0.0,
                "memory": 2 * 384 * GIB, "memory_used": 80 * GIB,
                "emptiest": {
                    "machine": "skiff", "sessions": 1, "cores": 96, "cores_taken": 0.0,
                },
                "verdict": "one_fewer",
            }),
            "the sums and the one to go are of the two that say; kestrel, which holds \
             the fewest, is named as silent and never as the one to go"
        );
    }

    // The same day: a verdict is acted on only once a watch holds it,
    // so one said of those that say is held as any other is.
    #[test]
    fn a_watch_holds_one_fewer_said_of_those_that_say() {
        let [osprey, skiff, tern] = idle_pair_and_tern();
        let part = [osprey, skiff, silent(tern)];
        let mut followed = Followed::seasoned();
        assert_eq!(
            followed.held_after(HELD_FROM, &part),
            goes("skiff", HELD_FROM),
            "held of the one to go among those that say, in eight readings"
        );
    }

    /// The idle pair beside tern silent: a part that fits on one
    /// fewer, skiff the one to go.
    fn idle_pair_beside_silent_tern() -> [Machine; 3] {
        let [osprey, skiff, tern] = idle_pair_and_tern();
        [osprey, skiff, silent(tern)]
    }

    /// The pair that wants one more beside tern silent: a part short
    /// of the overhead among themselves, of which no verdict is said.
    fn short_pair_beside_silent_tern() -> [Machine; 3] {
        let [osprey, skiff] = wanting_more("skiff");
        let [.., tern] = idle_pair_and_tern();
        [osprey, skiff, silent(tern)]
    }

    // Our council 000155, 7 December 2026: a part short of the
    // overhead says no verdict, since a silent machine may hold the
    // cores, and a watch spared one fewer only on a SAID one more. So
    // two short minutes in ten spared the whole's one fewer and not a
    // part's, where the figures are thinnest and a machine drained in
    // error is the dearer. A reading says its part is short, and a
    // watch spares one fewer on that as on one more.
    #[test]
    fn a_part_short_of_the_overhead_spares_one_fewer_as_a_said_one_more_does() {
        let short = short_pair_beside_silent_tern();
        let idle = idle_pair_beside_silent_tern();
        let mut followed = Followed::seasoned();
        followed.held_after(WINDOW - HELD_FROM, &short);
        assert_eq!(
            followed.held_after(HELD_FROM, &idle),
            unheld(HELD_FROM),
            "eight say one fewer, and two of the ten were short: spared"
        );
        assert_eq!(
            followed.held_after(WINDOW - HELD_FROM, &idle),
            goes("skiff", WINDOW),
            "held once no reading of the ten was short"
        );
        let said = pack(&short);
        assert_eq!(
            (&said["verdict"], &said["short"]),
            (&Value::Null, &json!(true)),
            "no verdict of the part, which is said to be short: {said}"
        );
    }

    // Short is said of a part alone, and of one that is: the whole
    // says one more for it, and a part that isn't short but doesn't
    // fit on one fewer says nothing of it.
    #[test]
    fn only_a_part_without_the_overhead_among_themselves_is_said_short() {
        let short = pack(&short_pair_beside_silent_tern());
        assert_eq!(short["short"], json!(true), "a short part: {short}");
        let whole = pack(&wanting_more("skiff"));
        assert_eq!(
            (&whole["verdict"], &whole["short"]),
            (&json!("one_more"), &Value::Null),
            "{whole}"
        );
        let between = pack(&[
            machine("osprey", 40, 0.25, 100, 3),
            machine("skiff", 40, 0.25, 100, 1),
            silent(machine("tern", 0, 0.0, 40, 5)),
        ]);
        assert_eq!(
            (
                &between["verdict"],
                &between["short"],
                &between["overhead_cores"]
            ),
            (&Value::Null, &Value::Null, &json!(96)),
            "112 cores are free of 96 wanted, and the two don't fit on one: {between}"
        );
        let fits = pack(&idle_pair_beside_silent_tern());
        assert_eq!(
            (&fits["verdict"], &fits["short"]),
            (&json!("one_fewer"), &Value::Null),
            "{fits}"
        );
    }

    // The same council: a watch held a verdict of those that say, so
    // readings from while a silent machine was weighed counted as the
    // same once it was let go, the minute its work lands on the rest,
    // and one made that hadn't yet spoken joined without the count
    // beginning again. A verdict is held of the same machines weighed
    // and the same of them saying.
    #[test]
    fn a_silent_machine_made_or_let_go_has_one_fewer_earn_its_readings_again() {
        let part = idle_pair_beside_silent_tern();
        let [osprey, skiff, _] = idle_pair_and_tern();
        let pair = [osprey, skiff];
        assert_eq!(pack(&pair)["emptiest"]["machine"], "skiff");
        assert_eq!(pack(&part)["emptiest"]["machine"], "skiff");
        let mut followed = Followed::seasoned();
        followed.held_after(HELD_FROM / 2, &part);
        assert_eq!(
            followed.held_after(HELD_FROM / 2, &pair),
            unheld(HELD_FROM / 2),
            "tern let go: only the readings of the two alone count as the same"
        );
        let mut followed = Followed::seasoned();
        followed.held_after(HELD_FROM / 2, &pair);
        assert_eq!(
            followed.held_after(HELD_FROM / 2, &part),
            unheld(HELD_FROM / 2),
            "tern made and silent: only the readings beside it count as the same"
        );
    }

    // The same council: every lack was passed over alike. A machine
    // whose facts are stale or that says no room may be one whose
    // node died while it still reads ready, its sessions about to
    // land on the rest: facts and a room come again within minutes
    // from a machine that is up. So a part is said only past machines
    // heard this minute, which lack a figure and nothing else.
    #[test]
    fn nothing_is_said_of_a_part_beside_a_machine_unheard_this_minute() {
        let beside = |tern: Machine| {
            let [osprey, skiff, _] = idle_pair_and_tern();
            pack(&[osprey, skiff, tern])
        };
        let lacks = |said: &Value, what: &str| {
            let lacks = said["unsaid"][0]["lacks"].as_array().expect("its lacks");
            lacks.contains(&json!(what))
        };
        let mut stale = machine("tern", 0, 0.0, 40, 5);
        stale.measured_at = "2026-11-15T23:30:00Z".to_owned();
        let said = beside(stale);
        assert!(lacks(&said, "fresh_facts"), "{said}");
        assert_eq!(
            (&said["verdict"], &said["cores"], &said["overhead_cores"]),
            (&Value::Null, &Value::Null, &json!(96)),
            "facts nine minutes old: {said}"
        );
        let mut roomless = machine("tern", 0, 0.0, 40, 5);
        roomless.room = None;
        let said = beside(roomless);
        assert!(lacks(&said, "room"), "{said}");
        assert_eq!(
            (&said["verdict"], &said["cores"], &said["overhead_cores"]),
            (&Value::Null, &Value::Null, &json!(96)),
            "no room said: {said}"
        );
    }

    // The same council: a packer's pass judged what a cordon bites
    // for among every machine weighed, so a silent one, which the
    // verdict counted as no room, could be the only other machine a
    // cordon was laid for, and new work was ordered onto a machine
    // whose runs in hand nobody knows. The others a cordon bites for
    // are those the verdict was said of.
    #[test]
    fn a_silent_machine_is_no_other_a_cordon_bites_for() {
        let part = idle_pair_beside_silent_tern();
        let mut followed = Followed::seasoned();
        for _ in 1..HELD_FROM {
            followed.reading(&part);
        }
        let reading = followed.reading(&part);
        let at = reading.at.parse().expect("a time");
        let act_on = |stands: &[Stands]| {
            let act = act(Some(&reading), stands, &Standing::None, at);
            (act.cordoned, act.why, act.beside)
        };
        let beside = |on_its_kit, with_a_core_free| Beside {
            newest_kit: true,
            on_its_kit,
            with_a_core_free,
        };
        let only_tern = [
            stood("osprey", Some(1), true, false),
            stood("skiff", Some(2), true, true),
            stood("tern", Some(2), true, true),
        ];
        assert_eq!(
            act_on(&only_tern),
            (None, Why::NoBite, Some(beside(0, 0))),
            "tern alone is as good, and tern is silent"
        );
        let osprey_too = [
            stood("osprey", Some(2), true, true),
            stood("skiff", Some(2), true, true),
            stood("tern", Some(2), true, true),
        ];
        assert_eq!(
            act_on(&osprey_too),
            (Some("skiff".to_owned()), Why::Held, Some(beside(1, 1))),
            "osprey is as good, and it alone is counted beside skiff"
        );
    }

    // VTE40Q, 7 December 2026: a sentence counts those that say as
    // the machines counted less the silent, where a watch holds a
    // verdict of those weighed by name less the silent. The two are
    // one count: each machine counted is weighed by name, a silent
    // one among them and one that refuses apart.
    #[test]
    fn the_machines_counted_are_those_weighed_by_name() {
        let said = pack(&[
            machine("osprey", 0, 0.0, 40, 3),
            machine("skiff", 0, 0.0, 40, 1),
            silent(machine("kestrel", 0, 0.0, 40, 0)),
            refusing(machine("tern", 0, 0.0, 40, 0)),
        ]);
        let weighed = said["weighed"].as_array().expect("those weighed");
        assert_eq!(said["machines"], json!(weighed.len()), "{said}");
        assert_eq!(said["machines"], 3, "the one that refuses is apart: {said}");
    }

    #[test]
    fn the_emptiest_holds_the_fewest_sessions_then_has_the_fewest_cores_taken() {
        let emptiest = |machines: &[Machine]| pack(machines)["emptiest"]["machine"].clone();
        let mut away = machine("kestrel", 0, 0.0, 40, 0);
        away.state = Readiness::Unreachable;
        let mut free = machine("wren", 0, 0.0, 40, 0);
        free.declared = None;
        let machines = [
            machine("tern", 0, 0.0, 40, 2),
            machine("skiff", 12, 0.0, 40, 2),
            machine("osprey", 0, 0.0, 40, 4),
            away,
            free,
        ];
        assert_eq!(
            (emptiest(&machines), pack(&machines)["machines"].clone()),
            (json!("tern"), json!(3)),
            "of the two holding fewest, the one with no cores taken; one out of reach \
             and one that costs nothing are not weighed"
        );
        let alike = [
            machine("tern", 0, 0.0, 40, 2),
            machine("skiff", 0, 0.0, 40, 2),
        ];
        assert_eq!(emptiest(&alike), json!("skiff"), "alike, the first by name");
        let known = [
            machine("tern", 0, 0.0, 40, 1),
            machine("skiff", 0, 0.0, 40, 0),
        ];
        let sessions: Vec<Session> = ["a", "b"]
            .iter()
            .map(|id| {
                serde_json::from_value(json!({
                    "id": id, "address": id, "machine": "skiff", "groups": [],
                    "state": "idle", "at": NOW,
                }))
                .expect("a session")
            })
            .collect();
        let line = serde_json::to_value(read(&known, &sessions, now())).expect("a reading");
        assert_eq!(
            line["pack"]["emptiest"],
            json!({"machine": "tern", "sessions": 1, "cores": 96, "cores_taken": 0.0}),
            "a machine holds the more of what its node counts and the mesh knows there"
        );
    }

    // The council's round on the first reading: what follows pins what
    // it found untried or wrong.
    #[test]
    fn the_verdict_turns_exactly_where_the_overhead_is_met() {
        let two = |taken| {
            [
                machine("osprey", taken, 0.0, 40, 2),
                machine("skiff", 1, 0.0, 40, 1),
            ]
        };
        assert_eq!(
            (verdict(&two(95)), verdict(&two(96))),
            (json!("as_is"), json!("one_more")),
            "ninety-six free of two machines is the overhead kept, and one fewer is not"
        );
        let three = |taken| {
            [
                machine("osprey", taken, 0.0, 40, 2),
                machine("skiff", 0, 0.0, 40, 1),
                machine("tern", 1, 0.0, 40, 2),
            ]
        };
        assert_eq!(
            (verdict(&three(95)), verdict(&three(96))),
            (json!("one_fewer"), json!("as_is")),
            "ninety-six taken and ninety-six kept fill the two left, and one more doesn't fit"
        );
        // The emptiest by sessions has the work: it still counts.
        let its_own = [
            machine("osprey", 1, 0.0, 40, 2),
            machine("skiff", 96, 0.0, 40, 1),
            machine("tern", 0, 0.0, 40, 2),
        ];
        assert_eq!(
            (
                verdict(&its_own),
                pack(&its_own)["emptiest"]["machine"].clone()
            ),
            (json!("as_is"), json!("skiff")),
            "the work of the one that would go moves to the rest, so it is counted"
        );
        assert_eq!(
            verdict(&[machine("osprey", 0, 0.02, 40, 1)]),
            json!("one_more"),
            "one machine alone wants another once a whole core of it is busy, run or none"
        );
    }

    #[test]
    fn machines_of_unlike_size_keep_the_largest_of_those_left() {
        let small = |name, taken| sized(machine(name, taken, 0.0, 0, 1), 8, 2);
        let large = machine("osprey", 0, 0.0, 0, 0);
        let fits = [large.clone(), small("skiff", 4), small("tern", 4)];
        assert_eq!(
            pack(&fits),
            json!({
                "machines": 3, "weighed": ["osprey", "skiff", "tern"], "roomy": 3,
                "overhead_cores": 96, "overhead_by": "largest",
                "cores": 112, "cores_taken": 8.0,
                "memory": 400 * GIB, "memory_used": 4 * GIB,
                "emptiest": {
                    "machine": "osprey", "sessions": 0, "cores": 96, "cores_taken": 0.0,
                },
                "verdict": "one_fewer",
            }),
            "the largest gone, eight taken and the eight the rest would keep fit in sixteen"
        );
        let tight = [large, small("skiff", 5), small("tern", 4)];
        assert_eq!(
            verdict(&tight),
            json!("as_is"),
            "nine taken and eight kept don't fit in sixteen"
        );
    }

    #[test]
    fn no_machine_with_room_wants_one_more_whatever_fits() {
        let none = [
            pressed(machine("osprey", 0, 0.0, 40, 2)),
            pressed(machine("skiff", 0, 0.0, 40, 1)),
            pressed(machine("tern", 0, 0.0, 40, 2)),
        ];
        // One that costs nothing has room, and is none of theirs.
        let mut free = machine("wren", 0, 0.0, 40, 0);
        free.declared = None;
        let mut with_free = none.to_vec();
        with_free.push(free);
        assert_eq!(
            (verdict(&with_free), pack(&with_free)["roomy"].clone()),
            (json!("one_more"), json!(0)),
            "idle cores that would fit on two, and none of the three has room"
        );
    }

    #[test]
    fn the_only_machine_with_room_is_not_the_one_to_go() {
        let machines = [
            pressed(machine("osprey", 20, 0.0, 40, 3)),
            machine("skiff", 0, 0.0, 40, 0),
            pressed(machine("tern", 20, 0.0, 40, 3)),
        ];
        assert_eq!(
            (
                verdict(&machines),
                pack(&machines)["roomy"].clone(),
                pack(&machines)["emptiest"]["machine"].clone()
            ),
            (json!("as_is"), json!(1), json!("skiff")),
            "forty taken and ninety-six kept fit in the two left, and neither has room"
        );
        let mut roomier = machines.clone();
        roomier[0].room.as_mut().expect("a room").pressure.cpu = 0.0;
        assert_eq!(
            verdict(&roomier),
            json!("one_fewer"),
            "one of those left with room, the emptiest may go"
        );
    }

    #[test]
    fn a_share_no_machine_could_have_is_weighed_within_its_cores() {
        let line = |machines: &[Machine]| {
            let line = serde_json::to_string(&read(machines, &[], now())).expect("a line");
            let kept: Reading = serde_json::from_str(&line).expect("a line kept reads back");
            serde_json::to_value(kept.pack.expect("with its pack")).expect("a part")
        };
        let absurd = machine("skiff", 0, 1e308, 40, 0);
        let over = line(&[machine("osprey", 0, 0.0, 40, 1), absurd]);
        assert_eq!(
            (
                over["cores_taken"].clone(),
                over["emptiest"]["cores_taken"].clone()
            ),
            (json!(96.0), json!(96.0)),
            "more than all its cores busy is all of them, and its line still reads"
        );
        let mut below = machine("skiff", 0, -10.0, 40, 9);
        let room = below.room.as_mut().expect("a room");
        room.in_hand.as_mut().expect("runs in hand").cores.unsaid = 1;
        let under = line(&[
            machine("osprey", 90, 0.0, 40, 1),
            below,
            machine("tern", 90, 0.0, 40, 2),
        ]);
        assert_eq!(
            (under["cores_taken"].clone(), under["verdict"].clone()),
            (json!(180.0), json!("as_is")),
            "fewer than none busy takes nothing back from what the others have taken"
        );
    }

    #[test]
    fn a_pack_this_build_cant_read_leaves_the_rest_of_its_line() {
        let machines = [machine("osprey", 0, 0.0, 40, 1)];
        let mut line = serde_json::to_value(read(&machines, &[], now())).expect("a reading");
        line["pack"]["overhead_by"] = json!("declared");
        let kept: Reading = serde_json::from_value(line.clone()).expect("the line still reads");
        assert_eq!(
            (kept.pack, kept.machines.len(), kept.paid.is_some()),
            (None, 1, true),
            "a word of a later build spoils its part alone, never the loads beside it"
        );
        line["pack"] = json!("packed");
        let kept: Reading = serde_json::from_value(line).expect("the line still reads");
        assert_eq!(kept.pack, None, "as does a part in another shape");
    }

    // Nothing could say a machine must stay, so the emptiest was the
    // one to go whatever it was: the machine a realm's builds are
    // signed on as soon as any other.
    /// `machine` refusing work by a key of its own, as a taint that
    /// says never does.
    fn refusing(mut machine: Machine) -> Machine {
        use crate::declared::{Effect, Taint};
        machine.declared.get_or_insert_with(Default::default).taints = vec![Taint {
            key: "key-held".to_owned(),
            effect: Effect::Never,
            why: "it holds a key".to_owned(),
        }];
        machine
    }

    // A council on the balance's sentences (2026-12-07): a machine
    // that refuses stood `refuses` in its row while the pack counted
    // it as one with room and its free cores as free, so the emptiest
    // could be named to go on room no work is placed in. Placement
    // sends such a machine no work that doesn't tolerate its key, so
    // it isn't among those that take work: it is not weighed, and is
    // named apart.
    #[test]
    fn a_machine_that_refuses_is_not_weighed_and_is_named_apart() {
        // With none refusing, skiff is the one to go and none is named.
        let free = pack(&packing_without("skiff"));
        assert_eq!(free["verdict"], "one_fewer");
        assert_eq!(free["emptiest"]["machine"], "skiff");
        assert!(free.get("refusing").is_none(), "{free}");
        // Refusing, it is no machine to go and no room: the two left
        // are weighed alone, and don't fit on one.
        let [osprey, skiff, tern] = packing_without("skiff");
        let held = pack(&[osprey.clone(), refusing(skiff.clone()), tern.clone()]);
        assert_eq!(held["refusing"], json!(["skiff"]));
        assert_eq!(
            (&held["machines"], &held["weighed"], &held["roomy"]),
            (&json!(2), &json!(["osprey", "tern"]), &json!(2)),
        );
        assert_eq!(
            (&held["cores"], &held["cores_taken"]),
            (&json!(192), &json!(60.0))
        );
        assert_eq!(held["emptiest"]["machine"], "osprey");
        assert_eq!(held["verdict"], "as_is");
        // The only one with room refusing, they want one more.
        let full = pack(&[
            pressed(osprey.clone()),
            refusing(skiff.clone()),
            pressed(tern.clone()),
        ]);
        assert_eq!(
            (&full["roomy"], &full["verdict"]),
            (&json!(0), &json!("one_more"))
        );
        // What one that refuses doesn't say leaves the verdict be.
        let mut quiet = refusing(skiff.clone());
        quiet.room = None;
        let said = pack(&[osprey.clone(), quiet, tern.clone()]);
        assert!(said.get("unsaid").is_none(), "{said}");
        assert_eq!(said["verdict"], "as_is");
        // One that would rather not is weighed as it was.
        let mut rather = refusing(skiff.clone());
        let declared = rather.declared.as_mut().expect("what it declares");
        declared.taints[0].effect = crate::declared::Effect::PreferNot;
        let weighed = pack(&[osprey.clone(), rather, tern.clone()]);
        assert_eq!(
            (&weighed["machines"], &weighed["verdict"]),
            (&json!(3), &json!("one_fewer"))
        );
        assert!(weighed.get("refusing").is_none(), "{weighed}");
    }

    // Our council on what a room lacks (2026-12-07): a room that says
    // a session there would lack a thing takes runs still. The pack
    // weighs where the sessions of a machine to go would land, and
    // none lands there, so it is named apart as any that refuses: its
    // free cores are no room for them.
    #[test]
    fn a_room_that_lacks_a_thing_is_named_apart_though_runs_still_go_there() {
        let [osprey, mut skiff, tern] = packing_without("skiff");
        skiff.room.as_mut().expect("a room").lacks = Some(vec!["delta".to_owned()]);
        let held = pack(&[osprey, skiff, tern]);
        assert_eq!(held["refusing"], json!(["skiff"]));
        assert_eq!(
            (&held["machines"], &held["weighed"], &held["verdict"]),
            (&json!(2), &json!(["osprey", "tern"]), &json!("as_is")),
        );
    }

    // Council 000126: with every machine that costs money refusing no
    // pack was said, so a line read the same as a realm's that pays
    // for none, and named no machine as refusing. It is said, of no
    // machine weighed, with each that refuses named and nothing else.
    #[test]
    fn where_every_paid_machine_refuses_the_pack_names_them_and_weighs_none() {
        let [osprey, skiff, tern] = packing_without("skiff");
        let none = pack(&[refusing(osprey), refusing(skiff), refusing(tern)]);
        assert_eq!(none["refusing"], json!(["osprey", "skiff", "tern"]));
        assert_eq!(
            (&none["machines"], &none["weighed"], &none["roomy"]),
            (&json!(0), &json!([]), &json!(0))
        );
        assert!(none["verdict"].is_null() && none["emptiest"].is_null());
        assert!(none["overhead_cores"].is_null() && none["cores"].is_null());
        assert!(none.get("unsaid").is_none(), "{none}");
        // A realm that pays for no machine still says no pack.
        let mut unpaid = packing_without("skiff");
        for machine in &mut unpaid {
            machine.declared.as_mut().expect("declared").costs_money = false;
        }
        assert!(pack(&unpaid).is_null());
    }

    // Council 000126: a machine kept by its own word that refuses was
    // named in `refusing` alone, though `kept` is where README says to
    // check that its word arrived.
    #[test]
    fn a_kept_machine_that_refuses_is_still_named_as_kept() {
        let [osprey, mut skiff, tern] = packing_without("skiff");
        skiff.declared.as_mut().expect("declared").kept = Kept::Yes;
        let said = pack(&[osprey, refusing(skiff.clone()), tern]);
        assert_eq!(
            (&said["kept"], &said["refusing"], &said["weighed"]),
            (
                &json!(["skiff"]),
                &json!(["skiff"]),
                &json!(["osprey", "tern"])
            )
        );
        // And where it is the only one that costs money.
        let alone = pack(&[refusing(skiff)]);
        assert_eq!(
            (&alone["kept"], &alone["refusing"], &alone["machines"]),
            (&json!(["skiff"]), &json!(["skiff"]), &json!(0))
        );
    }

    // Council 000126: who is named as refusing was held for one ready
    // machine alone. Those named are the machines that would be
    // weighed but for refusing, in order: one not ready, one that
    // costs nothing and one within another are named no more than
    // they would be weighed.
    #[test]
    fn those_named_as_refusing_would_be_weighed_but_for_it_and_are_in_order() {
        let [osprey, skiff, tern] = packing_without("skiff");
        let two = pack(&[
            refusing(tern.clone()),
            osprey.clone(),
            refusing(skiff.clone()),
        ]);
        assert_eq!(two["refusing"], json!(["skiff", "tern"]));
        assert_eq!(two["weighed"], json!(["osprey"]));
        let mut away = refusing(skiff.clone());
        away.state = Readiness::Unreachable;
        let mut free = refusing(skiff.clone());
        free.declared.as_mut().expect("declared").costs_money = false;
        let mut within = refusing(skiff.clone());
        within.declared.as_mut().expect("declared").within = Some(crate::declared::Within {
            machine: "osprey".to_owned(),
            file: "/run/host/said.json".into(),
        });
        for unnamed in [away, free, within] {
            let said = pack(&[osprey.clone(), unnamed, tern.clone()]);
            assert!(said.get("refusing").is_none(), "{said}");
            assert_eq!(said["weighed"], json!(["osprey", "tern"]));
        }
    }

    #[test]
    fn a_machine_declared_kept_is_never_the_one_to_go() {
        let keeping = |kept: &[&str]| {
            let mut machines = packing_without("skiff");
            for machine in &mut machines {
                let declared = machine.declared.as_mut().expect("what it declares");
                if kept.contains(&machine.name.as_str()) {
                    declared.kept = Kept::Yes;
                }
            }
            let pack = pack(&machines);
            (pack["emptiest"]["machine"].clone(), pack["verdict"].clone())
        };
        assert_eq!(
            keeping(&[]),
            (json!("skiff"), json!("one_fewer")),
            "with none kept the emptiest is the one to go"
        );
        assert_eq!(
            keeping(&["skiff"]),
            (json!("osprey"), json!("one_fewer")),
            "a kept machine is passed over for the emptiest of the rest"
        );
        assert_eq!(
            keeping(&["osprey", "skiff", "tern"]),
            (Value::Null, json!("as_is")),
            "with all of them kept none may go, so they stay as they are"
        );
        // Kept, it is still weighed: its work and its room count.
        let mut machines = packing_without("skiff");
        machines[1].declared.as_mut().expect("declared").kept = Kept::Yes;
        let (kept, free) = (pack(&machines), pack(&packing_without("skiff")));
        assert_eq!(
            (
                kept["machines"].clone(),
                kept["cores"].clone(),
                kept["weighed"].clone()
            ),
            (
                free["machines"].clone(),
                free["cores"].clone(),
                free["weighed"].clone()
            ),
            "and a kept machine is weighed as any other"
        );
    }

    /// `machines` with each of `kept` declaring itself kept.
    fn keeping<const N: usize>(mut machines: [Machine; N], kept: &[&str]) -> [Machine; N] {
        for machine in &mut machines {
            if kept.contains(&machine.name.as_str()) {
                machine.declared.as_mut().expect("declared").kept = Kept::Yes;
            }
        }
        machines
    }

    // Every machine tried was the same size, so the verdict read the
    // same whichever went: one worked out for the kept machine passed
    // over, beside the name of another, would have gone unseen.
    #[test]
    fn the_verdict_is_of_the_machine_named_once_a_kept_one_is_passed_over() {
        let named = |machines: &[Machine]| {
            let pack = pack(machines);
            (pack["emptiest"]["machine"].clone(), pack["verdict"].clone())
        };
        // The rest carry their work without skiff, the smallest, and
        // not without osprey, the largest.
        let uneven = || {
            [
                sized(machine("osprey", 12, 0.0, 100, 3), 384, 100),
                sized(machine("skiff", 0, 0.0, 10, 1), 48, 10),
                machine("tern", 30, 0.5, 120, 5),
            ]
        };
        assert_eq!(
            named(&uneven()),
            (json!("skiff"), json!("one_fewer")),
            "with none kept the smallest goes and the rest carry its work"
        );
        assert_eq!(
            named(&keeping(uneven(), &["skiff"])),
            (json!("osprey"), json!("as_is")),
            "with it kept the next is named, and the rest can't carry on without that one"
        );
        assert_eq!(
            named(&keeping(packing_without("skiff"), &["osprey", "skiff"])),
            (json!("tern"), json!("one_fewer")),
            "one machine alone unkept is the one named, though it holds the most"
        );
        let two = [
            machine("osprey", 0, 0.0, 100, 3),
            machine("skiff", 0, 0.0, 40, 1),
        ];
        assert_eq!(
            named(&keeping(two, &["skiff"])),
            (json!("osprey"), json!("one_fewer")),
            "of two with one kept the other may go, the kept one carrying on alone"
        );
    }

    // A host was kept by the word of any record that said it ran
    // within it: a word that lapsed with its guest's node, and one any
    // machine could say of another. A host is kept by its own word.
    #[test]
    fn a_kept_machine_is_weighed_and_said_and_a_guests_word_keeps_no_host() {
        // Kept with work on it, its work and its room still count.
        let free = pack(&packing_without("skiff"));
        let mut kept = pack(&keeping(packing_without("skiff"), &["tern", "osprey"]));
        assert_eq!(
            kept["kept"],
            json!(["osprey", "tern"]),
            "the reading names those kept, in order"
        );
        assert_eq!(
            free.get("kept"),
            None,
            "and says nothing of it with none kept"
        );
        kept.as_object_mut().expect("a pack").remove("kept");
        assert_eq!(kept, free, "kept machines are weighed as any other");

        let mut unsaid = keeping(packing_without("skiff"), &["tern"]);
        unsaid[0].room = None;
        let unsaid = pack(&unsaid);
        assert_eq!(
            (unsaid["kept"].clone(), unsaid["verdict"].clone()),
            (json!(["tern"]), Value::Null),
            "those kept are named though a machine unsaid leaves no verdict"
        );

        let mut guest = machine("wren", 0, 0.0, 10, 0);
        let declared = guest.declared.as_mut().expect("declared");
        declared.kept = Kept::Yes;
        declared.within = Some(crate::declared::Within {
            machine: "osprey".to_owned(),
            file: "/run/host/declared.json".into(),
        });
        let [osprey, skiff, tern] = packing_without("osprey");
        let hosting = pack(&[osprey, skiff, tern, guest]);
        assert_eq!(
            (
                hosting["machines"].clone(),
                hosting.get("kept"),
                hosting["emptiest"]["machine"].clone()
            ),
            (json!(3), None, json!("osprey")),
            "a machine within another isn't weighed and its word keeps no host"
        );
    }

    // A machine named the one to go in eight readings, kept for two
    // and named again was held at once: the two it was kept in were
    // the two a held verdict may miss.
    #[test]
    fn one_fewer_isnt_held_of_a_machine_any_of_the_last_readings_kept() {
        let skiff_goes = packing_without("skiff");
        let skiff_kept = keeping(packing_without("skiff"), &["skiff"]);
        let mut followed = Followed::seasoned();
        assert_eq!(
            followed.held_after(HELD_FROM, &skiff_goes),
            goes("skiff", HELD_FROM),
            "held of the machine named in eight"
        );
        followed.held_after(2, &skiff_kept);
        assert_eq!(
            followed.held(&skiff_goes),
            unheld(WINDOW - 2),
            "named again in eight of ten, it isn't held while two of them kept it"
        );
        assert_eq!(
            followed.held_after(WINDOW - 2, &skiff_goes),
            unheld(WINDOW - 1),
            "nor while one of them did"
        );
        assert_eq!(
            followed.held(&skiff_goes),
            goes("skiff", WINDOW),
            "and is once none of the last ten kept it"
        );
    }

    // A follower started again has none of the readings its last run
    // took, so it held one fewer of a machine in eight of its own
    // though one before them, which it never saw, kept that machine.
    // It names no machine until it has taken ten itself, as many as
    // it looks back over, and each line it holds one off in says how
    // many it has taken.
    #[test]
    fn a_watch_names_no_machine_until_it_has_taken_ten_readings_itself() {
        let skiff_goes = packing_without("skiff");
        let held_off = |taken: usize| json!({"verdict": null, "readings": taken, "taken": taken});
        let mut followed = Followed::default();
        for seen in 1..HELD_FROM {
            assert_eq!(
                followed.held(&skiff_goes),
                unheld(seen),
                "said in only {seen}, one fewer is held off by nothing but that"
            );
        }
        for taken in HELD_FROM..WINDOW {
            assert_eq!(
                followed.held(&skiff_goes),
                held_off(taken),
                "said in {taken}, all it has taken, it names no machine and says why"
            );
        }
        assert_eq!(
            followed.held(&skiff_goes),
            goes("skiff", WINDOW),
            "and names it once it has taken ten"
        );
        assert_eq!(
            Followed::seasoned().held_after(HELD_FROM, &skiff_goes),
            goes("skiff", HELD_FROM),
            "ten that said no verdict are its own no less"
        );
        // What names no machine is held as it was.
        assert_eq!(
            Followed::default().held_after(HELD_FROM, &wanting_more("skiff")),
            json!({"verdict": "one_more", "readings": HELD_FROM}),
            "one more names no machine, so a watch new to its run holds it"
        );
        // Held off for another cause, the line says nothing of this.
        let mut followed = Followed::default();
        followed.held(&keeping(packing_without("skiff"), &["skiff"]));
        assert_eq!(
            followed.held_after(HELD_FROM, &skiff_goes),
            unheld(HELD_FROM),
            "one fewer of a machine a reading kept isn't held, however many it has taken"
        );
        // What it says is how many it took, not how many said the same.
        let mut followed = Followed::default();
        followed.reading(&[]);
        assert_eq!(
            followed.held_after(HELD_FROM, &skiff_goes),
            json!({"verdict": null, "readings": HELD_FROM, "taken": HELD_FROM + 1}),
            "it says how many it has taken, though fewer of them said one fewer"
        );
        // A count begun again is of a watch that has taken none.
        let mut followed = Followed::seasoned();
        followed.held_after(2, &skiff_goes);
        followed.minute -= 4;
        assert_eq!(
            followed.held_after(HELD_FROM, &skiff_goes),
            held_off(HELD_FROM),
            "after a reading dated before the one it follows, it takes its ten again"
        );
        let no_sessions: [Session; 0] = [];
        let mut timeless = read(&skiff_goes, &no_sessions, now());
        timeless.at = "no time".to_owned();
        let mut followed = Followed::seasoned();
        followed.watch.hold(&mut timeless);
        assert_eq!(
            followed.held_after(HELD_FROM, &skiff_goes),
            held_off(HELD_FROM),
            "and after one of no time it says"
        );
        // A line that holds one off reads back saying the same, and a
        // pass acts on it as on any that holds none.
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM - 1, &skiff_goes);
        let reading = followed.reading(&skiff_goes);
        let line = serde_json::to_value(&reading).expect("a reading");
        let kept: Reading = serde_json::from_value(line.clone()).expect("a line kept");
        assert_eq!(
            (
                line["pack"]["held"].clone(),
                serde_json::to_value(&kept).expect("a reading")
            ),
            (held_off(HELD_FROM), line),
            "a line that holds one off reads back saying the same"
        );
        let at = reading.at.parse().expect("a time");
        let act = act(Some(&kept), &alike(), &Standing::None, at);
        assert_eq!(
            (act.cordoned, act.why, act.file),
            (None, Why::NoneHeld, None),
            "and a pass, which reads no `taken`, cordons nothing on it as on any null verdict"
        );
    }

    // Rounds 000093 and 000095: a watch left fewer than eight readings
    // to look back over, as by minutes nobody read, can hold nothing
    // on them, and the minutes it missed are as unseen as those
    // before one new to its run. Its count went on all the same, so a
    // watch that stood silent named a machine on eight readings where
    // one started again waits for ten. The count begins again there.
    #[test]
    fn a_watch_left_fewer_than_eight_readings_begins_its_count_again() {
        let skiff_goes = packing_without("skiff");
        let held_off = |taken: usize| json!({"verdict": null, "readings": taken, "taken": taken});
        // Nine minutes nobody read leave it none of its ten readings,
        // the next being ten minutes after the last; three leave it
        // six, seven with the next.
        for unread in [9, 3] {
            let mut followed = Followed::seasoned();
            followed.minute += unread;
            assert_eq!(
                followed.held_after(HELD_FROM, &skiff_goes),
                held_off(HELD_FROM),
                "{unread} unread: with too few left to look back over, it takes its ten again"
            );
            assert_eq!(
                followed.held(&skiff_goes),
                held_off(HELD_FROM + 1),
                "{unread} unread: saying so in each line it holds one off in"
            );
            assert_eq!(
                followed.held(&skiff_goes),
                goes("skiff", WINDOW),
                "{unread} unread: and names the machine once it has"
            );
        }
        let mut followed = Followed::seasoned();
        // Two: eight are left with the next, as many as hold a verdict.
        followed.minute += 2;
        assert_eq!(
            followed.held_after(HELD_FROM, &skiff_goes),
            goes("skiff", HELD_FROM),
            "two unread minutes leave the count as it was"
        );
    }

    // Round 000097: readings missed here and there thin the ten as one
    // silence does. A watch whose node misses one reading in four is
    // left seven each fourth reading, so its count begins again before
    // it reaches ten, and it names no machine while that lasts.
    #[test]
    fn a_watch_missing_one_reading_in_four_names_no_machine() {
        let skiff_goes = packing_without("skiff");
        let mut followed = Followed::seasoned();
        let mut held_off = 0;
        for _ in 0..8 {
            // One minute nobody read, then three read.
            followed.minute += 1;
            for _ in 0..3 {
                let held = followed.held(&skiff_goes);
                assert_eq!(held["verdict"], Value::Null, "it names none: {held}");
                held_off += usize::from(held.get("taken").is_some());
            }
        }
        assert!(
            held_off > 0,
            "and says, in each line it holds one off in, how short its count is"
        );
    }

    // A pass wrote its file whatever the machine held to go was named,
    // and the node reading it turns away a file naming what could be
    // no machine's name: so the loop said each pass that it cordoned a
    // machine no node kept work off. It names none such, and says why.
    #[test]
    fn a_pass_names_no_machine_whose_name_the_nodes_reader_would_refuse() {
        let (reading, at) = held_of("skiff");
        let named = |name: &str, standing: &Standing| {
            let mut reading = reading.clone();
            let pack = reading.pack.as_mut().expect("a pack");
            for weighed in &mut pack.weighed {
                if weighed == "skiff" {
                    name.clone_into(weighed);
                }
            }
            pack.held.as_mut().expect("held").machine = Some(name.to_owned());
            let stands = [
                stood("osprey", Some(2), true, true),
                stood(name, Some(2), true, true),
                stood("tern", Some(1), true, true),
            ];
            let act = act(Some(&reading), &stands, standing, at);
            let why = serde_json::to_value(act.why).expect("a word");
            (act.cordoned, why, act.file)
        };
        let longest = "s".repeat(64);
        assert_eq!(
            named(&longest, &Standing::None),
            (
                Some(longest.clone()),
                json!("held"),
                Some(Cordon::of(&longest, at))
            ),
            "a name of 64 bytes is one the reader takes, so it is cordoned"
        );
        let refused = [
            "s".repeat(65),
            "skiff one".to_owned(),
            "skiff/one".to_owned(),
            "ski\u{fb00}".to_owned(),
            String::new(),
        ];
        for name in &refused {
            assert_eq!(
                named(name, &Standing::None),
                (None, json!("name_refused"), None),
                "{name:?} is no name the reader takes, so no file names it"
            );
        }
        assert_eq!(
            named("skiff one", &cordoning("osprey", at, 60)),
            (
                None,
                json!("name_refused"),
                Some(Cordon::lifting(Some("osprey"), at))
            ),
            "and a cordon that stood is lifted, as on any pass that names none"
        );
    }

    // The watch spares the machine a reading kept and no other: a
    // realm whose signing machine is kept in every reading still
    // holds one fewer of the emptiest of the rest.
    #[test]
    fn one_fewer_is_held_of_another_machine_while_one_is_kept() {
        let skiff_kept = keeping(packing_without("skiff"), &["skiff"]);
        assert_eq!(
            Followed::seasoned().held_after(HELD_FROM, &skiff_kept),
            goes("osprey", HELD_FROM),
            "held of the emptiest of the rest, which no reading kept"
        );
    }

    // What a reading kept was held inside what it said, so one that
    // said no verdict forgot it, and one more said of the same
    // machines was unheld each time any of them changed its word.
    #[test]
    fn what_a_reading_kept_is_held_apart_from_the_verdict_it_said() {
        let skiff_goes = packing_without("skiff");
        let mut unsaid = keeping(packing_without("skiff"), &["skiff"]);
        unsaid[0].room = None;
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM, &skiff_goes);
        assert_eq!(
            followed.held_after(2, &unsaid),
            unheld(0),
            "a reading with a machine unsaid says no verdict"
        );
        assert_eq!(
            followed.held(&skiff_goes),
            unheld(HELD_FROM),
            "and still tells that it kept the machine, so one fewer isn't held of it"
        );

        let more = wanting_more("skiff");
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM, &more);
        assert_eq!(
            followed.held(&keeping(wanting_more("skiff"), &["osprey"])),
            json!({"verdict": "one_more", "readings": HELD_FROM + 1}),
            "one more is held on, whichever of them is kept or no longer is"
        );
    }

    #[test]
    fn a_machine_within_another_is_weighed_as_its_host_alone() {
        let mut guest = machine("skiff", 0, 0.0, 40, 1);
        guest.declared.as_mut().expect("what it declares").within = Some(
            serde_json::from_value(json!({"machine": "osprey", "file": "/run/host"}))
                .expect("within"),
        );
        // As its node says it: its host's room, and no runs in hand.
        guest.room.as_mut().expect("a room").in_hand = None;
        let machines = [machine("osprey", 0, 0.0, 40, 1), guest];
        assert_eq!(
            pack(&machines),
            json!({
                "machines": 1, "weighed": ["osprey"], "roomy": 1,
                "overhead_cores": 96, "overhead_by": "largest",
                "cores": 96, "cores_taken": 0.0,
                "memory": 384 * GIB, "memory_used": 40 * GIB,
                "emptiest": null,
                "verdict": "as_is",
            }),
            "its cores and memory are its host's, so it adds none and keeps no verdict back"
        );
    }

    #[test]
    fn each_figure_a_machine_doesnt_say_is_named_beside_it() {
        let beside = |silent: Machine| {
            let pack = pack(&[machine("osprey", 0, 0.0, 40, 1), silent]);
            (pack["unsaid"].clone(), pack["verdict"].clone())
        };
        let lacks = |words: &[&str]| (json!([{"machine": "skiff", "lacks": words}]), Value::Null);
        let skiff = || machine("skiff", 0, 0.0, 40, 1);
        let mut ahead = skiff();
        ahead.measured_at = "2026-11-15T23:42:00Z".to_owned();
        assert_eq!(
            beside(ahead),
            lacks(&["fresh_facts"]),
            "facts dated ahead are no newer"
        );
        let mut undated = skiff();
        undated.measured_at = "lately".to_owned();
        assert_eq!(
            beside(undated),
            lacks(&["fresh_facts"]),
            "nor facts at no time it says"
        );
        let mut roomless = skiff();
        roomless.room = None;
        assert_eq!(
            beside(roomless),
            lacks(&["runs_in_hand", "room"]),
            "no room says neither its runs in hand nor its memory in use"
        );
        let mut waiting = skiff();
        let in_hand = waiting.room.as_mut().expect("a room").in_hand.as_mut();
        let in_hand = in_hand.expect("runs in hand");
        in_hand.waiting = 1;
        in_hand.waiting_cores = Some(Cores { said: 0, unsaid: 1 });
        assert_eq!(
            beside(waiting),
            lacks(&["runs_in_hand"]),
            "a run waiting that said no cores"
        );
        let mut shared = skiff();
        shared.declared.as_mut().expect("what it declares").cores = Some(8);
        let in_hand = shared.room.as_mut().expect("a room").in_hand.as_mut();
        in_hand.expect("runs in hand").cores.unsaid = 1;
        assert_eq!(
            beside(shared),
            lacks(&["runs_in_hand"]),
            "a run running that said none, on a machine that counts no cores busy"
        );
        let mut several = skiff();
        several.measured_at = "2026-11-15T23:36:00Z".to_owned();
        several.cpu.busy = Some(f64::NAN);
        several.memory = Some(0);
        assert_eq!(
            beside(several),
            lacks(&["fresh_facts", "busy_share", "memory"]),
            "each thing lacking is said, in the one order"
        );
        let mut coreless = skiff();
        coreless.cpu.cores = None;
        let pack = pack(&[machine("osprey", 0, 0.0, 40, 1), coreless]);
        assert_eq!(
            (pack["unsaid"].clone(), pack["overhead_cores"].clone()),
            (
                json!([{"machine": "skiff", "lacks": ["cores"]}]),
                Value::Null
            ),
            "one that shows no cores may be the largest, so the overhead is unknown"
        );
    }

    /// Three machines whose work fits on two, `first` holding the
    /// fewest sessions, so the one to go.
    fn packing_without(first: &str) -> [Machine; 3] {
        let holds = |name: &str| if name == first { 1 } else { 3 };
        [
            machine("osprey", 12, 0.125, 100, holds("osprey")),
            machine("skiff", 0, 0.0, 40, holds("skiff")),
            machine("tern", 30, 0.5, 120, 5),
        ]
    }

    /// Two machines that want one more, `first` holding the fewer
    /// sessions, so the emptiest.
    fn wanting_more(first: &str) -> [Machine; 2] {
        let holds = |name: &str| if name == first { 1 } else { 3 };
        [
            machine("osprey", 60, 0.25, 100, holds("osprey")),
            machine("skiff", 48, 0.25, 100, holds("skiff")),
        ]
    }

    /// A watch and the minute its next reading is of.
    #[derive(Default)]
    struct Followed {
        watch: Watch,
        minute: i64,
    }

    impl Followed {
        /// The reading of `machines` a minute after the last, as the
        /// watch leaves it.
        fn reading(&mut self, machines: &[Machine]) -> Reading {
            let no_sessions: [Session; 0] = [];
            let mut reading = read(machines, &no_sessions, now());
            self.minute += 1;
            let at = now() + jiff::SignedDuration::from_mins(self.minute);
            reading.at = at.to_string();
            self.watch.hold(&mut reading);
            reading
        }

        /// What the watch holds of the pack as of that reading.
        fn held(&mut self, machines: &[Machine]) -> Value {
            let reading = self.reading(machines);
            serde_json::to_value(&reading).expect("a reading")["pack"]["held"].clone()
        }

        /// A watch that has taken ten readings, each of a realm paying
        /// for no machine, so saying no verdict: one well into its
        /// run, which names a machine as soon as one fewer is held.
        fn seasoned() -> Self {
            let mut followed = Self::default();
            for _ in 0..WINDOW {
                followed.reading(&[]);
            }
            followed
        }

        /// The same, after `times` readings of `machines`, the last
        /// among them.
        fn held_after(&mut self, times: usize, machines: &[Machine]) -> Value {
            for _ in 1..times {
                self.held(machines);
            }
            self.held(machines)
        }
    }

    /// A verdict not held, said in `readings` of the last.
    fn unheld(readings: usize) -> Value {
        json!({"verdict": null, "readings": readings})
    }

    /// One fewer held of `machine`, said in `readings` of the last.
    fn goes(machine: &str, readings: usize) -> Value {
        json!({"verdict": "one_fewer", "machine": machine, "readings": readings})
    }

    // Nothing held a verdict: whatever drains a machine or has one made
    // had only each minute's word, which one run's start or end turns.
    #[test]
    fn a_watch_holds_a_verdict_said_now_and_in_most_of_the_last_readings() {
        let fewer = packing_without("skiff");
        let as_is = [
            machine("osprey", 12, 0.0, 40, 1),
            machine("skiff", 0, 0.0, 40, 1),
        ];
        let mut followed = Followed::seasoned();
        for seen in 1..HELD_FROM {
            assert_eq!(
                followed.held(&fewer),
                unheld(seen),
                "not held while said in only {seen}, and the watch says so"
            );
        }
        assert_eq!(
            followed.held(&fewer),
            goes("skiff", HELD_FROM),
            "held once said in {HELD_FROM}, with the machine that would go"
        );
        assert_eq!(
            followed.held(&as_is),
            unheld(1),
            "a minute that says another holds neither: the old isn't said now, the new not in most"
        );
        assert_eq!(
            followed.held(&fewer),
            goes("skiff", WINDOW - 1),
            "said again it is held again, in the nine of the last ten that said it"
        );
        assert_eq!(
            Followed::default().held_after(HELD_FROM, &as_is),
            json!({"verdict": "as_is", "readings": HELD_FROM}),
            "as they are is held as the others are"
        );
        // The emptiest of the two changes by turns, and one more is of
        // no one machine.
        let mut followed = Followed::default();
        for seen in 1..HELD_FROM {
            let first = if seen % 2 == 0 { "osprey" } else { "skiff" };
            assert_eq!(
                followed.held(&wanting_more(first)),
                unheld(seen),
                "one more isn't held while said in only {seen}"
            );
        }
        assert_eq!(
            followed.held(&wanting_more("osprey")),
            json!({"verdict": "one_more", "readings": HELD_FROM}),
            "and is once said in {HELD_FROM}, whichever is the emptiest, naming no machine"
        );
        assert_eq!(
            followed.held_after(WINDOW + 1, &wanting_more("skiff")),
            json!({"verdict": "one_more", "readings": WINDOW}),
            "in no more readings than the last ten"
        );
    }

    /// The last line `reading` is drawn with, its pack's sentence.
    fn drawn(reading: &Reading) -> String {
        let shown = crate::balance::said(reading, "work", crate::swarm::WHOLE, false);
        let last = shown.trim_end().lines().last().unwrap_or_default();
        last.to_owned()
    }

    /// What a watch counting `readings` saying the same is drawn as.
    fn counts(readings: usize) -> String {
        format!("the watch counts {readings} of its last readings saying the same")
    }

    /// What a verdict said too seldom ends with.
    fn seldom(readings: usize) -> String {
        format!(
            "; not held: {}, and holds nothing on fewer than 8",
            counts(readings)
        )
    }

    // The sentence a person reads under the table is of the reading a
    // follower's watch left. Until 7 December 2026 its cases drew packs
    // set out by hand, one of them a state no watch says, and the one
    // that didn't read only its start and end. Here it is drawn whole
    // from machines weighed and a watch that held them. A verdict said
    // too seldom read "8 of the last 10 hold it", which no watch new
    // to its run holds one fewer on: it says now what the watch
    // counts, and the fewest it holds anything on.
    #[test]
    fn a_followers_reading_is_drawn_with_its_verdict_and_what_its_watch_holds() {
        let fewer = packing_without("skiff");
        let said = "pack: this minute the 3 machines that cost money and take work \
                    fit on one fewer, skiff going first with its 1 session; \
                    60 of their 288 cores are taken, with 96 kept free, \
                    and 23% of their memory is in use";
        let mut followed = Followed::seasoned();
        assert_eq!(
            drawn(&followed.reading(&fewer)),
            format!("{said}{}", seldom(1)),
            "said once, it says what the watch counts and the fewest it holds on"
        );
        for _ in 2..HELD_FROM {
            followed.reading(&fewer);
        }
        assert_eq!(
            drawn(&followed.reading(&fewer)),
            format!("{said}; held: {}", counts(HELD_FROM))
        );
        followed.reading(&wanting_more("skiff"));
        assert_eq!(
            drawn(&followed.reading(&fewer)),
            format!(
                "{said}; not held, though {}: another of them wanted one more \
                 or kept the machine to go",
                counts(9)
            ),
            "a minute that wanted one more spares it, and the reading says so"
        );
        // A watch new to its run holds one fewer on ten readings of
        // its own, so it promises no eight.
        let mut new = Followed::default();
        for seen in 1..HELD_FROM {
            assert_eq!(
                drawn(&new.reading(&fewer)),
                format!("{said}{}", seldom(seen))
            );
        }
        assert_eq!(
            drawn(&new.reading(&fewer)),
            format!(
                "{said}; not held yet: {}, and has taken 8 of the 10 \
                 it holds one fewer on since its count began",
                counts(HELD_FROM)
            )
        );
    }

    // The same reading: "the watch has taken 8 of the 10 readings" was
    // true of a watch new to its run alone. One whose count began
    // again, as after minutes it missed, has taken many more, so the
    // line says since when; and the README says each followed reading
    // says what its watch counts, which this one didn't. A reading the
    // watch can't tell the time of it counts for none, this one
    // neither, and until 7 December 2026 that read "the watch counts
    // 0 of its last readings saying the same" under the verdict the
    // reading said itself.
    #[test]
    fn a_watch_whose_count_began_again_says_what_it_has_taken_since() {
        let fewer = packing_without("skiff");
        let said = "pack: this minute the 3 machines that cost money and take work \
                    fit on one fewer, skiff going first with its 1 session; \
                    60 of their 288 cores are taken, with 96 kept free, \
                    and 23% of their memory is in use";
        let mut followed = Followed::seasoned();
        followed.minute += 30;
        for seen in 1..HELD_FROM {
            assert_eq!(
                drawn(&followed.reading(&fewer)),
                format!("{said}{}", seldom(seen))
            );
        }
        assert_eq!(
            drawn(&followed.reading(&fewer)),
            format!(
                "{said}; not held yet: {}, and has taken 8 of the 10 \
                 it holds one fewer on since its count began",
                counts(HELD_FROM)
            ),
            "a watch well into its run that missed half an hour"
        );
        let no_sessions: [Session; 0] = [];
        let mut timeless = read(&fewer, &no_sessions, now());
        timeless.at = String::new();
        followed.watch.hold(&mut timeless);
        assert_eq!(
            drawn(&timeless),
            format!(
                "{said}; not held: the watch couldn't tell when this was read, \
                 so it counts none and its count begins again"
            )
        );
        assert_eq!(
            drawn(&followed.reading(&fewer)),
            format!("{said}{}", seldom(1)),
            "and it has begun again"
        );
    }

    // The same reading: a watch counts only the readings that said the
    // same verdict of the same machines, naming the same one to go. So
    // one fewer said eight minutes running, of two machines by turns,
    // read "said so in 4 of its readings", as if miscounted; and a
    // verdict held by a watch eight readings old read "of the last 10
    // readings". One machine alone is drawn as a reading makes it.
    #[test]
    fn a_followers_watch_is_said_to_count_readings_saying_the_same() {
        let mut turned = Followed::seasoned();
        for _ in 0..4 {
            turned.reading(&packing_without("skiff"));
        }
        for _ in 1..4 {
            turned.reading(&packing_without("osprey"));
        }
        let line = drawn(&turned.reading(&packing_without("osprey")));
        assert!(
            line.contains("fit on one fewer, osprey going first with its 1 session; ")
                && line.ends_with(&seldom(4)),
            "{line}"
        );
        let as_is = [
            machine("osprey", 12, 0.0, 40, 1),
            machine("skiff", 0, 0.0, 40, 1),
        ];
        let mut young = Followed::default();
        for _ in 1..HELD_FROM {
            young.reading(&as_is);
        }
        assert_eq!(
            drawn(&young.reading(&as_is)),
            format!(
                "pack: this minute the 2 machines that cost money and take work \
                 stay as they are; 12 of their 192 cores are taken, with 96 kept free, \
                 and 10% of their memory is in use; held: {}",
                counts(HELD_FROM)
            ),
            "held of eight readings, it names no ten"
        );
        let alone = [machine("osprey", 12, 0.125, 100, 1)];
        assert_eq!(
            drawn(&Followed::default().reading(&alone)),
            format!(
                "pack: this minute the 1 machine that costs money and takes work \
                 wants one more, since 84 of its 96 cores are free, \
                 fewer than the 96 kept free; 26% of its memory is in use{}",
                seldom(1)
            )
        );
    }

    // What acts on one fewer drains a machine, and on one more has one
    // made: so one fewer is held of one machine, never while a minute
    // of the last ten wanted one more, and a verdict said of other
    // machines than before earns its eight again.
    #[test]
    fn a_verdict_is_held_of_one_machine_to_go_and_of_the_machines_weighed() {
        let (skiff_goes, osprey_goes) = (packing_without("skiff"), packing_without("osprey"));
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM / 2, &skiff_goes);
        assert_eq!(
            followed.held_after(HELD_FROM / 2, &osprey_goes),
            unheld(HELD_FROM / 2),
            "one fewer said in eight, of two machines by turns, is held of neither"
        );
        assert_eq!(
            followed.held_after(HELD_FROM / 2, &osprey_goes),
            goes("osprey", HELD_FROM),
            "and of the one named in eight"
        );
        assert_eq!(
            followed.held(&skiff_goes),
            unheld(2),
            "never of a machine the newest minute doesn't name"
        );
        let mut followed = Followed::default();
        followed.held_after(2, &wanting_more("skiff"));
        assert_eq!(
            followed.held_after(HELD_FROM, &skiff_goes),
            unheld(HELD_FROM),
            "one fewer isn't held while any of the last ten wanted one more"
        );
        assert_eq!(
            followed.held_after(2, &skiff_goes),
            goes("skiff", WINDOW),
            "and is once none of them did"
        );
        assert_eq!(
            followed.held_after(HELD_FROM, &wanting_more("skiff")),
            json!({"verdict": "one_more", "readings": HELD_FROM}),
            "one more is held beside a one fewer: a machine drained in error is the dearer"
        );
        // Three machines, none with room, want one more as two did.
        let full = [
            machine("osprey", 0, 0.0, 340, 3),
            machine("skiff", 0, 0.0, 340, 3),
            machine("tern", 0, 0.0, 340, 3),
        ];
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM, &wanting_more("skiff"));
        assert_eq!(
            (verdict(&full), followed.held(&full)),
            (json!("one_more"), unheld(1)),
            "one more said of three machines isn't held on what was said of two"
        );
        // As many as before, one of them another: skiff gone, tern made.
        let swapped = [
            machine("osprey", 60, 0.25, 100, 3),
            machine("tern", 48, 0.25, 100, 1),
        ];
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM, &wanting_more("skiff"));
        assert_eq!(
            (verdict(&swapped), followed.held(&swapped)),
            (json!("one_more"), unheld(1)),
            "nor of as many machines where one of them is another"
        );
    }

    // A minute that can't say its figures, or weighs no machine, says
    // nothing, so it holds nothing and counts for none; and a minute
    // nobody read is no minute that said it.
    #[test]
    fn a_verdict_is_held_on_no_guess_and_over_no_gap() {
        let osprey_goes = packing_without("osprey");
        let mut unsaid = packing_without("osprey");
        unsaid[2].room.as_mut().expect("a room").in_hand = None;
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM, &osprey_goes);
        let reading = followed.reading(&unsaid);
        let pack = serde_json::to_value(&reading).expect("a reading")["pack"].clone();
        assert_eq!(
            (pack["verdict"].clone(), pack["held"].clone()),
            (Value::Null, unheld(0)),
            "a minute with a machine unsaid says no verdict, so none is held"
        );
        followed.held_after(2, &unsaid);
        assert_eq!(
            followed.held(&osprey_goes),
            unheld(HELD_FROM - 1),
            "and counts for none: with three such, seven of the last ten said it"
        );
        let mut free = packing_without("osprey");
        for machine in &mut free {
            machine.declared = None;
        }
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM, &osprey_goes);
        followed.held_after(2, &free);
        assert!(
            followed.reading(&free).pack.is_none(),
            "a realm paying for no machine has no pack to say a verdict held in"
        );
        assert_eq!(
            followed.held(&osprey_goes),
            unheld(HELD_FROM - 1),
            "and its minutes count for none too"
        );
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM, &osprey_goes);
        // An hour nobody read, as with a node that didn't answer.
        followed.minute += 60;
        assert_eq!(
            followed.held(&osprey_goes),
            unheld(1),
            "a verdict said before a gap is none of the last ten minutes'"
        );
        assert_eq!(
            followed.held_after(HELD_FROM - 1, &osprey_goes),
            json!({"verdict": null, "readings": HELD_FROM, "taken": HELD_FROM}),
            "so eight minutes since say it again, of a watch that takes its ten again"
        );
        assert_eq!(
            followed.held_after(2, &osprey_goes),
            goes("osprey", WINDOW),
            "and it is held once it has"
        );
        let no_sessions: [Session; 0] = [];
        let mut timeless = read(&osprey_goes, &no_sessions, now());
        timeless.at = "no time".to_owned();
        followed.watch.hold(&mut timeless);
        let pack = serde_json::to_value(&timeless).expect("a reading")["pack"].clone();
        assert_eq!(
            (pack["held"].clone(), followed.held(&osprey_goes)),
            (unheld(0), unheld(1)),
            "a reading of no time it says is of no minute, and nothing is held over it"
        );
    }

    // The last readings are those of the ten minutes to the newest, by
    // the time each says, so what is held leaves at most two of those
    // minutes unread; and a reading dated before the one it follows is
    // of a clock set back, which no count is carried over.
    #[test]
    fn a_verdict_is_held_of_the_ten_minutes_to_its_reading_by_their_times() {
        let osprey_goes = packing_without("osprey");
        let mut followed = Followed::seasoned();
        followed.held_after(HELD_FROM - 1, &osprey_goes);
        // Two minutes nobody read: the first is nine minutes back.
        followed.minute += 2;
        assert_eq!(
            followed.held(&osprey_goes),
            goes("osprey", HELD_FROM),
            "held with two of its ten minutes unread"
        );
        let mut followed = Followed::default();
        followed.held_after(HELD_FROM - 1, &osprey_goes);
        // Three: the first is ten minutes back, so not of the last ten.
        followed.minute += 3;
        assert_eq!(
            followed.held(&osprey_goes),
            unheld(HELD_FROM - 1),
            "and not with three, the first reading being ten minutes back"
        );
        let mut followed = Followed::default();
        followed.held_after(4, &osprey_goes);
        followed.held_after(2, &wanting_more("skiff"));
        // The clock goes back three minutes, over those that wanted more.
        followed.minute -= 4;
        assert_eq!(
            followed.held(&osprey_goes),
            unheld(1),
            "a reading dated before the one it follows begins the count again"
        );
        assert_eq!(
            followed.held_after(HELD_FROM - 2, &osprey_goes),
            unheld(HELD_FROM - 1),
            "so none from before it counts, though dated within its ten minutes"
        );
        // Eleven readings half a minute apart, all within ten minutes.
        let no_sessions: [Session; 0] = [];
        let mut watch = Watch::default();
        let mut held = Value::Null;
        for half in 0..=WINDOW {
            let mut reading = read(&wanting_more("skiff"), &no_sessions, now());
            let seconds = 30 * i64::try_from(half).expect("a few");
            reading.at = (now() + jiff::SignedDuration::from_secs(seconds)).to_string();
            watch.hold(&mut reading);
            held = serde_json::to_value(&reading).expect("a reading")["pack"]["held"].clone();
        }
        assert_eq!(
            held,
            json!({"verdict": "one_more", "readings": WINDOW}),
            "readings nearer than a minute are still no more than the last ten"
        );
    }

    // What acts reads the latest line kept, so a follower's line says
    // what its watch holds, and a line kept reads back saying the same.
    #[test]
    fn a_follower_keeps_what_its_watch_holds_in_the_line_and_the_latest() {
        let fewer = packing_without("skiff");
        let no_sessions: [Session; 0] = [];
        let folder = tempfile::tempdir().expect("a folder");
        let day: jiff::civil::Date = "2026-11-15".parse().expect("a day");
        let mut watch = Watch::default();
        for minute in 1..=WINDOW {
            let mut reading = read(&fewer, &no_sessions, now());
            let minutes = i64::try_from(minute).expect("a few minutes");
            reading.at = (now() + jiff::SignedDuration::from_mins(minutes)).to_string();
            let unkept = follow(&mut watch, folder.path(), &mut reading, day);
            assert!(
                matches!(unkept, Ok(None)),
                "the line and the latest are kept"
            );
        }
        let lines = std::fs::read_to_string(folder.path().join("2026-11-15.jsonl"));
        let lines: Vec<Value> = lines
            .expect("the day's file")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a reading a line"))
            .collect();
        let latest = std::fs::read_to_string(folder.path().join("now.json")).expect("the latest");
        let latest: Value = serde_json::from_str(&latest).expect("a reading");
        let newest = lines.last().expect("ten lines").clone();
        assert_eq!(
            (
                lines.len(),
                lines[0]["pack"]["held"].clone(),
                newest["pack"]["held"].clone(),
                newest["held"].is_array(),
                latest == newest,
            ),
            (WINDOW, unheld(1), goes("skiff", WINDOW), true, true),
            "each line says what the watch held then, beside the flags, and the latest is the newest"
        );
        let kept: Reading = serde_json::from_value(newest.clone()).expect("a line kept with it");
        assert_eq!(
            serde_json::to_value(kept).expect("a reading"),
            newest,
            "a line kept with it said reads back saying the same"
        );
        let unread = [
            json!({"verdict": "split", "readings": 3}),
            json!({"verdict": "one_fewer", "machine": "skiff", "readings": 9, "since": 4}),
        ];
        for held in unread {
            let mut later = newest.clone();
            later["pack"]["held"] = held;
            let later: Reading = serde_json::from_value(later).expect("a later build's line");
            let pack = later.pack.expect("its pack");
            assert_eq!(
                (pack.verdict, pack.held, pack.machines),
                (Some(super::Verdict::OneFewer), None, 3),
                "what is held in a word or a part this build doesn't know reads as none"
            );
        }
    }

    // A follower goes on where only the latest can't be kept, and ends
    // where its line can't: the line is what holds the verdict.
    #[test]
    fn a_follower_answers_a_latest_unkept_and_fails_on_a_line_unkept() {
        let fewer = packing_without("skiff");
        let no_sessions: [Session; 0] = [];
        let folder = tempfile::tempdir().expect("a folder");
        let day: jiff::civil::Date = "2026-11-15".parse().expect("a day");
        let staged = format!("now.json.{}.new", std::process::id());
        std::os::unix::fs::symlink("elsewhere", folder.path().join(staged)).expect("a link");
        let mut watch = Watch::default();
        let mut reading = read(&fewer, &no_sessions, now());
        let unkept = follow(&mut watch, folder.path(), &mut reading, day);
        let line = std::fs::read_to_string(folder.path().join("2026-11-15.jsonl"));
        let line: Value = serde_json::from_str(&line.expect("the day's file")).expect("a line");
        assert_eq!(
            (matches!(unkept, Ok(Some(_))), line["pack"]["held"].clone()),
            (true, unheld(1)),
            "a latest that can't be staged is answered, and the line is kept with what is held"
        );
        let a_file = folder.path().join("2026-11-15.jsonl");
        let unkept = follow(&mut watch, &a_file, &mut reading, day);
        assert!(unkept.is_err(), "a line that can't be kept is an error");
    }

    /// The reading a follower keeps once its watch holds one fewer of
    /// `first` among osprey, skiff and tern, and when it was read.
    fn held_of(first: &str) -> (Reading, jiff::Timestamp) {
        let mut followed = Followed::seasoned();
        let machines = packing_without(first);
        for _ in 1..HELD_FROM {
            followed.reading(&machines);
        }
        let reading = followed.reading(&machines);
        let at = reading.at.parse().expect("a time");
        (reading, at)
    }

    /// What the node says of `machine`, not kept: its kit first heard
    /// `kit` minutes in, whether it has room and whether a core of it
    /// is free.
    fn stood(machine: &str, kit: Option<i64>, roomy: bool, core_free: bool) -> Stands {
        Stands {
            machine: machine.to_owned(),
            kit: kit.map(|minutes| now() + jiff::SignedDuration::from_mins(minutes)),
            roomy,
            core_free,
            kept: false,
        }
    }

    /// The loop's file cordoning `machine`, written `seconds` before
    /// `at`.
    fn cordoning(machine: &str, at: jiff::Timestamp, seconds: i64) -> Standing {
        Standing::Kept(Cordon::of(
            machine,
            at - jiff::SignedDuration::from_secs(seconds),
        ))
    }

    /// The loop's file lifting the cordon `last` was under, written
    /// `seconds` before `at`.
    fn lifting(last: Option<&str>, at: jiff::Timestamp, seconds: i64) -> Standing {
        Standing::Kept(Cordon::lifting(
            last,
            at - jiff::SignedDuration::from_secs(seconds),
        ))
    }

    /// Skiff on the newest kit beside osprey on it too and tern on an
    /// older, each with room and a core free.
    fn alike() -> [Stands; 3] {
        [
            stood("osprey", Some(2), true, true),
            stood("skiff", Some(2), true, true),
            stood("tern", Some(1), true, true),
        ]
    }

    // Nothing acted on what a watch held: a session read the verdict and
    // drained a machine by hand. KP0L6A ruled what the loop may do
    // (5b717606) and what a cordon must bite for (38d1bf19): placement
    // orders one cordoned only after its equals, so one laid where no
    // other machine is as good keeps nothing off it.
    #[test]
    fn a_pass_cordons_the_machine_held_to_go_and_says_what_that_bites_for() {
        let (reading, at) = held_of("skiff");
        let cordons = |stands: &[Stands]| {
            let act = act(Some(&reading), stands, &Standing::None, at);
            (act.cordoned, act.why, act.bites, act.file)
        };
        let skiff = Some(Cordon {
            v: 1,
            at: at.to_string(),
            cordoned: vec!["skiff".to_owned()],
            lifted: None,
        });
        let held = |bites: &[Bites]| {
            let cordoned = Some("skiff".to_owned());
            (cordoned, Why::Held, bites.to_vec(), skiff.clone())
        };
        assert_eq!(
            cordons(&alike()),
            held(&[Bites::Cloud, Bites::Runs]),
            "on the newest kit beside another on it with room, and another has a core free"
        );
        let no_cores = [
            stood("osprey", Some(2), true, false),
            stood("skiff", Some(2), true, true),
            stood("tern", Some(1), true, false),
        ];
        assert_eq!(
            cordons(&no_cores),
            held(&[Bites::Cloud]),
            "for cloud work alone where no other has a core free"
        );
        let older = [
            stood("osprey", Some(2), true, true),
            stood("skiff", Some(1), true, true),
            stood("tern", Some(2), true, false),
        ];
        assert_eq!(
            cordons(&older),
            held(&[Bites::Runs]),
            "for runs alone on an older kit, which cloud work passes over already"
        );
        let full = [
            stood("osprey", Some(2), true, true),
            stood("skiff", Some(1), false, false),
        ];
        assert_eq!(
            cordons(&full),
            held(&[Bites::Runs]),
            "judged by the others alone: with no core free itself, it bites once it has one"
        );
    }

    #[test]
    fn a_cordon_that_would_bite_for_nothing_is_not_laid() {
        let (reading, at) = held_of("skiff");
        let act_on = |stands: &[Stands]| {
            let act = act(Some(&reading), stands, &Standing::None, at);
            (act.cordoned, act.why, act.beside, act.file)
        };
        let nothing = |newest_kit, on_its_kit| {
            let beside = Beside {
                newest_kit,
                on_its_kit,
                with_a_core_free: 0,
            };
            (None, Why::NoBite, Some(beside), None)
        };
        let alone = [
            stood("osprey", Some(1), true, false),
            stood("skiff", Some(2), true, true),
            stood("tern", Some(1), true, false),
        ];
        assert_eq!(
            act_on(&alone),
            nothing(true, 0),
            "alone on the newest kit with no core free elsewhere, it takes the work regardless"
        );
        let behind = [
            stood("osprey", Some(1), true, false),
            stood("skiff", Some(1), true, true),
            stood("tern", Some(2), true, false),
        ];
        assert_eq!(
            act_on(&behind),
            nothing(false, 1),
            "on an older kit cloud work passes it already, another on its kit or not"
        );
        let full = [
            stood("osprey", Some(2), false, true),
            stood("skiff", Some(2), true, true),
            stood("wren", Some(2), true, true),
        ];
        assert_eq!(
            act_on(&full),
            nothing(true, 0),
            "one with no room, or that the reading doesn't weigh, is no other to take it"
        );
        let act = act(Some(&reading), &alone, &cordoning("skiff", at, 60), at);
        assert_eq!(
            (act.cordoned, act.why, act.file),
            (None, Why::NoBite, Some(Cordon::lifting(Some("skiff"), at))),
            "and one laid while it bit is lifted"
        );
    }

    #[test]
    fn a_pass_cordons_nothing_on_no_reading_an_old_one_or_no_verdict_held() {
        let (reading, at) = held_of("skiff");
        let secs = jiff::SignedDuration::from_secs;
        let why = |latest: Option<&Reading>, now: jiff::Timestamp| {
            let act = act(latest, &alike(), &Standing::None, now);
            (act.cordoned.is_some(), act.why, act.file.is_some())
        };
        let nothing = |why: Why| (false, why, false);
        assert_eq!(why(None, at), nothing(Why::NoReading));
        assert_eq!(
            why(Some(&reading), at + secs(FRESH_SECONDS)),
            (true, Why::Held, true),
            "a reading two minutes old is acted on"
        );
        assert_eq!(
            why(Some(&reading), at + secs(FRESH_SECONDS + 1)),
            nothing(Why::OldReading),
            "an older one isn't: its follower stopped"
        );
        assert_eq!(
            why(Some(&reading), at - secs(FRESH_SECONDS + 1)),
            nothing(Why::OldReading),
            "nor one read after now, as by a clock set back"
        );
        let mut untimed = reading.clone();
        untimed.at = "lately".to_owned();
        assert_eq!(why(Some(&untimed), at), nothing(Why::OldReading));
        let mut other = reading.clone();
        other.measures = "balance/other".to_owned();
        assert_eq!(
            why(Some(&other), at),
            nothing(Why::NoReading),
            "one under other measures means another thing by its figures"
        );
        let mut followed = Followed::default();
        let first = followed.reading(&packing_without("skiff"));
        let read = first.at.parse().expect("a time");
        assert_eq!(
            why(Some(&first), read),
            nothing(Why::NoneHeld),
            "one fewer said and not yet held cordons nothing"
        );
        let mut as_is = reading.clone();
        let held = as_is.pack.as_mut().and_then(|pack| pack.held.as_mut());
        held.expect("held").verdict = Some(super::Verdict::AsIs);
        assert_eq!(
            why(Some(&as_is), at),
            nothing(Why::NoneHeld),
            "nor does another verdict, whatever machine is said beside it"
        );
        let mut unpacked = reading.clone();
        unpacked.pack = None;
        assert_eq!(why(Some(&unpacked), at), nothing(Why::NoneHeld));
    }

    #[test]
    fn a_machine_kept_or_that_the_node_says_too_little_of_is_never_cordoned() {
        let (reading, at) = held_of("skiff");
        let why = |latest: &Reading, stands: &[Stands]| {
            let act = act(Some(latest), stands, &Standing::None, at);
            (act.cordoned, act.why, act.file)
        };
        let mut kept = reading.clone();
        let pack = kept.pack.as_mut().expect("a pack");
        pack.kept.push("skiff".to_owned());
        assert_eq!(
            why(&kept, &alike()),
            (None, Why::Kept, None),
            "one its reading keeps is never cordoned, whatever a watch held of it"
        );
        let [osprey, skiff, tern] = alike();
        let now_kept = Stands {
            kept: true,
            ..skiff.clone()
        };
        assert_eq!(
            why(&reading, &[osprey.clone(), now_kept, tern.clone()]),
            (None, Why::Kept, None),
            "nor one the node says is kept now, since the reading was read"
        );
        assert_eq!(
            why(&reading, &[osprey.clone(), tern.clone()]),
            (None, Why::Absent, None),
            "nor one the node's machines lack now"
        );
        let mut unweighed = reading.clone();
        let pack = unweighed.pack.as_mut().expect("a pack");
        pack.weighed.retain(|one| one != "skiff");
        assert_eq!(
            why(&unweighed, &alike()),
            (None, Why::Absent, None),
            "nor one its own reading doesn't weigh, whatever the node says of it"
        );
        let unheard = Stands { kit: None, ..skiff };
        assert_eq!(
            why(&reading, &[osprey, unheard, tern]),
            (None, Why::KitUnheard, None),
            "nor one whose kit the node never heard, which may be the newest"
        );
    }

    #[test]
    fn a_cordon_is_lifted_the_pass_its_machine_stops_being_held() {
        let (reading, at) = held_of("skiff");
        let renewed = act(Some(&reading), &alike(), &cordoning("skiff", at, 60), at);
        assert_eq!(
            (renewed.cordoned.as_deref(), renewed.file),
            (Some("skiff"), Some(Cordon::of("skiff", at))),
            "while it is held the file is written again, so its age tells a loop that stopped"
        );
        let mut followed = Followed::default();
        let unheld = followed.reading(&packing_without("skiff"));
        let read: jiff::Timestamp = unheld.at.parse().expect("a time");
        let standing = cordoning("skiff", read, 60);
        let lifted = act(Some(&unheld), &alike(), &standing, read);
        assert_eq!(
            (lifted.cordoned, lifted.why, lifted.file),
            (
                None,
                Why::NoneHeld,
                Some(Cordon::lifting(Some("skiff"), read))
            ),
            "lifted by a file naming none, which says the machine it lifted"
        );
        let stopped = act(None, &[], &standing, read);
        assert_eq!(
            (stopped.why, stopped.file),
            (Why::NoReading, Some(Cordon::lifting(Some("skiff"), read))),
            "and the pass no reading is kept"
        );
        let already = lifting(Some("skiff"), read, 60);
        assert_eq!(
            act(Some(&unheld), &alike(), &already, read).file,
            None,
            "a lifted one is left as it is, so its time stays the time of the lift"
        );
    }

    // Our council 000078 (2026-12-06): a lifted file named nobody, so
    // one minute the node didn't say a machine, or the verdict wasn't
    // said, lifted the cordon and then kept that same machine out for a
    // window, as if it were another.
    #[test]
    fn a_minute_that_lifts_a_cordon_costs_its_machine_that_minute_alone() {
        let (reading, at) = held_of("skiff");
        let mins = jiff::SignedDuration::from_mins;
        let first = act(Some(&reading), &alike(), &Standing::None, at);
        let file = first.file.expect("a file naming skiff");
        let missed = act(Some(&reading), &[], &Standing::Kept(file), at + mins(1));
        assert_eq!(missed.why, Why::Absent, "a minute the node lacks it");
        let file = missed.file.expect("a file lifting it");
        let again = act(
            Some(&reading),
            &alike(),
            &Standing::Kept(file.clone()),
            at + mins(2),
        );
        assert_eq!(
            (again.cordoned.as_deref(), again.why),
            (Some("skiff"), Why::Held),
            "the machine a file lifted is named again the next pass it is held"
        );
        let (other, read) = held_of("osprey");
        assert_eq!(read, at, "read the same minute");
        let another = act(Some(&other), &alike(), &Standing::Kept(file), at + mins(2));
        assert_eq!(
            (another.cordoned, another.why, another.file),
            (None, Why::Lately, None),
            "and no other machine is, within a window of the lift"
        );
    }

    #[test]
    fn at_most_one_machine_is_cordoned_a_window() {
        let (reading, at) = held_of("skiff");
        let passes = |standing: &Standing| {
            let act = act(Some(&reading), &alike(), standing, at);
            (act.cordoned, act.why, act.file)
        };
        let skiff = || {
            let cordoned = Some("skiff".to_owned());
            (cordoned, Why::Held, Some(Cordon::of("skiff", at)))
        };
        assert_eq!(
            passes(&cordoning("osprey", at, 60)),
            (
                None,
                Why::Another,
                Some(Cordon::lifting(Some("osprey"), at))
            ),
            "a file cordoning another is lifted, and the machine held now isn't named yet"
        );
        for last in [Some("osprey"), None] {
            assert_eq!(
                passes(&lifting(last, at, LAST_SECONDS - 1)),
                (None, Why::Lately, None),
                "nor within a window of a lift of {last:?}, the file left as it is"
            );
            assert_eq!(
                passes(&lifting(last, at, LAST_SECONDS)),
                skiff(),
                "it is once a window has passed"
            );
        }
        assert_eq!(
            passes(&cordoning("osprey", at, LAST_SECONDS)),
            skiff(),
            "or once another's cordon is a window old"
        );
        assert_eq!(
            passes(&cordoning("skiff", at, 86_400)),
            skiff(),
            "its own machine is named again however old the file"
        );
    }

    // The window is told by the file alone, so a file that says nothing
    // a pass can trust must not read as no file: it would let a second
    // machine be named at once.
    #[test]
    fn a_file_that_isnt_the_loops_own_begins_a_window_rather_than_none() {
        let (reading, at) = held_of("skiff");
        let passes = |latest: Option<&Reading>, standing: &Standing| {
            let act = act(latest, &alike(), standing, at);
            (act.cordoned, act.why, act.file)
        };
        let replaced = |why: Why| (None, why, Some(Cordon::lifting(None, at)));
        assert_eq!(
            passes(Some(&reading), &Standing::Unread),
            replaced(Why::Unread),
            "replaced by a lifted one written now, and none is named"
        );
        assert_eq!(
            passes(None, &Standing::Unread),
            replaced(Why::NoReading),
            "replaced where nothing is held too, so the next pass reads its own"
        );
        assert_eq!(
            passes(Some(&reading), &lifting(None, at, 0)),
            (None, Why::Lately, None),
            "and a window is waited from there"
        );
        assert_eq!(
            passes(Some(&reading), &cordoning("osprey", at, -31)),
            (None, Why::Unread, Some(Cordon::lifting(Some("osprey"), at))),
            "one written after now, as by a clock set back, is no time to count from"
        );
        let ahead = passes(Some(&reading), &cordoning("skiff", at, -30));
        assert_eq!(
            (ahead.0.as_deref(), ahead.1),
            (Some("skiff"), Why::Held),
            "a clock's slip aside"
        );
    }

    // A clock set back leaves the loop's own file ahead of now. That is
    // no time to count a window from, but the machine it names is still
    // the one that was cordoned, so the lift says it: that machine is
    // named again at once, as after any lift, and no other is.
    #[test]
    fn a_file_ahead_of_now_is_lifted_saying_the_machine_it_named() {
        let (reading, at) = held_of("skiff");
        let passes = |standing: &Standing| {
            let act = act(Some(&reading), &alike(), standing, at);
            (act.cordoned, act.why, act.file)
        };
        let lifted = |last: &str| {
            let file = Cordon::lifting(Some(last), at);
            (None, Why::Unread, Some(file))
        };
        assert_eq!(
            passes(&cordoning("skiff", at, -31)),
            lifted("skiff"),
            "the machine it cordoned"
        );
        assert_eq!(
            passes(&lifting(Some("skiff"), at, -31)),
            lifted("skiff"),
            "or the one it lifted"
        );
        let unheld = |standing: &Standing| act(None, &[], standing, at).file;
        assert_eq!(
            unheld(&cordoning("skiff", at, -31)),
            Some(Cordon::lifting(Some("skiff"), at)),
            "where nothing is held too, as while a follower's readings are ahead with it"
        );
        let next = at + jiff::SignedDuration::from_mins(1);
        let after = |ahead: &Standing| {
            let lift = act(Some(&reading), &alike(), ahead, at).file;
            let stands = Standing::Kept(lift.expect("a lift"));
            let act = act(Some(&reading), &alike(), &stands, next);
            (act.cordoned, act.why)
        };
        assert_eq!(
            after(&cordoning("skiff", at, -31)),
            (Some("skiff".to_owned()), Why::Held),
            "so the machine held is named again the pass after that lift"
        );
        assert_eq!(
            after(&cordoning("osprey", at, -31)),
            (None, Why::Lately),
            "and no other is within a window of it"
        );
    }

    // A file's time is the last pass that kept its cordon, so one a
    // window old lapsed then, whether its loop stopped or its node went
    // that long unanswered. Lifted as of now it would begin a window in
    // which nothing had been cordoned, and left as it stood the file
    // would go on naming a machine its loop says isn't cordoned, so it
    // is lifted as of its own time.
    #[test]
    fn a_cordon_a_window_old_is_lifted_as_of_its_own_time_and_begins_no_window() {
        let (reading, at) = held_of("skiff");
        let lifts = |seconds: i64| act(None, &[], &cordoning("osprey", at, seconds), at).file;
        assert_eq!(
            lifts(LAST_SECONDS - 1),
            Some(Cordon::lifting(Some("osprey"), at)),
            "one within the window is lifted as of now"
        );
        let lapsed = lifts(LAST_SECONDS).expect("a lift");
        let then = at - jiff::SignedDuration::from_secs(LAST_SECONDS);
        assert_eq!(
            lapsed,
            Cordon::lifting(Some("osprey"), then),
            "one a window old as of when it was last kept"
        );
        let next = at + jiff::SignedDuration::from_mins(1);
        let stands = Standing::Kept(lapsed);
        assert_eq!(
            act(None, &[], &stands, next).file,
            None,
            "which is left as it is from there"
        );
        let act = act(Some(&reading), &alike(), &stands, next);
        assert_eq!(
            (act.cordoned.as_deref(), act.why),
            (Some("skiff"), Why::Held),
            "so another machine is named the pass after, with no window to wait"
        );
    }

    #[test]
    fn a_decision_is_said_as_a_line_with_its_figures() {
        let (reading, at) = held_of("skiff");
        let line = |stands: &[Stands]| {
            let act = act(Some(&reading), stands, &Standing::None, at);
            serde_json::to_value(act).expect("a line")
        };
        assert_eq!(
            line(&alike()),
            json!({
                "at": at.to_string(),
                "cordoned": "skiff",
                "why": "held",
                "bites": ["cloud", "runs"],
                "beside": {"newest_kit": true, "on_its_kit": 1, "with_a_core_free": 2},
                "reading": reading.at,
                "held": goes("skiff", HELD_FROM),
            }),
        );
        assert_eq!(
            line(&[]),
            json!({
                "at": at.to_string(),
                "cordoned": null,
                "why": "absent",
                "reading": reading.at,
                "held": goes("skiff", HELD_FROM),
            }),
            "one that cordons none says why, and what was held"
        );
    }

    /// `machine` carrying the kit at `path`.
    fn carrying(mut machine: Machine, path: &str) -> Machine {
        machine.kit = Some(facts::Kit {
            path: path.to_owned(),
            tools: Vec::new(),
            refused: None,
            made: None,
        });
        machine
    }

    #[test]
    fn what_the_node_says_of_each_machine_weighed_is_what_a_pass_reads() {
        let [osprey, skiff, tern] = packing_without("skiff");
        let mut free = machine("wren", 0, 0.0, 40, 1);
        free.declared.as_mut().expect("declared").costs_money = false;
        let mut kept = sized(machine("kestrel", 8, 0.0, 4, 1), 8, 4);
        kept.declared.as_mut().expect("declared").kept = Kept::Yes;
        let mut machines = [
            carrying(osprey, "/kit/new"),
            skiff,
            pressed(carrying(tern, "/kit/old")),
            carrying(kept, "/kit/never"),
            carrying(free, "/kit/new"),
        ];
        let mut kits = placement::Kits::default();
        let mins = jiff::SignedDuration::from_mins;
        let _ = kits.hear(&machines[2..3], now() - mins(9));
        let _ = kits.hear(&machines[..1], now() - mins(5));
        let no_sessions: [Session; 0] = [];
        let reading = read(&machines, &no_sessions, now());
        let never = placement::Kits::default();
        assert_eq!(
            stands(&reading, &machines[..4], &never, now())[0].kit,
            None,
            "a kit this node never heard is of no time"
        );
        let said = |kit: Option<i64>, roomy, core_free, kept| Stands {
            kit: kit.map(|minutes| now() - mins(minutes)),
            roomy,
            core_free,
            kept,
            machine: String::new(),
        };
        let named = |name: &str, said: Stands| Stands {
            machine: name.to_owned(),
            ..said
        };
        assert_eq!(
            stands(&reading, &machines, &kits, now()),
            [
                named("osprey", said(Some(5), true, true, false)),
                named("skiff", said(None, true, true, false)),
                named("tern", said(Some(9), false, true, false)),
                named("kestrel", said(None, true, false, true)),
            ],
            "each weighed, as the node says it: its kit's first hearing, room by the \
             reading, a core free as placement counts those taken, kept by its own \
             word; none not weighed"
        );
        machines[0].state = Readiness::Unreachable;
        assert!(
            !stands(&reading, &machines, &kits, now())[0].roomy,
            "one out of reach since the reading has no room now, whatever the reading said"
        );
    }

    #[test]
    fn a_cordon_is_kept_whole_by_rename_and_read_back() {
        use std::os::unix::fs::PermissionsExt as _;
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cordon.json");
        assert_eq!(Cordon::read(&file), Standing::None, "no file is none");
        let cordon = Cordon::of("skiff", now());
        cordon.keep(&file).expect("kept");
        assert_eq!(
            std::fs::read_to_string(&file).expect("the file"),
            format!("{{\"v\":1,\"at\":\"{NOW}\",\"cordoned\":[\"skiff\"]}}\n"),
            "in the shape a node reads"
        );
        let mode = std::fs::metadata(&file).expect("the file").permissions();
        // Whatever umask the test runs under: the command run under
        // the loosest shows the mode is asked for (`tests/pack.rs`).
        assert_eq!(mode.mode() & 0o022, 0, "its owner's alone to write");
        let lifted = Cordon::lifting(Some("skiff"), now());
        lifted.keep(&file).expect("kept over it");
        assert_eq!(
            std::fs::read_to_string(&file).expect("the file"),
            format!("{{\"v\":1,\"at\":\"{NOW}\",\"cordoned\":[],\"lifted\":\"skiff\"}}\n"),
            "a lifted one names none, and says what it lifted beside"
        );
        assert_eq!(Cordon::read(&file), Standing::Kept(lifted));
        let left = || -> Vec<_> {
            let entries = std::fs::read_dir(folder.path()).expect("the folder");
            let mut names: Vec<_> = entries
                .map(|entry| entry.expect("an entry").file_name())
                .collect();
            names.sort();
            names
        };
        assert_eq!(left(), ["cordon.json"], "nothing is left beside it");
        let staged = format!("cordon.json.{}.new", std::process::id());
        std::os::unix::fs::symlink("elsewhere", folder.path().join(&staged)).expect("a link");
        assert!(
            cordon.keep(&file).is_err(),
            "a link where it stages is refused"
        );
        assert_eq!(
            left(),
            ["cordon.json"],
            "followed nowhere, and not left there"
        );
        assert_eq!(
            Cordon::read(&file),
            Standing::Kept(Cordon::lifting(Some("skiff"), now()))
        );
        let nowhere = folder.path().join("none").join("cordon.json");
        assert!(cordon.keep(&nowhere).is_err(), "no folder to keep it in");
    }

    #[test]
    fn only_a_file_of_this_shape_naming_one_machine_at_most_is_read_as_the_loops() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cordon.json");
        let reads = |whole: &str| {
            std::fs::write(&file, whole).expect("written");
            Cordon::read(&file)
        };
        let said = |v: u32, at: &str, cordoned: &[&str]| {
            json!({"v": v, "at": at, "cordoned": cordoned, "by": "a later build"}).to_string()
        };
        assert_eq!(
            reads(&said(1, NOW, &["skiff"])),
            Standing::Kept(Cordon::of("skiff", now())),
            "its own is read, a part it doesn't know passed over"
        );
        let unread = [
            (said(2, NOW, &["skiff"]), "another shape"),
            (said(1, NOW, &["skiff", "tern"]), "two machines"),
            (said(1, "lately", &["skiff"]), "no time"),
            ("{\"v\":1}".to_owned(), "a part lacking"),
            (
                format!("{}{}", said(1, NOW, &["skiff"]), " ".repeat(4097)),
                "too large, though it reads as far as it is read",
            ),
            (String::new(), "nothing"),
        ];
        for (whole, what) in unread {
            assert_eq!(reads(&whole), Standing::Unread, "{what} is not the loop's");
        }
        assert_eq!(
            Cordon::read(folder.path()),
            Standing::Unread,
            "nor is what can't be read as a file"
        );
    }

    // A follower that stopped leaves its last reading there, growing
    // old, and one that holds nothing names no machine. Neither needs
    // the node, so a node that is down too keeps no cordon from lifting.
    #[test]
    fn a_pass_asks_no_node_where_its_reading_names_no_machine() {
        let folder = tempfile::tempdir().expect("a folder");
        let balance = folder.path().join("balance");
        std::fs::create_dir(&balance).expect("a folder");
        let file = folder.path().join("cordon.json");
        let kits = placement::Kits::default();
        let mut silent = || Err(std::io::Error::other("no node answers"));
        let (held, at) = held_of("skiff");
        let whole = |reading: &Reading| serde_json::to_vec(reading).expect("a reading");
        let mut none_held = held.clone();
        none_held.pack.as_mut().expect("a pack").held = None;
        let old = at + jiff::SignedDuration::from_secs(FRESH_SECONDS + 1);
        let kept = [
            (whole(&held), old, Why::OldReading),
            (whole(&none_held), at, Why::NoneHeld),
            (b"no reading".to_vec(), at, Why::NoReading),
        ];
        for (latest, now, why) in kept {
            std::fs::write(balance.join("now.json"), latest).expect("a latest reading");
            Cordon::of("skiff", at)
                .keep(&file)
                .expect("a cordon standing");
            let act = pass(&balance, &kits, &mut silent, &file, now).expect("no node is asked");
            assert_eq!(
                (act.why, Cordon::read(&file)),
                (why, Standing::Kept(Cordon::lifting(Some("skiff"), now))),
                "the cordon is lifted with no word from the node"
            );
        }
    }

    #[test]
    fn a_pass_reads_what_a_follower_and_the_node_kept_and_keeps_its_file() {
        let folder = tempfile::tempdir().expect("a folder");
        let balance = folder.path().join("balance");
        std::fs::create_dir(&balance).expect("a folder");
        let file = folder.path().join("cordon.json");
        let [osprey, skiff, tern] = packing_without("skiff");
        let machines = [
            carrying(osprey, "/kit/new"),
            carrying(skiff, "/kit/new"),
            carrying(tern, "/kit/new"),
        ];
        let mut kits = placement::Kits::default();
        let _ = kits.hear(&machines, now());
        let asked = std::cell::Cell::new(0);
        let mut says = || {
            asked.set(asked.get() + 1);
            Ok(machines.to_vec())
        };
        let none = pass(&balance, &kits, &mut says, &file, now()).expect("a pass");
        assert_eq!(
            (none.why, file.exists(), asked.get()),
            (Why::NoReading, false, 0),
            "with no reading kept it cordons none, writes no file and asks no node"
        );
        let mut watch = Watch::default();
        let no_sessions: [Session; 0] = [];
        let day = jiff::civil::date(2026, 11, 15);
        let mut at = now();
        // Ten readings, as a watch takes before it names a machine, the
        // first two from before the rooms were heard.
        for minute in 0..WINDOW {
            let minutes = i64::try_from(minute).expect("few") - 2;
            at = now() + jiff::SignedDuration::from_mins(minutes);
            let mut reading = read(&machines, &no_sessions, now());
            reading.at = at.to_string();
            let unkept = follow(&mut watch, &balance, &mut reading, day).expect("followed");
            assert!(unkept.is_none(), "the latest is kept");
        }
        // The pass is seven minutes after the rooms were heard, so no
        // core is counted free and the cordon bites for cloud work alone.
        let act = pass(&balance, &kits, &mut says, &file, at).expect("a pass");
        assert_eq!(
            (act.cordoned.as_deref(), act.why, act.bites, act.reading),
            (
                Some("skiff"),
                Why::Held,
                vec![Bites::Cloud],
                Some(at.to_string())
            ),
            "it acts on the latest reading kept there, by the kits and machines given"
        );
        assert_eq!(
            (Cordon::read(&file), act.unkept, asked.get()),
            (Standing::Kept(Cordon::of("skiff", at)), None, 1),
            "and keeps its file, the node asked once"
        );
        let mut silent = || Err(std::io::Error::other("no node answers"));
        assert!(
            pass(&balance, &kits, &mut silent, &file, at).is_err(),
            "a node that doesn't answer decides nothing"
        );
        assert_eq!(
            Cordon::read(&file),
            Standing::Kept(Cordon::of("skiff", at)),
            "and the file is left to lapse by its age"
        );
        let unheard = placement::Kits::default();
        let act = pass(&balance, &unheard, &mut says, &file, at).expect("a pass");
        assert_eq!(
            (act.why, Cordon::read(&file)),
            (
                Why::KitUnheard,
                Standing::Kept(Cordon::lifting(Some("skiff"), at))
            ),
            "by the kits it is given, lifting what it kept"
        );
        let nowhere = folder.path().join("none").join("cordon.json");
        let act = pass(&balance, &kits, &mut says, &nowhere, at).expect("a pass");
        assert!(
            act.cordoned.is_some() && act.unkept.is_some(),
            "a file that can't be kept is said beside what was decided: {act:?}"
        );
    }

    // Round 000093, F2: a pass asks the name before it asks the node,
    // so for a name it refuses it asks no node and keeps no file.
    #[test]
    fn a_pass_asks_no_node_and_keeps_no_file_for_a_name_it_refuses() {
        let folder = tempfile::tempdir().expect("a folder");
        let balance = folder.path().join("balance");
        std::fs::create_dir(&balance).expect("a folder");
        let file = folder.path().join("cordon.json");
        let [osprey, mut skiff, tern] = packing_without("skiff");
        "skiff one".clone_into(&mut skiff.name);
        let machines = [
            carrying(osprey, "/kit/new"),
            carrying(skiff, "/kit/new"),
            carrying(tern, "/kit/new"),
        ];
        let mut kits = placement::Kits::default();
        let _ = kits.hear(&machines, now());
        let asked = std::cell::Cell::new(0);
        let mut says = || {
            asked.set(asked.get() + 1);
            Ok(machines.to_vec())
        };
        let mut watch = Watch::default();
        let no_sessions: [Session; 0] = [];
        let day = jiff::civil::date(2026, 11, 15);
        let mut at = now();
        for minute in 0..WINDOW {
            let minutes = i64::try_from(minute).expect("few") - 2;
            at = now() + jiff::SignedDuration::from_mins(minutes);
            let mut reading = read(&machines, &no_sessions, now());
            reading.at = at.to_string();
            let unkept = follow(&mut watch, &balance, &mut reading, day).expect("followed");
            assert!(unkept.is_none(), "the latest is kept");
        }
        let act = pass(&balance, &kits, &mut says, &file, at).expect("a pass");
        let why = serde_json::to_value(act.why).expect("a word");
        assert_eq!(
            (act.cordoned, why, file.exists(), asked.get()),
            (None, json!("name_refused"), false, 0),
            "one fewer held of a machine named as no node's reader takes asks no node"
        );
    }
}
