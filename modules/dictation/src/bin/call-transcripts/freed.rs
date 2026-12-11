//! Frees what it can of the memory the summarizer's model takes, before
//! the model loads.
//!
//! A model on the GPU takes about its size in memory that no cgroup is
//! charged for, as fast as the driver allocates it. Memory that's only
//! available, idle cache the kernel counts in `MemAvailable`, reaches
//! the driver through direct reclaim, which every program allocating
//! meanwhile waits in. On 11 December, in the first 33 s of a summary's
//! load as a call ended, 12.3 GB of idle cache went, 19,686 allocations
//! waited in reclaim, and the Normal zone fell to 74 MiB free.
//!
//! So the room is made first, by this process alone and a step at a
//! time. While `MemFree` is short of what the model takes, the group of
//! everything the user runs (`user@UID.service`) is asked through its
//! `memory.reclaim` for a step of file cache alone (`swappiness=0`, as
//! jobs-sorter's leftovers.rs asks the groups it ends), and then left be
//! for a moment. The asker does that reclaim itself, so nothing else
//! waits in it, and systemd hands that file to the user, so no root is
//! asked. The daemon ends this process the second a call starts
//! (summarizer.rs), and the asking with it.
//!
//! Only cache that's surely idle is asked for: what a group's
//! `memory.stat` counts as inactive, less all that is mapped, dirty or
//! being written back, as jobs-sorter's revive.rs counts its own slice's
//! and for its reason, that an ask for cache which outruns the idle goes
//! on to the pages programs map, their own code among them, before it
//! says so. Each step is no more than that figure as it reads then.
//!
//! And only cache above the floors. The slices under the user's group
//! keep memory with floors of their own (modules/slices). A hard floor
//! an ask of the group can't take from. A soft one it takes from once
//! nothing unprotected is left in the group, and answers that it gave,
//! where the load's own reclaim, which is the whole machine's, would
//! have found cache outside the group first. So the figure is summed
//! over the groups directly under the user's: of each, the lesser of
//! its idle cache and what it holds above the greater of its floors.
//! The kernel's own count is the test of that reading: each of those
//! groups' `memory.events` counts the times its soft floor was taken
//! from, they're read before the first ask and after each, and the
//! first rise ends the asking.
//!
//! The room is made as far as it can be, and the model loads whether
//! or not it was reached, as it did before there was any: a summary
//! that waited for a room would wait for good where the cache is
//! charged elsewhere, to the system's services or to no group, which
//! takes root to ask for and on that day was about half of what went.
//! What's left short the load takes as it always did, and the journal
//! says how short it was and what the load then cost (ask.rs).
//!
//! Long because over half of it is its cases and the kernel they stand
//! on, each pinning one way a room's making ends or one file the kernel
//! is read by; the making itself is under a hundred lines.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How much cache is asked for at a time: enough that a model's room is
/// a few dozen asks, and little enough that one ask is over in about a
/// second.
pub const STEP: u64 = 1 << 30;

/// How long the kernel is left be after each ask, so what else runs has
/// its turn at the disk and the processors before the next, and what
/// the ask freed is counted in `MemFree` when it's read again.
const BETWEEN: Duration = Duration::from_secs(1);

/// The least cache worth an ask: with less than it idle the group has
/// no more to give that's surely idle, and a room short by less is
/// asked for this much, since the memory free moves by more between two
/// reads of it.
const LEAST: u64 = 1 << 20;

/// How often each group directly under the user's has had its soft
/// floor taken from, by the group's name.
pub type Floors = BTreeMap<String, u64>;

/// The memory a model loads into, so a case can stand in for the kernel.
pub trait Memory {
    /// The memory no program or cache holds, in bytes.
    fn free(&mut self) -> Result<u64, String>;
    /// The memory a new program could have, in bytes, idle cache it
    /// would have to give up first among it.
    fn available(&mut self) -> Result<u64, String>;
    /// The file cache the user's group holds that's surely idle and
    /// above its groups' floors, in bytes.
    fn idle(&mut self) -> Result<u64, String>;
    /// How often each group's soft floor has been taken from so far; a
    /// group that doesn't say is left out.
    fn floors(&mut self) -> Floors;
    /// Asks the user's group to give `bytes` of its file cache back. The
    /// kernel answers an ask it met only in part with `EAGAIN`.
    fn ask(&mut self, bytes: u64) -> io::Result<()>;
    /// Leaves the kernel be for `time`.
    fn pause(&mut self, time: Duration);
    /// What reclaim has cost every program so far.
    fn reclaimed(&mut self) -> Result<Reclaimed, String>;
}

/// What making a room came to: how many asks were made, the cache
/// those met in full were for, the idle cache above the floors as the
/// first ask was weighed, none where none was, the memory free before
/// the first ask and after the last, all in bytes, and why the asking
/// ended short of the room, where it did.
#[derive(Debug, PartialEq, Eq)]
pub struct Made {
    pub asks: u32,
    pub given: u64,
    pub idle: Option<u64>,
    pub before: u64,
    pub after: u64,
    pub short: Option<String>,
}

