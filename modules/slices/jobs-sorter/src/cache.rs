//! Holds each piece of agents' work to a page cache of its own.
//!
//! Long because its cases, half of it, stay beside the looks they drive,
//! as every module in this crate keeps them.
//!
//! jobs.slice has one ceiling for all of agents' work (src/ceiling.rs), so
//! one piece of it can take that whole at once. On 18 December, from
//! 00:06:44Z, jobs' file pages went from 5,580 to 11,712 MiB in ten
//! seconds, 1,967 MiB of it in the first two, and the pages came out of
//! everything beside it: about 4 GiB of cache left the account's other
//! slices and the system's, 250 MiB of the sessions' own memory went to
//! swap, and free memory sat where the kernel wakes its reclaim thread
//! for as long as it lasted. Nothing kept a row for each scope, so the
//! reader is a reading: most likely one scope in jobs-work-unranked.slice.
//! The day before a service a session started straight in jobs-work.slice
//! peaked at 6.3 GiB the same way.
//!
//! So each piece of work under the cgroup `--cache-ceiling` names keeps a
//! memory ceiling of its own, its `memory.high`. Past it the piece gives
//! back its own pages as it takes new ones, in its own time, so no more
//! than its ceiling ever comes out of the rest. A piece is a unit
//! straight in that cgroup or in one of its tiers' slices (src/tiers.rs):
//! a quest's slice, whole; a scope the sorter gave work for no quest; or
//! a scope or a service a session started there itself, which the sorter
//! never placed. A ceiling slows the work past it and never ends it,
//! where `memory.max` would have the kernel kill what it can't reclaim.
//!
//! `memory.high` counts a program's own memory with its cache, and an
//! evaluation holds gigabytes of its own: under a ceiling of a few it
//! would sit in swap. So a piece's ceiling is what its programs hold
//! themselves, `anon` and `shmem` in its `memory.stat`, with the cache it
//! is allowed on top, and a look every [`EVERY`] moves it as they change.
//! A look lists the pieces again only when one came or went
//! (src/cache/found.rs), and reads a piece's `memory.stat` only where
//! what it holds, its ceiling or its count of meeting it moved since it
//! was last read (src/cache/reads.rs), so a piece that stands costs three
//! short reads of files kept open.
//! A look also adds what they grew since the look before, room for the
//! same again before the next. A ceiling stays where it stands while it
//! is no more than a [`SHORT`]h of the cache allowed under that and an
//! [`OVER`]th past it, so a program's memory that only wavers costs no
//! write. A piece whose programs grow faster than that between two looks
//! meets its ceiling for the rest of that second: the kernel takes its
//! cache first, and once that's gone, its own memory to swap, until the
//! next look. What the kernel holds for a piece, the names and inodes of
//! the files it walked most of all, counts with its cache, and is given
//! back with it.
//!
//! The kernel counts each time a piece meets its ceiling, in its
//! `memory.events`, and the first time in [`QUIET`] looks that count has
//! moved the sorter says the piece, its cache and its programs' memory,
//! so the journal names what burst and when.
//!
//! A unit found with a ceiling this never gave declared its own, and
//! keeps it: a session that bounds its own unit is left to. One this gave
//! and finds lifted or moved is put back at the next look, so a hand
//! takes them off for all, not for one: while the file [`OFF`] in the
//! folder `--cache-ceilings` names is under [`OFF_FOR`] old, every
//! ceiling this gave is lifted and none is given.
//!
//! The sorter writes each ceiling into the kernel's file itself, where
//! jobs' own goes through systemd as a property (src/ceiling.rs). Whoever
//! writes a ceiling under what a cgroup holds reclaims the rest before
//! the write returns, so a first ceiling for a piece already past its
//! cache would hold the account's manager still for as long, and with it
//! every unit it is asked to start; here it holds this thread alone. And
//! systemd keeps a property set as a unit runs after the unit has gone,
//! and gives it to the next of that name, where a ceiling written into a
//! cgroup goes with the cgroup. systemd knows nothing of it, so when it
//! lays a unit's memory settings again, as its reload does, the ceiling
//! reads `max` until the next look gives it again.
//!
//! A ceiling nobody moves is a program held in swap. So the sorter lists
//! the cgroup of each unit it gives one, in that folder, and its unit
//! lifts every one listed as it stops (`jobs-sorter lift-cache-ceilings`),
//! however it ended. A sorter that starts takes up each one still listed
//! as its own, so one a stop didn't lift is moved from its first look.
//! And the looks are a thread's, which can end or stand, as on a write
//! that never returns, while the sorter lives: the sorter's own loop asks
//! after it ([`Tender`]), and where its last look ended over [`STALE`]
//! ago, or it has gone, the sorter ends failed, so its unit lifts what is
//! listed and starts it again.
//!
//! `--cache-ceiling` may name more than one cgroup, each with a cache of
//! its own: a machine holds the units of its background slice as it holds
//! agents' work, since a walk's cache comes out of the rest whoever
//! walks. On 18 December a toolchain's nightly walk there put 5.3 GiB of
//! file pages into that slice in seventy seconds, under its own unit's
//! `memory.max` and nothing else, and a fixed ceiling low enough to hold
//! the walk would hold its nightly evaluation's own memory with no swap
//! to go to, which the following ceiling here doesn't. Each cgroup named
//! has a thread and a list of its own, the list named for the cgroup's
//! slice ([`list_of`]), so a ceiling's write that waits on the kernel
//! holds up no other cgroup's looks, and a stop lifts each cgroup's list
//! by itself. The hand's file is one, and lifts them all.
//!
//! The list lies where any program of the account can write, so a line of
//! it is believed only where a piece would be ([`placed`]): a stop lifts
//! no ceiling of jobs' own, of the cgroup the pieces are under or of a
//! slice beside them, whatever the list names.
//!
//! Known, and left: any program of the account lifts every ceiling for
//! an hour by making the hand's file; one dated ahead of the clock lifts
//! them until the clock has passed its date by that hour; and a line
//! added to the list for a unit that declared its own ceiling has the
//! sorter that starts next take that ceiling up as its own, and a stop
//! lift it. And until a thread's first look has ended, how long it has
//! gone unlooked is counted from its start: a first look that itself
//! takes over [`STALE`], as first ceilings written under what several
//! pieces hold may, each write waiting on the kernel's reclaim, ends the
//! sorter, and the one that starts next meets what is left of the same.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::ceiling;

