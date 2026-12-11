//! Brings back the kernel's reclaim thread, kswapd, after it gives up.
//!
//! kswapd gives up on a node after 16 runs that reclaim nothing, and from
//! then on every program that needs a page reclaims it itself, stalling
//! as it does. Since 7.2 the give-up is cleared only once the node is
//! balanced, its free memory over the high watermark, so that throttling
//! at a cgroup's `memory.high` can't keep reviving a kswapd that can't
//! balance. But a program reclaims only what it needs, which keeps free
//! memory near the min watermark, under high, so a give-up outlasts
//! whatever caused it, until a lump of memory comes free at once. On 2
//! November one ended in the OOM killer with 20 GB of clean file cache
//! and 117 GB of swap free.
//!
//! So while the node has given up, this asks the jobs slice, agents' work,
//! to give memory back through its `memory.reclaim`: reclaim that makes
//! progress clears the give-up once the node is balanced.
//!
//! A give-up's first ask is sized to what the node is short of. Until 10
//! December every ask was [`WHOLE`], and that day the jobs slice gave a
//! gibibyte back 9 to 29 times an hour, 6 TB since the boot by its own
//! count of pages taken so. In an hour watched a second at a time, two of
//! four give-ups began with free memory over every zone's high watermark,
//! once five times over, one began 132 MiB under it and one 285 MiB under,
//! beside a 10 GB read in the slice. What the slice gives back comes off
//! its file cache, read again from the drive when wanted, and off its
//! programs, which go to swap: two asks ten seconds apart put 363 MiB in
//! the swap file. So the first ask is [`MARGIN`] times what the zones
//! of the nodes that gave up lack of their high watermarks, [`LEAST`]
//! at the least, and [`WHOLE`] at the most.
//!
//! Whether so little brings kswapd back where a gibibyte did, and keeps
//! it back, isn't known, so wherever the sized ask may not have been
//! enough the give-up gets the gibibyte it had before. One still
//! standing at the next look is asked for the rest of [`WHOLE`], a look
//! late. One that begins within [`AGAIN`] of the last coming back is
//! asked for [`WHOLE`] from the first, and its line says how soon it
//! came. Where the zones' room can't be read, the first ask is
//! [`WHOLE`]. A sized ask the slice fell short of is followed by no
//! rest: a slice that couldn't give the less has no more to give, and
//! the give-up waits [`SPACED`] as it did before sizing.
//!
//! Each line says what was asked, and the line that ends a give-up says
//! how far short it began, how many asks it took, how many of them fell
//! short and how much in all, so the journal counts how often the sized
//! ask was enough. It was where a give-up ends «asked once, for» under
//! 1024 MiB and none begins «again» within [`AGAIN`] after it: a line
//! that begins so names what the one before was asked in all, so it
//! alone says a sized ask didn't hold. The give-ups an hour are read
//! beside that count, against the 9 to 29 of 10 December, since a
//! smaller ask may bring the next sooner than [`AGAIN`] sees. The
//! seconds a line gives count from when an ask was made, so the time
//! the ask itself took is among them.
//!
//! Every ask is for the slice's cache alone first (`swappiness=0`),
//! and only where the slice falls short of that is it asked again the
//! plain way, which takes its programs' memory too. Until 11 December
//! every ask was the plain one, and the kernel shared it between cache
//! and programs by its usual balance: in the first forty minutes after
//! a boot nine asks, 6,231 MiB in all, left 3.8 GiB of the slice's
//! programs in swap and 1.5 GiB in memory, with 8.9 GiB of idle cache
//! still in the slice. A page of cache frees the node as well as a page
//! of a program does, and is read back from the drive only if wanted,
//! where a program's page is written to swap and faulted back as soon
//! as the program runs on. A kernel that takes no ask for cache alone
//! is asked the plain way from then on, said once. The line that ends
//! a give-up says how much of what was asked was asked of programs too.
//!
//! After that a give-up is asked at most once every [`SPACED`],
//! so one that lasts doesn't empty the jobs slice, and each ask the
//! give-up outlasts doubles the wait before the next, up to [`LONGEST`]:
//! on 8 November free memory sat at 70 MB for hours, and an ask every
//! 5 s, 599 in six hours, kept the sorter reclaiming at a whole core and
//! pushed agents' work into swap without clearing anything.

