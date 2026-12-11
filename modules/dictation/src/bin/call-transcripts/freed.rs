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
//! time. While `MemFree` is short of what the model takes, one of the
//! groups directly under the group of everything the user runs
//! (`user@UID.service`) is asked through its own `memory.reclaim` for a
//! step of file cache alone (`swappiness=0`, as jobs-sorter's
//! leftovers.rs asks the groups it ends), and then left be for a
//! moment. The asker does that reclaim itself, so nothing else waits in
//! it, and those files are the user's own manager's, so no root is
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
//! And only cache above the floors (modules/slices), so that the
//! asking takes nothing the load's own reclaim, which is the whole
//! machine's and honours every floor, would have left. Floors sit at
//! three heights. The user's group and the groups over it keep the
//! account's: an ask inside the account doesn't see those, so all that
//! is asked for is held to the least any of them holds above its
//! floors. Each group under the user's keeps its own, which an ask of
//! that group doesn't see either, so its figure is held to what it
//! holds above them. And units inside a group keep theirs, which the
//! kernel does honour for an ask of the group, but whose idle cache
//! the group's own counts take in, so a group's figure is summed over
//! the groups inside it, each held the same way, all the way down.
//!
//! The group with the most to give is asked first, and the two the
//! user touches, `app.slice` and `session.slice`, only once the others
//! have none. The kernel's own count is the test of each figure: a
//! group's `memory.events` counts the times a soft floor in it was
//! taken from, by any reclaim, so it's read straight before and after
//! each ask of that group, and a group whose count rose across one is
//! asked no more, as is one that gave less than it was asked for or
//! wouldn't be asked.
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
//! is read by; the making itself is a hundred lines.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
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

/// The least cache worth an ask: with less than it idle a group has
/// no more to give that's surely idle, and a room short by less is
/// asked for this much, since the memory free moves by more between two
/// reads of it.
const LEAST: u64 = 1 << 20;

/// The groups asked only once every other has no idle cache left: what
/// the user touches, the programs they opened and the desktop itself,
/// which the load's own reclaim reaches last by their floors.
const LAST: [&str; 2] = ["app.slice", "session.slice"];

/// Why the asking ends where no group has idle cache left to ask for.
const GAVE: &str = "its groups having given the idle cache they could";

/// The memory a model loads into, so a case can stand in for the kernel.
pub trait Memory {
    /// The memory no program or cache holds, in bytes.
    fn free(&mut self) -> Result<u64, String>;
    /// The memory a new program could have, in bytes, idle cache it
    /// would have to give up first among it.
    fn available(&mut self) -> Result<u64, String>;
    /// Each group directly under the user's, by name and in the order
    /// of their names, with the file cache it holds that's surely idle
    /// and above every floor, in bytes.
    fn idle(&mut self) -> Result<Vec<(String, u64)>, String>;
    /// How often a soft floor in `group` has been taken from so far;
    /// none where it doesn't say.
    fn taken(&mut self, group: &str) -> Option<u64>;
    /// Asks `group` to give `bytes` of its file cache back. The kernel
    /// answers an ask it met only in part with `EAGAIN`.
    fn ask(&mut self, group: &str, bytes: u64) -> io::Result<()>;
    /// Leaves the kernel be for `time`.
    fn pause(&mut self, time: Duration);
    /// What reclaim has cost every program so far.
    fn reclaimed(&mut self) -> Result<Reclaimed, String>;
}

/// What making a room came to: how many asks the kernel took, the
/// cache those met in full were for and how many groups met one, the idle
/// cache above the floors in all the groups as the first ask was
/// weighed, none where none was, the memory free before the first ask
/// and after the last, all in bytes, why the asking ended short of the
/// room, where it did, and why each group asked no more was.
#[derive(Debug, PartialEq, Eq)]
pub struct Made {
    pub asks: u32,
    pub given: u64,
    pub gave: usize,
    pub idle: Option<u64>,
    pub before: u64,
    pub after: u64,
    pub short: Option<String>,
    pub out: Vec<String>,
}

