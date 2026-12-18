//! How much memory the programs Joel keeps many of, or keeps open all day,
//! hold, and how that grows with their age: each agent's pi session and
//! the shell. A program that only grows as it ages leaks, which no journal
//! line tells of until the machine runs short and swaps.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

/// The programs watched, by the last part of the path each was started by,
/// since the shell's own name in `/proc` is its wrapper's, cut short; and
/// the pi host and each conversation's own process, which are started by
/// the host's node, so they are known by the program it runs (`HOSTS`).
pub const WATCHED: [&str; 4] = ["pi", "quickshell", "pi-host", "pi-conversation"];

/// The harness's programs a pi host's node runs, for the host and, with
/// `--child` after it, for each conversation's own process: the entry a
/// host's unit starts, and the one it started before, which a host and
/// its conversations keep until they next start.
const HOSTS: [&str; 2] = ["pi-host.mjs", "pi-host.ts"];

/// The ages copies are grouped by, in seconds: under an hour, under six
/// hours, under a day, and older.
pub const AGES: [u64; 3] = [3_600, 21_600, 86_400];

/// How often the watched programs' memory is looked at, in microseconds.
/// A look has the kernel walk every page each copy maps, to say its own
/// share: on 18 December 21 copies took 0.15 s of one core a look, so a
/// look each half minute was 17 s of it an hour, and more with every
/// agent started. What's kept shows growth by age, which moves over
/// hours, so five minutes tells it as well.
pub const EVERY: i64 = 300_000_000;

/// Whether it's time to look again at `at`, by when the day's `kept`
/// memory was last looked at, which a restart resumes: at once in a day
/// with no look yet, and at a moment before the last look, as after the
/// clock is stepped back, which would otherwise wait out the step.
#[must_use]
pub fn due(kept: &BTreeMap<String, Memory>, at: i64) -> bool {
    kept.values()
        .map(|held| held.at)
        .max()
        .is_none_or(|last| at < last || at - last >= EVERY)
}

/// The clock ticks a second `/proc` counts a program's start in, which
/// Linux fixes at 100 for every program.
const TICKS: u64 = 100;

/// What one copy of a program held when looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    /// In memory, in KiB: its own share, its Pss, where the kernel says
    /// it, so pages every copy shares, as node's own program, count once
    /// across them rather than once in each.
    pub kib: u64,
    /// Put out to swap, in KiB.
    pub swap_kib: u64,
    /// How long it had run, in seconds.
    pub age: u64,
    /// Whether `kib` is all it had resident, shared pages and all, since
    /// its share couldn't be read: on a Mac, where `ps` says only that,
    /// or for a process whose rollup this user may not read.
    pub by_rss: bool,
}

impl Held {
    fn total(&self) -> u64 {
        self.kib + self.swap_kib
    }
}

/// Look in `proc` at each watched program's copies.
#[must_use]
pub fn look(proc: &Path) -> BTreeMap<String, Vec<Held>> {
    let uptime = fs::read_to_string(proc.join("uptime"))
        .ok()
        .and_then(|said| said.split(['.', ' ']).next()?.parse::<u64>().ok())
        .unwrap_or(0);
    let mut seen: BTreeMap<String, Vec<Held>> = BTreeMap::new();
    let copies = fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|process| {
            let path = process.path();
            let name = started_by(&path).filter(|name| WATCHED.contains(&name.as_str()))?;
            Some((name, held(&path, uptime)?))
        });
    for (name, held) in copies {
        seen.entry(name).or_default().push(held);
    }
    seen
}

/// Ask `ps` for each watched program's copies, where there's no `/proc`
/// to look in, as on a Mac. Its copies put nothing out to swap, since `ps`
/// doesn't say what a process has there.
#[must_use]
pub fn asked() -> BTreeMap<String, Vec<Held>> {
    Command::new("/bin/ps")
        .args(["-axo", "rss=,etime=,comm="])
        .output()
        .ok()
        .filter(|said| said.status.success())
        .map(|said| from_ps(&String::from_utf8_lossy(&said.stdout)))
        .unwrap_or_default()
}

/// The watched programs' copies in what `ps -o rss=,etime=,comm=` said: a
/// line a process, its memory in KiB, how long it has run, and the path
/// it was started by, which may hold spaces.
fn from_ps(said: &str) -> BTreeMap<String, Vec<Held>> {
    let mut seen: BTreeMap<String, Vec<Held>> = BTreeMap::new();
    for line in said.lines() {
        let Some((kib, rest)) = line.trim_start().split_once(' ') else {
            continue;
        };
        let Some((ran, path)) = rest.trim_start().split_once(' ') else {
            continue;
        };
        let name = path.rsplit('/').next().unwrap_or(path);
        if !WATCHED.contains(&name) {
            continue;
        }
        let (Ok(kib), Some(age)) = (kib.parse::<u64>(), seconds_of(ran)) else {
            continue;
        };
        seen.entry(name.to_owned()).or_default().push(Held {
            kib,
            swap_kib: 0,
            age,
            by_rss: true,
        });
    }
    seen
}

