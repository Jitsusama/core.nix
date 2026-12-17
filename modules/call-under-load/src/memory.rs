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

/// The kB free on the machine whose `/` is `root`, or why they can't
/// be told, as a run's line says it.
fn read(root: &Path) -> Result<u64, String> {
    let file = root.join(MEMINFO);
    let meminfo = fs::read_to_string(&file)
        .map_err(|error| format!("{} can't be read ({error})", file.display()))?;
    free_kb(&meminfo).ok_or_else(|| format!("{} names no MemFree in kB", file.display()))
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

#[cfg(test)]
#[path = "memory_tests.rs"]
mod tests;
