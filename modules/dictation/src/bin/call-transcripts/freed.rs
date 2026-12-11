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
//! Only cache that's surely idle is asked for: what the group's
//! `memory.stat` counts as inactive, less all that is mapped, dirty or
//! being written back, as jobs-sorter's revive.rs counts its own slice's
//! and for its reason, that an ask for cache which outruns the idle goes
//! on to the pages programs map, their own code among them, before it
//! says so. Each step is no more than that figure as it reads then. The
//! figure counts cache the slices under the group keep with floors of
//! their own (modules/slices), which an ask of the group can't take, so
//! the kernel may answer that it gave less sooner than the figure says;
//! that ends the asking.
//!
//! The room is made as far as it can be, and the model loads whether
//! or not it was reached, as it did before there was any: a summary
//! that waited for a room would wait for good where the cache is
//! charged elsewhere, to the system's services or to no group, which
//! takes root to ask for and on that day was about half of what went.
//! What's left short the load takes as it always did, and the journal
//! says how short it was and what the load then cost (ask.rs).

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

/// What making a room came to: how many asks were made, none when it
/// was free already, the memory free before the first and after the
/// last, in bytes, and why the asking ended short of the room, where it
/// did.
#[derive(Debug, PartialEq, Eq)]
pub struct Made {
    pub asks: u32,
    pub before: u64,
    pub after: u64,
    pub short: Option<String>,
}

/// Makes what it can of `needed` bytes of memory free, asking the
/// user's group for its idle cache a step at a time, and says what that
/// came to. A room left short is no failure: what loads into it takes
/// the rest as it would have taken it all.
///
/// # Errors
///
/// When the memory free can't be read, so nothing is known of the room.
pub fn make(needed: u64, memory: &mut dyn Memory) -> Result<Made, String> {
    let before = memory.free()?;
    // Twice what the room needs when nothing else takes memory, since
    // what else runs takes some of what each ask frees; past that the
    // asks would only race it, at the cost of its cache.
    let mut allowed = u32::try_from(
        needed
            .saturating_sub(before)
            .div_ceil(STEP)
            .saturating_mul(2),
    )
    .unwrap_or(u32::MAX);
    let mut gave_out = false;
    let mut asks = 0;
    loop {
        let free = memory.free()?;
        let made = |short: Option<String>| Made {
            asks,
            before,
            after: free,
            short,
        };
        if free >= needed {
            return Ok(made(None));
        }
        let gave = || "its group having given the idle cache it could".to_owned();
        if asks == allowed {
            return Ok(made(Some(if gave_out {
                gave()
            } else {
                "other programs taking what its group's cache freed".to_owned()
            })));
        }
        // No more than is surely idle now, which other programs and the
        // asks before this one have changed.
        let idle = match memory.idle() {
            Ok(idle) => idle,
            Err(why) => {
                return Ok(made(Some(format!(
                    "its group's idle cache not to be read: {why}"
                ))));
            }
        };
        if idle < LEAST {
            return Ok(made(Some(gave())));
        }
        asks += 1;
        match memory.ask(STEP.min(needed - free).max(LEAST).min(idle)) {
            Ok(()) => {}
            // What the group could give is given, so this ask is the
            // last, and the memory free is read once more after it.
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                gave_out = true;
                allowed = asks;
            }
            Err(error) => {
                return Ok(Made {
                    asks,
                    before,
                    after: free,
                    short: Some(format!("its group's cache not to be asked for: {error}")),
                });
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
    /// Where the kernel says its memory, `/proc` but in a case.
    proc: PathBuf,
}

/// What the kernel's counters say reclaim has cost every program since
/// the machine started: the allocations that waited in it, and the
/// pages it looked at for them while they waited.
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
        }
    }

    fn group(&self) -> Result<&Path, String> {
        self.group.as_deref().map_err(Clone::clone)
    }

    fn said_in(&self, file: &str) -> Result<String, String> {
        let path = self.proc.join(file);
        fs::read_to_string(&path).map_err(|why| format!("reading {}: {why}", path.display()))
    }

    /// What reclaim has cost so far, from `/proc/vmstat`, to be read
    /// before and after a load.
    ///
    /// # Errors
    ///
    /// When the file can't be read or doesn't count them.
    pub fn reclaimed(&self) -> Result<Reclaimed, String> {
        reclaimed_in(&self.said_in("vmstat")?)
            .ok_or_else(|| "/proc/vmstat counts no stalls or pages scanned".to_owned())
    }
}