/// Makes what it can of `needed` bytes of memory free, `before` of it
/// free already, asking the user's group for its idle cache a step at a
/// time, and says what that came to. A room left short is no failure:
/// what loads into it takes the rest as it would have taken it all.
pub fn make(needed: u64, before: u64, memory: &mut dyn Memory) -> Made {
    // Twice what the room needs when nothing else takes memory, since
    // what else runs takes some of what each ask frees; past that the
    // asks would only race it, at the cost of its cache.
    let allowed = u32::try_from(
        needed
            .saturating_sub(before)
            .div_ceil(STEP)
            .saturating_mul(2),
    )
    .unwrap_or(u32::MAX);
    let mut made = Made {
        asks: 0,
        given: 0,
        idle: None,
        before,
        after: before,
        short: None,
    };
    let gave = || "its group having given the idle cache it could".to_owned();
    let mut floors = None;
    // Whether the ask just made is the last, the group having given
    // out; the memory free is read once more after it all the same.
    let mut gave_out = false;
    loop {
        // Said though the room was reached, since it's the one way the
        // asking costs what the load alone wouldn't have.
        let taken = floors
            .as_ref()
            .and_then(|first| taken_from(first, &memory.floors()));
        if let Some(group) = taken {
            made.short = Some(format!("stopped: {group}'s floor was taken from"));
            break;
        }
        if made.after >= needed {
            break;
        }
        if gave_out {
            made.short = Some(gave());
            break;
        }
        if made.asks == allowed {
            made.short = Some(format!(
                "the asks it's allowed spent, {} MiB given for them",
                made.given >> 20
            ));
            break;
        }
        // No more than is surely idle now, which other programs and the
        // asks before this one have changed.
        let idle = match memory.idle() {
            Ok(idle) => idle,
            Err(why) => {
                made.short = Some(format!("its group's idle cache not to be read: {why}"));
                break;
            }
        };
        if made.idle.is_none() {
            made.idle = Some(idle);
        }
        if idle < LEAST {
            made.short = Some(gave());
            break;
        }
        if floors.is_none() {
            floors = Some(memory.floors());
        }
        let bytes = STEP.min(needed - made.after).max(LEAST).min(idle);
        made.asks += 1;
        match memory.ask(bytes) {
            Ok(()) => made.given += bytes,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => gave_out = true,
            Err(error) => {
                made.short = Some(format!("its group's cache not to be asked for: {error}"));
                break;
            }
        }
        memory.pause(BETWEEN);
        match memory.free() {
            Ok(free) => made.after = free,
            Err(why) => {
                made.short = Some(format!("the memory free not to be read: {why}"));
                break;
            }
        }
    }
    made
}

/// The first group whose soft floor has been taken from since `first`
/// was read, by what `now` counts.
fn taken_from(first: &Floors, now: &Floors) -> Option<String> {
    first
        .iter()
        .find(|(group, before)| now.get(*group).is_some_and(|after| after > *before))
        .map(|(group, _)| group.clone())
}

/// The kernel's own memory, and the user's group in it that this process
/// runs under.
pub struct Kernel {
    /// The group's folder in the cgroup tree, or why there's none.
    group: Result<PathBuf, String>,
    /// Where the kernel says its memory, `/proc` but in a case.
    proc: PathBuf,
    /// The groups under the user's whose cache is counted as none idle,
    /// since they didn't say how much is, each said in the journal once.
    uncounted: BTreeSet<String>,
}

/// What the kernel's counters say reclaim has cost every program since
/// the machine started: the allocations that waited in direct reclaim,
/// and the pages direct reclaim scanned, for those and for groups held
/// at their ceilings alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reclaimed {
    pub stalls: u64,
    pub scanned: u64,
}

impl Kernel {
    /// The kernel as this process finds it, with the user's group read
    /// from `/proc/self/cgroup`.
    pub fn here() -> Self {
        let group = fs::read_to_string("/proc/self/cgroup")
            .map_err(|why| format!("reading /proc/self/cgroup: {why}"))
            .and_then(|cgroup| {
                users_group(&cgroup).ok_or_else(|| {
                    format!("this runs under no group of a user's ({})", cgroup.trim())
                })
            });
        Self {
            group,
            proc: PathBuf::from("/proc"),
            uncounted: BTreeSet::new(),
        }
    }

    fn group(&self) -> Result<&Path, String> {
        self.group.as_deref().map_err(Clone::clone)
    }

    fn said_in(&self, file: &str) -> Result<String, String> {
        said_by(&self.proc.join(file))
    }

    /// The groups directly under the user's, slices or not, by name.
    fn under(&self) -> Result<Vec<(String, PathBuf)>, String> {
        let group = self.group()?;
        let read = |why: io::Error| format!("reading {}: {why}", group.display());
        let mut under = Vec::new();
        for entry in fs::read_dir(group).map_err(read)? {
            let path = entry.map_err(read)?.path();
            if path.is_dir() {
                under.push((path.file_name().map_or_else(String::new, name), path));
            }
        }
        under.sort();
        Ok(under)
    }
}

fn name(file: &std::ffi::OsStr) -> String {
    file.to_string_lossy().into_owned()
}

fn said_by(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|why| format!("reading {}: {why}", path.display()))
}