mod found;
mod reads;

const MIB: u64 = 1 << 20;

/// How often the ceilings are looked at.
pub const EVERY: Duration = Duration::from_secs(1);

/// The share of the cache allowed, one in this many, that a ceiling may
/// stand under what its piece's programs hold with that cache before it's
/// raised: what their memory may grow by without a call, 256 MiB of 4 GiB.
pub const SHORT: u64 = 16;

/// The share, one in this many, it may stand past it before it's lowered:
/// the cache a piece may hold over what it's allowed, 64 MiB of 4 GiB.
pub const OVER: u64 = 64;

/// How many looks a piece must go without meeting its ceiling before its
/// meeting it is said again: a minute of them.
pub const QUIET: u32 = 60;

/// How long the hand's file lifts every ceiling for.
pub const OFF_FOR: Duration = Duration::from_secs(3600);

/// The file, in the folder the sorter keeps, whose making lifts every
/// ceiling for [`OFF_FOR`].
pub const OFF: &str = "cache-ceilings-off";

/// What opens the name of each file there that lists the units whose
/// ceilings are the sorter's, one file for each cgroup it holds pieces
/// under ([`list_of`]).
const LISTED: &str = "cache-ceilings";

/// How long ago the last look may have ended before the sorter ends
/// itself for its unit to lift every ceiling: sixty looks missed.
pub const STALE: Duration = Duration::from_secs(60);

/// A unit's ceiling as its `memory.high` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum High {
    /// It couldn't be read, as of a unit just gone.
    Unread,
    /// None at all: `max`.
    None,
    At(u64),
}

/// The ceiling `memory.high`'s text says.
pub fn high(text: Option<&str>) -> High {
    match text.and_then(ceiling::high) {
        None => High::Unread,
        Some(u64::MAX) => High::None,
        Some(high) => High::At(high),
    }
}

/// What a piece holds, from its `memory.stat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holding {
    /// Its programs' own memory, which only swap takes: `anon` and
    /// `shmem`.
    pub own: u64,
    /// Its page cache: `file` less `shmem`, which the kernel counts in it.
    pub cache: u64,
}

/// What `memory.stat`'s text says a piece holds, or none where it names
/// no `anon` or no `file`.
pub fn holding(stat: &str) -> Option<Holding> {
    let figure = |name: &str| {
        stat.lines().find_map(|line| {
            let (key, value) = line.split_once(' ')?;
            (key == name).then(|| value.trim().parse::<u64>().ok())?
        })
    };
    let shmem = figure("shmem").unwrap_or(0);
    Some(Holding {
        own: figure("anon")?.saturating_add(shmem),
        cache: figure("file")?.saturating_sub(shmem),
    })
}

/// How often a piece has met its ceiling, from `memory.events`' text.
pub fn met(events: &str) -> Option<u64> {
    events
        .lines()
        .find_map(|line| line.strip_prefix("high "))?
        .trim()
        .parse()
        .ok()
}

/// One piece as a look finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub unit: String,
    pub high: High,
    pub holding: Option<Holding>,
    /// How often it has met its ceiling, where that could be read.
    pub met: Option<u64>,
}

/// What a look has written into a unit's `memory.high`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Set the unit's ceiling to `high` bytes.
    Set { unit: String, high: u64 },
    /// Take the unit's ceiling off.
    Lift { unit: String },
}

impl Act {
    /// The unit it's asked of.
    pub fn unit(&self) -> &str {
        match self {
            Act::Set { unit, .. } | Act::Lift { unit } => unit,
        }
    }

    /// What it writes into the unit's `memory.high`.
    fn written(&self) -> String {
        match self {
            Act::Set { high, .. } => format!("{high}\n"),
            Act::Lift { .. } => "max\n".to_owned(),
        }
    }
}

/// A piece whose ceiling a look moves.
struct Given {
    /// What its programs held themselves at the last look.
    own: u64,
    /// How often it had met its ceiling at the last look that read it.
    met: Option<u64>,
    /// How many looks ago it last met it.
    quiet: u32,
}

/// The ceilings that are the sorter's, and the cache each piece is
/// allowed.
pub struct Ceilings {
    allowed: u64,
    /// The pieces there now whose ceiling it set or took up.
    given: HashMap<String, Given>,
    /// Every unit there whose ceiling is its own: those given, those
    /// lifted while a hand's file has them off, and those an earlier
    /// sorter left listed.
    ours: HashSet<String>,
    /// How often each piece this look gives a first ceiling had met one
    /// before: any time more is this one met.
    fresh: HashMap<String, u64>,
}

impl Ceilings {
    /// Ceilings that allow each piece `allowed` bytes of cache, with
    /// those of the units `listed` taken up as its own.
    pub fn allowing(allowed: u64, listed: Vec<String>) -> Self {
        Self {
            allowed,
            given: HashMap::new(),
            ours: listed.into_iter().collect(),
            fresh: HashMap::new(),
        }
    }