impl Memory for Kernel {
    fn free(&mut self) -> Result<u64, String> {
        said(&self.said_in("meminfo")?, "MemFree:")
            .ok_or_else(|| "/proc/meminfo says no MemFree".to_owned())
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

/// What `/proc/vmstat` counts of reclaim's cost: its `allocstall_` lines,
/// one a zone, summed, and `pgscan_direct`.
fn reclaimed_in(vmstat: &str) -> Option<Reclaimed> {
    let count = |line: &str| line.split_whitespace().nth(1)?.parse::<u64>().ok();
    let stalls: Vec<u64> = vmstat
        .lines()
        .filter(|line| line.starts_with("allocstall_"))
        .filter_map(count)
        .collect();
    let scanned = vmstat
        .lines()
        .find(|line| line.starts_with("pgscan_direct "))
        .and_then(count)?;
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
        /// Why the memory free can't be read, from the read after this
        /// many.
        pub unread_free: Option<(usize, String)>,
        /// Why the group's idle cache can't be read.
        pub unread_idle: Option<String>,
        pub read_free: usize,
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
                unread_free: None,
                unread_idle: None,
                read_free: 0,
                asked: Vec::new(),
                paused: Vec::new(),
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

        fn idle(&mut self) -> Result<u64, String> {
            self.unread_idle.clone().map_or(Ok(self.idle), Err)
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

    const MIB: u64 = 1 << 20;

    fn short(asks: u32, before: u64, after: u64, why: &str) -> Made {
        Made {
            asks,
            before,
            after,
            short: Some(why.to_owned()),
        }
    }

    #[test]
    fn memory_free_already_is_asked_for_nothing() {
        let mut memory = Stood::with(17 * GIB, 9 * GIB);
        assert_eq!(
            make(16 * GIB, &mut memory),
            Ok(Made {
                asks: 0,
                before: 17 * GIB,
                after: 17 * GIB,
                short: None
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
                after: 16 * GIB,
                short: None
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
    fn idle_cache_that_cant_cover_the_room_is_given_all_the_same() {
        let mut memory = Stood::with(3 * GIB, 6 * GIB);
        assert_eq!(
            make(16 * GIB, &mut memory),
            Ok(short(
                6,
                3 * GIB,
                9 * GIB,
                "its group having given the idle cache it could"
            )),
            "the load takes what's short either way, so what's idle is better given gently"
        );
        assert_eq!(memory.asked, [GIB; 6]);
    }

    #[test]
    fn a_step_is_no_more_than_is_idle_then_and_ends_when_none_is() {
        let mut memory = Stood::with(14 * GIB, 2 * GIB + GIB / 2);
        memory.wakes = GIB;
        assert_eq!(
            make(16 * GIB, &mut memory),
            Ok(short(
                2,
                14 * GIB,
                15 * GIB + GIB / 2,
                "its group having given the idle cache it could"
            ))
        );
        assert_eq!(
            memory.asked,
            [GIB, GIB / 2],
            "an ask went past the cache idle as it was made, onto pages programs use"
        );
    }

    #[test]
    fn a_room_short_by_a_little_is_asked_for_the_least_and_not_given_up() {
        let mut memory = Stood::with(16 * GIB - MIB / 2, 9 * GIB);
        assert_eq!(
            make(16 * GIB, &mut memory).map(|made| (made.asks, made.short)),
            Ok((1, None)),
            "half a mebibyte short with gibibytes idle ended the asking"
        );
        assert_eq!(memory.asked, [LEAST]);
        let mut memory = Stood::with(15 * GIB, MIB - 1);
        assert_eq!(
            make(16 * GIB, &mut memory),
            Ok(short(
                0,
                15 * GIB,
                15 * GIB,
                "its group having given the idle cache it could"
            )),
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
        assert_eq!(
            make(16 * GIB, &mut memory),
            Ok(short(
                2,
                13 * GIB,
                14 * GIB + GIB / 2,
                "its group having given the idle cache it could"
            ))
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
            make(16 * GIB, &mut memory).map(|made| (made.asks, made.short)),
            Ok((1, None)),
            "the memory free wasn't read again after the last ask"
        );
    }

    #[test]
    fn asks_that_other_programs_outrun_stop_at_twice_the_room() {
        let mut memory = Stood::with(14 * GIB, 40 * GIB);
        memory.taken = GIB;
        assert_eq!(
            make(16 * GIB, &mut memory),
            Ok(short(
                4,
                14 * GIB,
                14 * GIB,
                "other programs taking what its group's cache freed"
            ))
        );
        assert_eq!(
            memory.asked.len(),
            4,
            "two gibibytes short allows four asks: {:?}",
            memory.asked
        );
    }

    #[test]
    fn a_kernel_that_wont_be_asked_is_asked_once_and_the_room_left_short() {
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.refuses = Some(io::ErrorKind::PermissionDenied);
        let made = make(16 * GIB, &mut memory).expect("a refused ask left nothing to load by");
        assert_eq!(
            (made.asks, made.before, made.after),
            (1, 14 * GIB, 14 * GIB)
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
            make(16 * GIB, &mut memory),
            Ok(short(
                0,
                14 * GIB,
                14 * GIB,
                "its group's idle cache not to be read: this runs under no group of a user's"
            ))
        );
        assert!(
            memory.asked.is_empty(),
            "cache not known to be idle was asked for"
        );
    }

    #[test]
    fn memory_free_that_cant_be_read_says_so_at_the_first_read_and_at_a_later_one() {
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.unread_free = Some((0, "reading /proc/meminfo: gone".to_owned()));
        assert_eq!(
            make(16 * GIB, &mut memory),
            Err("reading /proc/meminfo: gone".to_owned())
        );
        assert!(
            memory.asked.is_empty(),
            "asked with the memory free unknown"
        );
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        // Read before the asking, and again as each ask is weighed.
        memory.unread_free = Some((2, "reading /proc/meminfo: gone".to_owned()));
        assert_eq!(
            make(16 * GIB, &mut memory),
            Err("reading /proc/meminfo: gone".to_owned())
        );
        assert_eq!(
            memory.asked,
            [GIB],
            "the asking went on with the memory free unknown"
        );
    }

    /// A kernel whose files are a folder's: `proc` and the user's group.
    fn kernel_in(dir: &Path) -> Kernel {
        let group = dir.join("group");
        fs::create_dir_all(&group).unwrap();
        Kernel {
            group: Ok(group),
            proc: dir.to_owned(),
        }
    }

    #[test]
    fn the_kernel_is_read_for_memory_free_and_its_groups_idle_cache() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        fs::write(
            dir.path().join("meminfo"),
            "MemTotal:       65536000 kB\nMemFree:         1048576 kB\n\
             MemAvailable:   27262976 kB\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("group").join("memory.stat"),
            "inactive_file 9000\nfile_mapped 500\nfile_dirty 30\nfile_writeback 4\n",
        )
        .unwrap();
        assert_eq!(
            kernel.free(),
            Ok(GIB),
            "what's only available, or another field, was read as the memory free"
        );
        assert_eq!(kernel.idle(), Ok(9000 - 500 - 30 - 4));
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
        };
        assert_eq!(
            kernel.idle(),
            Err("this runs under no group of a user's".to_owned())
        );
        assert!(kernel.ask(GIB).is_err(), "asked of no group");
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
        let why = kernel.idle().expect_err("no memory.stat was read");
        assert!(
            why.starts_with(&format!(
                "reading {}/group/memory.stat: ",
                dir.path().display()
            )),
            "said otherwise: {why}"
        );
        fs::write(dir.path().join("meminfo"), "MemTotal: 1 kB\n").unwrap();
        assert_eq!(
            kernel.free(),
            Err("/proc/meminfo says no MemFree".to_owned())
        );
    }

    #[test]
    fn what_reclaim_cost_is_every_zones_stalls_and_the_pages_scanned_for_them() {
        let dir = tempfile::tempdir().unwrap();
        let kernel = kernel_in(dir.path());
        fs::write(
            dir.path().join("vmstat"),
            "nr_free_pages 2900000\nallocstall_dma 0\nallocstall_dma32 3\n\
             allocstall_normal 10761\nallocstall_movable 40\npgscan_kswapd 99\n\
             pgscan_direct 1700000\npgscan_direct_throttle 7\n",
        )
        .unwrap();
        assert_eq!(
            kernel.reclaimed(),
            Ok(Reclaimed {
                stalls: 10_804,
                scanned: 1_700_000
            })
        );
        fs::write(dir.path().join("vmstat"), "nr_free_pages 2900000\n").unwrap();
        assert_eq!(
            kernel.reclaimed(),
            Err("/proc/vmstat counts no stalls or pages scanned".to_owned())
        );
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
