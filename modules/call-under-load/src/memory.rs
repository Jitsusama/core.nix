//! The memory free as a run begins, said in its journal, and the least
//! a machine may hold a run to. The call starts a headless Weston and
//! two Chromiums, which took 796 MiB between them in four seconds at
//! 19:35 UTC on 17 December, faster than the kernel gave pages back,
//! and Joel's other apps stalled 274,658 µs on memory in those seconds.
//! The guard against that is the call's own: its starts are parted
//! (src/call.rs).
//!
//! No figure of free memory told that run from the others: 896 MiB
//! were free then, and of the day's runs seven began with 621 to 846
//! free and cost his apps 40 to 1,175 µs. So no machine is held to a
//! least unless it names one (home.nix), and each run says what was
//! free as it began, so a least can be judged from the run's own lines
//! before one is set. A run held to a least that can't tell it, or
//! what's free, doesn't begin: unguarded, it doesn't run.
//!
//! An hour passed over for memory writes no hour and keeps no rest
//! (src/power.rs), so cadence counts it among its hours with no
//! figures, and six of them as a fault.
//!
//! A run that made its starts says its own stall on memory as it ends
//! (`stalled`): its unit sits in Joel's apps' slice, so the slice's
//! stall over a run holds the call's own, and the kernel drops the
//! unit's count with its cgroup as the run ends.

use crate::power;
use std::fs;
use std::io;
use std::path::Path;

/// Where the kernel says what memory is free, under the root.
const MEMINFO: &str = "proc/meminfo";

/// Where the run's unit names the least memory free, in MiB, that a
/// run begins with, on a machine that holds it to one.
pub const LEAST: &str = "CALL_UNDER_LOAD_LEAST_FREE_MIB";

/// What a run's first gates, those before anything is asked or
/// started, say of it.
#[derive(Debug, PartialEq, Eq)]
pub enum Gate {
    /// It begins, and this is said of the memory it begins with.
    Begins(String),
    /// It makes no call, and this is why.
    Stops(String),
}

/// The kB free that `meminfo`, the kernel's own words, names as
/// `MemFree`: pages nothing holds, which a start takes without the
/// kernel giving any back. `MemAvailable` counts what it could give
/// back too, and giving back is the stall. A line with no count, or one
/// not in kB, names none.
fn free_kb(meminfo: &str) -> Option<u64> {
    let said = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemFree:"))?;
    let mut words = said.split_whitespace();
    let kb = words.next()?.parse().ok()?;
    (words.next() == Some("kB")).then_some(kb)
}

/// What `file` holds, or why it can't be read, as a run's line says it.
fn held(file: &Path) -> Result<String, String> {
    fs::read_to_string(file).map_err(|error| format!("{} can't be read ({error})", file.display()))
}

/// The kB free on the machine whose `/` is `root`, or why they can't
/// be told, as a run's line says it.
fn read(root: &Path) -> Result<u64, String> {
    let file = root.join(MEMINFO);
    free_kb(&held(&file)?).ok_or_else(|| format!("{} names no MemFree in kB", file.display()))
}

/// What the memory says of a run, with `root` standing for `/` and
/// `least` what its unit named. A run held to no least begins whatever
/// is free, and says it, or why it can't be told. One held to a least
/// begins with that many MiB free or more, said in whole MiB, and is
/// passed over under it, or where the least or what's free can't be
/// told.
fn free(root: &Path, least: Option<&str>) -> Gate {
    let passed_over = |why: String| Gate::Stops(format!("passed over: memory; {why}"));
    let read = read(root);
    let Some(said) = least else {
        return Gate::Begins(match read {
            Ok(kb) => format!(
                "{} MiB of memory are free as the run begins; it's held to no least",
                kb / 1024
            ),
            Err(why) => {
                format!("the memory free as the run begins is unread: {why}; it's held to no least")
            }
        });
    };
    let Ok(least) = said.parse::<u64>() else {
        return passed_over(format!(
            "{LEAST} is {said:?}, not a count of MiB, and a run that can't tell its least \
             doesn't begin"
        ));
    };
    match read {
        Err(why) => passed_over(format!(
            "{why}, and a run held to {least} MiB free that can't tell what's free doesn't begin"
        )),
        // Judged in kB, so a run a kB short of its least is passed over,
        // and says a MiB under it.
        Ok(kb) if kb < least.saturating_mul(1024) => passed_over(format!(
            "{} MiB are free, under the {least} MiB the run is held to",
            kb / 1024
        )),
        Ok(kb) => Gate::Begins(format!(
            "{} MiB of memory are free as the run begins; it's passed over under {least}",
            kb / 1024
        )),
    }
}

