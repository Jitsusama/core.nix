//! Frees the memory the summarizer's model takes, before the model loads.
//!
//! A model on the GPU takes about its size in memory that no cgroup is
//! charged for, as fast as the driver allocates it. Memory that's only
//! available, idle cache the kernel counts in `MemAvailable`, reaches
//! the driver through direct reclaim, which every program allocating
//! meanwhile waits in. On 11 December a summary's load took 15 GB in
//! 48 s as a call ended: 12.4 GB of idle cache went in 17 s, with 10,761
//! allocation stalls and the Normal zone 2 MiB above its floor.
//!
//! So the room is made first, by this process alone and a step at a
//! time. While `MemFree` is short of what the model takes, the group of
//! everything the user runs (`user@UID.service`) is asked through its
//! `memory.reclaim` for a step of file cache alone (`swappiness=0`, as
//! jobs-sorter's leftovers.rs asks), and then left be for a moment. The
//! asker does that reclaim itself, so nothing else waits in it, and
//! systemd hands that file to the user, so no root is asked. The daemon
//! ends this process the second a call starts (summarizer.rs), and the
//! asking with it.
//!
//! Only cache that's surely idle is asked for: what the group's
//! `memory.stat` counts as inactive, less all that is mapped, dirty or
//! being written back, as jobs-sorter's revive.rs counts it and for its
//! reason, that an ask for cache which outruns the idle goes on to the
//! pages programs map, their own code among them, before it says so.
//! Each step is no more than that figure as it reads then. The jobs
//! sorter asks the same group for the same cache when memory runs low,
//! so this isn't alone there, and what the other took is simply not
//! there to ask for.
//!
//! Nothing is asked for unless the memory free and the group's idle
//! cache together cover the model: cache given up for a load that then
//! can't happen is read again from the disk for nothing, and given up
//! again at every try. Cache charged elsewhere, to the system's services
//! or to no group, takes root to ask for; on that day it was about half
//! of what went. Where the room can't be made the model doesn't load,
//! and the daemon tries again later.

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

/// The least idle cache worth an ask: under it the group has no more to
/// give that's surely idle.
const LEAST: u64 = 1 << 20;

/// The memory an ask is made of, so a case can stand in for the kernel.
pub trait Memory {
    /// The memory no program or cache holds, in bytes.
    fn free(&mut self) -> Result<u64, String>;
    /// The file cache the user's group holds that's surely idle, in
    /// bytes.
    fn idle(&mut self) -> Result<u64, String>;
    /// Asks the user's group to give `bytes` of its file cache back. The
    /// kernel answers an ask it met only in part with `EAGAIN`.
    fn ask(&mut self, bytes: u64) -> io::Result<()>;
    /// Leaves the kernel be for `time`.
    fn pause(&mut self, time: Duration);
}

/// Why the room wasn't made.
#[derive(Debug, PartialEq, Eq)]
pub enum Unmade {
    /// It can't be made now, and may be later: the memory free and the
    /// group's idle cache don't cover it, the group gave all it could,
    /// or other programs took what the asks freed.
    Short(String),
    /// The kernel wouldn't be read or asked, which waiting doesn't mend.
    Failed(String),
}

/// The room, made: how many asks it took, none when it was free
/// already, and the memory free before the first and after the last,
/// in bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct Made {
    pub asks: u32,
    pub before: u64,
    pub after: u64,
}