/// The seconds in how long `ps` says a process has run, as `[[dd-]hh:]mm:ss`.
pub fn seconds_of(ran: &str) -> Option<u64> {
    let (days, clock) = ran.split_once('-').unwrap_or(("0", ran));
    let mut seconds = days.parse::<u64>().ok()? * 86_400;
    let parts: Vec<&str> = clock.split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    for (part, worth) in parts.iter().rev().zip([1, 60, 3_600]) {
        seconds += part.parse::<u64>().ok()? * worth;
    }
    Some(seconds)
}

/// The last part of the path a process was started by; or, for a node
/// running the pi host's program, the host or a conversation's process.
/// A node is any program whose name starts so, since a runtime may name
/// its own by its version, and a conversation counted as some other
/// program is lost from its figures without a word. The host's program is
/// the first word after node's own flags, each one word as the host's
/// unit writes them, so a script naming it later is not the host, and
/// a `--child` counts only after it.
fn started_by(process: &Path) -> Option<String> {
    let started = fs::read(process.join("cmdline")).ok()?;
    let mut words = started
        .split(|&byte| byte == 0)
        .map(String::from_utf8_lossy);
    let first = words.next()?;
    let last_part = |word: &str| word.rsplit('/').next().unwrap_or(word).to_owned();
    let name = last_part(&first);
    if name.starts_with("node") {
        let mut after = words.skip_while(|word| word.starts_with('-'));
        if after
            .next()
            .is_some_and(|program| HOSTS.contains(&last_part(&program).as_str()))
        {
            let child = after.any(|word| word == "--child");
            return Some(if child { "pi-conversation" } else { "pi-host" }.to_owned());
        }
    }
    (!name.is_empty()).then_some(name)
}

/// The KiB `said` gives for `field`, a line of `/proc`'s `Field:  n kB`.
fn kib_in(said: &str, field: &str) -> Option<u64> {
    said.lines()
        .find_map(|line| line.strip_prefix(field))
        .and_then(|value| value.split_whitespace().next()?.parse::<u64>().ok())
}

/// What a process holds, by its own share and its swap from the rollup of
/// its mappings, or by its status where the rollup can't be read; and its
/// age, from when its stat says it started. A kernel thread, holding none
/// of its own, is passed over.
fn held(process: &Path, uptime: u64) -> Option<Held> {
    let status = fs::read_to_string(process.join("status")).ok()?;
    let rss = kib_in(&status, "VmRSS:")?;
    let rollup = fs::read_to_string(process.join("smaps_rollup")).unwrap_or_default();
    let (kib, swap_kib, by_rss) = match kib_in(&rollup, "Pss:") {
        Some(pss) => (pss, kib_in(&rollup, "Swap:").unwrap_or(0), false),
        None => (rss, kib_in(&status, "VmSwap:").unwrap_or(0), true),
    };
    let stat = fs::read_to_string(process.join("stat")).ok()?;
    // Fields after the name, which may hold spaces, closed by its bracket:
    // the start is the 22nd field, the 20th after it.
    let (_, after) = stat.rsplit_once(')')?;
    let started = after.split_whitespace().nth(19)?.parse::<u64>().ok()?;
    Some(Held {
        kib,
        swap_kib,
        age: uptime.saturating_sub(started / TICKS),
        by_rss,
    })
}

/// A watched program's memory over the day: the last look, and the most
/// its copies held together.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// When it was last looked at, in microseconds since the epoch.
    pub at: i64,
    /// Its copies running then.
    pub copies: u64,
    /// What they held in memory, in KiB.
    pub kib: u64,
    /// What they had put out to swap, in KiB.
    pub swap_kib: u64,
    /// What the largest copy held, in memory and swap, in KiB.
    pub largest_kib: u64,
    /// How long the oldest copy had run, in seconds.
    pub oldest: u64,
    /// The most the copies held together in the day, in memory and swap.
    pub most_kib: u64,
    /// When they held it.
    pub most_at: i64,
    /// The most one copy held in the day, in memory and swap: what a
    /// program run as one, like the shell, held, where the sum above
    /// counts two for the looks its old and new copy both lived at.
    pub most_one_kib: u64,
    /// When it held it.
    pub most_one_at: i64,
    /// The copies by age, as `AGES` groups them, youngest first.
    pub by_age: Vec<Aged>,
    /// What the middle copy held, in memory and swap, in KiB, by nearest
    /// rank: a typical copy, which the sum of them all hides once there
    /// are a hundred. 0 when none was running.
    pub median_kib: u64,
    /// What the copy only one in twenty held more than held, the same way:
    /// a heavy copy. 0 when none was running.
    pub p95_kib: u64,
    /// The day's looks that saw a copy running.
    pub looks: u64,
    /// The sum of those looks' middle copies, so the day's typical copy
    /// is their mean.
    pub median_sum_kib: u64,
    /// The sum of those looks' heavy copies, the same way.
    pub p95_sum_kib: u64,
    /// The copies at the last look counted by their own share, Pss, rather
    /// than by all they had resident, as `Held::by_rss` says. A day kept
    /// before shares were read has none, as every copy then was by Rss.
    pub by_pss: u64,
    /// The day's looks that counted every copy they saw by its Pss, so
    /// the typical and heavy copy, means over the looks, say how much of
    /// them was by shares: fewer than `looks` on the day a machine moved
    /// to shares, or where some copy's share couldn't be read. None for a
    /// day kept with looks before this count was, whose looks' measure
    /// isn't known, rather than 0, which would say they were all by Rss.
    /// Left out of the file then, not written as null, which a build
    /// holding a plain count can't read, so it would start the day afresh.
    /// Such a build reads the absent count as 0 and writes it back plain,
    /// so a day rolled back to one and forward again within the day reads
    /// its count as known, short by the looks before the rollback: the
    /// file holds nothing to tell that count from one begun at the day's
    /// first look.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub looks_by_pss: Option<u64>,
}

