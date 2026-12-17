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
//! Short of memory is said of the whole machine, and the sessions a
//! node holds can be held to less: where a group they all run below
//! is at its ceiling with all its work stalling, the machine is over
//! its memory with most of its own free ([`shared`]).

use std::fs;
use std::path::Path;

use super::{Limit, Room, felt_from};
use crate::balance::ROOM_PROCESSOR;

mod shared;

/// This machine's room as its own kernel says it, read from `procs`
/// (Linux's `/proc`, or a stand-in for it) and said `at`: the pressure
/// from `pressure/cpu`, `pressure/memory` and `pressure/io`, the memory
/// free from `meminfo`, the load from `loadavg` and the cores from
/// `stat`, the memory of the groups its sessions share from
/// `self/cgroup`, `self/mounts` and those groups' own counts, and
/// the limits it is past judged here by [`crate::balance`]'s lines.
/// It is what a node eases its machine by,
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
    let idle = read("loadavg")
        .zip(read("stat"))
        .is_some_and(|(loadavg, stat)| cores_stand_idle(&loadavg, &stat));
    if idle && let Some(over) = room.over.as_mut() {
        over.retain(|limit| *limit != Limit::Cpu);
    }
    if let Some(over) = room.over.as_mut()
        && !over.contains(&Limit::Memory)
        && shared::spent(procs)
    {
        over.insert(0, Limit::Memory);
    }
    Some(room)
}

/// Whether the machine whose kernel says `loadavg` and `stat` had,
/// over the last minute, less work running or waiting for a core
/// than the half of its cores a machine with room may use. One that
/// says no load, or none of its cores, is not known to: it is judged
/// by its pressure alone.
fn cores_stand_idle(loadavg: &str, stat: &str) -> bool {
    let core = |line: &&str| {
        let named = line.strip_prefix("cpu");
        named.is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
    };
    let cores = u32::try_from(stat.lines().filter(core).count()).ok();
    let minute = loadavg.split_whitespace().next();
    let load = minute.and_then(|minute| minute.parse::<f64>().ok());
    load.zip(cores)
        .is_some_and(|(load, cores)| load < ROOM_PROCESSOR * f64::from(cores))
}

#[cfg(test)]
mod tests;
