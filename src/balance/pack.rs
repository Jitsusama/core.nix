//! Whether the realm's machines that cost money could carry their work
//! on one fewer, or want one more, said in every reading of its balance
//! beside what they carry ([`super::Paid`]). A reading says it and
//! nothing acts on it: whatever drains a machine or has one made reads
//! the lines kept each minute and holds a verdict over several before
//! it moves, so a verdict here is of its minute alone.
//!
//! It weighs the machines that cost money and take work. Their cores,
//! and those taken of them, are counted as a run that names its cores
//! is placed ([`placement::cores_taken`]), so what is weighed here and
//! where a run goes never disagree; their memory is what each has and
//! what its room says is in use. The overhead is how many cores are
//! kept free between them: the cores of the largest machine weighed,
//! until a realm declares the number, and [`Pack::overhead_by`] says
//! which.
//!
//! They want one more where fewer cores than the overhead are free
//! between them, or where none of them has room by the reading's own
//! lines. Otherwise they pack on one fewer where there are two or more
//! and, with the emptiest gone, the cores taken and the overhead still
//! fit in the cores of the rest and the memory in use in
//! [`ROOM_MEMORY`] of theirs. The emptiest is the one holding the
//! fewest sessions, then with the fewest cores taken, then first by
//! name, among those that may be drained ([`kept`]). Otherwise they
//! stay as they are.
//!
//! Never a guess: while any machine weighed doesn't say its figures
//! now, it is named, and the reading sums nothing and says no verdict.

use serde::{Deserialize, Serialize};

use super::Load;
use crate::facts::Machine;
use crate::record::Session;

/// Whether the machines that cost money and take work pack. Each part
/// reads as none where a line doesn't say it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pack {
    /// How many machines are weighed: those that cost money and take
    /// work.
    pub machines: usize,
    /// How many of them have room by the reading's own lines.
    pub roomy: usize,
    /// The cores kept free between them.
    pub overhead_cores: u32,
    /// Where that number is from.
    pub overhead_by: Overhead,
    /// Those that don't say their figures now: while there are any,
    /// nothing below is said.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unsaid: Vec<String>,
    /// The cores work may use on all of them.
    pub cores: Option<u32>,
    /// How many of those are taken, to a hundredth of a core.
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

/// The machine that would be drained first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Emptiest {
    /// The machine.
    pub machine: String,
    /// The sessions it holds, which would move.
    pub sessions: usize,
    /// The cores work may use on it.
    pub cores: u32,
    /// How many of those are taken, to a hundredth of a core.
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

/// Whether `machines` that cost money and take work pack as of `now`,
/// with the `sessions` the mesh knows and the `loads` this reading made
/// of them, or nothing where none costs money and takes work.
pub(super) fn read(
    _machines: &[Machine],
    _sessions: &[Session],
    _loads: &[Load],
    _now: jiff::Timestamp,
) -> Option<Pack> {
    None
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::balance::{Reading, read};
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
                "unsaid": ["skiff", "tern", "wren", "kestrel"],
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
}