use std::ffi::{c_int, c_long};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

/// The most the jobs slice is asked to give back at once, in bytes: a
/// gibibyte, more than the high watermark of about 375 MB.
pub const WHOLE: u64 = 1 << 30;

/// The least it is asked for at once, in bytes: where free memory is
/// already over every high watermark, reclaim only has to make progress.
pub const LEAST: u64 = 64 << 20;

/// How many times what the node is short of a give-up's first ask is,
/// since programs go on taking pages while the slice gives them back.
pub const MARGIN: u64 = 2;

/// The time between a give-up's first two asks once it has been asked
/// for [`WHOLE`] in all, or has fallen short of a sized ask.
pub const SPACED: Duration = Duration::from_secs(5);

/// How soon after the last give-up ended a new one is taken for the
/// same trouble come back, which what was asked then didn't keep away.
/// It is counted on a clock that stops while the machine sleeps, so a
/// give-up soon after a wake can be taken for one come back: it is
/// asked the gibibyte, as every give-up was before sizing.
pub const AGAIN: Duration = Duration::from_mins(1);

/// The most time between two asks while a give-up lasts.
pub const LONGEST: Duration = Duration::from_mins(5);

/// How often the give-up is looked for.
pub const EVERY: Duration = Duration::from_secs(1);

unsafe extern "C" {
    fn sysconf(name: c_int) -> c_long;
}

/// `sysconf`'s name for the bytes in a page, on Linux.
const SC_PAGESIZE: c_int = 30;

/// The bytes in a page of memory on the running kernel, which is what
/// /proc/zoneinfo counts in: 4 KiB on most machines and 16 KiB on some,
/// and none where the kernel won't say.
pub fn page() -> Option<u64> {
    // SAFETY: sysconf only reads a constant of the running system.
    let bytes = unsafe { sysconf(SC_PAGESIZE) };
    u64::try_from(bytes).ok().filter(|bytes| *bytes > 0)
}

/// Whether any node in `zoneinfo`, the text of /proc/zoneinfo, has given
/// up reclaiming.
pub fn hopeless(zoneinfo: &str) -> bool {
    zoneinfo.lines().any(|line| {
        line.trim()
            .strip_prefix("node_unreclaimable:")
            .is_some_and(|flag| flag.trim() != "0")
    })
}

/// What one zone of /proc/zoneinfo says of its room.
#[derive(Default)]
struct Zone {
    free: Option<u64>,
    high: Option<u64>,
    managed: Option<u64>,
    /// Its free pages kept for contiguous allocations, which the kernel
    /// leaves out when it holds a zone's free pages to a watermark for
    /// kswapd.
    free_cma: Option<u64>,
    /// Whether its node gave up, where the zone says.
    gave_up: Option<bool>,
}

impl Zone {
    /// The pages this zone lacks of its high watermark: nought where it
    /// manages no page, as an empty Movable zone does with a high
    /// watermark of 32 all the same, nought where it says its node
    /// hasn't given up, and none where either figure is missing.
    fn short(&self) -> Option<u64> {
        if self.managed == Some(0) || self.gave_up == Some(false) {
            return Some(0);
        }
        let free = self.free?.saturating_sub(self.free_cma.unwrap_or(0));
        Some(self.high?.saturating_sub(free))
    }
}

/// The pages the zones in `zoneinfo` lack of their high watermarks, all
/// told, over the nodes that gave up: none where it names no zone, or
/// one whose free pages or high watermark can't be read, so that a text
/// this can't read is never taken for a node with room to spare.
pub fn short(zoneinfo: &str) -> Option<u64> {
    // A zone's own figures are a name, spaces and a number. The lines of
    // its per-processor lists, `high:` and `high_min:` among them, go on
    // after the name with what is no number, and are passed over.
    let figure =
        |line: &str, name: &str| -> Option<u64> { line.strip_prefix(name)?.trim().parse().ok() };
    let mut pages = 0u64;
    let mut zone: Option<Zone> = None;
    for line in zoneinfo.lines() {
        let line = line.trim();
        if line.starts_with("Node ") {
            if let Some(zone) = zone.replace(Zone::default()) {
                pages = pages.saturating_add(zone.short()?);
            }
        } else if let Some(zone) = &mut zone {
            if let Some(free) = figure(line, "pages free") {
                zone.free = Some(free);
            } else if let Some(high) = figure(line, "high") {
                zone.high = Some(high);
            } else if let Some(managed) = figure(line, "managed") {
                zone.managed = Some(managed);
            } else if let Some(free_cma) = figure(line, "nr_free_cma") {
                zone.free_cma = Some(free_cma);
            } else if let Some(flag) = line.strip_prefix("node_unreclaimable:") {
                zone.gave_up = Some(flag.trim() != "0");
            }
        }
    }
    Some(pages.saturating_add(zone?.short()?))
}