/// Makes what it can of `needed` bytes of memory free, `before` of it
/// free already, asking the groups under the user's for their idle
/// cache a step at a time, and says what that came to. A room left
/// short is no failure: what loads into it takes the rest as it would
/// have taken it all.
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
        gave: 0,
        idle: None,
        before,
        after: before,
        short: None,
        out: Vec::new(),
    };
    // The groups asked no more, and those that met an ask.
    let mut out = BTreeSet::new();
    let mut gave = BTreeSet::new();
    while made.after < needed {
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
                made.short = Some(format!("its groups' idle cache not to be read: {why}"));
                break;
            }
        };
        if made.idle.is_none() {
            made.idle = Some(idle.iter().map(|(_, bytes)| bytes).sum());
        }
        let Some((group, most)) = next(&idle, &out) else {
            made.short = Some(GAVE.to_owned());
            break;
        };
        let bytes = STEP.min(needed - made.after).max(LEAST).min(most);
        let taken = memory.taken(&group);
        let asked = memory.ask(&group, bytes);
        let rose = taken
            .zip(memory.taken(&group))
            .is_some_and(|(before, after)| after > before);
        let ended = match asked {
            Ok(()) => {
                made.given += bytes;
                gave.insert(group.clone());
                None
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                Some(format!("{group} gave less than it was asked for"))
            }
            Err(error) => {
                // The kernel took no ask, so none is counted and it
                // isn't left be: the next group is asked at once.
                made.out
                    .push(format!("{group}'s cache wasn't to be asked for ({error})"));
                out.insert(group);
                continue;
            }
        };
        // A floor taken from is what the asking mustn't cost, so it's
        // the reason said where the ask was met only in part as well.
        let ended = if rose {
            Some(format!(
                "{group}'s floor was taken from across an ask of it"
            ))
        } else {
            ended
        };
        if let Some(why) = ended {
            made.out.push(why);
            out.insert(group);
        }
        made.asks += 1;
        memory.pause(BETWEEN);
        match memory.free() {
            Ok(free) => made.after = free,
            Err(why) => {
                made.short = Some(format!("the memory free not to be read: {why}"));
                break;
            }
        }
    }
    made.gave = gave.len();
    made
}

/// The group to ask next of `idle`, each group with its idle cache
/// above the floors, and how much it has: the one with the most, but
/// one of [`LAST`] only when no other has the least worth an ask, and
/// none of those `out` of the asking.
fn next(idle: &[(String, u64)], out: &BTreeSet<String>) -> Option<(String, u64)> {
    next_with(idle, out, LEAST)
}

/// `next`, where `least` bytes are the least worth an ask.
fn next_with(idle: &[(String, u64)], out: &BTreeSet<String>, least: u64) -> Option<(String, u64)> {
    let most = |last: bool| {
        idle.iter()
            .filter(|(group, bytes)| {
                LAST.contains(&group.as_str()) == last && !out.contains(group) && *bytes >= least
            })
            .max_by_key(|(_, bytes)| *bytes)
            .cloned()
    };
    most(false).or_else(|| most(true))
}