impl Memory for Kernel {
    fn free(&mut self) -> Result<u64, String> {
        said(&self.said_in("meminfo")?, "MemFree:")
            .ok_or_else(|| "/proc/meminfo says no MemFree".to_owned())
    }

    /// None, where the kernel doesn't say it, so a load waits.
    fn available(&mut self) -> Result<u64, String> {
        Ok(said(&self.said_in("meminfo")?, "MemAvailable:").unwrap_or(0))
    }

    fn idle(&mut self) -> Result<u64, String> {
        let mut idle = 0;
        for (group, folder) in self.under()? {
            match above_its_floors(&folder) {
                Ok(bytes) => idle += bytes,
                Err(why) => {
                    if self.uncounted.insert(group.clone()) {
                        eprintln!(
                            "call-transcripts: the summarizer asks for none of {group}'s \
                             cache: {why}"
                        );
                    }
                }
            }
        }
        Ok(idle)
    }

    fn floors(&mut self) -> Floors {
        // A group that doesn't say its count is left out of the test,
        // and is asked for none of its cache, which is said where that
        // is weighed (`above_its_floors`). With no group to read there
        // is none to ask either.
        self.under()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(group, folder)| Some((group, floor_taken_from(&folder).ok()?)))
            .collect()
    }

    fn ask(&mut self, bytes: u64) -> io::Result<()> {
        let group = self.group().map_err(io::Error::other)?;
        fs::write(
            group.join("memory.reclaim"),
            format!("{bytes} swappiness=0"),
        )
    }

    fn pause(&mut self, time: Duration) {
        std::thread::sleep(time);
    }

    fn reclaimed(&mut self) -> Result<Reclaimed, String> {
        reclaimed_in(&self.said_in("vmstat")?)
            .ok_or_else(|| "/proc/vmstat counts no stalls or pages scanned".to_owned())
    }
}

/// The bytes `/proc/meminfo` gives for `field`, named with its colon.
pub fn said(meminfo: &str, field: &str) -> Option<u64> {
    let line = meminfo.lines().find(|line| line.starts_with(field))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes * 1024)
}

/// What a file of counters, a name and a count a line, counts for
/// `name`, given with the space after it.
fn counted(file: &str, name: &str) -> Option<u64> {
    file.lines()
        .find_map(|line| line.strip_prefix(name))
        .and_then(|count| count.trim().parse().ok())
}

/// The idle cache of the group in `folder` that an ask of the group
/// over it takes without touching a floor, in bytes: the lesser of its
/// idle cache and what it holds above the greater of its floors, the
/// hard (`memory.min`) and the soft (`memory.low`). A floor of `max`
/// keeps all the group holds. A group that doesn't count how often its
/// soft floor was taken from has none of its cache asked for, since
/// the asking couldn't tell when it took from under that floor.
fn above_its_floors(folder: &Path) -> Result<u64, String> {
    floor_taken_from(folder)?;
    let stat = folder.join("memory.stat");
    let idle = idle_in(&said_by(&stat)?)
        .ok_or_else(|| format!("{} doesn't say its idle cache", stat.display()))?;
    let said_in = |file: &str| -> Result<Option<u64>, String> {
        let path = folder.join(file);
        let said = said_by(&path)?;
        match said.trim() {
            "max" => Ok(None),
            bytes => bytes
                .parse()
                .map(Some)
                .map_err(|_| format!("{} says {bytes}, no count of bytes", path.display())),
        }
    };
    let (Some(held), Some(hard), Some(soft)) = (
        said_in("memory.current")?,
        said_in("memory.min")?,
        said_in("memory.low")?,
    ) else {
        return Ok(0);
    };
    Ok(idle.min(held.saturating_sub(hard.max(soft))))
}

/// How often the soft floor of the group in `folder` has been taken
/// from, by its `memory.events`.
fn floor_taken_from(folder: &Path) -> Result<u64, String> {
    let events = folder.join("memory.events");
    counted(&said_by(&events)?, "low ")
        .ok_or_else(|| format!("{} doesn't count its floor taken from", events.display()))
}

/// The file cache a group's `memory.stat` counts that nothing maps and
/// no write holds, in bytes: its inactive cache less all that is
/// mapped, dirty or being written back, as jobs-sorter's revive.rs
/// counts it. Those may be the same pages or others, so it's a floor
/// under what is idle, never more than it.
fn idle_in(stat: &str) -> Option<u64> {
    Some(
        counted(stat, "inactive_file ")?
            .saturating_sub(counted(stat, "file_mapped ")?)
            .saturating_sub(counted(stat, "file_dirty ")?)
            .saturating_sub(counted(stat, "file_writeback ")?),
    )
}

/// What `/proc/vmstat` counts of reclaim's cost: its `allocstall_` lines,
/// one a zone, summed, and `pgscan_direct`.
fn reclaimed_in(vmstat: &str) -> Option<Reclaimed> {
    let count = |line: &str| line.split_whitespace().nth(1)?.parse::<u64>().ok();
    let stalls: Vec<u64> = vmstat
        .lines()
        .filter(|line| line.starts_with("allocstall_"))
        .filter_map(count)
        .collect();
    let scanned = counted(vmstat, "pgscan_direct ")?;
    (!stalls.is_empty()).then(|| Reclaimed {
        stalls: stalls.iter().sum(),
        scanned,
    })
}