    /// What to ask for the pieces `seen`, with the lines to say: each of
    /// its own ceilings lifted while they're `off`, and otherwise a
    /// ceiling for each piece that has none, and each of its own moved to
    /// what the piece's programs hold now. A unit no longer seen is
    /// forgotten, its ceiling gone with its cgroup.
    pub fn look(&mut self, seen: &[Seen], off: bool) -> (Vec<Act>, Vec<String>) {
        // Asked of each ceiling at every look, so by name and not by going
        // through the pieces for each.
        let units: HashSet<&str> = seen.iter().map(|piece| piece.unit.as_str()).collect();
        let there = |unit: &String| units.contains(unit.as_str());
        self.given.retain(|unit, _| there(unit));
        self.ours.retain(there);
        self.fresh.clear();
        let mut acts = Vec::new();
        let mut lines = Vec::new();
        for piece in seen {
            let unit = piece.unit.clone();
            let ours = self.ours.contains(&unit);
            if off {
                if ours && piece.high != High::None {
                    acts.push(Act::Lift { unit });
                }
                continue;
            }
            let Some(holding) = piece.holding else {
                continue;
            };
            let Some(given) = self.given.get_mut(&unit) else {
                // A ceiling that isn't the sorter's is the unit's own.
                if piece.high == High::None || (ours && piece.high != High::Unread) {
                    // One an earlier sorter left standing may have been
                    // met since its count was last read.
                    if let (High::None, Some(met)) = (piece.high, piece.met) {
                        self.fresh.insert(unit.clone(), met);
                    }
                    let high = self.allowed.saturating_add(holding.own);
                    acts.push(Act::Set { unit, high });
                }
                continue;
            };
            let grew = holding.own.saturating_sub(given.own);
            given.own = holding.own;
            let top = self
                .allowed
                .saturating_add(holding.own)
                .saturating_add(grew);
            let least = top.saturating_sub(self.allowed / SHORT);
            let most = top.saturating_add(self.allowed / OVER);
            let stands = matches!(piece.high, High::At(high) if least <= high && high <= most);
            if !stands && piece.high != High::Unread {
                acts.push(Act::Set { unit, high: top });
            }
            let Some(met) = piece.met else {
                continue;
            };
            if given.met.is_some_and(|before| met > before) {
                if given.quiet >= QUIET {
                    lines.push(format!(
                        "{} met its ceiling and gives back its own from here: it holds {} MiB \
                         of page cache, of the {} MiB it's allowed, and its programs {} MiB \
                         themselves.",
                        piece.unit,
                        holding.cache / MIB,
                        self.allowed / MIB,
                        holding.own / MIB
                    ));
                }
                given.quiet = 0;
            } else {
                given.quiet = given.quiet.saturating_add(1);
            }
            given.met = Some(met);
        }
        (acts, lines)
    }

    /// Notes that what `act` asked for has landed.
    pub fn landed(&mut self, act: &Act) {
        match act {
            Act::Set { unit, high } => {
                let own = high.saturating_sub(self.allowed);
                let met = self.fresh.remove(unit);
                self.given.entry(unit.clone()).or_insert(Given {
                    own,
                    met,
                    quiet: QUIET,
                });
                self.ours.insert(unit.clone());
            }
            // It stays the sorter's, to be held again once they're on.
            Act::Lift { unit } => {
                self.given.remove(unit);
            }
        }
    }

    /// Whether `unit`'s ceiling is the sorter's, which a stop lifts.
    pub fn ours(&self, unit: &str) -> bool {
        self.ours.contains(unit)
    }
}

/// Whether a name is a unit's of a kind that holds work.
fn unit_named(name: &str) -> bool {
    [".scope", ".service", ".slice"]
        .iter()
        .any(|kind| name.ends_with(kind))
}

/// The units in the cgroup at `folder`, by name, with each one's folder.
fn units_in(folder: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_owned();
            unit_named(&name).then(|| (name, entry.path()))
        })
        .collect()
}

/// Each piece of work under the cgroup at `base`, with its folder: every
/// unit straight in it but the `tiers`' slices, and every unit straight
/// in one of those.
pub fn pieces(base: &Path, tiers: &[String]) -> Vec<(String, PathBuf)> {
    let mut pieces = Vec::new();
    for (name, folder) in units_in(base) {
        if tiers.contains(&name) {
            pieces.extend(units_in(&folder));
        } else {
            pieces.push((name, folder));
        }
    }
    pieces.sort();
    pieces
}

/// Whether the hand's file in `folder` lifts every ceiling at `now`: it's
/// there, and under [`OFF_FOR`] old, or dated ahead of the clock.
pub fn off(folder: &Path, now: SystemTime) -> bool {
    fs::metadata(folder.join(OFF))
        .and_then(|file| file.modified())
        .is_ok_and(|made| !now.duration_since(made).is_ok_and(|age| age >= OFF_FOR))
}

/// How a slice's cgroup ends its name.
const SLICE: &str = ".slice";

