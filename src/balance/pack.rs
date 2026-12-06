//! Whether the realm's machines that cost money could carry their work
//! on one fewer, or want one more, said in every reading of its balance
//! beside what they carry ([`super::Paid`]). A reading says it and
//! nothing here acts on it. A verdict is of its minute alone, so a
//! watch holds the one said now and in most of the last ([`Verdicts`])
//! for whatever drains a machine or has one made, which reads the
//! lines `balance --follow` keeps. A node's own reading as it eases
//! itself carries the part too, made before it marks the machines it
//! hasn't heard again as out of reach, so the two may differ and the
//! lines kept are the ones to read.
//!
//! It weighs the machines that cost money and take work, but for one
//! that runs within another: its cores and memory are its host's, and
//! its host is weighed where it costs money. Their cores, and those
//! taken of them, are counted as a run that names its cores is placed
//! ([`placement::cores_taken`]), so what is weighed here and where a run
//! goes never disagree, each machine's held between none and all of its
//! cores, since one machine's word is summed with the others'; their
//! memory is what each has and what its room says is in use. The
//! overhead is how many cores are kept free between them: the cores of
//! the largest machine weighed, until a realm declares the number, and
//! [`Pack::overhead_by`] says which.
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
//! tried. Otherwise they stay as they are.
//!
//! Never a guess: while any machine weighed doesn't say its figures
//! now, it is named with what it lacks ([`Lacks`]), and the reading
//! sums nothing and says no verdict.
//!
//! Long because its tests, two thirds of it, each set out the figures
//! of a few machines beside the verdict they should give.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use super::{HELD_FROM, Load, ROOM_MEMORY, STALE_SECONDS, WINDOW};
use crate::facts::{Machine, Readiness};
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
    /// How many of them have room by the reading's own lines.
    pub roomy: usize,
    /// The cores kept free between them, none where one of them shows
    /// no cores, since it may be the largest.
    pub overhead_cores: Option<u32>,
    /// Where that number is from.
    pub overhead_by: Overhead,
    /// Those that don't say their figures now, each with what it lacks:
    /// while there are any, nothing below is said.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unsaid: Vec<Unsaid>,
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
    /// The verdict held over the last readings, where a watch follows
    /// them and one is held ([`VerdictHeld`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held: Option<VerdictHeld>,
}

/// A verdict held: said now and in most of the last readings, so
/// whatever acts on it moves on no one minute's word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerdictHeld {
    /// The verdict.
    pub verdict: Verdict,
    /// The machine that would go first, the same each time, where the
    /// verdict is one fewer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// In how many of the last readings it was said.
    pub readings: usize,
}

/// What each of the last [`WINDOW`] readings said of the pack: its
/// verdict and, where that is one fewer, the machine that would go
/// first; none where it said no verdict.
#[derive(Debug, Default)]
pub struct Verdicts(VecDeque<Option<(Verdict, Option<String>)>>);