/// The folder of the group everything a user runs is under, from
/// `cgroup`, a process's `/proc/PID/cgroup`: its path down to
/// `user@UID.service`. A process outside one has none.
fn users_group(cgroup: &str) -> Option<PathBuf> {
    let path = cgroup.lines().find_map(|line| line.strip_prefix("0::/"))?;
    let mut group = PathBuf::from("/sys/fs/cgroup");
    for part in path.split('/') {
        group.push(part);
        if part.starts_with("user@") && part.ends_with(".service") {
            return Some(group);
        }
    }
    None
}

/// A kernel for the cases, here and where a model loads (ask.rs): it
/// frees what it's asked for, as far as its group gives, and says what
/// was asked of it.
#[cfg(test)]
pub mod stand_in {
    use super::{Duration, Floors, Memory, Reclaimed, io};

    pub const GIB: u64 = 1 << 30;

    pub struct Stood {
        pub free: u64,
        /// The idle cache the group says it holds above its floors.
        pub idle: u64,
        /// The cache the group gives when asked, all it says is idle
        /// unless a case says less.
        pub gives: u64,
        /// What other programs take of the memory free at each pause.
        pub taken: u64,
        /// What other programs leave free at each pause.
        pub comes: u64,
        /// What other programs take up of the idle cache at each pause.
        pub wakes: u64,
        /// The idle cache that turns up at each pause, as files are
        /// read and let go.
        pub idles: u64,
        /// What the kernel answers an ask with, in place of giving.
        pub refuses: Option<io::ErrorKind>,
        /// The group whose soft floor is taken from, and by which ask.
        pub breaks: Option<(usize, &'static str)>,
        /// The memory available at each read of it, the last of them at
        /// every read after.
        pub available: Vec<u64>,
        /// Why the memory free can't be read, from the read after this
        /// many.
        pub unread_free: Option<(usize, String)>,
        /// Why the group's idle cache can't be read.
        pub unread_idle: Option<String>,
        pub read_free: usize,
        pub asked: Vec<u64>,
        pub paused: Vec<Duration>,
        /// What was done with it in order, but for the reads of the
        /// memory free, the idle cache and the floors.
        pub did: Vec<&'static str>,
    }

    impl Stood {
        pub fn with(free: u64, idle: u64) -> Self {
            Self {
                free,
                idle,
                gives: idle,
                taken: 0,
                comes: 0,
                wakes: 0,
                idles: 0,
                refuses: None,
                breaks: None,
                available: vec![u64::MAX],
                unread_free: None,
                unread_idle: None,
                read_free: 0,
                asked: Vec::new(),
                paused: Vec::new(),
                did: Vec::new(),
            }
        }
    }

    impl Memory for Stood {
        fn free(&mut self) -> Result<u64, String> {
            self.read_free += 1;
            match &self.unread_free {
                Some((after, why)) if self.read_free > *after => Err(why.clone()),
                _ => Ok(self.free),
            }
        }

        fn available(&mut self) -> Result<u64, String> {
            let read = self.did.iter().filter(|did| **did == "available").count();
            self.did.push("available");
            Ok(self.available[read.min(self.available.len() - 1)])
        }

        fn idle(&mut self) -> Result<u64, String> {
            self.unread_idle.clone().map_or(Ok(self.idle), Err)
        }

        fn floors(&mut self) -> Floors {
            let taken = |group: &str| {
                self.breaks
                    .is_some_and(|(by, broken)| broken == group && self.asked.len() >= by)
            };
            ["app.slice", "background.slice"]
                .into_iter()
                .map(|group| (group.to_owned(), 7 + u64::from(taken(group))))
                .collect()
        }