/// Makes `needed` bytes of memory free, asking the user's group for its
/// idle cache a step at a time.
///
/// # Errors
///
/// Why the room isn't made, as [`Unmade`] says.
pub fn make(needed: u64, memory: &mut dyn Memory) -> Result<Made, Unmade> {
    let mib = |bytes: u64| bytes >> 20;
    let before = memory.free().map_err(Unmade::Failed)?;
    if before >= needed {
        return Ok(Made {
            asks: 0,
            before,
            after: before,
        });
    }
    let idle = memory.idle().map_err(Unmade::Failed)?;
    if before.saturating_add(idle) < needed {
        return Err(Unmade::Short(format!(
            "the summarizer waits for {} MiB free, and {} MiB is, with {} MiB of idle cache its \
             group could give",
            mib(needed),
            mib(before),
            mib(idle)
        )));
    }
    // Twice what the room needs when nothing else takes memory, since
    // what else runs takes some of what each ask frees; past that the
    // asks would only race it, at the cost of its cache.
    let mut allowed =
        u32::try_from((needed - before).div_ceil(STEP).saturating_mul(2)).unwrap_or(u32::MAX);
    let mut gave_out = false;
    let mut asks = 0;
    loop {
        let free = memory.free().map_err(Unmade::Failed)?;
        if free >= needed {
            return Ok(Made {
                asks,
                before,
                after: free,
            });
        }
        // No more than is surely idle now, which other programs and the
        // asks before this one have changed.
        let step = STEP
            .min(needed - free)
            .min(memory.idle().map_err(Unmade::Failed)?);
        if asks == allowed || step < LEAST {
            let why = if gave_out || step < LEAST {
                "its group having given the idle cache it could"
            } else {
                "other programs taking what its group's cache freed"
            };
            return Err(Unmade::Short(format!(
                "the summarizer waits for {} MiB free, and {} MiB is after {asks} asks, {why}",
                mib(needed),
                mib(free)
            )));
        }
        asks += 1;
        match memory.ask(step) {
            Ok(()) => {}
            // What the group could give is given, so this ask is the
            // last, and the memory free is read once more after it.
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                gave_out = true;
                allowed = asks;
            }
            Err(error) => {
                return Err(Unmade::Failed(format!(
                    "the summarizer needs {} MiB free, and {} MiB is, with its group's cache \
                     not to be asked for: {error}",
                    mib(needed),
                    mib(free)
                )));
            }
        }
        memory.pause(BETWEEN);
    }
}

/// The kernel's own memory, and the user's group in it that this process
/// runs under.
pub struct Kernel {
    /// The group's folder in the cgroup tree, or why there's none.
    group: Result<PathBuf, String>,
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
        Self { group }
    }

    fn group(&self) -> Result<&Path, String> {
        self.group.as_deref().map_err(Clone::clone)
    }
}

impl Memory for Kernel {
    fn free(&mut self) -> Result<u64, String> {
        let meminfo = fs::read_to_string("/proc/meminfo")
            .map_err(|why| format!("reading /proc/meminfo: {why}"))?;
        said(&meminfo, "MemFree:").ok_or_else(|| "/proc/meminfo says no MemFree".to_owned())
    }

    fn idle(&mut self) -> Result<u64, String> {
        let stat = self.group()?.join("memory.stat");
        let read = fs::read_to_string(&stat)
            .map_err(|why| format!("reading {}: {why}", stat.display()))?;
        idle_in(&read).ok_or_else(|| format!("{} doesn't say its idle cache", stat.display()))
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
}

/// The bytes `/proc/meminfo` gives for `field`, named with its colon.
pub fn said(meminfo: &str, field: &str) -> Option<u64> {
    let line = meminfo.lines().find(|line| line.starts_with(field))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes * 1024)
}

/// The file cache a group's `memory.stat` counts that nothing maps and
/// no write holds, in bytes: its inactive cache less all that is
/// mapped, dirty or being written back, as jobs-sorter's revive.rs
/// counts it. Those may be the same pages or others, so it's a floor
/// under what is idle, never more than it.
fn idle_in(stat: &str) -> Option<u64> {
    let line = |name: &str| -> Option<u64> {
        stat.lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|bytes| bytes.trim().parse().ok())
    };
    Some(
        line("inactive_file ")?
            .saturating_sub(line("file_mapped ")?)
            .saturating_sub(line("file_dirty ")?)
            .saturating_sub(line("file_writeback ")?),
    )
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

/// A kernel for the cases, here and where a model's room is asked for
/// (ask.rs): it frees what it's asked for, as far as its group gives,
/// and says what was asked of it.
#[cfg(test)]
pub mod stand_in {
    use super::{Duration, Memory, io};

    pub const GIB: u64 = 1 << 30;