/// The bytes a give-up's first ask is for, given the bytes the node is
/// `short` of its high watermarks: [`WHOLE`] where less would leave under
/// [`LEAST`] of it to ask for after.
pub fn sized(short: u64) -> u64 {
    let ask = short.saturating_mul(MARGIN).clamp(LEAST, WHOLE);
    if WHOLE - ask < LEAST { WHOLE } else { ask }
}

/// `bytes` in whole mebibytes, rounded down, for a line.
fn mib(bytes: u64) -> u64 {
    bytes >> 20
}

/// Where a give-up stands.
struct GaveUp {
    /// When it was first seen.
    began: Instant,
    /// The bytes the node was short of its high watermarks then, or
    /// why that can't be said, in a line's words.
    short: Result<u64, &'static str>,
    /// When the jobs slice was last asked.
    asked: Instant,
    /// What it was last asked for, in bytes.
    asked_for: u64,
    /// How many times it has been asked.
    asks: u32,
    /// How many of those asks the slice fell short of, or refused.
    fell_short: u32,
    /// What it has been asked for in all, in bytes.
    in_all: u64,
    /// How much of that was asked the plain way, which takes the
    /// slice's programs' memory too, in bytes.
    of_programs: u64,
    /// The wait before the next ask, once it has been asked for
    /// [`WHOLE`] in all or has fallen short of a sized ask.
    spacing: Duration,
}

impl GaveUp {
    /// How far short the node was when it began, for a line.
    fn was_short(&self) -> String {
        match self.short {
            Ok(bytes) => format!("{} MiB short of its high marks", mib(bytes)),
            Err(why) => why.to_owned(),
        }
    }

    /// The line that says it ended at `now`.
    fn ended(&self, now: Instant) -> String {
        let asks = match (self.asks, self.fell_short) {
            (1, 0) => "once".to_owned(),
            (1, _) => "once, which fell short".to_owned(),
            (asks, 0) => format!("{asks} times"),
            (asks, fell_short) => format!("{asks} times, {fell_short} of them falling short"),
        };
        let of_programs = match self.of_programs {
            0 => String::new(),
            bytes => format!(", {} MiB of it of its programs too", mib(bytes)),
        };
        format!(
            "kswapd came back {} s after giving up, {}: the jobs slice was asked {asks}, \
             for {} MiB in all{of_programs}, last {} s before.",
            now.duration_since(self.began).as_secs(),
            self.was_short(),
            mib(self.in_all),
            now.duration_since(self.asked).as_secs()
        )
    }

    /// Counts `gave`, what the slice made of the ask just made.
    fn count(&mut self, gave: &Gave) {
        self.in_all = self.in_all.saturating_add(gave.asked);
        self.of_programs = self.of_programs.saturating_add(gave.of_programs);
        if !gave.met {
            self.fell_short = self.fell_short.saturating_add(1);
        }
    }
}

/// What the kernel is told through a cgroup's `memory.reclaim`: the
/// file and the words written to it.
pub type Tell = Box<dyn FnMut(&Path, &str) -> io::Result<()> + Send>;

/// What the slice made of one ask.
struct Gave {
    /// Whether it gave all that was asked, of its cache or the plain
    /// way.
    met: bool,
    /// The bytes it was asked for, both ways together.
    asked: u64,
    /// The bytes it was asked for the plain way, which takes its
    /// programs' memory too.
    of_programs: u64,
}

/// The jobs slice as it is asked.
struct Slice {
    /// Its `memory.reclaim`.
    reclaim: PathBuf,
    tell: Tell,
    /// Whether the kernel takes an ask for cache alone, as far as is
    /// known: it is until the kernel refuses one as no ask at all.
    cache_alone: bool,
}