        fn ask(&mut self, bytes: u64) -> io::Result<()> {
            self.did.push("ask");
            self.asked.push(bytes);
            if let Some(kind) = self.refuses {
                return Err(kind.into());
            }
            let given = bytes.min(self.gives);
            self.gives -= given;
            self.idle -= given;
            self.free += given;
            if given < bytes {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            Ok(())
        }

        fn pause(&mut self, time: Duration) {
            self.paused.push(time);
            self.free = (self.free + self.comes).saturating_sub(self.taken);
            self.idle = (self.idle + self.idles).saturating_sub(self.wakes);
            self.gives = (self.gives + self.idles).min(self.idle);
        }

        fn reclaimed(&mut self) -> Result<Reclaimed, String> {
            self.did.push("reclaimed");
            Ok(Reclaimed {
                stalls: 0,
                scanned: 0,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::stand_in::{GIB, Stood};
    use super::*;

    const MIB: u64 = 1 << 20;

    const GAVE: &str = "its group having given the idle cache it could";

    /// What `make` says of `memory` for a room of `needed`, read free
    /// first as a load reads it.
    fn made(needed: u64, memory: &mut Stood) -> Made {
        let before = memory.free;
        make(needed, before, memory)
    }

    #[test]
    fn memory_free_already_is_asked_for_nothing() {
        let mut memory = Stood::with(17 * GIB, 9 * GIB);
        assert_eq!(
            made(16 * GIB, &mut memory),
            Made {
                asks: 0,
                given: 0,
                idle: None,
                before: 17 * GIB,
                after: 17 * GIB,
                short: None
            }
        );
        assert!(
            memory.asked.is_empty(),
            "cache was asked for with the room free: {:?}",
            memory.asked
        );
        assert_eq!(
            memory.read_free, 0,
            "the memory free was read again before any ask, to differ from what a load read"
        );
    }

    #[test]
    fn the_room_is_made_a_step_at_a_time_with_a_pause_after_each() {
        let mut memory = Stood::with(11 * GIB + GIB / 2, 9 * GIB);
        assert_eq!(
            made(16 * GIB, &mut memory),
            Made {
                asks: 5,
                given: 4 * GIB + GIB / 2,
                idle: Some(9 * GIB),
                before: 11 * GIB + GIB / 2,
                after: 16 * GIB,
                short: None
            },
            "what it took, what was idle at the first ask, and the memory free before and \
             after, aren't said as they were"
        );
        assert_eq!(
            memory.asked,
            [GIB, GIB, GIB, GIB, GIB / 2],
            "each ask is a step, and the last only what's still short"
        );
        assert_eq!(
            memory.paused, [BETWEEN; 5],
            "the kernel is left be after every ask"
        );
    }

    #[test]
    fn idle_cache_that_cant_cover_the_room_is_given_all_the_same() {
        let mut memory = Stood::with(3 * GIB, 6 * GIB);
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.asks, made.given, made.after, made.short.as_deref()),
            (6, 6 * GIB, 9 * GIB, Some(GAVE)),
            "the load takes what's short either way, so what's idle is better given gently"
        );
        assert_eq!(memory.asked, [GIB; 6]);
    }

    #[test]
    fn a_step_is_no_more_than_is_idle_then_and_ends_when_none_is() {
        let mut memory = Stood::with(14 * GIB, 2 * GIB + GIB / 2);
        memory.wakes = GIB;
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.asks, made.after, made.short.as_deref()),
            (2, 15 * GIB + GIB / 2, Some(GAVE))
        );
        assert_eq!(
            memory.asked,
            [GIB, GIB / 2],
            "an ask went past the cache idle as it was made, onto pages programs use"
        );
        assert_eq!(
            made.idle,
            Some(2 * GIB + GIB / 2),
            "the idle cache said isn't what the first ask was weighed by"
        );
    }

    #[test]
    fn a_room_short_by_a_little_is_asked_for_the_least_and_not_given_up() {
        let mut memory = Stood::with(16 * GIB - MIB / 2, 9 * GIB);
        let little = made(16 * GIB, &mut memory);
        assert_eq!(
            (little.asks, little.short),
            (1, None),
            "half a mebibyte short with gibibytes idle ended the asking"
        );
        assert_eq!(memory.asked, [LEAST]);
        let mut memory = Stood::with(15 * GIB, MIB - 1);
        let none = made(16 * GIB, &mut memory);
        assert_eq!(
            (none.asks, none.idle, none.after, none.short.as_deref()),
            (0, Some(MIB - 1), 15 * GIB, Some(GAVE)),
            "under the least idle is none worth an ask"
        );
        assert!(
            memory.asked.is_empty(),
            "less than the least was asked for: {:?}",
            memory.asked
        );
    }

    #[test]
    fn a_group_that_gives_out_short_of_the_room_ends_the_asking() {
        let mut memory = Stood::with(13 * GIB, 5 * GIB);
        memory.gives = GIB + GIB / 2;
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.asks, made.given, made.after, made.short.as_deref()),
            (2, GIB, 14 * GIB + GIB / 2, Some(GAVE)),
            "an ask met in part is counted as given, or the memory free after it isn't read"
        );
        assert_eq!(
            memory.asked,
            [GIB, GIB],
            "the asking went on after the group gave out"
        );
    }

