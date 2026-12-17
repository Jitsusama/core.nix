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
//! pressure of the last ten seconds says: tasks that sleep on
//! memory they are kept from wait on no processor, and are in the
//! load. So is a task the kernel holds asleep on a disk, as a
//! large build's writes hold many, which wants no core: a hundred
//! of those beside idle cores crowd no machine. So where the load
//! of the last minute is at the machine's cores and its kernel
//! says work stalled through half that minute ([`work_stalled`]),
//! its node judges its processors saturated and the machine over
//! them, and eases it after two such looks on end, not the minutes
//! a pressure must hold ([`crate::carry::ease`]). A machine whose
//! kernel says no minute of its stalls is judged by its load alone.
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

/// The load of the last minute, for each core, from which a machine's
/// processors are saturated: as much work running or waiting as it
/// has cores.
const SATURATED: f64 = 1.0;

/// The share of the last minute, in percent, from which a machine's
/// work stalled through it: half of it.
const STALLED: f64 = 50.0;

/// This machine's room as its own kernel says it, read from `procs`
/// (Linux's `/proc`, or a stand-in for it) and said `at`: the pressure
/// from `pressure/cpu`, `pressure/memory` and `pressure/io`, the memory
/// free from `meminfo`, the load from `loadavg` and the cores from
/// `stat`, the memory of the groups its sessions share from
/// `self/cgroup`, `self/mounts` and those groups' own counts, and
/// the limits it is past judged here by [`crate::balance`]'s lines,
/// its processors saturated and the machine over them where its
/// load is at its cores and its work stalled ([`work_stalled`]),
/// whatever its pressure of the last ten seconds. It is what a node
/// eases its machine by,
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
    let loaded = load.is_some_and(|load| load >= SATURATED);
    let saturated = loaded && work_stalled(&room) != Some(false);
    if saturated
        && let Some(over) = room.over.as_mut()
        && !over.contains(&Limit::Cpu)
    {
        over.push(Limit::Cpu);
    }
    room.saturated = saturated.then_some(true);
    if let Some(over) = room.over.as_mut()
        && !over.contains(&Limit::Memory)
        && shared::spent(procs)
    {
        over.insert(0, Limit::Memory);
    }
    Some(room)
}