/// What a run at `now` is told by its first gates, with `root` standing
/// for `/`, its rests kept in `folder` and `least` what its unit named.
/// The power's two come first (`power::stops`), which keep what they
/// found before anything else is asked, and then the memory: a run on
/// battery or off its tick makes no call whatever is free, and says
/// which of those stopped it.
pub fn gate(
    root: &Path,
    folder: &Path,
    now: u64,
    off_the_tick: impl FnOnce() -> Option<String>,
    least: Option<&str>,
) -> io::Result<Gate> {
    Ok(match power::stops(root, folder, now, off_the_tick)? {
        Some(why) => Gate::Stops(why),
        None => free(root, least),
    })
}

/// Where the kernel names the cgroups a process runs in, under the root.
const CGROUP: &str = "proc/self/cgroup";

/// Where the kernel keeps each cgroup's files, under the root.
const CGROUPS: &str = "sys/fs/cgroup";

/// The file of a cgroup's in which the kernel totals its stall on memory.
const STALL: &str = "memory.pressure";

/// The path in the cgroup tree of the service this runs as, from
/// `cgroup`, the kernel's lines on the cgroups it runs in: its line of
/// the one tree (cgroup v2), which opens `0::`. A run in anything but a
/// service has no unit of its own, as one started in a terminal is in
/// the terminal's scope, whose stall is of all that runs there.
fn service(cgroup: &str) -> Result<&str, String> {
    let path = cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
        .ok_or("the kernel names the run no cgroup of the one tree (cgroup v2)")?;
    if path.ends_with(".service") {
        Ok(path)
    } else {
        Err(format!("the run is in {path}, no service of its own"))
    }
}

/// The µs a cgroup's stall on memory, in the kernel's words `said`,
/// totals on its line named `kind`: `some`, while any of its tasks
/// waited, or `full`, while all of them did.
fn total(said: &str, kind: &str) -> Option<u64> {
    let mut words = said
        .lines()
        .map(str::split_whitespace)
        .find(|words| words.clone().next() == Some(kind))?;
    words
        .find_map(|word| word.strip_prefix("total="))?
        .parse()
        .ok()
}

/// The run's own stall on memory on the machine whose `/` is `root`,
/// as its line says it, or why it can't be told.
fn stall(root: &Path) -> Result<String, String> {
    let path = held(&root.join(CGROUP))?;
    let path = service(&path)?;
    let file = root
        .join(CGROUPS)
        .join(path.trim_start_matches('/'))
        .join(STALL);
    let said = held(&file)?;
    let (Some(some), Some(full)) = (total(&said, "some"), total(&said, "full")) else {
        return Err(format!("{} names no some and full totals", file.display()));
    };
    let (above, unit) = path.rsplit_once('/').unwrap_or(("", path));
    // The cgroup the unit sits in, whose own count holds the unit's.
    let holds = match above.rsplit('/').next() {
        Some(slice) if !slice.is_empty() => format!("; {slice}'s some holds its some"),
        _ => String::new(),
    };
    Ok(format!(
        "the run's own memory stall since {unit} began: some {some} µs, full {full} µs{holds}"
    ))
}

/// What a run says of its own stall on memory as it ends, with `root`
/// standing for `/`: the µs any of its tasks, and all of them, have
/// waited on memory since its unit began, which the kernel totals in
/// the unit's cgroup and drops with it as the run ends. The unit is the
/// one the run is in, asked of the kernel and named nowhere here.
///
/// The test call's unit sits in Joel's apps' slice (home.nix), whose
/// some counts each moment a task of the run's waited. On 18 December
/// the slice's rose 14,626 µs over the 02:35 UTC run, past the 10,000
/// its timer is stopped at, and 9,114 of them were the call's own,
/// known only because the unit's count was read by hand while the run
/// lived. Taking the run's some from the slice's leaves the least that
/// fell on his apps, since a moment both waited is counted once there.
///
/// A stall that can't be read, as on a kernel that keeps none or in a
/// run no service holds, is said so, and holds the run to nothing.
pub fn stalled(root: &Path) -> String {
    stall(root).unwrap_or_else(|why| format!("the run's own memory stall is unread: {why}"))
}

#[cfg(test)]
#[path = "memory_tests.rs"]
mod tests;
