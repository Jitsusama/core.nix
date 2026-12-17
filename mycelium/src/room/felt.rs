//! This machine's room as its own kernel says it, and whether the
//! pressure on its processors is the machine's.
//!
//! The kernel's pressure is machine-wide and counts a task held back
//! by a cap of its own: a run kept to its share of the cores stalls
//! there while cores beside it stand idle, which is no crowd a new
//! session would feel. So a machine pressed on its processors is
//! over them only where its load of the last minute is at the half
//! of its cores a machine with room may use
//! ([`crate::balance::ROOM_PROCESSOR`]), as it is over its memory
//! only where it is short of it. A task the kernel holds back at a
//! cap is in no load, so the load says the cores that work wants and
//! may have. The load is slower than the pressure: a machine filled
//! all at once is over some tens of seconds later than it is
//! pressed, and is over no longer as soon as it is pressed no more.
//!
//! A machine with more work than cores is over them whatever its
//! pressure says: tasks that sleep on memory they are kept from
//! wait on no processor, and are in the load. So where the load of
//! the last minute is at the machine's cores its node judges its
//! processors saturated and the machine over them, and eases it
//! after two such looks on end, not the minutes a pressure must
//! hold ([`crate::carry::ease`]).

use std::fs;
use std::path::Path;

use super::{Limit, Room, felt_from};
use crate::balance::ROOM_PROCESSOR;

/// The load of the last minute, for each core, from which a machine's
/// processors are saturated: as much work running or waiting as it
/// has cores.
const SATURATED: f64 = 1.0;

/// This machine's room as its own kernel says it, read from `procs`
/// (Linux's `/proc`, or a stand-in for it) and said `at`: the pressure
/// from `pressure/cpu`, `pressure/memory` and `pressure/io`, the memory
/// free from `meminfo`, the load from `loadavg` and the cores from
/// `stat`, and the limits it is past judged here by
/// [`crate::balance`]'s lines, its processors saturated and the
/// machine over them where its load is at its cores, whatever its
/// pressure. It is what a node eases its machine by,
/// since a queue's record is a file any session can write, and none of
/// it is. A machine whose kernel says none of it, as a Mac's, has no room
/// felt, so its node never judges it over. It takes nothing, since a
/// session carried by it is no build or VM test.
#[must_use]
pub fn felt(procs: &Path, at: &str) -> Option<Room> {
    // A file that can't be read is one its kernel doesn't say: with
    // no pressure or memory said the machine has no room felt, and
    // with no load or cores said it is judged by its pressure alone.
    let read = |name: &str| fs::read_to_string(procs.join(name)).ok();
    let mut room = felt_from(
        &read("pressure/cpu")?,
        &read("pressure/memory")?,
        &read("pressure/io")?,
        &read("meminfo")?,
        at,
    )?;
    let load = read("loadavg")
        .zip(read("stat"))
        .and_then(|(loadavg, stat)| load_a_core(&loadavg, &stat));
    let idle = load.is_some_and(|load| load < ROOM_PROCESSOR);
    if idle && let Some(over) = room.over.as_mut() {
        over.retain(|limit| *limit != Limit::Cpu);
    }
    let saturated = load.is_some_and(|load| load >= SATURATED);
    if saturated
        && let Some(over) = room.over.as_mut()
        && !over.contains(&Limit::Cpu)
    {
        over.push(Limit::Cpu);
    }
    room.saturated = saturated.then_some(true);
    Some(room)
}

/// The work the machine whose kernel says `loadavg` and `stat` had
/// running or waiting for a core over the last minute, for each of
/// its cores: under [`ROOM_PROCESSOR`] its cores stand idle, and
/// from [`SATURATED`] it has more work than cores. None where it
/// says no load, or none of its cores: it is judged by its pressure
/// alone.
fn load_a_core(loadavg: &str, stat: &str) -> Option<f64> {
    let core = |line: &&str| {
        let named = line.strip_prefix("cpu");
        named.is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
    };
    let cores = u32::try_from(stat.lines().filter(core).count()).ok();
    let cores = cores.filter(|cores| *cores > 0)?;
    let minute = loadavg.split_whitespace().next()?;
    Some(minute.parse::<f64>().ok()? / f64::from(cores))
}