/// The kernel's own memory, and the user's group in it that this process
/// runs under.
pub struct Kernel {
    /// The group's folder in the cgroup tree, or why there's none.
    group: Result<PathBuf, String>,
    /// The groups over it, which keep the account's floors with it.
    over: Vec<PathBuf>,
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
        let over = group
            .as_deref()
            .map_or_else(|_| Vec::new(), |group| over(group, Path::new(GROUPS)));
        Self {
            group,
            over,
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

    fn idle(&mut self) -> Result<Vec<(String, u64)>, String> {
        // What the account holds above its own floors, which no ask
        // inside it sees: the least of the user's group's and of each
        // group's over it.
        let mut most = spare_in(self.group()?)?;
        for over in &self.over {
            most = most.min(spare_in(over)?);
        }
        let mut idle = Vec::new();
        for (group, folder) in self.under()? {
            // A group that doesn't count how often a soft floor in it
            // was taken from has none of its cache asked for, since
            // the asking couldn't tell when it took from under one.
            match floor_taken_from(&folder).and_then(|_| above_its_floors(&folder)) {
                Ok(bytes) => idle.push((group, bytes)),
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
        Ok(held_to(idle, most))
    }

    fn taken(&mut self, group: &str) -> Option<u64> {
        // A group that doesn't say its count has none of its cache
        // asked for, which is said where that's weighed (`idle`); with
        // no count there is no rise to read.
        floor_taken_from(&self.group().ok()?.join(group)).ok()
    }

    fn ask(&mut self, group: &str, bytes: u64) -> io::Result<()> {
        let file = self
            .group()
            .map_err(io::Error::other)?
            .join(group)
            .join("memory.reclaim");
        // Opened as it is and never made, so a group with no such file
        // says that, not that it may not be written.
        fs::OpenOptions::new()
            .write(true)
            .open(file)?
            .write_all(format!("{bytes} swappiness=0").as_bytes())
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

/// The figures of `idle`, each group's idle cache above its floors,
/// held to `most` bytes in all, in the order the groups are asked: the
/// first asked keeps what it has, and those after it what is left.
fn held_to(mut idle: Vec<(String, u64)>, most: u64) -> Vec<(String, u64)> {
    let mut left = most;
    let mut held = BTreeSet::new();
    while let Some((group, bytes)) = next_with(&idle, &held, 1) {
        let kept = bytes.min(left);
        left -= kept;
        for (name, figure) in &mut idle {
            if *name == group {
                *figure = kept;
            }
        }
        held.insert(group);
    }
    idle
}

/// The groups over `group` in the cgroup tree, up to its `root`.
fn over(group: &Path, root: &Path) -> Vec<PathBuf> {
    group
        .ancestors()
        .skip(1)
        .take_while(|over| *over != root && over.starts_with(root))
        .map(Path::to_owned)
        .collect()
}

/// The idle cache of the group in `folder` that an ask of it takes
/// without touching a floor, in bytes: its idle cache, or with groups
/// inside it the sum of theirs, each worked out the same way, and no
/// more than it holds above its own floors. A group inside that can't
/// be read has ended since it was listed, and holds none.
fn above_its_floors(folder: &Path) -> Result<u64, String> {
    let spare = spare_in(folder)?;
    let inside = inside(folder)?;
    let idle = if inside.is_empty() {
        let stat = folder.join("memory.stat");
        idle_in(&said_by(&stat)?)
            .ok_or_else(|| format!("{} doesn't say its idle cache", stat.display()))?
    } else {
        inside
            .iter()
            .map(|group| above_its_floors(group).unwrap_or(0))
            .sum()
    };
    Ok(idle.min(spare))
}

/// The groups inside the group in `folder` that count their own
/// memory. One whose groups inside don't is the last to count it, and
/// is read as having none inside.
fn inside(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let read = |why: io::Error| format!("reading {}: {why}", folder.display());
    let mut inside = Vec::new();
    for entry in fs::read_dir(folder).map_err(read)? {
        let path = entry.map_err(read)?.path();
        if path.join("memory.current").is_file() {
            inside.push(path);
        }
    }
    Ok(inside)
}

/// What the group in `folder` holds above the greater of its floors,
/// the hard (`memory.min`) and the soft (`memory.low`), in bytes. A
/// floor of `max` keeps all the group holds.
fn spare_in(folder: &Path) -> Result<u64, String> {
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
    Ok(held.saturating_sub(hard.max(soft)))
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

/// Where the kernel keeps its tree of groups.
const GROUPS: &str = "/sys/fs/cgroup";

/// The folder of the group everything a user runs is under, from
/// `cgroup`, a process's `/proc/PID/cgroup`: its path down to
/// `user@UID.service`. A process outside one has none.
fn users_group(cgroup: &str) -> Option<PathBuf> {
    let path = cgroup.lines().find_map(|line| line.strip_prefix("0::/"))?;
    let mut group = PathBuf::from(GROUPS);
    for part in path.split('/') {
        group.push(part);
        if part.starts_with("user@") && part.ends_with(".service") {
            return Some(group);
        }
    }
    None
}

/// A kernel for the cases, here and where a model loads (ask.rs): it
/// frees what it's asked for, as far as its groups give, and says what
/// was asked of it.
#[cfg(test)]
pub mod stand_in {
    use super::{Duration, Memory, Reclaimed, io};

    pub const GIB: u64 = 1 << 30;

    /// The group a case's idle cache is in unless it names others.
    pub const GROUP: &str = "background.slice";

    pub struct Stood {
        pub free: u64,
        /// The idle cache [`GROUP`] says it holds above the floors.
        pub idle: u64,
        /// The cache [`GROUP`] gives when asked, all it says is idle
        /// unless a case says less.
        pub gives: u64,
        /// The other groups under the user's, each with the idle cache
        /// it says it holds and gives.
        pub others: Vec<(&'static str, u64)>,
        /// What other programs take of the memory free at each pause.
        pub taken: u64,
        /// What other programs leave free at each pause.
        pub comes: u64,
        /// What other programs take up of the idle cache at each pause.
        pub wakes: u64,
        /// The idle cache that turns up at each pause, as files are
        /// read and let go.
        pub idles: u64,
        /// What the kernel answers every ask with, in place of giving.
        pub refuses: Option<io::ErrorKind>,
        /// The one group that may not be asked.
        pub shut: Option<&'static str>,
        /// The group a soft floor is taken from in, and by which ask.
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
        /// The group each ask was of.
        pub of: Vec<String>,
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
                others: Vec::new(),
                taken: 0,
                comes: 0,
                wakes: 0,
                idles: 0,
                refuses: None,
                shut: None,
                breaks: None,
                available: vec![u64::MAX],
                unread_free: None,
                unread_idle: None,
                read_free: 0,
                asked: Vec::new(),
                of: Vec::new(),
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

        fn idle(&mut self) -> Result<Vec<(String, u64)>, String> {
            if let Some(why) = &self.unread_idle {
                return Err(why.clone());
            }
            let mut idle = vec![(GROUP.to_owned(), self.idle)];
            idle.extend(
                self.others
                    .iter()
                    .map(|(group, idle)| ((*group).to_owned(), *idle)),
            );
            idle.sort();
            Ok(idle)
        }

        fn taken(&mut self, group: &str) -> Option<u64> {
            let rose = self
                .breaks
                .is_some_and(|(by, broken)| broken == group && self.asked.len() >= by);
            Some(7 + u64::from(rose))
        }

        fn ask(&mut self, group: &str, bytes: u64) -> io::Result<()> {
            self.did.push("ask");
            self.asked.push(bytes);
            self.of.push(group.to_owned());
            if let Some(kind) = self.refuses {
                return Err(kind.into());
            }
            if self.shut == Some(group) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            let given = if group == GROUP {
                let given = bytes.min(self.gives);
                self.gives -= given;
                self.idle -= given;
                given
            } else {
                let other = self
                    .others
                    .iter_mut()
                    .find(|(name, _)| *name == group)
                    .ok_or(io::ErrorKind::NotFound)?;
                let given = bytes.min(other.1);
                other.1 -= given;
                given
            };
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
    use super::stand_in::{GIB, GROUP, Stood};
    use super::*;

    const MIB: u64 = 1 << 20;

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
                gave: 0,
                idle: None,
                before: 17 * GIB,
                after: 17 * GIB,
                short: None,
                out: Vec::new()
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
                gave: 1,
                idle: Some(9 * GIB),
                before: 11 * GIB + GIB / 2,
                after: 16 * GIB,
                short: None,
                out: Vec::new()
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
            made.out,
            ["background.slice gave less than it was asked for"]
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
    fn a_group_whose_floor_is_taken_from_across_an_ask_is_asked_no_more_and_the_rest_are() {
        let mut memory = Stood::with(10 * GIB, 9 * GIB);
        memory.others = vec![("agents.slice", 3 * GIB)];
        memory.breaks = Some((2, GROUP));
        let short = made(16 * GIB, &mut memory);
        assert_eq!(
            memory.of,
            [GROUP, GROUP, "agents.slice", "agents.slice", "agents.slice"],
            "a group went on being asked after a floor in it was taken from, or the group \
             with less was asked before the one with more, or not at all"
        );
        assert_eq!(
            short.out,
            ["background.slice's floor was taken from across an ask of it"]
        );
        assert_eq!(
            (short.asks, short.gave, short.after, short.short.as_deref()),
            (5, 2, 15 * GIB, Some(GAVE))
        );
        assert_eq!(
            short.idle,
            Some(12 * GIB),
            "the figure the first ask was weighed by isn't every group's idle cache"
        );
        assert_eq!(memory.paused.len(), 5, "an ask wasn't paused after");
        let mut memory = Stood::with(15 * GIB, 9 * GIB);
        memory.breaks = Some((1, GROUP));
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.after, made.short, made.out.len()),
            (16 * GIB, None, 1),
            "a room the last ask made hid the floor that ask took from"
        );
    }

    #[test]
    fn the_group_with_the_most_is_asked_first_and_what_the_user_touches_last() {
        let idle = |agents: u64| {
            vec![
                ("agents.slice".to_owned(), agents),
                ("app.slice".to_owned(), 8 * GIB),
                ("background.slice".to_owned(), 5 * GIB),
                ("session.slice".to_owned(), 9 * GIB),
            ]
        };
        let out = |groups: &[&str]| -> BTreeSet<String> {
            groups.iter().map(|group| (*group).to_owned()).collect()
        };
        let next = |agents: u64, groups: &[&str]| next(&idle(agents), &out(groups));
        assert_eq!(
            next(3 * GIB, &[]),
            Some((GROUP.to_owned(), 5 * GIB)),
            "the desktop's own groups, or one with less, went before the one with the most"
        );
        assert_eq!(
            next(3 * GIB, &[GROUP]),
            Some(("agents.slice".to_owned(), 3 * GIB))
        );
        assert_eq!(
            next(LEAST - 1, &[GROUP]),
            Some(("session.slice".to_owned(), 9 * GIB)),
            "with under the least in every other group, what the user touches isn't asked"
        );
        assert_eq!(
            next(LEAST, &[GROUP]),
            Some(("agents.slice".to_owned(), LEAST))
        );
        assert_eq!(
            next(0, &[GROUP, "session.slice"]),
            Some(("app.slice".to_owned(), 8 * GIB))
        );
        assert_eq!(next(0, &[GROUP, "session.slice", "app.slice"]), None);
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
                gave: 1,
                idle: Some(40 * GIB),
                before: 14 * GIB,
                after: 14 * GIB,
                short: Some("the asks it's allowed spent, 4096 MiB given for them".to_owned()),
                out: Vec::new()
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
    fn a_group_that_wont_be_asked_is_asked_once_and_the_others_still_are() {
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.refuses = Some(io::ErrorKind::PermissionDenied);
        let refused = made(16 * GIB, &mut memory);
        assert_eq!(
            (
                refused.asks,
                refused.given,
                refused.gave,
                refused.after,
                refused.short.as_deref()
            ),
            (0, 0, 0, 14 * GIB, Some(GAVE)),
            "a refused ask was taken as room made, as cache given, or as an ask the kernel \
             took, after which the memory available is read again"
        );
        assert_eq!(
            refused.out,
            ["background.slice's cache wasn't to be asked for (permission denied)"]
        );
        assert_eq!(memory.asked.len(), 1, "asked again after a refusal");
        assert!(memory.paused.is_empty(), "paused after a refusal");
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.others = vec![("jobs.slice", 20 * GIB)];
        memory.shut = Some("jobs.slice");
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            memory.of,
            ["jobs.slice", GROUP, GROUP],
            "one group's refusal ended the asking of them all"
        );
        assert_eq!(
            (made.asks, made.gave, made.short, made.out.len()),
            (2, 1, None, 1)
        );
        assert_eq!(memory.paused.len(), 2, "paused after a refusal");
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
                gave: 0,
                idle: None,
                before: 14 * GIB,
                after: 14 * GIB,
                short: Some(
                    "its groups' idle cache not to be read: this runs under no group of a \
                     user's"
                        .to_owned()
                ),
                out: Vec::new()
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
                gave: 1,
                idle: Some(9 * GIB),
                before: 14 * GIB,
                after: 14 * GIB,
                short: Some("the memory free not to be read: reading /proc/meminfo: gone".into()),
                out: Vec::new()
            },
            "the cache asked for and given isn't said, or the asking went on blind"
        );
    }

    /// A kernel whose files are a folder's: `proc` and the user's group.
    fn kernel_in(dir: &Path) -> Kernel {
        let group = dir.join("group");
        fs::create_dir_all(&group).unwrap();
        floors_in(&group, "100000\n", "0\n", "0\n");
        Kernel {
            group: Ok(group),
            over: Vec::new(),
            proc: dir.to_owned(),
            uncounted: BTreeSet::new(),
        }
    }

    /// Says in `folder` that its group holds `held` bytes over floors
    /// of `hard` and `soft`.
    fn floors_in(folder: &Path, held: &str, hard: &str, soft: &str) {
        for (file, says) in [
            ("memory.current", held),
            ("memory.min", hard),
            ("memory.low", soft),
        ] {
            fs::write(folder.join(file), says).unwrap();
        }
    }

    /// A group under the user's in `dir`, holding `held` bytes over
    /// floors of `hard` and `soft`, 9000 bytes of its cache idle.
    fn group_in(dir: &Path, name: &str, held: &str, hard: &str, soft: &str) -> PathBuf {
        group_at(&dir.join("group").join(name), held, hard, soft)
    }

    /// A group in `folder`, as `group_in` makes one.
    fn group_at(folder: &Path, held: &str, hard: &str, soft: &str) -> PathBuf {
        fs::create_dir_all(folder).unwrap();
        floors_in(folder, held, hard, soft);
        for (file, says) in [
            (
                "memory.stat",
                "inactive_file 9534\nfile_mapped 500\nfile_dirty 30\nfile_writeback 4\n",
            ),
            ("memory.events", "low 0\nhigh 0\nmax 0\noom 0\n"),
        ] {
            fs::write(folder.join(file), says).unwrap();
        }
        folder.to_owned()
    }

    /// Groups and their figures, as `idle` gives them.
    fn figures(groups: &[(&str, u64)]) -> Vec<(String, u64)> {
        groups
            .iter()
            .map(|(group, bytes)| ((*group).to_owned(), *bytes))
            .collect()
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
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[
                ("agents.slice", 0),
                ("app.slice", 4000),
                ("background.slice", 9000),
                ("held.service", 0),
                ("init.scope", 9000),
                ("kept.service", 0),
                ("session.slice", 2500),
            ]))
        );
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
                Ok(figures(&[("background.slice", 9000)])),
                "cache a group didn't say is above its floors was counted idle"
            );
        }
        assert_eq!(
            kernel.uncounted.iter().collect::<Vec<_>>(),
            ["app.slice", "jobs.slice", "odd.slice", "session.slice"]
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
    fn idle_cache_under_a_floor_inside_a_group_isnt_counted_as_the_groups() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        // 14000 above its own floor, with four groups inside it.
        let agents = group_in(dir.path(), "agents.slice", "20000\n", "0\n", "6000\n");
        // Under its hard floor: its 9000 idle can't be had.
        group_at(&agents.join("node.service"), "2400\n", "2500\n", "0\n");
        // 3000 above its soft floor.
        group_at(&agents.join("a.scope"), "3500\n", "0\n", "500\n");
        // No floor: all 9000 idle, and a folder inside that counts no
        // memory leaves it the last that does.
        let last = group_at(&agents.join("b.scope"), "9500\n", "0\n", "0\n");
        fs::create_dir(last.join("threads")).unwrap();
        // Ended since it was listed: none.
        let ended = group_at(&agents.join("c.scope"), "9500\n", "0\n", "0\n");
        fs::remove_file(ended.join("memory.stat")).unwrap();
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[("agents.slice", 3000 + 9000)])),
            "the group's own count, which takes in cache under floors inside it, was used"
        );
        fs::write(agents.join("memory.low"), "11000\n").unwrap();
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[("agents.slice", 9000)])),
            "more was counted than the group holds above its own floor"
        );
    }

    #[test]
    fn all_thats_asked_for_is_held_to_what_the_account_holds_above_its_own_floors() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        group_in(dir.path(), "app.slice", "50000\n", "0\n", "0\n");
        group_in(dir.path(), "background.slice", "50000\n", "0\n", "0\n");
        group_in(dir.path(), "jobs.slice", "50000\n", "0\n", "0\n");
        floors_in(&dir.path().join("group"), "30000\n", "0\n", "18000\n");
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[
                ("app.slice", 0),
                ("background.slice", 3000),
                ("jobs.slice", 9000),
            ])),
            "more is counted than the 12000 the user's group holds above its soft floor, or \
             what the user touches keeps its figure ahead of the others"
        );
        let over = dir.path().join("over");
        fs::create_dir(&over).unwrap();
        floors_in(&over, "30000\n", "25000\n", "0\n");
        kernel.over = vec![over.clone()];
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[
                ("app.slice", 0),
                ("background.slice", 0),
                ("jobs.slice", 5000),
            ])),
            "a group over the user's with less above its floors didn't hold the asking to that"
        );
        fs::remove_file(over.join("memory.low")).unwrap();
        let why = kernel
            .idle()
            .expect_err("an account's floor that can't be read was no floor");
        assert!(
            why.starts_with(&format!(
                "reading {}/over/memory.low: ",
                dir.path().display()
            )),
            "said otherwise: {why}"
        );
    }

    #[test]
    fn the_groups_over_the_users_are_those_up_to_the_trees_root() {
        let root = Path::new(GROUPS);
        assert_eq!(
            over(
                &root.join("user.slice/user-1000.slice/user@1000.service"),
                root
            ),
            [
                root.join("user.slice/user-1000.slice"),
                root.join("user.slice")
            ]
        );
        assert!(
            over(Path::new("/elsewhere/user@1000.service"), root).is_empty(),
            "folders outside the tree were read as groups"
        );
    }

    #[test]
    fn the_kernel_counts_how_often_a_soft_floor_in_a_group_was_taken_from() {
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
        // One that doesn't say has no count, not one of never.
        let silent = group_in(dir.path(), "jobs.slice", "50000\n", "0\n", "0\n");
        fs::remove_file(silent.join("memory.events")).unwrap();
        assert_eq!(kernel.taken("app.slice"), Some(12));
        assert_eq!(kernel.taken("agents.slice"), Some(3));
        assert_eq!(kernel.taken("jobs.slice"), None);
        assert_eq!(kernel.taken("gone.slice"), None);
    }

    #[test]
    fn a_group_is_asked_for_file_cache_alone_through_its_own_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        let jobs = group_in(dir.path(), "jobs.slice", "50000\n", "0\n", "0\n");
        fs::write(jobs.join("memory.reclaim"), "").unwrap();
        kernel.ask("jobs.slice", GIB).unwrap();
        assert_eq!(
            fs::read_to_string(jobs.join("memory.reclaim")).unwrap(),
            "1073741824 swappiness=0",
            "an ask without those words takes programs' own memory to swap as well"
        );
        assert!(
            !dir.path().join("group").join("memory.reclaim").exists(),
            "the user's whole group was asked, where the kernel takes from any group it likes"
        );
        let app = group_in(dir.path(), "app.slice", "50000\n", "0\n", "0\n");
        let refused = kernel
            .ask("app.slice", GIB)
            .expect_err("a group with no file to ask through was asked");
        assert_eq!(refused.kind(), io::ErrorKind::NotFound);
        assert!(
            !app.join("memory.reclaim").exists(),
            "the file to ask through was made where the group had none"
        );
    }

    #[test]
    fn a_kernel_with_no_group_of_a_users_says_so_and_asks_nothing() {
        let mut kernel = Kernel {
            group: Err("this runs under no group of a user's".to_owned()),
            over: Vec::new(),
            proc: PathBuf::from("/proc"),
            uncounted: BTreeSet::new(),
        };
        assert_eq!(
            kernel.idle(),
            Err("this runs under no group of a user's".to_owned())
        );
        assert!(kernel.ask("jobs.slice", GIB).is_err(), "asked of no group");
        assert_eq!(kernel.taken("jobs.slice"), None);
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
        fs::remove_file(dir.path().join("group").join("memory.min")).unwrap();
        let why = kernel.idle().expect_err("no floor of the group's was read");
        assert!(
            why.starts_with(&format!(
                "reading {}/group/memory.min: ",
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
