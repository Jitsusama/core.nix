//! The machines the pack's cases weigh: one that costs money and
//! takes work, the same of another size, and the same under pressure.

use super::{GIB, NOW};
use crate::facts::{self, Machine, Readiness, Sources};
use crate::room::{Cores, InHand, Pressure, Room, Takes};

/// The cores [`machine`] has until [`sized`] gives it others.
const CORES: u32 = 96;

/// The share of `cores` that reads as `taken` of them busy, counted
/// whole: half a core past them, so no rounding reads one fewer.
fn share(taken: u32, cores: u32) -> f64 {
    (f64::from(taken) + 0.5) / f64::from(cores)
}

/// A machine that costs money and takes work, of 96 cores and 384
/// GiB, saying now that its runs in hand `said` this many cores,
/// that `busy` of its cores are, that `used` GiB of its memory are
/// and that it `holds` this many sessions.
///
/// Such a machine is weighed by the cores it measures busy, and what
/// its runs said counts for nothing ([`crate::placement::cores_taken`]),
/// so it shows as many busy as its runs said where `busy` is fewer:
/// a case that gives it runs of so many cores means so many taken,
/// and one of 48 or more has no room either, as a machine so busy
/// has none. [`using`] gives it runs that use less than they said.
pub(super) fn machine(name: &str, said: u32, busy: f64, used: u64, holds: u32) -> Machine {
    let mut machine = facts::measure(name, &Sources::nowhere());
    machine.state = Readiness::Ready;
    machine.measured_at = NOW.to_owned();
    machine.cpu.cores = Some(CORES);
    machine.cpu.busy = Some(if said > 0 {
        busy.max(share(said, CORES))
    } else {
        busy
    });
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

/// `machine` busy on `busy` of its cores and no more, whatever its
/// runs said: one whose runs asked more than they use, as most do.
pub(super) fn using(mut machine: Machine, busy: u32) -> Machine {
    let cores = machine.cpu.cores.unwrap_or(CORES);
    machine.cpu.busy = Some(if busy > 0 { share(busy, cores) } else { 0.0 });
    machine
}

/// `machine` saying this many heavy runs `running` and `waiting`,
/// each waiting one having said a core.
pub(super) fn in_hand(mut machine: Machine, running: u32, waiting: u32) -> Machine {
    let room = machine.room.as_mut().expect("a room");
    let runs = room.in_hand.as_mut().expect("runs in hand");
    (runs.running, runs.waiting) = (running, waiting);
    runs.waiting_cores = Some(Cores {
        said: waiting,
        unsaid: 0,
    });
    machine
}

/// `machine` with `cores` and as many GiB of memory, `used` of them,
/// as many of its cores busy as were before.
pub(super) fn sized(mut machine: Machine, cores: u32, used: u64) -> Machine {
    let memory = u64::from(cores) * GIB;
    let was = f64::from(machine.cpu.cores.unwrap_or(CORES));
    machine.cpu.busy = machine.cpu.busy.map(|busy| busy * was / f64::from(cores));
    machine.cpu.cores = Some(cores);
    machine.memory = Some(memory);
    machine.room.as_mut().expect("a room").memory_available = memory - used * GIB;
    machine
}

/// `machine` under pressure, so over a limit and with no room.
pub(super) fn pressed(mut machine: Machine) -> Machine {
    machine.room.as_mut().expect("a room").pressure.cpu = 80.0;
    machine
}