/// Whether `cgroup` is where a piece under the cgroup at `base` would
/// be, as [`pieces`] finds them: a unit straight in it, or straight in a
/// slice straight in it. Not `base` itself, nothing above or beside it,
/// nothing deeper, and nothing reached by stepping back out with `..`.
fn placed(cgroup: &Path, base: &Path) -> bool {
    let Ok(below) = cgroup.strip_prefix(base) else {
        return false;
    };
    let names: Option<Vec<&str>> = below
        .components()
        .map(|part| match part {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect();
    match names.as_deref() {
        Some([unit]) => unit_named(unit),
        Some([slice, unit]) => slice.ends_with(SLICE) && unit_named(unit),
        _ => false,
    }
}

/// The name of the list kept for the pieces under the cgroup at `base`:
/// `cache-ceilings.` and its slice's name, as
/// `cache-ceilings.jobs-work.slice`, so each cgroup held has a list no
/// other's thread writes.
fn list_of(base: &Path) -> String {
    let slice = base.file_name().map(|name| name.to_string_lossy());
    format!("{LISTED}.{}", slice.unwrap_or_default())
}

/// The cgroups the list in `folder` for `base` names, one a line, leaving
/// out a line that names no place a piece under `base` would be
/// ([`placed`]); none where there's no list.
pub fn listed(folder: &Path, base: &Path) -> Vec<PathBuf> {
    // No list there is no ceiling given yet, as before a sorter's first look.
    fs::read_to_string(folder.join(list_of(base)))
        .unwrap_or_default()
        .lines()
        .map(PathBuf::from)
        .filter(|cgroup| placed(cgroup, base))
        .collect()
}

/// Writes the list in `folder` for `base`, whole by rename, so a stop
/// never reads half of one.
fn list(folder: &Path, base: &Path, cgroups: &[PathBuf]) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let named = list_of(base);
    let writing = folder.join(format!("{named}.writing"));
    let mut text = String::new();
    for cgroup in cgroups {
        text.push_str(&cgroup.to_string_lossy());
        text.push('\n');
    }
    fs::write(&writing, text)?;
    fs::rename(writing, folder.join(named))
}

/// Lists in `folder` the cgroup of each of the `found` pieces under
/// `base` whose ceiling is the sorter's, where the list as `written`
/// doesn't name them already, and says whether it names them now. A list
/// that couldn't be written is said once, and tried again at the next
/// look.
fn listing(
    folder: &Path,
    base: &Path,
    found: &[(String, PathBuf)],
    ceilings: &Ceilings,
    written: &mut Vec<PathBuf>,
    failed: &mut bool,
) -> bool {
    let cgroups: Vec<PathBuf> = found
        .iter()
        .filter(|(unit, _)| ceilings.ours(unit))
        .map(|(_, cgroup)| cgroup.clone())
        .collect();
    if cgroups == *written {
        return true;
    }
    match list(folder, base, &cgroups) {
        Ok(()) => {
            *written = cgroups;
            true
        }
        Err(error) => {
            if !std::mem::replace(failed, true) {
                eprintln!(
                    "Couldn't list the cache ceilings in {}, so a stop would leave them: {error}",
                    folder.display()
                );
            }
            false
        }
    }
}

/// Writes what `act` says into the `memory.high` of the unit's `cgroup`.
/// A ceiling written under what the cgroup holds returns once the kernel
/// has reclaimed the rest from it, or as much as it could.
fn lay(cgroup: &Path, act: &Act) -> io::Result<()> {
    fs::write(cgroup.join("memory.high"), act.written())
}

/// Lifts the ceiling of each piece under the cgroup at `base` that the
/// list in `folder` names, saying how many it lifted of how many it
/// took from the list. One that couldn't be lifted, as a scope that has
/// ended can't, is passed by, and the list is left: the sorter that
/// starts next takes up what's on it.
pub fn lift_listed(folder: &Path, base: &Path) -> (usize, usize) {
    let cgroups = listed(folder, base);
    let lifted = cgroups
        .iter()
        .filter(|cgroup| fs::write(cgroup.join("memory.high"), "max\n").is_ok())
        .count();
    (lifted, cgroups.len())
}

/// The thread that looks at the ceilings, for the sorter's own loop to
/// ask after.
pub struct Tender {
    /// When it was started.
    began: Instant,
    /// When its last look ended, in milliseconds after it began.
    looked: Arc<AtomicU64>,
    thread: thread::JoinHandle<()>,
}

impl Tender {
    /// Why nothing moves the ceilings any more at `now`, where nothing
    /// does: the thread has ended, or its last look ended over [`STALE`]
    /// ago.
    pub fn stopped(&self, now: Instant) -> Option<String> {
        let looked = Duration::from_millis(self.looked.load(Ordering::Relaxed));
        let since = now
            .saturating_duration_since(self.began)
            .saturating_sub(looked);
        let why = if self.thread.is_finished() {
            "the thread that looks at them has ended".to_owned()
        } else if since > STALE {
            format!("their last look ended {} s ago", since.as_secs())
        } else {
            return None;
        };
        Some(format!(
            "nothing moves the cache ceilings any more, as {why}: ending, so the sorter's \
             unit lifts each one listed and the sorter that starts next takes them up"
        ))
    }
}

/// Where the pieces are and where the sorter keeps what it knows of
/// their ceilings.
pub struct Places {
    /// The cgroup the pieces are under.
    pub base: PathBuf,
    /// Its tiers' slices, by name.
    pub tiers: Vec<String>,
    /// The folder of the list and the hand's file.
    pub folder: PathBuf,
}

/// That the ceilings are still looked at at `now`, by each of the
/// `tenders` started to, one for each cgroup held: else why the first
/// that isn't isn't, which ends the sorter.
pub fn looked_at(tenders: &[Tender], now: Instant) -> Result<(), String> {
    tenders
        .iter()
        .find_map(|tender| tender.stopped(now))
        .map_or(Ok(()), Err)
}

/// Holds each piece under `places`' cgroup to `allowed` bytes of cache
/// for as long as the program runs, on a thread of its own, since a
/// ceiling written under what a piece holds waits on the kernel's
/// reclaim. What it gives back says whether that thread still looks.
pub fn watch(places: Places, allowed: u64) -> Tender {
    let Places {
        base,
        tiers,
        folder,
    } = places;
    eprintln!(
        "Holding each piece of work under {} to {} MiB of page cache beside its programs' own \
         memory; {} lifts them all for an hour.",
        base.display(),
        allowed / MIB,
        folder.join(OFF).display()
    );
    // Made now, so a hand's file has somewhere to go before any ceiling
    // is listed there.
    if let Err(error) = fs::create_dir_all(&folder) {
        eprintln!(
            "Couldn't make {}, so no file there lifts the cache ceilings: {error}",
            folder.display()
        );
    }
    let began = Instant::now();
    let looked = Arc::new(AtomicU64::new(0));
    let ended = Arc::clone(&looked);
    let thread = thread::spawn(move || {
        let mut written = listed(&folder, &base);
        let left = written
            .iter()
            .filter_map(|cgroup| Some(cgroup.file_name()?.to_str()?.to_owned()))
            .collect();
        let mut ceilings = Ceilings::allowing(allowed, left);
        let mut was_off = false;
        let mut failed = false;
        let mut finder = found::Found::new();
        let mut reads = reads::Reads::default();
        // Whether the list as written may no longer name each ceiling
        // given: it's made again only at a look that could have moved it.
        let mut relist = true;
        loop {
            let is_off = off(&folder, SystemTime::now());
            if is_off != was_off {
                eprintln!(
                    "{}",
                    if is_off {
                        format!(
                            "Lifting every cache ceiling until {} is an hour old.",
                            folder.join(OFF).display()
                        )
                    } else {
                        "Holding each piece of work to its cache ceiling again.".to_owned()
                    }
                );
                was_off = is_off;
            }
            let (found, anew) = finder.look(&base, &tiers);
            relist |= anew;
            let seen = reads.see(found);
            let (acts, lines) = ceilings.look(&seen, is_off);
            for line in lines {
                eprintln!("{line}");
            }
            for act in acts {
                let Some((_, cgroup)) = found.iter().find(|(unit, _)| unit == act.unit()) else {
                    continue;
                };
                match lay(cgroup, &act) {
                    Ok(()) => {
                        ceilings.landed(&act);
                        failed = false;
                        relist = true;
                    }
                    // A unit gone since the look has nothing to set.
                    Err(_) if !cgroup.exists() => {}
                    Err(why) => {
                        if !std::mem::replace(&mut failed, true) {
                            eprintln!("Couldn't set {}'s cache ceiling: {why}", act.unit());
                        }
                    }
                }
            }
            if relist {
                relist = !listing(&folder, &base, found, &ceilings, &mut written, &mut failed);
            }
            let after = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
            ended.store(after, Ordering::Relaxed);
            thread::sleep(EVERY);
        }
    });
    Tender {
        began,
        looked,
        thread,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;

    const GIB: u64 = 1 << 30;

    /// The cache each piece is allowed in these cases, and how far a
    /// ceiling may stand short of it and over it.
    const ALLOWED: u64 = 4 * GIB;
    const SHORT_BY: u64 = ALLOWED / SHORT;
    const OVER_BY: u64 = ALLOWED / OVER;

    /// No line said, and no unit listed.
    const NOTHING: [String; 0] = [];

    /// A piece whose programs hold `own` and whose cache is `cache`, with
    /// its ceiling as `high` reads.
    fn piece(unit: &str, high: High, own: u64, cache: u64) -> Seen {
        Seen {
            unit: unit.to_owned(),
            high,
            holding: Some(Holding { own, cache }),
            met: Some(0),
        }
    }

    fn look(ceilings: &mut Ceilings, seen: &[Seen], off: bool) -> (Vec<Act>, Vec<String>) {
        ceilings.look(seen, off)
    }

    /// The ceilings once `pieces` were each looked at and given theirs.
    fn given(pieces: &[Seen]) -> Ceilings {
        let mut ceilings = Ceilings::allowing(ALLOWED, Vec::new());
        let (acts, _) = look(&mut ceilings, pieces, false);
        for act in &acts {
            ceilings.landed(act);
        }
        ceilings
    }

    /// Those of `units` whose ceiling is the sorter's.
    fn ours<'a>(ceilings: &Ceilings, units: &[&'a str]) -> Vec<&'a str> {
        units
            .iter()
            .copied()
            .filter(|unit| ceilings.ours(unit))
            .collect()
    }

    fn set(unit: &str, high: u64) -> Act {
        Act::Set {
            unit: unit.to_owned(),
            high,
        }
    }

    fn lift(unit: &str) -> Act {
        Act::Lift {
            unit: unit.to_owned(),
        }
    }

    #[test]
    fn a_piece_with_no_ceiling_is_given_its_cache_over_what_its_programs_hold() {
        let mut ceilings = Ceilings::allowing(ALLOWED, Vec::new());
        let fresh = [piece("work-1-2.scope", High::None, GIB, 0)];
        let (acts, lines) = look(&mut ceilings, &fresh, false);
        assert_eq!(acts, [set("work-1-2.scope", 5 * GIB)]);
        assert_eq!(lines, NOTHING);
    }

    #[test]
    fn a_unit_that_declared_its_own_ceiling_keeps_it() {
        let mut ceilings = Ceilings::allowing(ALLOWED, Vec::new());
        let own = [piece("bounded.service", High::At(2 * GIB), 0, GIB)];
        assert_eq!(look(&mut ceilings, &own, false).0, []);
        // Nor is it lifted with the sorter's, which never gave it.
        assert_eq!(look(&mut ceilings, &own, true).0, []);
        assert_eq!(ours(&ceilings, &["bounded.service"]), NOTHING);
    }

    #[test]
    fn a_ceiling_follows_what_the_programs_hold_and_leaves_room_for_as_much_again() {
        let mut ceilings = given(&[piece("work-1-2.scope", High::None, GIB, 0)]);
        // An evaluation took 3 GiB in the second: the ceiling covers
        // that, the cache, and 3 GiB more before the next look.
        let grown = [piece("work-1-2.scope", High::At(5 * GIB), 4 * GIB, 0)];
        assert_eq!(
            look(&mut ceilings, &grown, false).0,
            [set("work-1-2.scope", 11 * GIB)]
        );
        // It ended, and its memory went back: the ceiling comes down.
        let ended = [piece("work-1-2.scope", High::At(11 * GIB), 0, 0)];
        assert_eq!(
            look(&mut ceilings, &ended, false).0,
            [set("work-1-2.scope", 4 * GIB)]
        );
    }

    #[test]
    fn a_ceiling_stands_while_the_programs_memory_only_wavers() {
        let mut ceilings = given(&[piece("work-1-2.scope", High::None, GIB, 0)]);
        // Up a quarter of what it may stand short by, which counts twice,
        // as held and as grown; back; down by what it may stand over; back.
        for own in [GIB + SHORT_BY / 4, GIB, GIB - OVER_BY, GIB] {
            let wavering = [piece("work-1-2.scope", High::At(5 * GIB), own, 0)];
            assert_eq!(look(&mut ceilings, &wavering, false).0, [], "at {own}");
        }
        let fell = [piece(
            "work-1-2.scope",
            High::At(5 * GIB),
            GIB - OVER_BY - MIB,
            0,
        )];
        assert_eq!(
            look(&mut ceilings, &fell, false).0,
            [set("work-1-2.scope", 5 * GIB - OVER_BY - MIB)]
        );
        let rose = [piece(
            "work-1-2.scope",
            High::At(5 * GIB),
            GIB + SHORT_BY + MIB,
            0,
        )];
        let grew = SHORT_BY + OVER_BY + 2 * MIB;
        assert_eq!(
            look(&mut ceilings, &rose, false).0,
            [set("work-1-2.scope", 5 * GIB + SHORT_BY + MIB + grew)]
        );
    }

    #[test]
    fn a_given_ceiling_found_lifted_or_moved_is_put_back() {
        let mut ceilings = given(&[piece("work-1-2.scope", High::None, 0, 0)]);
        let lifted = [piece("work-1-2.scope", High::None, 0, 0)];
        assert_eq!(
            look(&mut ceilings, &lifted, false).0,
            [set("work-1-2.scope", ALLOWED)]
        );
        let moved = [piece("work-1-2.scope", High::At(GIB), 0, 0)];
        assert_eq!(
            look(&mut ceilings, &moved, false).0,
            [set("work-1-2.scope", ALLOWED)]
        );
    }

    #[test]
    fn a_piece_that_cannot_be_read_is_left_as_it_is() {
        let mut ceilings = given(&[piece("work-1-2.scope", High::None, 0, 0)]);
        let unread = Seen {
            unit: "work-1-2.scope".to_owned(),
            high: High::Unread,
            holding: None,
            met: None,
        };
        assert_eq!(
            look(&mut ceilings, std::slice::from_ref(&unread), false).0,
            []
        );
        let no_high = Seen {
            holding: Some(Holding { own: GIB, cache: 0 }),
            ..unread
        };
        assert_eq!(look(&mut ceilings, &[no_high], false).0, []);
        let fresh = Seen {
            unit: "work-3-4.scope".to_owned(),
            high: High::None,
            holding: None,
            met: None,
        };
        assert_eq!(look(&mut ceilings, &[fresh], false).0, []);
    }

    #[test]
    fn the_hands_file_lifts_every_ceiling_of_the_sorters_and_gives_none() {
        let mut ceilings = given(&[piece("work-1-2.scope", High::None, 0, 0)]);
        let pieces = [
            piece("work-1-2.scope", High::At(ALLOWED), 0, 0),
            piece("work-3-4.scope", High::None, 0, 0),
        ];
        let (acts, _) = look(&mut ceilings, &pieces, true);
        assert_eq!(acts, [lift("work-1-2.scope")]);
        ceilings.landed(&acts[0]);
        let lifted = [
            piece("work-1-2.scope", High::None, 0, 0),
            piece("work-3-4.scope", High::None, 0, 0),
        ];
        assert_eq!(look(&mut ceilings, &lifted, true).0, []);
        // Once the file has aged, both are held again.
        assert_eq!(
            look(&mut ceilings, &lifted, false).0,
            [
                set("work-1-2.scope", ALLOWED),
                set("work-3-4.scope", ALLOWED)
            ]
        );
    }

    #[test]
    fn a_ceiling_an_earlier_sorter_left_listed_is_taken_up_and_moved() {
        let listed = vec!["work-1-2.scope".to_owned(), "work-9-9.scope".to_owned()];
        let mut ceilings = Ceilings::allowing(ALLOWED, listed);
        // Left at 9 GiB by a sorter that was killed; the programs have
        // since let go of their memory. The other scope has ended.
        let left = [piece("work-1-2.scope", High::At(9 * GIB), 0, 0)];
        let (acts, _) = look(&mut ceilings, &left, false);
        assert_eq!(acts, [set("work-1-2.scope", ALLOWED)]);
        assert_eq!(
            ours(&ceilings, &["work-1-2.scope", "work-9-9.scope"]),
            ["work-1-2.scope"]
        );
    }

    #[test]
    fn a_unit_made_again_by_a_name_that_went_starts_with_no_ceiling_of_the_sorters() {
        let slice = "jobs-work-qest1.slice";
        let mut ceilings = given(&[piece(slice, High::None, GIB, 0)]);
        assert_eq!(ours(&ceilings, &[slice]), [slice]);
        // Its cgroup went, and the ceiling with it.
        assert_eq!(look(&mut ceilings, &[], false).0, []);
        assert_eq!(ours(&ceilings, &[slice]), NOTHING);
        // Made again declaring a ceiling, it keeps what it declared.
        let again = [piece(slice, High::At(2 * GIB), 0, 0)];
        assert_eq!(look(&mut ceilings, &again, false).0, []);
    }

    #[test]
    fn a_piece_meeting_its_ceiling_is_said_and_not_again_until_it_has_gone_quiet() {
        let mut ceilings = given(&[piece("work-1-2.scope", High::None, 0, 0)]);
        let at = |met| {
            [Seen {
                met: Some(met),
                ..piece("work-1-2.scope", High::At(ALLOWED), 0, 3 * GIB)
            }]
        };
        // Given its first ceiling at a count of none, it met that one
        // before the next look.
        assert_eq!(
            look(&mut ceilings, &at(9), false).1,
            [
                "work-1-2.scope met its ceiling and gives back its own from here: it holds \
                 3072 MiB of page cache, of the 4096 MiB it's allowed, and its programs 0 MiB \
                 themselves."
            ]
        );
        // It goes on meeting it, and then a look short of quiet for long enough.
        assert_eq!(look(&mut ceilings, &at(12), false).1, NOTHING);
        for _ in 1..QUIET {
            assert_eq!(look(&mut ceilings, &at(12), false).1, NOTHING);
        }
        assert_eq!(look(&mut ceilings, &at(13), false).1, NOTHING);
        for _ in 0..QUIET {
            assert_eq!(look(&mut ceilings, &at(13), false).1, NOTHING);
        }
        assert_eq!(look(&mut ceilings, &at(14), false).1.len(), 1);
    }

    #[test]
    fn a_ceiling_taken_up_is_not_said_as_met_for_what_its_count_already_read() {
        let mut ceilings = Ceilings::allowing(ALLOWED, vec!["work-1-2.scope".to_owned()]);
        let at = |high, met| {
            [Seen {
                met: Some(met),
                ..piece("work-1-2.scope", high, 0, GIB)
            }]
        };
        let (acts, _) = look(&mut ceilings, &at(High::At(9 * GIB), 7), false);
        ceilings.landed(&acts[0]);
        // Its count as first read says nothing of when it met it.
        assert_eq!(
            look(&mut ceilings, &at(High::At(ALLOWED), 7), false).1,
            NOTHING
        );
        assert_eq!(
            look(&mut ceilings, &at(High::At(ALLOWED), 8), false)
                .1
                .len(),
            1
        );
    }

    #[test]
    fn how_often_a_piece_met_its_ceiling_is_the_kernels_count_of_it() {
        assert_eq!(met("low 0\nhigh 41\nmax 0\noom 0\n"), Some(41));
        assert_eq!(met("low 3\nmax 0\n"), None);
    }

    #[test]
    fn what_a_piece_holds_is_read_with_shared_memory_as_its_programs_own() {
        let stat = "anon 1000\nfile 5000\nkernel 7\nshmem 300\nfile_mapped 12\n";
        assert_eq!(
            holding(stat),
            Some(Holding {
                own: 1300,
                cache: 4700
            })
        );
        assert_eq!(holding("file 5000\n"), None);
        assert_eq!(holding("anon 1\nanon_thp 9\n"), None);
    }

    #[test]
    fn a_ceiling_reads_as_none_at_max_and_unread_when_it_says_nothing() {
        assert_eq!(high(Some("max\n")), High::None);
        assert_eq!(high(Some("4294967296\n")), High::At(4 * GIB));
        assert_eq!(high(Some("")), High::Unread);
        assert_eq!(high(None), High::Unread);
    }

    #[test]
    fn a_piece_is_a_unit_in_the_cgroup_or_in_one_of_its_tiers() {
        let dir = own_dir("jobs-sorter-cache-pieces");
        let base = dir.0.join("jobs-work.slice");
        for unit in [
            "jobs-work-first.slice/jobs-work-first-qest1.slice/work-1-2.scope",
            "jobs-work-unranked.slice/work-3-4.scope",
            "jobs-work-unranked.slice/jobs-work-unranked-qest2.slice",
            "checks-abc.service",
            "pi-spawner-5-6.scope",
        ] {
            fs::create_dir_all(base.join(unit)).unwrap();
        }
        // The kernel's own files there aren't units.
        fs::write(base.join("memory.high"), "max\n").unwrap();
        let names = |tiers: &[String]| -> Vec<String> {
            pieces(&base, tiers)
                .into_iter()
                .map(|(unit, _)| unit)
                .collect()
        };
        let tiers = [
            "jobs-work-first.slice".to_owned(),
            "jobs-work-unranked.slice".to_owned(),
        ];
        assert_eq!(
            names(&tiers),
            [
                "checks-abc.service",
                "jobs-work-first-qest1.slice",
                "jobs-work-unranked-qest2.slice",
                "pi-spawner-5-6.scope",
                "work-3-4.scope",
            ]
        );
        // With no tiers, a slice straight in it is a piece whole.
        assert_eq!(
            names(&[]),
            [
                "checks-abc.service",
                "jobs-work-first.slice",
                "jobs-work-unranked.slice",
                "pi-spawner-5-6.scope",
            ]
        );
    }

    #[test]
    fn a_ceiling_is_written_into_the_units_own_file_and_lifted_as_max() {
        let dir = own_dir("jobs-sorter-cache-lay");
        let high = dir.0.join("memory.high");
        lay(&dir.0, &set("work-1-2.scope", 5 * GIB)).unwrap();
        assert_eq!(fs::read_to_string(&high).unwrap(), "5368709120\n");
        lay(&dir.0, &lift("work-1-2.scope")).unwrap();
        assert_eq!(fs::read_to_string(&high).unwrap(), "max\n");
        let gone = lay(&dir.0.join("gone.scope"), &lift("gone.scope"));
        assert_eq!(
            gone.map_err(|error| error.kind()),
            Err(io::ErrorKind::NotFound)
        );
    }

    #[test]
    fn a_stop_lifts_each_ceiling_listed_and_passes_by_a_unit_that_has_gone() {
        let dir = own_dir("jobs-sorter-cache-lift");
        let folder = dir.0.join("kept");
        let base = dir.0.join("cgroup/jobs.slice/jobs-work.slice");
        let there = base.join("work-1-2.scope");
        let gone = base.join("work-3-4.scope");
        fs::create_dir_all(&there).unwrap();
        fs::write(there.join("memory.high"), "5368709120\n").unwrap();
        list(&folder, &base, &[there.clone(), gone]).unwrap();
        assert_eq!(lift_listed(&folder, &base), (1, 2));
        assert_eq!(
            fs::read_to_string(there.join("memory.high")).unwrap(),
            "max\n"
        );
        // The list is left for the sorter that starts next.
        assert_eq!(listed(&folder, &base).len(), 2);
    }

    #[test]
    fn a_stop_lifts_no_ceiling_but_a_pieces_whatever_the_list_names() {
        let dir = own_dir("jobs-sorter-cache-lift-placed");
        let folder = dir.0.join("kept");
        let jobs = dir.0.join("cgroup/jobs.slice");
        let base = jobs.join("jobs-work.slice");
        let piece = base.join("jobs-work-first.slice/jobs-work-first-qest1.slice");
        // All of agents' work, the cgroup the pieces are under, a slice
        // of the person's apps beside them, a unit three deep, and one
        // straight in a unit that is no slice.
        let others = [
            jobs.clone(),
            base.clone(),
            dir.0.join("cgroup/app.slice"),
            piece.join("work-1-2.scope"),
            base.join("checks.service/inner.scope"),
        ];
        for cgroup in others.iter().chain([&piece]) {
            fs::create_dir_all(cgroup).unwrap();
            fs::write(cgroup.join("memory.high"), "5368709120\n").unwrap();
        }
        let mut named = others.to_vec();
        named.push(piece.clone());
        list(&folder, &base, &named).unwrap();
        assert_eq!(lift_listed(&folder, &base), (1, 1));
        let highs: Vec<String> = named
            .iter()
            .map(|cgroup| fs::read_to_string(cgroup.join("memory.high")).unwrap())
            .collect();
        assert_eq!(
            highs,
            [
                "5368709120\n",
                "5368709120\n",
                "5368709120\n",
                "5368709120\n",
                "5368709120\n",
                "max\n"
            ]
        );
        // A sorter that starts takes up none of them either.
        assert_eq!(listed(&folder, &base), [piece]);
    }

    #[test]
    fn a_last_look_over_a_minute_old_ends_the_sorter_and_a_newer_one_does_not() {
        let (let_go, waits) = std::sync::mpsc::channel::<()>();
        let began = Instant::now();
        let tender = Tender {
            began,
            looked: Arc::new(AtomicU64::new(5_000)),
            // It stands until the case lets go of its end, as a thread
            // on a write that never returns stands.
            thread: thread::spawn(move || waits.recv().unwrap_or(())),
        };
        let looked = began + Duration::from_secs(5);
        assert_eq!(tender.stopped(looked), None);
        assert_eq!(tender.stopped(looked + STALE), None);
        let said = tender
            .stopped(looked + STALE + Duration::from_secs(1))
            .expect("a look that ended 61 s ago kept the sorter going");
        assert!(
            said.contains("their last look ended 61 s ago") && said.contains("ending"),
            "it said {said:?}"
        );
        let tenders = [tender];
        assert_eq!(looked_at(&tenders, looked), Ok(()));
        assert_eq!(looked_at(&[], looked + STALE * 2), Ok(()));
        assert_eq!(
            looked_at(&tenders, looked + STALE * 2).map_err(|_| "ended"),
            Err("ended")
        );
        drop(let_go);
    }

    #[test]
    fn a_thread_that_has_ended_ends_the_sorter_however_new_its_last_look() {
        let began = Instant::now();
        let tender = Tender {
            began,
            looked: Arc::new(AtomicU64::new(0)),
            thread: thread::spawn(|| ()),
        };
        while !tender.thread.is_finished() {
            thread::yield_now();
        }
        let said = tender
            .stopped(began)
            .expect("a thread that ended kept the sorter going");
        assert!(
            said.contains("the thread that looks at them has ended"),
            "it said {said:?}"
        );
    }

    #[test]
    fn the_hands_file_lifts_for_an_hour_from_when_it_was_made() {
        let dir = own_dir("jobs-sorter-cache-off");
        let now = SystemTime::now();
        assert!(!off(&dir.0, now), "they're off with no file there");
        fs::write(dir.0.join(OFF), "").unwrap();
        let minute = Duration::from_secs(60);
        let lifts: Vec<bool> = [now, now + OFF_FOR - minute, now + OFF_FOR + minute]
            .into_iter()
            .map(|at| off(&dir.0, at))
            .collect();
        assert_eq!(lifts, [true, true, false]);
        // One dated ahead of the clock lifts until its date has passed.
        assert!(
            off(&dir.0, now - minute),
            "a file dated ahead lifts nothing"
        );
    }

    #[test]
    fn the_list_is_read_back_as_written_leaving_out_what_names_no_unit() {
        let dir = own_dir("jobs-sorter-cache-list");
        let folder = dir.0.join("kept");
        let under = Path::new("/sys/fs/cgroup/jobs.slice/jobs-work.slice");
        assert_eq!(listed(&folder, under), Vec::<PathBuf>::new());
        let cgroups = [
            under.join("jobs-work-first.slice/jobs-work-first-qest1.slice"),
            under.join("work-1-2.scope"),
        ];
        list(&folder, under, &cgroups).unwrap();
        assert_eq!(listed(&folder, under), cgroups);
        // Another cgroup's list is its own: neither reads the other's.
        let beside = Path::new("/sys/fs/cgroup/background.slice");
        assert_eq!(listed(&folder, beside), Vec::<PathBuf>::new());
        let walk = [beside.join("walk.service")];
        list(&folder, beside, &walk).unwrap();
        assert_eq!(listed(&folder, beside), walk);
        assert_eq!(listed(&folder, under), cgroups);
        assert_eq!(list_of(beside), "cache-ceilings.background.slice");
        // A cgroup elsewhere, one reached by stepping back out, a folder
        // that is no unit's, a name with no folder and an empty line.
        fs::write(
            folder.join("cache-ceilings.jobs-work.slice"),
            "/sys/fs/cgroup/jobs.slice/jobs-work.slice/work-1-2.scope\n\n\
             /sys/fs/cgroup/app.slice/kitty-1-2.scope\n\
             /sys/fs/cgroup/jobs.slice/jobs-work.slice/../../app.slice/kitty-1-2.scope\n\
             /sys/fs/cgroup/jobs.slice/jobs-work.slice/a.slice/../work-5-6.scope\n\
             /sys/fs/cgroup/jobs.slice/jobs-work.slice/memory.high\n\
             work-3-4.scope\n\
             /sys/fs/cgroup/jobs.slice/jobs-work.slice/checks.service\n",
        )
        .unwrap();
        assert_eq!(
            listed(&folder, under),
            [under.join("work-1-2.scope"), under.join("checks.service")]
        );
    }
}