    #[test]
    fn memory_freed_elsewhere_after_the_last_ask_still_makes_the_room() {
        let mut memory = Stood::with(15 * GIB, 5 * GIB);
        memory.gives = GIB / 2;
        memory.comes = GIB / 2;
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.asks, made.short),
            (1, None),
            "the memory free wasn't read again after the last ask"
        );
    }

    #[test]
    fn a_floor_taken_from_ends_the_asking_and_names_the_group() {
        let mut memory = Stood::with(10 * GIB, 9 * GIB);
        memory.breaks = Some((2, "app.slice"));
        let short = made(16 * GIB, &mut memory);
        assert_eq!(
            (short.asks, short.after, short.short.as_deref()),
            (
                2,
                12 * GIB,
                Some("stopped: app.slice's floor was taken from")
            ),
            "the kernel's own count of floors taken from didn't end the asking at its first rise"
        );
        assert_eq!(memory.paused.len(), 2, "the last ask wasn't paused after");
        let mut memory = Stood::with(15 * GIB, 9 * GIB);
        memory.breaks = Some((1, "background.slice"));
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.after, made.short.as_deref()),
            (
                16 * GIB,
                Some("stopped: background.slice's floor was taken from")
            ),
            "a room the last ask made hid the floor that ask took from"
        );
    }

    #[test]
    fn a_floor_taken_from_is_one_whose_count_rose_since_the_first_read() {
        let floors = |app: u64, agents: u64| -> Floors {
            [
                ("agents.slice".to_owned(), agents),
                ("app.slice".to_owned(), app),
            ]
            .into()
        };
        assert_eq!(taken_from(&floors(7, 300), &floors(7, 300)), None);
        assert_eq!(
            taken_from(&floors(7, 300), &floors(8, 300)),
            Some("app.slice".to_owned())
        );
        assert_eq!(
            taken_from(&floors(7, 300), &floors(7, 299)),
            None,
            "a count that fell was taken for a floor taken from"
        );
        let mut came = floors(7, 300);
        came.insert("jobs.slice".to_owned(), 4);
        assert_eq!(
            taken_from(&floors(7, 300), &came),
            None,
            "a group first seen after the asking began was taken for one taken from"
        );
        assert_eq!(
            taken_from(&floors(7, 300), &Floors::new()),
            None,
            "groups that no longer say were taken for ones taken from"
        );
    }

    #[test]
    fn asks_that_other_programs_outrun_stop_at_twice_the_room() {
        let mut memory = Stood::with(14 * GIB, 40 * GIB);
        memory.taken = GIB;
        assert_eq!(
            made(16 * GIB, &mut memory),
            Made {
                asks: 4,
                given: 4 * GIB,
                idle: Some(40 * GIB),
                before: 14 * GIB,
                after: 14 * GIB,
                short: Some("the asks it's allowed spent, 4096 MiB given for them".to_owned())
            },
            "two gibibytes short allows four asks"
        );
    }

    #[test]
    fn asks_of_a_little_idle_at_a_time_stop_at_as_many_and_say_what_they_were_given() {
        let mut memory = Stood::with(14 * GIB, 300 * MIB);
        memory.idles = 300 * MIB;
        let made = made(16 * GIB, &mut memory);
        assert_eq!(memory.asked, [300 * MIB; 4]);
        assert_eq!(
            (made.after, made.short.as_deref()),
            (
                14 * GIB + 1200 * MIB,
                Some("the asks it's allowed spent, 1200 MiB given for them")
            ),
            "asks that were each given, and kept, are said as other programs' taking"
        );
    }

    #[test]
    fn a_kernel_that_wont_be_asked_is_asked_once_and_the_room_left_short() {
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.refuses = Some(io::ErrorKind::PermissionDenied);
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.asks, made.given, made.before, made.after),
            (1, 0, 14 * GIB, 14 * GIB)
        );
        let why = made.short.expect("a refused ask was taken as room made");
        assert!(
            why.starts_with("its group's cache not to be asked for: "),
            "said otherwise: {why}"
        );
        assert_eq!(memory.asked.len(), 1, "asked again after a refusal");
        assert!(memory.paused.is_empty(), "paused after a refusal");
    }

    #[test]
    fn idle_cache_that_cant_be_read_leaves_the_room_as_it_is_and_says_why() {
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.unread_idle = Some("this runs under no group of a user's".to_owned());
        assert_eq!(
            made(16 * GIB, &mut memory),
            Made {
                asks: 0,
                given: 0,
                idle: None,
                before: 14 * GIB,
                after: 14 * GIB,
                short: Some(
                    "its group's idle cache not to be read: this runs under no group of a \
                     user's"
                        .to_owned()
                )
            }
        );
        assert!(
            memory.asked.is_empty(),
            "cache not known to be idle was asked for"
        );
    }

    #[test]
    fn memory_free_that_cant_be_read_after_an_ask_ends_the_asking_and_keeps_its_count() {
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.unread_free = Some((0, "reading /proc/meminfo: gone".to_owned()));
        assert_eq!(
            made(16 * GIB, &mut memory),
            Made {
                asks: 1,
                given: GIB,
                idle: Some(9 * GIB),
                before: 14 * GIB,
                after: 14 * GIB,
                short: Some("the memory free not to be read: reading /proc/meminfo: gone".into())
            },
            "the cache asked for and given isn't said, or the asking went on blind"
        );
    }

    /// A kernel whose files are a folder's: `proc` and the user's group.
    fn kernel_in(dir: &Path) -> Kernel {
        let group = dir.join("group");
        fs::create_dir_all(&group).unwrap();
        Kernel {
            group: Ok(group),
            proc: dir.to_owned(),
            uncounted: BTreeSet::new(),
        }
    }

    /// A group under the user's in `dir`, holding `held` bytes over
    /// floors of `hard` and `soft`, 9000 bytes of its cache idle.
    fn group_in(dir: &Path, name: &str, held: &str, hard: &str, soft: &str) -> PathBuf {
        let folder = dir.join("group").join(name);
        fs::create_dir_all(&folder).unwrap();
        for (file, says) in [
            (
                "memory.stat",
                "inactive_file 9534\nfile_mapped 500\nfile_dirty 30\nfile_writeback 4\n",
            ),
            ("memory.current", held),
            ("memory.min", hard),
            ("memory.low", soft),
            ("memory.events", "low 0\nhigh 0\nmax 0\noom 0\n"),
        ] {
            fs::write(folder.join(file), says).unwrap();
        }
        folder
    }

    #[test]
    fn the_kernel_is_read_for_the_memory_free_and_available() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        fs::write(
            dir.path().join("meminfo"),
            "MemTotal:       65536000 kB\nMemFree:         1048576 kB\n\
             MemAvailable:   27262976 kB\n",
        )
        .unwrap();
        assert_eq!(
            kernel.free(),
            Ok(GIB),
            "what's only available, or another field, was read as the memory free"
        );
        assert_eq!(kernel.available(), Ok(26 * GIB));
        fs::write(dir.path().join("meminfo"), "MemFree: 1048576 kB\n").unwrap();
        assert_eq!(
            kernel.available(),
            Ok(0),
            "a kernel that doesn't say what's available is taken to have room for a load"
        );
    }

    #[test]
    fn the_kernel_here_says_its_memory_free_available_and_what_reclaim_cost() {
        let mut kernel = Kernel::here();
        let free = kernel
            .free()
            .expect("this kernel's memory free wasn't read");
        let available = kernel
            .available()
            .expect("this kernel's memory available wasn't read");
        assert!(
            free > 0 && available > 0,
            "a running kernel was read as having no memory free ({free}) or available \
             ({available})"
        );
        kernel
            .reclaimed()
            .expect("this kernel's count of what reclaim cost wasn't read");
    }

    #[test]
    fn idle_cache_is_counted_in_each_group_under_the_users_and_only_above_its_floors() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        // Far above its floors: all that's idle.
        group_in(dir.path(), "background.slice", "50000\n", "0\n", "0\n");
        // 4000 above its soft floor, the greater: no more than that.
        group_in(dir.path(), "app.slice", "20000\n", "13000\n", "16000\n");
        // 2500 above its hard floor, the greater here.
        group_in(dir.path(), "session.slice", "20000\n", "17500\n", "0\n");
        // Under its floor: none, and not a count below nothing.
        group_in(dir.path(), "agents.slice", "20000\n", "0\n", "30000\n");
        // A floor of all it holds: none.
        group_in(dir.path(), "kept.service", "50000\n", "0\n", "max\n");
        group_in(dir.path(), "held.service", "50000\n", "max\n", "0\n");
        // No slice, and counted as the slices are.
        group_in(dir.path(), "init.scope", "9100\n", "0\n", "100\n");
        // The group's own files are no group under it.
        fs::write(dir.path().join("group").join("memory.stat"), "").unwrap();
        assert_eq!(kernel.idle(), Ok(9000 + 4000 + 2500 + 9000));
        assert!(
            kernel.uncounted.is_empty(),
            "a group that said its cache was said not to: {:?}",
            kernel.uncounted
        );
    }

    #[test]
    fn a_group_that_doesnt_say_its_cache_or_floors_is_asked_for_none_and_said_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        group_in(dir.path(), "background.slice", "50000\n", "0\n", "0\n");
        let floorless = group_in(dir.path(), "jobs.slice", "50000\n", "0\n", "0\n");
        fs::remove_file(floorless.join("memory.low")).unwrap();
        group_in(dir.path(), "odd.slice", "many\n", "0\n", "0\n");
        let statless = group_in(dir.path(), "app.slice", "50000\n", "0\n", "0\n");
        fs::write(statless.join("memory.stat"), "file 12\ninactive_file 4\n").unwrap();
        // One whose floor's taking can't be told is asked for none.
        let untold = group_in(dir.path(), "session.slice", "50000\n", "0\n", "0\n");
        fs::write(untold.join("memory.events"), "high 0\nmax 0\n").unwrap();
        for _ in 0..2 {
            assert_eq!(
                kernel.idle(),
                Ok(9000),
                "cache a group didn't say is above its floors was counted idle"
            );
        }
        assert_eq!(
            kernel.uncounted.iter().collect::<Vec<_>>(),
            ["app.slice", "jobs.slice", "odd.slice", "session.slice"]
        );
        assert_eq!(
            kernel.floors().keys().collect::<Vec<_>>(),
            ["app.slice", "background.slice", "jobs.slice", "odd.slice"],
            "a group that doesn't count its floor taken from was read as never taken from"
        );
        assert_eq!(
            above_its_floors(&dir.path().join("group").join("odd.slice")),
            Err(format!(
                "{}/group/odd.slice/memory.current says many, no count of bytes",
                dir.path().display()
            ))
        );
    }

    #[test]
    fn the_kernel_counts_how_often_each_groups_soft_floor_was_taken_from() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        let app = group_in(dir.path(), "app.slice", "50000\n", "0\n", "0\n");
        fs::write(
            app.join("memory.events"),
            "low 12\nhigh 0\nmax 0\noom 0\noom_kill 0\noom_group_kill 0\n",
        )
        .unwrap();
        let agents = group_in(dir.path(), "agents.slice", "50000\n", "0\n", "0\n");
        fs::write(agents.join("memory.events"), "high 400\nlow 3\n").unwrap();
        // One that doesn't say is left out, not counted as never taken
        // from.
        let silent = group_in(dir.path(), "jobs.slice", "50000\n", "0\n", "0\n");
        fs::remove_file(silent.join("memory.events")).unwrap();
        assert_eq!(
            kernel.floors(),
            Floors::from([("agents.slice".to_owned(), 3), ("app.slice".to_owned(), 12)])
        );
    }

    #[test]
    fn the_kernel_is_asked_for_file_cache_alone_in_the_users_group() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        kernel.ask(GIB).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("group").join("memory.reclaim")).unwrap(),
            "1073741824 swappiness=0",
            "an ask without those words takes programs' own memory to swap as well"
        );
    }

    #[test]
    fn a_kernel_with_no_group_of_a_users_says_so_and_asks_nothing() {
        let mut kernel = Kernel {
            group: Err("this runs under no group of a user's".to_owned()),
            proc: PathBuf::from("/proc"),
            uncounted: BTreeSet::new(),
        };
        assert_eq!(
            kernel.idle(),
            Err("this runs under no group of a user's".to_owned())
        );
        assert!(kernel.ask(GIB).is_err(), "asked of no group");
        assert_eq!(kernel.floors(), Floors::new());
    }

    #[test]
    fn a_kernel_that_cant_be_read_says_which_file_and_why() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        let why = kernel.free().expect_err("no meminfo was read");
        assert!(
            why.starts_with(&format!("reading {}/meminfo: ", dir.path().display())),
            "said otherwise: {why}"
        );
        let why = kernel.available().expect_err("no meminfo was read");
        assert!(
            why.starts_with(&format!("reading {}/meminfo: ", dir.path().display())),
            "said otherwise: {why}"
        );
        fs::remove_dir(dir.path().join("group")).unwrap();
        let why = kernel.idle().expect_err("no group was read");
        assert!(
            why.starts_with(&format!("reading {}/group: ", dir.path().display())),
            "said otherwise: {why}"
        );
        fs::write(dir.path().join("meminfo"), "MemTotal: 1 kB\n").unwrap();
        assert_eq!(
            kernel.free(),
            Err("/proc/meminfo says no MemFree".to_owned())
        );
    }

    #[test]
    fn what_reclaim_cost_is_every_zones_stalls_and_the_pages_direct_reclaim_scanned() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        fs::write(
            dir.path().join("vmstat"),
            "nr_free_pages 2900000\nallocstall_dma 0\nallocstall_dma32 3\n\
             allocstall_normal 10761\nallocstall_movable 40\npgscan_kswapd 99\n\
             pgscan_direct_throttle 7\npgscan_direct 1700000\n",
        )
        .unwrap();
        assert_eq!(
            kernel.reclaimed(),
            Ok(Reclaimed {
                stalls: 10_804,
                scanned: 1_700_000
            })
        );
        for uncounted in [
            "nr_free_pages 2900000\n",
            "allocstall_normal 10761\npgscan_direct_throttle 7\n",
            "pgscan_direct 1700000\n",
        ] {
            fs::write(dir.path().join("vmstat"), uncounted).unwrap();
            assert_eq!(
                kernel.reclaimed(),
                Err("/proc/vmstat counts no stalls or pages scanned".to_owned()),
                "a count the kernel didn't give was read as none, from {uncounted:?}"
            );
        }
    }

    #[test]
    fn memory_is_read_in_bytes_by_its_fields_name() {
        let meminfo = "MemTotal:       65536000 kB\nMemFree:         1048576 kB\n\
                       MemAvailable:   27262976 kB\n";
        assert_eq!(said(meminfo, "MemFree:"), Some(GIB));
        assert_eq!(said(meminfo, "MemAvailable:"), Some(26 * GIB));
        assert_eq!(said("MemTotal: 1 kB\n", "MemFree:"), None);
    }

    #[test]
    fn a_groups_idle_cache_is_its_inactive_less_the_mapped_and_the_being_written() {
        let stat = "anon 100\nfile 12035629056\nfile_mapped 1810448384\nfile_dirty 1048576\n\
                    file_writeback 2097152\nshmem 108380160\ninactive_anon 5\n\
                    inactive_file 9771675648\nactive_file 2155573248\n";
        assert_eq!(
            idle_in(stat),
            Some(9_771_675_648 - 1_810_448_384 - 1_048_576 - 2_097_152)
        );
        assert_eq!(
            idle_in("inactive_file 5\nfile_mapped 9\nfile_dirty 0\nfile_writeback 0\n"),
            Some(0),
            "more mapped than inactive is none idle, not a count below nothing"
        );
        assert_eq!(idle_in("file 12\ninactive_file 4\n"), None);
    }

    #[test]
    fn the_users_group_is_the_one_all_they_run_is_under() {
        let cgroup = "0::/user.slice/user-1000.slice/user@1000.service/background.slice/\
                      call-transcripts.service\n";
        assert_eq!(
            users_group(cgroup),
            Some(PathBuf::from(
                "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"
            ))
        );
        assert_eq!(users_group("0::/system.slice/sshd.service\n"), None);
        assert_eq!(
            users_group("0::/user.slice/user-1000.slice/session-2.scope\n"),
            None
        );
    }
}