    pub struct Stood {
        pub free: u64,
        /// The idle cache the group says it holds.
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
        /// What the kernel answers an ask with, in place of giving.
        pub refuses: Option<io::ErrorKind>,
        pub asked: Vec<u64>,
        pub paused: Vec<Duration>,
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
                refuses: None,
                asked: Vec::new(),
                paused: Vec::new(),
            }
        }
    }

    impl Memory for Stood {
        fn free(&mut self) -> Result<u64, String> {
            Ok(self.free)
        }

        fn idle(&mut self) -> Result<u64, String> {
            Ok(self.idle)
        }

        fn ask(&mut self, bytes: u64) -> io::Result<()> {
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
            self.idle = self.idle.saturating_sub(self.wakes);
            self.gives = self.gives.min(self.idle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::stand_in::{GIB, Stood};
    use super::*;

    fn short(why: &str) -> Result<Made, Unmade> {
        Err(Unmade::Short(why.to_owned()))
    }

    #[test]
    fn memory_free_already_is_asked_for_nothing() {
        let mut memory = Stood::with(17 * GIB, 9 * GIB);
        assert_eq!(
            make(16 * GIB, &mut memory),
            Ok(Made {
                asks: 0,
                before: 17 * GIB,
                after: 17 * GIB
            })
        );
        assert!(
            memory.asked.is_empty(),
            "cache was asked for with the room free: {:?}",
            memory.asked
        );
    }

    #[test]
    fn the_room_is_made_a_step_at_a_time_with_a_pause_after_each() {
        let mut memory = Stood::with(11 * GIB + GIB / 2, 9 * GIB);
        assert_eq!(
            make(16 * GIB, &mut memory),
            Ok(Made {
                asks: 5,
                before: 11 * GIB + GIB / 2,
                after: 16 * GIB
            }),
            "what it took, and the memory free before and after, aren't said as they were"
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
    fn idle_cache_that_cant_cover_the_room_is_left_alone() {
        let mut memory = Stood::with(3 * GIB, 6 * GIB);
        assert_eq!(
            make(16 * GIB, &mut memory),
            short(
                "the summarizer waits for 16384 MiB free, and 3072 MiB is, with 6144 MiB of \
                 idle cache its group could give"
            )
        );
        assert!(
            memory.asked.is_empty(),
            "cache was given up for a load that can't happen: {:?}",
            memory.asked
        );
    }

    #[test]
    fn a_step_is_no_more_than_is_idle_then_and_ends_when_none_is() {
        let mut memory = Stood::with(14 * GIB, 2 * GIB + GIB / 2);
        memory.wakes = GIB;
        assert_eq!(
            make(16 * GIB, &mut memory),
            short(
                "the summarizer waits for 16384 MiB free, and 15872 MiB is after 2 asks, its \
                 group having given the idle cache it could"
            )
        );
        assert_eq!(
            memory.asked,
            [GIB, GIB / 2],
            "an ask went past the cache idle as it was made, onto pages programs use"
        );
    }

    #[test]
    fn a_group_that_gives_out_short_of_the_room_ends_the_asking() {
        let mut memory = Stood::with(13 * GIB, 5 * GIB);
        memory.gives = GIB + GIB / 2;
        assert_eq!(
            make(16 * GIB, &mut memory),
            short(
                "the summarizer waits for 16384 MiB free, and 14848 MiB is after 2 asks, its \
                 group having given the idle cache it could"
            )
        );
        assert_eq!(
            memory.asked,
            [GIB, GIB],
            "the asking went on after the group gave out"
        );
    }

    #[test]
    fn memory_freed_elsewhere_after_the_group_gave_out_still_makes_the_room() {
        let mut memory = Stood::with(15 * GIB, 5 * GIB);
        memory.gives = GIB / 2;
        memory.comes = GIB / 2;
        assert_eq!(
            make(16 * GIB, &mut memory).map(|made| made.asks),
            Ok(1),
            "the memory free wasn't read again after the last ask"
        );
    }

    #[test]
    fn asks_that_other_programs_outrun_stop_at_twice_the_room() {
        let mut memory = Stood::with(14 * GIB, 40 * GIB);
        memory.taken = GIB;
        assert_eq!(
            make(16 * GIB, &mut memory),
            short(
                "the summarizer waits for 16384 MiB free, and 14336 MiB is after 4 asks, other \
                 programs taking what its group's cache freed"
            )
        );
        assert_eq!(
            memory.asked.len(),
            4,
            "two gibibytes short allows four asks: {:?}",
            memory.asked
        );
    }

    #[test]
    fn a_kernel_that_wont_be_asked_is_a_failure_and_asked_once() {
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.refuses = Some(io::ErrorKind::PermissionDenied);
        let Err(Unmade::Failed(why)) = make(16 * GIB, &mut memory) else {
            panic!("an ask the kernel refused was taken as room made, or as a wait");
        };
        assert!(
            why.starts_with(
                "the summarizer needs 16384 MiB free, and 14336 MiB is, with its group's cache \
                 not to be asked for: "
            ),
            "said otherwise: {why}"
        );
        assert_eq!(memory.asked.len(), 1, "asked again after a refusal");
        assert!(memory.paused.is_empty(), "paused after a refusal");
    }

    #[test]
    fn memory_free_is_read_in_bytes_and_not_what_is_only_available() {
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