/// The copies of an age, and what they held in memory and swap, in KiB.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aged {
    pub copies: u64,
    pub kib: u64,
}

impl Memory {
    /// Keep what a look at `at` saw of the program's copies.
    pub fn saw(&mut self, at: i64, copies: &[Held]) {
        self.at = at;
        self.copies = copies.len() as u64;
        self.by_pss = copies.iter().filter(|held| !held.by_rss).count() as u64;
        self.kib = copies.iter().map(|held| held.kib).sum();
        self.swap_kib = copies.iter().map(|held| held.swap_kib).sum();
        self.largest_kib = copies.iter().map(Held::total).max().unwrap_or(0);
        self.oldest = copies.iter().map(|held| held.age).max().unwrap_or(0);
        let together = self.kib + self.swap_kib;
        if together > self.most_kib {
            self.most_kib = together;
            self.most_at = at;
        }
        if self.largest_kib > self.most_one_kib {
            self.most_one_kib = self.largest_kib;
            self.most_one_at = at;
        }
        let mut each: Vec<u64> = copies.iter().map(Held::total).collect();
        each.sort_unstable();
        self.median_kib = ranked(&each, 50);
        self.p95_kib = ranked(&each, 95);
        // A day with no looks yet has none uncounted, so its count starts.
        if self.looks == 0 && self.looks_by_pss.is_none() {
            self.looks_by_pss = Some(0);
        }
        if !each.is_empty() {
            self.looks += 1;
            self.median_sum_kib += self.median_kib;
            self.p95_sum_kib += self.p95_kib;
            if let Some(counted) = self.looks_by_pss.as_mut()
                && self.by_pss == self.copies
            {
                *counted += 1;
            }
        }
        self.by_age = vec![Aged::default(); AGES.len() + 1];
        for held in copies {
            let group = AGES.iter().take_while(|&&under| held.age >= under).count();
            self.by_age[group].copies += 1;
            self.by_age[group].kib += held.total();
        }
    }
}

/// What the last look counted its copies by: their own share (Pss), all
/// they had resident (Rss), or, when it was both, how many were by Rss,
/// in brackets so the count can't read as one of the line's sizes;
/// nothing when none was running. A kept day saying more copies by Pss
/// than it saw reads as all by Pss rather than a wrapped count.
#[must_use]
pub fn measure(held: &Memory) -> String {
    match (held.copies, held.by_pss) {
        (0, _) => String::new(),
        (_, 0) => "by Rss".to_owned(),
        (all, pss) if pss >= all => "by Pss".to_owned(),
        (all, pss) => format!("by Pss ({} by Rss)", all - pss),
    }
}

/// The value at `percent` of `sorted`, by nearest rank: the smallest that
/// at least that share of them are no larger than; none when empty.
fn ranked(sorted: &[u64], percent: usize) -> u64 {
    let rank = (sorted.len() * percent).div_ceil(100).max(1);
    sorted.get(rank - 1).copied().unwrap_or(0)
}

/// An amount of memory in KiB, in plain words: MiB under a GiB, else GiB
/// to a tenth.
#[must_use]
pub fn size(kib: u64) -> String {
    if kib < 1 << 20 {
        return format!("{} MiB", kib >> 10);
    }
    let tenths = (kib * 10) >> 20;
    format!("{}.{} GiB", tenths / 10, tenths % 10)
}

/// An age in seconds, in plain words: minutes under an hour, else hours.
#[must_use]
pub fn age(seconds: u64) -> String {
    if seconds < 3_600 {
        format!("{} min", seconds / 60)
    } else {
        format!("{} h", seconds / 3_600)
    }
}

/// What an age group is called, by its place among `AGES`.
#[must_use]
pub fn aged(group: usize) -> String {
    match (
        group.checked_sub(1).map(|before| AGES[before]),
        AGES.get(group),
    ) {
        (None, Some(&under)) => format!("under {}", age(under)),
        (Some(from), Some(&under)) => format!("{} to {}", age(from), age(under)),
        (Some(from), None) => format!("over {}", age(from)),
        (None, None) => String::new(),
    }
}

#[cfg(test)]
mod tests;