impl Verdicts {
    /// Takes in what a reading's `pack` says, answering the verdict
    /// held now: the one it says, where at least [`HELD_FROM`] of the
    /// last [`WINDOW`] readings, this one among them, said it, and,
    /// where it is one fewer, named the same machine to go first. A
    /// reading that says no verdict, as one with a machine unsaid or
    /// with no machine that costs money, counts for none, so nothing is
    /// held on a guess. Nothing lingers as a flag does: a verdict the
    /// newest reading doesn't say isn't held, since what acts on one
    /// changes the machines it was said of.
    pub fn take(&mut self, pack: Option<&Pack>) -> Option<VerdictHeld> {
        let said = pack.and_then(|pack| {
            let verdict = pack.verdict?;
            let goes = pack.emptiest.as_ref().map(|one| one.machine.clone());
            Some((verdict, goes.filter(|_| verdict == Verdict::OneFewer)))
        });
        self.0.push_back(said);
        while self.0.len() > WINDOW {
            self.0.pop_front();
        }
        let (verdict, machine) = self.0.back()?.clone()?;
        let same = |one: &&(Verdict, Option<String>)| one.0 == verdict && one.1 == machine;
        let readings = self.0.iter().flatten().filter(same).count();
        (readings >= HELD_FROM).then_some(VerdictHeld {
            verdict,
            machine,
            readings,
        })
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

/// A reading's part as a line kept says it, or none where this build
/// can't read it, as with a word a later build wrote: it spoils its own
/// part, never the loads and the rest of the line beside it.
pub(super) fn or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<Pack>>, D::Error> {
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
/// of them, or nothing where none weighed costs money and takes work.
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
    let counted: Vec<&Machine> = machines.iter().filter(counts).collect();
    if counted.is_empty() {
        return None;
    }
    let roomy = |machine: &Machine| {
        let named = |load: &&Load| load.machine == machine.name;
        loads.iter().find(named).is_some_and(|load| load.room)
    };
    let shown: Option<Vec<u32>> = counted.iter().map(|one| cores_of(one)).collect();
    let largest = shown.and_then(|cores| cores.into_iter().max());
    let mut pack = Pack {
        machines: counted.len(),
        roomy: counted.iter().filter(|one| roomy(one)).count(),
        overhead_cores: largest,
        ..Pack::default()
    };
    let mut weighed = Vec::new();
    for machine in counted {
        match weigh(machine, sessions, roomy(machine), now) {
            Ok(one) => weighed.push(one),
            Err(lacks) => pack.unsaid.push(Unsaid {
                machine: machine.name.clone(),
                lacks,
            }),
        }
    }
    let Some(overhead) = pack.overhead_cores.filter(|_| pack.unsaid.is_empty()) else {
        return Some(pack);
    };
    let sum = |of: fn(&Weighed) -> u64| {
        weighed
            .iter()
            .fold(0_u64, |sum, one| sum.saturating_add(of(one)))
    };
    let cores = u32::try_from(sum(|one| u64::from(one.cores))).unwrap_or(u32::MAX);
    let taken: f64 = weighed.iter().map(|one| one.taken).sum();
    let (memory, used) = (sum(|one| one.memory), sum(|one| one.used));
    let emptiest = emptiest(&weighed);
    let fits = |gone: &Weighed| {
        let rest = || weighed.iter().filter(|one| !std::ptr::eq(*one, gone));
        let kept_free = rest().map(|one| one.cores).max().unwrap_or(0);
        rest().any(|one| one.roomy)
            && taken + f64::from(kept_free) <= f64::from(cores.saturating_sub(gone.cores))
            && within(used, memory.saturating_sub(gone.memory))
    };
    let wants_more = f64::from(cores) - taken < f64::from(overhead) || pack.roomy == 0;
    pack.verdict = Some(if wants_more {
        Verdict::OneMore
    } else if emptiest.is_some_and(fits) {
        Verdict::OneFewer
    } else {
        Verdict::AsIs
    });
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
    Some(pack)
}

/// Whether `machine` is kept: never software's to drain or stop. None
/// is today; a machine's entry in what the realm declares will say so,
/// and this is the one place that reads it.
fn kept(_machine: &Machine) -> bool {
    false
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
/// more and any may be drained.
fn emptiest<'a, 'b>(weighed: &'b [Weighed<'a>]) -> Option<&'b Weighed<'a>> {
    if weighed.len() < 2 {
        return None;
    }
    weighed
        .iter()
        .filter(|one| !kept(one.machine))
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

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::balance::{HELD_FROM, Reading, WINDOW, Watch, read};
    use crate::facts::{self, Machine, Readiness, Sources};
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
            }),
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
                "machines": 3, "roomy": 3,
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
    fn a_machine_that_doesnt_say_its_figures_leaves_no_verdict() {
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
             enough to place by or its memory is named, and nothing is summed over the rest"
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
                "machines": 3, "roomy": 3,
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
                "machines": 1, "roomy": 1,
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

    /// What a watch holds of the pack once it takes in a reading of
    /// `machines`.
    fn held(watch: &mut Watch, machines: &[Machine]) -> Value {
        let no_sessions: [Session; 0] = [];
        let mut reading = read(machines, &no_sessions, now());
        watch.hold(&mut reading);
        serde_json::to_value(&reading).expect("a reading")["pack"]["held"].clone()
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
        let more = [machine("osprey", 12, 0.0, 40, 1)];
        let mut watch = Watch::default();
        for seen in 1..HELD_FROM {
            assert_eq!(
                held(&mut watch, &fewer),
                Value::Null,
                "not held while said in only {seen}"
            );
        }
        let skiff_goes = |readings: usize| json!({"verdict": "one_fewer", "machine": "skiff", "readings": readings});
        assert_eq!(
            held(&mut watch, &fewer),
            skiff_goes(HELD_FROM),
            "held once said in {HELD_FROM}, with the machine that would go"
        );
        assert_eq!(
            held(&mut watch, &as_is),
            Value::Null,
            "a minute that says another holds neither: the old isn't said now, the new not in most"
        );
        assert_eq!(
            held(&mut watch, &fewer),
            skiff_goes(WINDOW - 1),
            "said again it is held again, in the nine of the last ten that said it"
        );
        for seen in 1..HELD_FROM {
            assert_eq!(
                held(&mut watch, &more),
                Value::Null,
                "one more isn't held while said in only {seen}"
            );
        }
        assert_eq!(
            held(&mut watch, &more),
            json!({"verdict": "one_more", "readings": HELD_FROM}),
            "and is once said in {HELD_FROM}, naming no machine"
        );
        for _ in 0..WINDOW {
            held(&mut watch, &more);
        }
        assert_eq!(
            held(&mut watch, &more),
            json!({"verdict": "one_more", "readings": WINDOW}),
            "in no more readings than the last ten"
        );
    }

    // One fewer is of a machine: a verdict said of one machine, then of
    // another, names none to drain; and a minute that can't say its
    // figures says nothing, so it holds nothing and counts for none.
    #[test]
    fn a_verdict_is_held_of_one_machine_to_go_and_on_no_guess() {
        let (skiff_goes, osprey_goes) = (packing_without("skiff"), packing_without("osprey"));
        let mut watch = Watch::default();
        for _ in 0..HELD_FROM / 2 {
            held(&mut watch, &skiff_goes);
        }
        for _ in 1..HELD_FROM / 2 {
            held(&mut watch, &osprey_goes);
        }
        assert_eq!(
            held(&mut watch, &osprey_goes),
            Value::Null,
            "one fewer said in eight, of two machines by turns, is held of neither"
        );
        for _ in 1..HELD_FROM / 2 {
            held(&mut watch, &osprey_goes);
        }
        assert_eq!(
            held(&mut watch, &osprey_goes),
            json!({"verdict": "one_fewer", "machine": "osprey", "readings": HELD_FROM}),
            "and of the one named in eight"
        );
        let mut unsaid = packing_without("osprey");
        unsaid[2].room.as_mut().expect("a room").in_hand = None;
        let no_sessions: [Session; 0] = [];
        let mut reading = read(&unsaid, &no_sessions, now());
        watch.hold(&mut reading);
        let pack = serde_json::to_value(&reading).expect("a reading")["pack"].clone();
        assert_eq!(
            (pack["verdict"].clone(), pack.get("held")),
            (Value::Null, None),
            "a minute with a machine unsaid says no verdict, so none held"
        );
        for _ in 0..2 {
            held(&mut watch, &unsaid);
        }
        assert_eq!(
            held(&mut watch, &osprey_goes),
            Value::Null,
            "and counts for none: with three such, seven of the last ten said it"
        );
        // Until only two of the last ten are minutes that said nothing.
        for _ in 0..6 {
            held(&mut watch, &osprey_goes);
        }
        assert_eq!(
            held(&mut watch, &osprey_goes),
            json!({"verdict": "one_fewer", "machine": "osprey", "readings": HELD_FROM}),
            "so it is held again once eight of them do"
        );
        let mut free = packing_without("osprey");
        for machine in &mut free {
            machine.declared = None;
        }
        assert_eq!(
            held(&mut watch, &free),
            Value::Null,
            "a realm paying for no machine has no pack to hold a verdict of"
        );
    }

    // What acts reads the latest line kept, so the verdict held is in
    // the line, and a line kept reads back saying the same.
    #[test]
    fn a_verdict_held_is_kept_in_the_readings_line_and_read_back() {
        let fewer = packing_without("skiff");
        let no_sessions: [Session; 0] = [];
        let mut watch = Watch::default();
        let mut reading = read(&fewer, &no_sessions, now());
        for _ in 0..HELD_FROM {
            reading = read(&fewer, &no_sessions, now());
            watch.hold(&mut reading);
        }
        let line = serde_json::to_value(&reading).expect("a reading");
        assert_eq!(
            (line["held"].is_array(), line["pack"]["held"].clone()),
            (
                true,
                json!({"verdict": "one_fewer", "machine": "skiff", "readings": HELD_FROM})
            ),
            "in its pack, beside the flags held"
        );
        let kept: Reading = serde_json::from_value(line.clone()).expect("a line kept with it");
        assert_eq!(
            serde_json::to_value(kept).expect("a reading"),
            line,
            "a line kept with it said reads back saying the same"
        );
    }
}