/// Whether `room`'s kernel says work stalled through [`STALLED`] of
/// the last minute: some of it waiting on a processor, or all of it
/// at once on memory. None where neither did and it doesn't say
/// both, so a load at the cores beside it is judged alone: a task
/// asleep on a disk is in the load and in neither stall.
#[must_use]
pub fn work_stalled(room: &Room) -> Option<bool> {
    let through = |minute: Option<f64>| minute.map(|share| share >= STALLED);
    match (through(room.cpu_minute), through(room.memory_full_minute)) {
        (Some(true), _) | (_, Some(true)) => Some(true),
        (Some(false), Some(false)) => Some(false),
        _ => None,
    }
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

#[cfg(test)]
mod tests {
    //! What a machine's own kernel says it is past where the memory its
    //! sessions share is spent or isn't, with most of the machine's own
    //! free.

    use std::fs;
    use std::path::Path;

    use super::super::Limit;
    use super::felt;
    use crate::hold::start::Scope;

    /// When each reading here is taken.
    const AT: &str = "2026-11-17T23:50:00Z";

    /// The group of the account whose sessions these are.
    const ACCOUNT: &str = "user.slice/user-1000.slice";

    /// The group of that account's service manager.
    const MANAGER: &str = "user.slice/user-1000.slice/user@1000.service";

    /// A ceiling of 127.7 GB, as one account's group is held to.
    const CEILING: &str = "127700000000";

    /// Past no limit.
    const NONE: [Limit; 0] = [];

    /// What a control group says of its memory.
    struct Group {
        /// Its name below where the groups are mounted.
        name: String,
        /// Its `memory.high`.
        high: &'static str,
        /// Its `memory.max`.
        max: &'static str,
        /// The bytes it uses.
        used: u64,
        /// The share of the last ten seconds in which all its work at
        /// once stalled, in percent.
        full: f64,
    }

    /// The group `name`, all its work stalled near half the time, using
    /// 126 GB under a `memory.high` of [`CEILING`].
    fn crowded(name: &str) -> Group {
        Group {
            name: name.to_owned(),
            high: CEILING,
            max: "max",
            used: 126_000_000_000,
            full: 47.85,
        }
    }

    /// The slice a hold's scope is started in, as its command names it.
    fn slice() -> String {
        let started = Scope::Apart.command(Path::new("pi"), "held");
        let named =
            |word: &std::ffi::OsStr| Some(word.to_str()?.strip_prefix("--slice=")?.to_owned());
        let slice = started.get_args().find_map(named);
        slice.expect("a hold's scope is started in a slice")
    }

    /// The group a node runs in as a service of the account's manager,
    /// in the slice its sessions are started in.
    fn a_service() -> String {
        format!("{MANAGER}/{}/mycelium.service", slice())
    }

    /// A pressure file where some work stalled `some` percent of the
    /// last ten seconds, and all of it at once `full`.
    fn pressed(some: f64, full: f64) -> String {
        format!(
            "some avg10={some:.2} avg60={some:.2} avg300={some:.2} total=599105047\n\
             full avg10={full:.2} avg60={full:.2} avg300={full:.2} total=588734946\n"
        )
    }

    /// What a machine of 377 GiB with 240 of it free is past, its memory
    /// stalling some work half the time, where its node runs in `node`
    /// and each of `groups` says its memory.
    fn past(node: &str, groups: &[Group]) -> Vec<Limit> {
        let procs = tempfile::tempdir().expect("a folder");
        let (procs, root) = (procs.path(), procs.path().join("groups"));
        let write = |name: &Path, said: String| {
            fs::create_dir_all(name.parent().expect("a folder of its own")).expect("its folder");
            fs::write(name, said).expect("written");
        };
        for (name, some) in [("cpu", 3.0), ("memory", 48.0), ("io", 3.0)] {
            write(&procs.join("pressure").join(name), pressed(some, 0.0));
        }
        let meminfo = "MemTotal:       395313152 kB\nMemAvailable:   251658240 kB\n";
        write(&procs.join("meminfo"), meminfo.to_owned());
        write(&procs.join("self/cgroup"), format!("0::/{node}\n"));
        let mounts = format!("cgroup2 {} cgroup2 rw,nosuid 0 0\n", root.display());
        write(&procs.join("self/mounts"), mounts);
        for group in groups {
            let at = root.join(&group.name);
            write(&at.join("memory.high"), format!("{}\n", group.high));
            write(&at.join("memory.max"), format!("{}\n", group.max));
            write(&at.join("memory.current"), format!("{}\n", group.used));
            write(&at.join("memory.pressure"), pressed(group.full, group.full));
        }
        let read = felt(procs, AT).expect("a kernel that says its pressure and memory is read");
        read.over.expect("a kernel says what it is past")
    }

    #[test]
    fn a_lane_stalled_at_a_cap_of_its_own_leaves_its_machine_under_its_memory() {
        let far_under = Group {
            used: 40_000_000_000,
            ..crowded(ACCOUNT)
        };
        assert_eq!(
            past(&a_service(), &[far_under]),
            NONE,
            "a group stalled far under its ceiling is stalled by a cap below it, not crowded"
        );
    }

    #[test]
    fn sessions_at_their_ceiling_that_still_move_leave_their_machine_under_its_memory() {
        let moving = Group {
            full: 0.5,
            ..crowded(ACCOUNT)
        };
        assert_eq!(
            past(&a_service(), &[moving]),
            NONE,
            "a group kept at its ceiling by what it has read, its work moving, is not crowded"
        );
    }

    #[test]
    fn sessions_stalled_below_no_ceiling_leave_their_machine_under_its_memory() {
        let unbounded = Group {
            high: "max",
            ..crowded(ACCOUNT)
        };
        assert_eq!(
            past(&a_service(), &[unbounded]),
            NONE,
            "a group that says no ceiling is at none"
        );
    }

    #[test]
    fn a_node_of_no_accounts_manager_is_judged_by_its_machine_alone() {
        assert_eq!(
            past("system.slice/mycelium.service", &[crowded("system.slice")]),
            NONE,
            "a group no session of the node is started below says nothing of them"
        );
    }

    #[test]
    fn the_persons_own_programs_at_their_ceiling_leave_the_machine_under_its_memory() {
        let beside = crowded(&format!("{MANAGER}/app.slice"));
        assert_eq!(
            past(&a_service(), &[beside]),
            NONE,
            "a slice no session is started in, at its ceiling, crowds none of them"
        );
    }

    #[test]
    fn sessions_stalled_at_the_ceiling_their_account_is_held_to_put_a_machine_over_its_memory() {
        assert_eq!(
            past(&a_service(), &[crowded(ACCOUNT)]),
            [Limit::Memory],
            "sessions stalled together at a ceiling they share are a machine over its memory"
        );
    }

    #[test]
    fn the_most_a_group_may_use_is_its_ceiling_where_it_is_held_to_none_sooner() {
        let agents = Group {
            high: "max",
            max: CEILING,
            ..crowded(&format!("{MANAGER}/{}", slice()))
        };
        assert_eq!(
            past(&a_service(), &[agents]),
            [Limit::Memory],
            "the slice the sessions are started in, stalled at the most it may use, is spent"
        );
    }

    #[test]
    fn a_node_begun_from_a_terminal_reads_the_slice_its_sessions_are_started_in() {
        let agents = crowded(&format!("{MANAGER}/{}", slice()));
        let node = format!("{MANAGER}/app.slice/terminal.scope");
        assert_eq!(
            past(&node, &[agents]),
            [Limit::Memory],
            "a node in the person's own slice starts its sessions in the agents' slice beside it"
        );
    }
}