impl Slice {
    /// Asks for `bytes` back, of its cache alone where the kernel takes
    /// that ask, and the plain way where the cache fell short or no
    /// such ask is taken. Adds the line that says so, after `why`, to
    /// `said`.
    fn ask(&mut self, bytes: u64, why: &str, said: &mut Vec<String>) -> Gave {
        let size = mib(bytes);
        if self.cache_alone {
            match (self.tell)(&self.reclaim, &format!("{bytes} swappiness=0")) {
                Ok(()) => {
                    said.push(format!(
                        "{why}, so the jobs slice gave back {size} MiB of cache to bring it back."
                    ));
                    return Gave {
                        met: true,
                        asked: bytes,
                        of_programs: 0,
                    };
                }
                // The kernel's answer to an ask it met in part: the cache
                // had less to give, and what it had is given.
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return self.plainly(
                        bytes,
                        bytes,
                        &format!(
                            "{why}, and the jobs slice had less than {size} MiB of cache to give"
                        ),
                        said,
                    );
                }
                // Its answer to words it doesn't know.
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                    self.cache_alone = false;
                    said.push(
                        "The kernel takes no ask for cache alone, so each time kswapd gives up \
                         the jobs slice is asked for its programs' memory too."
                            .to_owned(),
                    );
                }
                // Anything else a plain ask would meet too.
                Err(error) => {
                    said.push(format!(
                        "{why}, and the jobs slice gave back less than {size} MiB: {error}"
                    ));
                    return Gave {
                        met: false,
                        asked: bytes,
                        of_programs: 0,
                    };
                }
            }
        }
        self.plainly(bytes, 0, why, said)
    }

    /// Asks for `bytes` back the plain way, which takes programs'
    /// memory too, after `before` bytes were asked of the cache alone,
    /// and adds the line that says so, after `why`, to `said`.
    fn plainly(&mut self, bytes: u64, before: u64, why: &str, said: &mut Vec<String>) -> Gave {
        // A reclaim that falls short of the ask says so, having still
        // given back what it could, which is what clears the give-up.
        let told = (self.tell)(&self.reclaim, &bytes.to_string());
        let too = if before > 0 {
            " of its programs too"
        } else {
            ""
        };
        said.push(match &told {
            Ok(()) => format!(
                "{why}, so the jobs slice gave back {} MiB{too} to bring it back.",
                mib(bytes)
            ),
            Err(error) => format!(
                "{why}, and the jobs slice gave back less than {} MiB{too}: {error}",
                mib(bytes)
            ),
        });
        Gave {
            met: told.is_ok(),
            asked: before.saturating_add(bytes),
            of_programs: bytes,
        }
    }
}

/// Asks of the jobs slice while a node has given up.
pub struct Reviver {
    slice: Slice,
    /// The bytes in a page of /proc/zoneinfo's counts, where known.
    page: Option<u64>,
    gave_up: Option<GaveUp>,
    /// When the last give-up ended, and what it had been asked for in
    /// all, in bytes.
    came_back: Option<(Instant, u64)>,
    /// Each line to say in the journal, oldest first, until
    /// [`Reviver::turn`] says it.
    said: Vec<String>,
}

impl Reviver {
    /// A reviver asking of the cgroup at `jobs`, on a kernel whose pages
    /// are `page` bytes.
    pub fn new(jobs: &Path, page: Option<u64>) -> Reviver {
        Reviver::telling(
            jobs,
            page,
            Box::new(|reclaim, words| fs::write(reclaim, words)),
        )
    }

    /// A reviver asking of the cgroup at `jobs` through `tell`, on a
    /// kernel whose pages are `page` bytes.
    pub fn telling(jobs: &Path, page: Option<u64>, tell: Tell) -> Reviver {
        let mut said = Vec::new();
        if page.is_none() {
            said.push(
                "The kernel won't say how many bytes a page is, so each time kswapd gives up \
                 the jobs slice is asked for 1024 MiB, sized to nothing."
                    .to_owned(),
            );
        }
        Reviver {
            slice: Slice {
                reclaim: jobs.join("memory.reclaim"),
                tell,
                cache_alone: true,
            },
            page,
            gave_up: None,
            came_back: None,
            said,
        }
    }

    /// One look: reads the text at `zoneinfo`, takes a [`Reviver::step`]
    /// at `now` where it can be read, and writes each line there is to
    /// say to `journal`.
    pub fn turn(&mut self, zoneinfo: &Path, now: Instant, journal: &mut impl Write) {
        if let Ok(zoneinfo) = fs::read_to_string(zoneinfo) {
            self.step(&zoneinfo, now);
        }
        for line in self.said.drain(..) {
            // A journal that takes no line stops no ask.
            let _ = writeln!(journal, "{line}");
        }
    }

    /// Looks at `zoneinfo` at `now` and asks the jobs slice for memory
    /// back if a node has given up and the last ask is long enough ago.
    /// A give-up's first ask is [`sized`] to what the node is short of,
    /// or [`WHOLE`] where that can't be read or the last give-up ended
    /// within [`AGAIN`]; one still standing at the next look, its sized
    /// ask met, is asked for what is left of [`WHOLE`]; then [`WHOLE`]
    /// again [`SPACED`] later, then after twice the wait before, up to
    /// [`LONGEST`]. Says whether it asked.
    pub fn step(&mut self, zoneinfo: &str, now: Instant) -> bool {
        if !hopeless(zoneinfo) {
            if let Some(gave_up) = self.gave_up.take() {
                self.said.push(gave_up.ended(now));
                self.came_back = Some((now, gave_up.in_all));
            }
            return false;
        }
        let Some(gave_up) = &mut self.gave_up else {
            let short = match self.page {
                Some(page) => short(zoneinfo)
                    .map(|pages| pages.saturating_mul(page))
                    .ok_or("how far short of its high marks can't be read"),
                None => {
                    Err("how far short of its high marks can't be said of pages of no known size")
                }
            };
            // A give-up this soon after the last is the same trouble, which
            // what was asked then didn't keep away: it gets the gibibyte.
            let again = self
                .came_back
                .map(|(came_back, in_all)| (now.duration_since(came_back), in_all))
                .filter(|(since, _)| *since < AGAIN);
            let ask = match again {
                Some(_) => WHOLE,
                None => short.map_or(WHOLE, sized),
            };
            let mut gave_up = GaveUp {
                began: now,
                short,
                asked: now,
                asked_for: ask,
                asks: 1,
                fell_short: 0,
                in_all: 0,
                of_programs: 0,
                spacing: SPACED,
            };
            let why = match again {
                Some((since, in_all)) => format!(
                    "kswapd gave up reclaiming again {} s after it came back with the jobs slice \
                     asked for {} MiB in all, {}",
                    since.as_secs(),
                    mib(in_all),
                    gave_up.was_short()
                ),
                None => format!("kswapd gave up reclaiming, {}", gave_up.was_short()),
            };
            gave_up.count(&self.slice.ask(ask, &why, &mut self.said));
            self.gave_up = Some(gave_up);
            return true;
        };
        let waited = now.duration_since(gave_up.asked);
        let ask = if gave_up.in_all < WHOLE && gave_up.fell_short == 0 {
            // The sized ask was met and didn't bring kswapd back by this
            // look, so the give-up gets the rest of the gibibyte it had
            // before.
            WHOLE - gave_up.in_all
        } else {
            if waited < gave_up.spacing {
                return false;
            }
            // The give-up outlasted a whole gibibyte, or a sized ask the
            // slice fell short of, so this ask waits longer for the next.
            gave_up.spacing = (gave_up.spacing * 2).min(LONGEST);
            WHOLE
        };
        let why = format!(
            "kswapd gave up reclaiming and stayed so {} s after the jobs slice was asked for \
             {} MiB",
            waited.as_secs(),
            mib(gave_up.asked_for)
        );
        gave_up.asked = now;
        gave_up.asked_for = ask;
        gave_up.asks = gave_up.asks.saturating_add(1);
        gave_up.count(&self.slice.ask(ask, &why, &mut self.said));
        true
    }
}

/// Revives kswapd for as long as the program runs, on a thread of its own,
/// since an ask can take a second.
pub fn watch(jobs: &Path) {
    let mut reviver = Reviver::new(jobs, page());
    thread::spawn(move || {
        loop {
            reviver.turn(
                Path::new("/proc/zoneinfo"),
                Instant::now(),
                &mut std::io::stderr(),
            );
            thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests;
