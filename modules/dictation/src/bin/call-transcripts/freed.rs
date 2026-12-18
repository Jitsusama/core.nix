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
//! That count is the multi-gen LRU's, whose inactive is every page but
//! the newest two generations'. Where the kernel ranks pages by its
//! older two lists, as the memory module now sets it, a file read once
//! counts about half inactive, and cache read twice stays on the active
//! list however long ago, until reclaim moves it over as an ask goes.
//! On 15 December 2026 the count said 2088 MiB idle there and the asks
//! then gave 8133, a quarter of a step at a time, so a room of 15650
//! MiB was half made when its asks ran out, and the load took the rest
//! from every program. So under the older lists both lists are
//! counted, still less the mapped and the being written (`Lists`).
//!
//! And only cache above the floors (modules/slices), so that the
//! asking takes nothing a floor keeps from the load's own reclaim,
//! which is the whole machine's and honours every floor. Floors sit at
//! three heights. The user's group and the groups over it keep the
//! account's: an ask inside the account doesn't see those, so no ask
//! is for more than the least any of them holds above its floors. Each
//! group under the user's keeps its own, which an ask of that group
//! doesn't see either and the kernel counts no taking from, so its
//! figure is held to what it holds above them as each ask is weighed.
//! And units inside a group keep theirs, which the kernel does honour
//! for an ask of the group, but whose idle cache the group's own
//! counts take in, so what the floors inside a group keep is left out
//! of its figure, all the way down. What's left in it is the idle
//! cache of units above their floors and of units since ended, whose
//! cache stays in the group's count under no floor.
//!
//! Two kinds of group are asked for none. What the user touches,
//! `app.slice` and `session.slice`: the load's reclaim spreads over
//! every group on the machine, the system's among them, so it takes
//! less of those two's cache than asks that reach only the account
//! would, and their share is left to it as before. And the group this
//! process runs in: its idle cache may be the model's own files from
//! an earlier load, which this load is about to read, and to free them
//! is to have them read back from the disk into the room. The other
//! groups may give more of their idle cache than the load alone would
//! have taken from them, which is the trade: the idle cache of work
//! in the background, at a pace, for everything's wait in reclaim.
//!
//! The group with the most to give is asked first. The kernel's own
//! count is the test of the floors inside a group: its `memory.events`
//! counts the times a soft floor in it was taken from, by any reclaim,
//! so it's read straight before and after each ask of that group, and
//! a group whose count rose across one is asked no more, as is one
//! that gave less than it was asked for or wouldn't be asked.
//!
//! And the asking ends where it costs what the user touches a wait.
//! Each figure a making is held to before it begins (the least
//! memory free, the share of the idle cache, the load's cover: ask.rs)
//! was fitted to a handful of makings and counts memory that is cold
//! already, which a busy kernel keeps little of however much it could
//! give back: on 18 December 2026 none of 74 looks a minute apart
//! found the least free, with 27.8 GiB available. What they stand in
//! for can be read as it happens. The kernel counts how long some
//! task in a group has waited for memory (`memory.pressure`), so that
//! count for the two groups the asks leave alone is read as a room's
//! asks begin and again before each further one, and the asking ends
//! once it has risen past the most the machine names. That ends a
//! round after the wait is paid and prevents none, and it ends rounds
//! that weren't the cause, since what else runs makes those groups
//! wait too. The journal says the rise across every round's asks.
//!
//! The room is made as far as it can be, and whether a model loads
//! into it is ask.rs's to say: only where the model's own size came
//! free. At first the model loaded whether or not its room was
//! reached, since a summary that waits for a room waits long where the
//! cache is charged elsewhere, to the system's services or to no
//! group, which takes root to ask for and on that day was about half
//! of what went. On a full machine that load took what was short from
//! every program at once and then failed (ask.rs), so a summary does
//! wait now, and a room these asks can't reach is told beforehand, by
//! the figure the first ask is weighed by, and asked for nothing
//! (`within_reach`). The journal says how short a room was left.
//!
//! Long because well over half of it is its cases and the kernel they
//! stand on, each pinning one way a room's making ends or one file the
//! kernel is read by; the making itself is about a hundred lines.

use std::collections::{BTreeMap, BTreeSet};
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

/// The groups asked for none of their cache: what the user touches, the
/// programs they opened and the desktop itself. The load's reclaim
/// takes its share of theirs, and that is left to it.
const LEFT: [&str; 2] = ["app.slice", "session.slice"];

/// Why the asking ends where no group is left in it with idle cache
/// worth an ask: each gave what it had, or was asked no more.
const GAVE: &str = "no group being left to ask for idle cache";

/// Why it ends where the account holds nothing above its own floors.
const HELD: &str = "its account holding no more above its own floors";

/// What names, in MiB, the least memory free a room's making begins
/// with: the machine's one setting (modules/call-transcripts), given
/// to the account's service and to root's unit alike.
const LEAST_FREE: &str = "SUMMARIZER_LEAST_FREE";

/// What names, in hundredths, how much of the idle cache a room's
/// making is counted on to free before it begins: the machine's one
/// setting (modules/call-transcripts), given to both programs too.
const IDLE_COUNTED: &str = "SUMMARIZER_IDLE_COUNTED";

/// What names, in MiB, what the memory free and the machine's
/// inactive file cache must come to before a room's making begins,
/// the most its load is taken to draw: the machine's one setting
/// (modules/call-transcripts), given to both programs too.
const LOAD_COVERED: &str = "SUMMARIZER_LOAD_COVERED";

/// What names, in millionths of a second, the most that what the
/// user touches may wait for memory across a room's asks: the
/// machine's one setting (modules/call-transcripts), given to both
/// programs too.
const MOST_WAITED: &str = "SUMMARIZER_MOST_WAITED";

/// The memory a model loads into, so a case can stand in for the kernel.
pub trait Memory {
    /// The memory no program or cache holds, in bytes.
    fn free(&mut self) -> Result<u64, String>;
    /// The least memory free a room's making begins with here, in
    /// bytes, none where the machine names none; or why what it names
    /// isn't read (ask.rs says why a making waits for it).
    fn least_free(&mut self) -> Result<u64, String>;
    /// How much of the idle cache a room's making is counted on to
    /// free here, in hundredths, all of it where the machine names no
    /// share; or why what it names isn't read (ask.rs says what the
    /// share was measured on).
    fn idle_counted(&mut self) -> Result<u64, String>;
    /// What the memory free and the machine's inactive file cache
    /// must come to before a room's making begins here, in bytes,
    /// none where the machine names none; or why what it names isn't
    /// read (ask.rs says what the figure is and what it was read on).
    fn load_covered(&mut self) -> Result<u64, String>;
    /// The file cache in the whole machine that the kernel ranks
    /// inactive, floors or none, in bytes: one line of the tree's own
    /// root, and no measure of what an ask frees.
    fn machine_inactive(&mut self) -> Result<u64, String>;
    /// The memory a new program could have, in bytes, idle cache it
    /// would have to give up first among it.
    fn available(&mut self) -> Result<u64, String>;
    /// Each group directly under the user's that may be asked, by name
    /// and in the order of their names, with the file cache it holds
    /// that's surely idle and above its floors and those inside it, in
    /// bytes.
    fn idle(&mut self) -> Result<Vec<(String, u64)>, String>;
    /// What the account holds above its own floors, which no ask
    /// inside it sees, in bytes.
    fn spare(&mut self) -> Result<u64, String>;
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
    /// How much longer some task of what the user touches has waited
    /// for memory since this was first read, in millionths of a
    /// second, each group held to its own count (`Touched`); none
    /// where no such group keeps that count; or why it isn't read.
    fn waited(&mut self) -> Result<Option<u64>, String>;
    /// The most that what the user touches may wait for memory across
    /// a room's asks here, in millionths of a second, none where the
    /// machine names none; or why what it names isn't read.
    fn most_waited(&mut self) -> Result<u64, String>;
}

/// What making a room came to: how many asks the kernel took, the
/// cache those met in full were for and how many groups met one, the idle
/// cache above the floors in all the groups as the first ask was
/// weighed, none where none was, the memory free before the first ask
/// and after the last, all in bytes, how long what the user touches
/// waited for memory across the asks and across the one ask that cost
/// it most, in millionths of a second, none where that wasn't read,
/// why the asking ended short of the room, where it did, and why each
/// group asked no more was.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Made {
    pub asks: u32,
    pub given: u64,
    pub gave: usize,
    pub idle: Option<u64>,
    pub before: u64,
    pub after: u64,
    pub waited: Option<u64>,
    pub dearest: Option<u64>,
    pub short: Option<String>,
    pub out: Vec<String>,
}

/// Makes what it can of `needed` bytes of memory free, `before` of it
/// free already, asking the groups under the user's for their idle
/// cache a step at a time, and says what that came to. A room left
/// short is no failure here: whether a model loads into it is the
/// caller's to say.
pub fn make(needed: u64, before: u64, memory: &mut dyn Memory) -> Made {
    let allowed = allowed(needed, before);
    let mut made = Made {
        before,
        after: before,
        ..Made::default()
    };
    if before >= needed {
        return made;
    }
    let mut spared = match Spared::begun(memory) {
        Ok(spared) => spared,
        Err(why) => {
            made.short = Some(why);
            return made;
        }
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
        if let Some(why) = spared.passed(made.asks, memory) {
            made.short = Some(why);
            break;
        }
        // No more than is surely idle now, which other programs and the
        // asks before this one have changed.
        let weighed = match weighed(memory, &out) {
            Ok(weighed) => weighed,
            Err(why) => {
                made.short = Some(why);
                break;
            }
        };
        if made.idle.is_none() {
            made.idle = Some(weighed.all);
        }
        let (group, most) = match weighed.next {
            Ok(next) => next,
            Err(why) => {
                made.short = Some(why.to_owned());
                break;
            }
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
    (made.waited, made.dearest) = spared.across(made.asks, memory);
    made
}

/// How many asks a room of `needed` bytes is allowed, `before` of them
/// free already: twice what it needs when nothing else takes memory,
/// since what else runs takes some of what each ask frees; past that
/// the asks would only race it, at the cost of its cache.
fn allowed(needed: u64, before: u64) -> u32 {
    u32::try_from(
        needed
            .saturating_sub(before)
            .div_ceil(STEP)
            .saturating_mul(2),
    )
    .unwrap_or(u32::MAX)
}

/// What a room's asks cost what the user touches: the most it may
/// wait for memory across them, none where that is 0, how long it had
/// waited as they began, none where no count of it is kept, how much
/// longer as last read, and the most it rose between two reads, which
/// one ask and its pause lie between, all in millionths of a second.
/// That most is none once a read between two asks has failed, since
/// the next read's rise is then across more than one.
struct Spared {
    most: u64,
    begun: Option<u64>,
    rose: u64,
    dearest: Option<u64>,
}

impl Spared {
    /// The wait of what the user touches as a room's asks begin in
    /// `memory`; none where no count of it is kept, which the journal
    /// says where the machine names a most, since nothing then holds
    /// the asks to it; or why no ask is made: the most the machine
    /// names isn't read, or it names one and the count can't be read.
    fn begun(memory: &mut dyn Memory) -> Result<Self, String> {
        let most = memory.most_waited()?;
        let begun = match memory.waited() {
            Ok(Some(begun)) => Some(begun),
            Ok(None) if most > 0 => {
                eprintln!(
                    "call-transcripts: no group the user touches says how long it has \
                     waited for memory, so the summarizer's asks are held to no wait of \
                     theirs"
                );
                None
            }
            Err(why) if most > 0 => return Err(unread_wait(&why)),
            Ok(None) | Err(_) => None,
        };
        Ok(Self {
            most,
            begun,
            rose: 0,
            dearest: Some(0),
        })
    }

    /// Reads how much longer what the user touches has waited since
    /// the asks began; or why that isn't read, the rise staying as it
    /// last read. Nothing is read where no count was kept as they
    /// began.
    fn read(&mut self, memory: &mut dyn Memory) -> Result<(), String> {
        let Some(begun) = self.begun else {
            return Ok(());
        };
        let now = memory
            .waited()
            .and_then(|now| now.ok_or_else(|| "no group the user touches says it any more".into()));
        let now = match now {
            Ok(now) => now,
            Err(why) => {
                self.dearest = None;
                return Err(why);
            }
        };
        let rose = now.saturating_sub(begun);
        let one = rose.saturating_sub(self.rose);
        self.dearest = self.dearest.map(|dearest| dearest.max(one));
        self.rose = rose;
        Ok(())
    }

    /// Why the asking ends before its next ask, `asks` made already,
    /// where it does: what the user touches has waited past the most
    /// the machine names since the asks began, or that can't be read
    /// where it names one. Never before the first ask: the wait was
    /// read as the asks began, so a rise by then is none of theirs,
    /// and a round always makes one. Never where no count is kept.
    /// Where the machine names no most the count is read all the same,
    /// for what each ask cost, and nothing read ends the asking.
    fn passed(&mut self, asks: u32, memory: &mut dyn Memory) -> Option<String> {
        if asks == 0 || self.begun.is_none() {
            return None;
        }
        match self.read(memory) {
            Ok(()) if self.most > 0 && self.rose > self.most => Some(format!(
                "its asks ended for costing what the user touches more than the {} \
                 millionths of a second they may",
                self.most
            )),
            Err(why) if self.most > 0 => Some(unread_wait(&why)),
            Ok(()) | Err(_) => None,
        }
    }

    /// How much longer what the user touches had waited once the
    /// `asks` made were over, read then, and the most of it across one
    /// ask, where one was made and every read between them was; none
    /// where no count of it is kept, and none where it can't be read
    /// then, since a rise read before the last ask, or before any,
    /// would be said as the cost of them all.
    fn across(&mut self, asks: u32, memory: &mut dyn Memory) -> (Option<u64>, Option<u64>) {
        if self.begun.is_none() || self.read(memory).is_err() {
            return (None, None);
        }
        (Some(self.rose), self.dearest.filter(|_| asks > 0))
    }
}

/// Why a room's asking ends, or makes no ask, where the wait of what
/// the user touches isn't read for `why`.
fn unread_wait(why: &str) -> String {
    format!("what the user touches' wait for memory not to be read: {why}")
}

/// The idle cache above the floors that `memory`'s groups could be
/// asked for now, as a room's first ask would weigh it, in bytes; or
/// why it wasn't read. With the memory free, it's the most a room's
/// making could come to, so a room past it is one to ask nothing for.
pub fn within_reach(memory: &mut dyn Memory) -> Result<u64, String> {
    weighed(memory, &BTreeSet::new()).map(|weighed| weighed.all)
}

/// What the groups' idle cache comes to at one weighing: all of it
/// that could be asked for, and the group asked next with the most it
/// is asked for, or why none is.
struct Weighed {
    all: u64,
    next: Result<(String, u64), &'static str>,
}

/// Weighs what `memory` says its groups hold idle and its account
/// holds above its floors, for the next ask of a group not `out` of
/// the asking; or why they weren't read.
fn weighed(memory: &mut dyn Memory, out: &BTreeSet<String>) -> Result<Weighed, String> {
    let idle = memory
        .idle()
        .map_err(|why| format!("its groups' idle cache not to be read: {why}"))?;
    let spare = memory
        .spare()
        .map_err(|why| format!("its account's floors not to be read: {why}"))?;
    let all: u64 = idle.iter().map(|(_, bytes)| bytes).sum();
    let next = match next(&idle, out) {
        None => Err(GAVE),
        Some(_) if spare < LEAST => Err(HELD),
        Some((group, most)) => Ok((group, most.min(spare))),
    };
    Ok(Weighed {
        all: all.min(spare),
        next,
    })
}

/// The group to ask next of `idle`, each group with its idle cache
/// above the floors, and how much it has: the one with the most that
/// has the least worth an ask and isn't `out` of the asking.
fn next(idle: &[(String, u64)], out: &BTreeSet<String>) -> Option<(String, u64)> {
    idle.iter()
        .filter(|(group, bytes)| !out.contains(group) && *bytes >= LEAST)
        .max_by_key(|(_, bytes)| *bytes)
        .cloned()
}

/// The kernel's own memory, and the user's group in it that this process
/// runs under.
pub struct Kernel {
    /// The group's folder in the cgroup tree, or why there's none.
    group: Result<PathBuf, String>,
    /// The groups over it, which keep the account's floors with it.
    over: Vec<PathBuf>,
    /// The group under it that this process runs in, where it's known.
    own: Option<String>,
    /// Where the kernel says its memory, `/proc` but in a case.
    proc: PathBuf,
    /// The groups under the user's that are asked for none of their
    /// cache, each said in the journal once with why.
    uncounted: BTreeSet<String>,
    /// The lists the kernel ranks pages by, which say what is idle.
    lists: Lists,
    /// The least memory free a room's making begins with, or why what
    /// the machine names for it isn't read.
    least: Result<u64, String>,
    /// The hundredths of the idle cache a making is counted on to
    /// free, or why what the machine names for it isn't read.
    counted: Result<u64, String>,
    /// What a making's load must be covered by before it begins, or
    /// why what the machine names for it isn't read.
    covered: Result<u64, String>,
    /// The most what the user touches may wait across a making's
    /// asks, or why what the machine names for it isn't read.
    most: Result<u64, String>,
    /// How long what the user touches has waited, as last read.
    touched: Touched,
    /// The root of the tree of groups, whose count of inactive file
    /// cache is the whole machine's.
    tree: PathBuf,
}

/// What the memory free and the machine's inactive file cache must
/// come to before a room's making begins, in bytes, as this process
/// is told it.
pub(crate) fn load_covered_here() -> Result<u64, String> {
    match std::env::var(LOAD_COVERED) {
        Ok(said) => load_covered_said(Some(&said)),
        Err(std::env::VarError::NotPresent) => load_covered_said(None),
        Err(why) => Err(format!("{LOAD_COVERED} isn't read: {why}")),
    }
}

/// What a making's load must be covered by where the machine says it
/// as `said`, a count of MiB, in bytes: none where it says nothing,
/// as on a machine with no such setting, and no figure where what it
/// says is no count, so that no making begins on a figure nobody set.
fn load_covered_said(said: Option<&str>) -> Result<u64, String> {
    let Some(said) = said else {
        return Ok(0);
    };
    said.trim()
        .parse::<u64>()
        .map(|mib| mib.saturating_mul(1 << 20))
        .map_err(|_| format!("{LOAD_COVERED} says {said:?}, no count of MiB"))
}

/// The file cache the kernel ranks inactive in the group in `folder`
/// and all inside it, in bytes, as its `memory.stat` says it on one
/// line: at the root of the tree, the whole machine's.
pub(crate) fn inactive_in(folder: &Path) -> Result<u64, String> {
    let stat = folder.join("memory.stat");
    counted(&said_by(&stat)?, "inactive_file ")
        .ok_or_else(|| format!("{} doesn't say its inactive file cache", stat.display()))
}

/// The hundredths of the idle cache a room's making is counted on to
/// free, as this process is told them.
pub(crate) fn idle_counted_here() -> Result<u64, String> {
    match std::env::var(IDLE_COUNTED) {
        Ok(said) => idle_counted_said(Some(&said)),
        Err(std::env::VarError::NotPresent) => idle_counted_said(None),
        Err(why) => Err(format!("{IDLE_COUNTED} isn't read: {why}")),
    }
}

/// The hundredths of the idle cache a room's making is counted on to
/// free where the machine says them as `said`: all of it where it
/// says nothing, as on a machine with no such setting, and no figure
/// where what it says is no count of hundredths up to the whole, so
/// that no making begins on a share nobody set.
fn idle_counted_said(said: Option<&str>) -> Result<u64, String> {
    let Some(said) = said else {
        return Ok(100);
    };
    said.trim()
        .parse::<u64>()
        .ok()
        .filter(|hundredths| *hundredths <= 100)
        .ok_or_else(|| format!("{IDLE_COUNTED} says {said:?}, no count of hundredths up to 100"))
}

/// The least memory free a room's making begins with, in bytes, as
/// this process is told it.
pub(crate) fn least_free_here() -> Result<u64, String> {
    match std::env::var(LEAST_FREE) {
        Ok(said) => least_free_said(Some(&said)),
        Err(std::env::VarError::NotPresent) => least_free_said(None),
        Err(why) => Err(format!("{LEAST_FREE} isn't read: {why}")),
    }
}

/// The least memory free a room's making begins with where the
/// machine says it as `said`, a count of MiB, in bytes: none where it
/// says nothing, as on a machine with no such setting, and no figure
/// where what it says is no count, so that no making begins on a
/// figure nobody set.
fn least_free_said(said: Option<&str>) -> Result<u64, String> {
    let Some(said) = said else {
        return Ok(0);
    };
    said.trim()
        .parse::<u64>()
        .map(|mib| mib.saturating_mul(1 << 20))
        .map_err(|_| format!("{LEAST_FREE} says {said:?}, no count of MiB"))
}

/// The most what the user touches may wait for memory across a room's
/// asks, in millionths of a second, as this process is told it.
pub(crate) fn most_waited_here() -> Result<u64, String> {
    match std::env::var(MOST_WAITED) {
        Ok(said) => most_waited_said(Some(&said)),
        Err(std::env::VarError::NotPresent) => most_waited_said(None),
        Err(why) => Err(format!("{MOST_WAITED} isn't read: {why}")),
    }
}

/// The most what the user touches may wait across a room's asks where
/// the machine says it as `said`, a count of millionths of a second:
/// none where it says nothing, as on a machine with no such setting,
/// and no figure where what it says is no count, so that no asking
/// begins held to a figure nobody set.
fn most_waited_said(said: Option<&str>) -> Result<u64, String> {
    let Some(said) = said else {
        return Ok(0);
    };
    said.trim()
        .parse::<u64>()
        .map_err(|_| format!("{MOST_WAITED} says {said:?}, no count of millionths of a second"))
}

/// How much longer what the user touches has waited for memory since
/// it was first read, each group held to its own count at the read
/// before, as the machine's floors are (room.rs): one sum of every
/// group's count falls when a group ends, as a user's do at a log-out,
/// and would hide every other group's rise for the rest of a round.
/// A group's count begins at nothing as the kernel makes the group,
/// so one that wasn't there at the read before, or whose count has
/// fallen since it, has waited its whole count since that read.
#[derive(Debug, Default)]
pub(crate) struct Touched {
    /// Each group's count as last read; none before the first read
    /// that found one.
    before: Option<BTreeMap<PathBuf, u64>>,
    /// How much the counts have risen since that first read.
    rose: u64,
}

impl Touched {
    /// Reads the counts under each of `users` and gives how much they
    /// have risen since the first read that found one, in millionths
    /// of a second; none where no group keeps one; or why one that is
    /// kept isn't read. A group first found after that read counts
    /// whole, as one does that ended and began again under the same
    /// name between two reads, its count having fallen: either was
    /// made since the read before, as a user's are at a log-in.
    pub(crate) fn read(&mut self, users: &[PathBuf]) -> Result<Option<u64>, String> {
        let now = waits_under(users)?;
        if now.is_empty() {
            return Ok(None);
        }
        if let Some(before) = &self.before {
            self.rose += now
                .iter()
                .map(|(group, count)| match before.get(group) {
                    Some(before) if before <= count => count - before,
                    Some(_) | None => *count,
                })
                .sum::<u64>();
        }
        self.before = Some(now);
        Ok(Some(self.rose))
    }
}

/// How long some task of each group the user touches has waited for
/// memory so far, in millionths of a second, under each of `users`,
/// the group of everything one user runs: the `some` line's total in
/// the `memory.pressure` of each group the asks leave alone, by the
/// group's folder. None where no such file is kept (`unkept`); or why
/// one that is kept isn't read.
pub(crate) fn waits_under(users: &[PathBuf]) -> Result<BTreeMap<PathBuf, u64>, String> {
    let mut waited = BTreeMap::new();
    for user in users {
        for touched in LEFT {
            let path = user.join(touched).join("memory.pressure");
            let said = match fs::read_to_string(&path) {
                Ok(said) => said,
                Err(why) if unkept(&why) => continue,
                Err(why) => return Err(format!("reading {}: {why}", path.display())),
            };
            let some = some_waited(&said).ok_or_else(|| {
                format!("{} doesn't say how long some of it waited", path.display())
            })?;
            waited.insert(user.join(touched), some);
        }
    }
    Ok(waited)
}

/// Whether a read of a group's count failed for `why` because no
/// count is kept there: there's no such group, the kernel counts no
/// waits, which it says as a read it doesn't support, or the group
/// ended between the file's being opened and read, which the kernel
/// says as no such device (ENODEV, 19 on Linux) and a log-out does.
fn unkept(why: &io::Error) -> bool {
    matches!(
        why.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::Unsupported
    ) || why.raw_os_error() == Some(19)
}

/// How long some task of a group has waited, in millionths of a
/// second, as its `pressure` says it: the total of its `some` line.
fn some_waited(pressure: &str) -> Option<u64> {
    pressure
        .lines()
        .find_map(|line| line.strip_prefix("some "))?
        .split_whitespace()
        .find_map(|figure| figure.strip_prefix("total="))?
        .parse()
        .ok()
}

/// The group of everything each user runs, in the tree of groups at
/// `tree`: every `user@UID.service` in a slice of `user.slice`. None
/// where no user has one, as before anyone logs in; or why the tree
/// isn't read.
pub(crate) fn users_in(tree: &Path) -> Result<Vec<PathBuf>, String> {
    let named = |path: &Path, starts: &str, ends: &str| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(starts) && name.ends_with(ends))
    };
    let listed = |folder: &Path| -> Result<Vec<PathBuf>, String> {
        let read = |why: io::Error| format!("reading {}: {why}", folder.display());
        match fs::read_dir(folder) {
            Ok(entries) => entries
                .map(|entry| entry.map(|entry| entry.path()).map_err(read))
                .collect(),
            Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(why) => Err(read(why)),
        }
    };
    let mut users = Vec::new();
    for slice in listed(&tree.join("user.slice"))? {
        if !named(&slice, "user-", ".slice") {
            continue;
        }
        for group in listed(&slice)? {
            if named(&group, "user@", ".service") {
                users.push(group);
            }
        }
    }
    users.sort();
    Ok(users)
}

/// The lists a kernel ranks a group's pages by, which decide what its
/// `memory.stat` counts as inactive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lists {
    /// The multi-gen LRU's generations: inactive is all but the newest.
    Generations,
    /// The older active and inactive lists: idle cache sits on both.
    Older,
}

/// Where the kernel says whether its multi-gen LRU is on.
const GENERATIONS: &str = "/sys/kernel/mm/lru_gen/enabled";

impl Lists {
    /// The lists this kernel ranks by: the older ones where it says its
    /// multi-gen LRU is off or has none, and the generations where it
    /// says it's on. Where what it says can't be read, the generations
    /// too, and the journal says so: theirs is the smaller count of
    /// idle cache, and an ask past what is idle goes on to what
    /// programs use.
    pub fn here() -> Self {
        match fs::read_to_string(GENERATIONS) {
            Ok(enabled) => Self::said_by(Some(&enabled)),
            Err(why) if why.kind() == io::ErrorKind::NotFound => Self::said_by(None),
            Err(why) => {
                eprintln!(
                    "call-transcripts: {GENERATIONS} isn't read ({why}), so idle cache is \
                     counted as under the generations, the smaller count"
                );
                Self::Generations
            }
        }
    }

    /// The lists a kernel ranks by whose `lru_gen/enabled` reads
    /// `enabled`, a mask in hexadecimal whose first bit is the switch;
    /// none where the kernel has no such file, having been built
    /// without the multi-gen LRU. A mask that reads as no number is
    /// taken for the generations, whose count is the smaller.
    fn said_by(enabled: Option<&str>) -> Self {
        let Some(enabled) = enabled else {
            return Self::Older;
        };
        let mask = enabled.trim().trim_start_matches("0x");
        match u32::from_str_radix(mask, 16) {
            Ok(mask) if mask & 1 == 0 => Self::Older,
            _ => Self::Generations,
        }
    }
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
        Self {
            least: least_free_here(),
            counted: idle_counted_here(),
            covered: load_covered_here(),
            most: most_waited_here(),
            ..Self::run_under(
                fs::read_to_string("/proc/self/cgroup")
                    .map_err(|why| format!("reading /proc/self/cgroup: {why}")),
            )
        }
    }

    /// The kernel as a process finds it whose `/proc/PID/cgroup` says
    /// `cgroup`, or why that wasn't read, a room's making beginning
    /// with any memory free, counted on to free all the idle cache,
    /// its load held to no cover and its asks to no wait.
    fn run_under(cgroup: Result<String, String>) -> Self {
        let found = cgroup.and_then(|cgroup| {
            users_group(&cgroup)
                .ok_or_else(|| format!("this runs under no group of a user's ({})", cgroup.trim()))
        });
        let (group, over, own) = match found {
            Ok((group, own)) => {
                let over = over(&group, Path::new(GROUPS));
                (Ok(group), over, own)
            }
            Err(why) => (Err(why), Vec::new(), None),
        };
        Self {
            group,
            over,
            own,
            proc: PathBuf::from("/proc"),
            uncounted: BTreeSet::new(),
            lists: Lists::here(),
            least: Ok(0),
            counted: Ok(100),
            covered: Ok(0),
            most: Ok(0),
            touched: Touched::default(),
            tree: PathBuf::from(GROUPS),
        }
    }

    /// The idle cache `group`, in `folder`, is asked for, or why it's
    /// asked for none.
    fn asked_of(&self, group: &str, folder: &Path) -> Result<u64, String> {
        if LEFT.contains(&group) {
            return Err("what the user touches runs there".to_owned());
        }
        if self.own.as_deref() == Some(group) {
            return Err(
                "the summarizer runs there, and its cache may be the model's own files".to_owned(),
            );
        }
        // A group that doesn't count how often a soft floor in it was
        // taken from has none of its cache asked for, since the asking
        // couldn't tell when it took from under one.
        floor_taken_from(folder)?;
        above_its_floors(folder, self.lists)
    }

    fn group(&self) -> Result<&Path, String> {
        self.group.as_deref().map_err(Clone::clone)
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

pub(crate) fn said_by(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|why| format!("reading {}: {why}", path.display()))
}

impl Memory for Kernel {
    fn free(&mut self) -> Result<u64, String> {
        free_by(&self.proc)
    }

    fn least_free(&mut self) -> Result<u64, String> {
        self.least.clone()
    }

    fn idle_counted(&mut self) -> Result<u64, String> {
        self.counted.clone()
    }

    fn load_covered(&mut self) -> Result<u64, String> {
        self.covered.clone()
    }

    fn machine_inactive(&mut self) -> Result<u64, String> {
        inactive_in(&self.tree)
    }

    fn available(&mut self) -> Result<u64, String> {
        available_by(&self.proc)
    }

    fn idle(&mut self) -> Result<Vec<(String, u64)>, String> {
        let mut idle = Vec::new();
        for (group, folder) in self.under()? {
            // A group the journal said is asked for none stays so, though
            // it says its cache at a later weighing.
            if self.uncounted.contains(&group) {
                continue;
            }
            match self.asked_of(&group, &folder) {
                Ok(bytes) => idle.push((group, bytes)),
                Err(why) => {
                    eprintln!(
                        "call-transcripts: the summarizer asks for none of {group}'s cache: {why}"
                    );
                    self.uncounted.insert(group);
                }
            }
        }
        Ok(idle)
    }

    /// The least of what the user's group and each group over it holds
    /// above its floors.
    fn spare(&mut self) -> Result<u64, String> {
        let mut spare = spare_in(self.group()?)?;
        for over in &self.over {
            spare = spare.min(spare_in(over)?);
        }
        Ok(spare)
    }

    fn taken(&mut self, group: &str) -> Option<u64> {
        // A group that doesn't say its count has none of its cache
        // asked for, which is said where that's weighed (`idle`); with
        // no count there is no rise to read.
        floor_taken_from(&self.group().ok()?.join(group)).ok()
    }

    fn ask(&mut self, group: &str, bytes: u64) -> io::Result<()> {
        asked_in(&self.group().map_err(io::Error::other)?.join(group), bytes)
    }

    fn pause(&mut self, time: Duration) {
        std::thread::sleep(time);
    }

    fn reclaimed(&mut self) -> Result<Reclaimed, String> {
        reclaimed_by(&self.proc)
    }

    fn waited(&mut self) -> Result<Option<u64>, String> {
        let group = self.group()?.to_owned();
        self.touched.read(&[group])
    }

    fn most_waited(&mut self) -> Result<u64, String> {
        self.most.clone()
    }
}

/// Asks the group in `folder` to give `bytes` of its file cache back,
/// and none of what its programs hold.
pub(crate) fn asked_in(folder: &Path, bytes: u64) -> io::Result<()> {
    // Opened as it is and never made, so a group with no such file
    // says that, not that it may not be written.
    fs::OpenOptions::new()
        .write(true)
        .open(folder.join("memory.reclaim"))?
        .write_all(format!("{bytes} swappiness=0").as_bytes())
}

/// The memory no program or cache holds, as `proc`'s meminfo says it.
pub(crate) fn free_by(proc: &Path) -> Result<u64, String> {
    said(&said_by(&proc.join("meminfo"))?, "MemFree:")
        .ok_or_else(|| "/proc/meminfo says no MemFree".to_owned())
}

/// The memory a new program could have, as `proc`'s meminfo says it:
/// none, where the kernel doesn't say it, so a load waits.
pub(crate) fn available_by(proc: &Path) -> Result<u64, String> {
    Ok(said(&said_by(&proc.join("meminfo"))?, "MemAvailable:").unwrap_or(0))
}

/// What reclaim has cost every program so far, as `proc`'s vmstat
/// counts it.
pub(crate) fn reclaimed_by(proc: &Path) -> Result<Reclaimed, String> {
    reclaimed_in(&said_by(&proc.join("vmstat"))?)
        .ok_or_else(|| "/proc/vmstat counts no stalls or pages scanned".to_owned())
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
/// without touching a floor, in bytes.
pub(crate) fn above_its_floors(folder: &Path, lists: Lists) -> Result<u64, String> {
    weighed_in(folder, lists).map(|(_, above)| above)
}

/// The idle cache of the group in `folder`, and how much of it is above
/// the floors, in bytes: all but what the floors of the groups inside
/// it keep, each worked out the same way, and no more than the group
/// holds above its own. A group's counts take in those of the groups
/// inside it and of groups since ended, which keep no floor.
fn weighed_in(folder: &Path, lists: Lists) -> Result<(u64, u64), String> {
    let spare = spare_in(folder)?;
    let idle = idle_of(folder, lists)?;
    let kept = kept_by(&inside(folder)?, lists)?;
    Ok((idle, idle.saturating_sub(kept).min(spare)))
}

/// The idle cache the group in `folder` says it holds, in bytes, floors
/// or none.
pub(crate) fn idle_of(folder: &Path, lists: Lists) -> Result<u64, String> {
    let stat = folder.join("memory.stat");
    idle_in(&said_by(&stat)?, lists)
        .ok_or_else(|| format!("{} doesn't say its idle cache", stat.display()))
}

/// The idle cache that the floors of `groups`, each listed inside
/// another, keep from an ask of that other.
pub(crate) fn kept_by(groups: &[PathBuf], lists: Lists) -> Result<u64, String> {
    let mut kept = 0_u64;
    for group in groups {
        kept = kept.saturating_add(match weighed_in(group, lists) {
            Ok((idle, above)) => idle.saturating_sub(above),
            // A group that ended since it was listed keeps none: its
            // files went with it, which is why they weren't read, and
            // its cache stays in the count of the group it was in,
            // under no floor. Only a folder the kernel says isn't there
            // is read so: one that can't be looked at may still stand.
            Err(_) if matches!(group.try_exists(), Ok(false)) => 0,
            Err(why) => return Err(why),
        });
    }
    Ok(kept)
}

/// The groups inside the group in `folder` that count their own
/// memory. One whose groups inside don't is the last to count it, and
/// is read as having none inside.
pub(crate) fn inside(folder: &Path) -> Result<Vec<PathBuf>, String> {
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
pub(crate) fn floor_taken_from(folder: &Path) -> Result<u64, String> {
    let events = folder.join("memory.events");
    counted(&said_by(&events)?, "low ")
        .ok_or_else(|| format!("{} doesn't count its floor taken from", events.display()))
}

/// The file cache a group's `memory.stat` counts that nothing maps and
/// no write holds, in bytes: its inactive cache less all that is
/// mapped, dirty or being written back, as jobs-sorter's revive.rs
/// counts it. Those may be the same pages or others, so it's a floor
/// under what is idle, never more than it. Under the older lists the
/// active cache is counted with the inactive, as the module's comment
/// says why.
fn idle_in(stat: &str, lists: Lists) -> Option<u64> {
    let active = match lists {
        Lists::Generations => 0,
        Lists::Older => counted(stat, "active_file ")?,
    };
    Some(
        counted(stat, "inactive_file ")?
            .saturating_add(active)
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
pub const GROUPS: &str = "/sys/fs/cgroup";

/// The folder of the group everything a user runs is under, from
/// `cgroup`, a process's `/proc/PID/cgroup`: its path down to
/// `user@UID.service`, with the group under that which the process
/// runs in, where it runs in one. A process outside one has none.
fn users_group(cgroup: &str) -> Option<(PathBuf, Option<String>)> {
    let path = cgroup.lines().find_map(|line| line.strip_prefix("0::/"))?;
    let mut group = PathBuf::from(GROUPS);
    let mut parts = path.split('/');
    for part in parts.by_ref() {
        group.push(part);
        if part.starts_with("user@") && part.ends_with(".service") {
            return Some((group, parts.next().map(str::to_owned)));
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
    pub const GROUP: &str = "agents.slice";

    pub struct Stood {
        pub free: u64,
        /// The least memory free a room's making begins with, none
        /// unless a case names one.
        pub least: u64,
        /// Why what the machine names for it can't be read.
        pub unread_least: Option<String>,
        /// The hundredths of the idle cache a making is counted on to
        /// free, all of it unless a case names fewer, or why what the
        /// machine names for it can't be read.
        pub counted: Result<u64, String>,
        /// What a making's load must be covered by, none unless a
        /// case names a figure, or why what the machine names for it
        /// can't be read.
        pub covered: Result<u64, String>,
        /// The file cache the whole machine ranks inactive, or why it
        /// can't be read.
        pub inactive: Result<u64, String>,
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
        /// Whether other reclaim takes from every group's soft floor at
        /// each pause.
        pub stirs: bool,
        /// What the account holds above its own floors.
        pub spare: u64,
        /// Why the account's floors can't be read.
        pub unread_spare: Option<String>,
        /// The memory available at each read of it, the last of them at
        /// every read after.
        pub available: Vec<u64>,
        /// Why the memory available can't be read, from the read after
        /// this many.
        pub unread_available: Option<(usize, String)>,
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
        /// What reclaim has cost every program so far.
        pub cost: Reclaimed,
        /// How long what the user touches has waited for memory so
        /// far, none where no group keeps the count, or why it can't
        /// be read.
        pub waited: Result<Option<u64>, String>,
        /// How much longer it waits at each pause.
        pub waits: u64,
        /// Why its wait can't be read, from the read after this many.
        pub unread_waited: Option<(usize, String)>,
        /// The one read of its wait, counted from 1, that fails.
        pub unread_once: Option<usize>,
        pub read_waited: usize,
        /// The most it may wait across a room's asks, none unless a
        /// case names one, or why what the machine names for it can't
        /// be read.
        pub most: Result<u64, String>,
        /// What was done with it in order, but for the reads of the
        /// memory free, the idle cache, the floors and that wait.
        pub did: Vec<&'static str>,
    }

    impl Stood {
        pub fn with(free: u64, idle: u64) -> Self {
            Self {
                free,
                least: 0,
                unread_least: None,
                counted: Ok(100),
                covered: Ok(0),
                inactive: Ok(0),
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
                stirs: false,
                spare: u64::MAX,
                unread_spare: None,
                available: vec![u64::MAX],
                unread_available: None,
                unread_free: None,
                unread_idle: None,
                read_free: 0,
                asked: Vec::new(),
                of: Vec::new(),
                paused: Vec::new(),
                cost: Reclaimed {
                    stalls: 0,
                    scanned: 0,
                },
                waited: Ok(Some(0)),
                waits: 0,
                unread_waited: None,
                unread_once: None,
                read_waited: 0,
                most: Ok(0),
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

        fn least_free(&mut self) -> Result<u64, String> {
            self.unread_least.clone().map_or(Ok(self.least), Err)
        }

        fn idle_counted(&mut self) -> Result<u64, String> {
            self.counted.clone()
        }

        fn load_covered(&mut self) -> Result<u64, String> {
            self.covered.clone()
        }

        fn machine_inactive(&mut self) -> Result<u64, String> {
            self.inactive.clone()
        }

        fn available(&mut self) -> Result<u64, String> {
            let read = self.did.iter().filter(|did| **did == "available").count();
            self.did.push("available");
            match &self.unread_available {
                Some((after, why)) if read >= *after => Err(why.clone()),
                _ => Ok(self.available[read.min(self.available.len() - 1)]),
            }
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

        fn spare(&mut self) -> Result<u64, String> {
            self.unread_spare.clone().map_or(Ok(self.spare), Err)
        }

        fn taken(&mut self, group: &str) -> Option<u64> {
            let rose = self
                .breaks
                .is_some_and(|(by, broken)| broken == group && self.asked.len() >= by);
            let stirred = if self.stirs { self.paused.len() } else { 0 };
            Some(7 + u64::from(rose) + stirred as u64)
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
            self.spare = self.spare.saturating_sub(given);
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
            if let Ok(Some(waited)) = &mut self.waited {
                *waited += self.waits;
            }
        }

        fn reclaimed(&mut self) -> Result<Reclaimed, String> {
            self.did.push("reclaimed");
            Ok(self.cost)
        }

        fn waited(&mut self) -> Result<Option<u64>, String> {
            self.read_waited += 1;
            if self.unread_once == Some(self.read_waited) {
                return Err("busy".to_owned());
            }
            match &self.unread_waited {
                Some((after, why)) if self.read_waited > *after => Err(why.clone()),
                _ => self.waited.clone(),
            }
        }

        fn most_waited(&mut self) -> Result<u64, String> {
            self.most.clone()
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
                waited: None,
                dearest: None,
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
        assert_eq!(
            memory.read_waited, 0,
            "what the user touches' wait was read for a room that asks for nothing"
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
                waited: Some(0),
                dearest: Some(0),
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
    fn what_is_within_reach_is_every_groups_idle_cache_held_to_the_accounts_spare() {
        let mut memory = Stood::with(3 * GIB, 6 * GIB);
        memory.others = vec![("jobs.slice", 2 * GIB)];
        assert_eq!(within_reach(&mut memory), Ok(8 * GIB));
        memory.spare = 5 * GIB;
        assert_eq!(
            within_reach(&mut memory),
            Ok(5 * GIB),
            "cache the account's own floors keep was counted as a room's to ask for"
        );
        memory.unread_idle = Some("no group".to_owned());
        assert_eq!(
            within_reach(&mut memory),
            Err("its groups' idle cache not to be read: no group".to_owned())
        );
        assert!(memory.asked.is_empty(), "weighing a room asked for cache");
    }

    #[test]
    fn idle_cache_that_cant_cover_the_room_is_given_all_the_same() {
        let mut memory = Stood::with(3 * GIB, 6 * GIB);
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.asks, made.given, made.after, made.short.as_deref()),
            (
                6,
                6 * GIB,
                9 * GIB,
                Some("no group being left to ask for idle cache")
            ),
            "a room's making, once begun, gives what's idle as far as it goes, and leaves \
             whether a model loads into the rest to its caller"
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
        assert_eq!(made.out, ["agents.slice gave less than it was asked for"]);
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
        memory.others = vec![("jobs.slice", 3 * GIB)];
        memory.breaks = Some((2, GROUP));
        let short = made(16 * GIB, &mut memory);
        assert_eq!(
            memory.of,
            [GROUP, GROUP, "jobs.slice", "jobs.slice", "jobs.slice"],
            "a group went on being asked after a floor in it was taken from, or the group \
             with less was asked before the one with more, or not at all"
        );
        assert_eq!(
            short.out,
            ["agents.slice's floor was taken from across an ask of it"]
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
        let reached = made(16 * GIB, &mut memory);
        assert_eq!(
            (reached.after, reached.short, reached.out.len()),
            (16 * GIB, None, 1),
            "a room the last ask made hid the floor that ask took from"
        );
        let mut memory = Stood::with(13 * GIB, 5 * GIB);
        memory.gives = GIB / 2;
        memory.breaks = Some((1, GROUP));
        assert_eq!(
            made(16 * GIB, &mut memory).out,
            ["agents.slice's floor was taken from across an ask of it"],
            "an ask met in part that took from a floor is said twice, or as only the lesser"
        );
    }

    #[test]
    fn the_group_with_the_most_is_asked_first_and_one_with_under_the_least_not_at_all() {
        let idle = |shared: u64| {
            vec![
                (GROUP.to_owned(), 5 * GIB),
                ("jobs.slice".to_owned(), 4 * GIB),
                ("shared.slice".to_owned(), shared),
            ]
        };
        let out = |groups: &[&str]| -> BTreeSet<String> {
            groups.iter().map(|group| (*group).to_owned()).collect()
        };
        let next = |shared: u64, groups: &[&str]| next(&idle(shared), &out(groups));
        assert_eq!(
            next(3 * GIB, &[]),
            Some((GROUP.to_owned(), 5 * GIB)),
            "a group with less went before the one with the most"
        );
        assert_eq!(
            next(3 * GIB, &[GROUP]),
            Some(("jobs.slice".to_owned(), 4 * GIB)),
            "a group out of the asking was asked"
        );
        assert_eq!(
            next(LEAST, &[GROUP, "jobs.slice"]),
            Some(("shared.slice".to_owned(), LEAST))
        );
        assert_eq!(
            next(LEAST - 1, &[GROUP, "jobs.slice"]),
            None,
            "under the least worth an ask was asked for"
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
                gave: 1,
                idle: Some(40 * GIB),
                before: 14 * GIB,
                after: 14 * GIB,
                waited: Some(0),
                dearest: Some(0),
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
            ["agents.slice's cache wasn't to be asked for (permission denied)"]
        );
        assert_eq!(memory.asked.len(), 1, "asked again after a refusal");
        assert!(memory.paused.is_empty(), "paused after a refusal");
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.others = vec![("jobs.slice", 20 * GIB)];
        memory.shut = Some("jobs.slice");
        memory.spare = 3 * GIB;
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            memory.of,
            ["jobs.slice", GROUP, GROUP],
            "one group's refusal ended the asking of them all, or the group that refused \
             kept what the account holds above its floors from the others"
        );
        assert_eq!(
            (made.asks, made.gave, made.short, made.out.len()),
            (2, 1, None, 1)
        );
        assert_eq!(memory.paused.len(), 2, "paused after a refusal");
    }

    #[test]
    fn no_ask_is_for_more_than_the_account_holds_above_its_own_floors() {
        let mut memory = Stood::with(10 * GIB, 9 * GIB);
        memory.spare = 2 * GIB + GIB / 2;
        let held = made(16 * GIB, &mut memory);
        assert_eq!(
            memory.asked,
            [GIB, GIB, GIB / 2],
            "cache the account's own floors keep from the load's reclaim was asked for"
        );
        assert_eq!(
            (held.idle, held.after, held.short.as_deref()),
            (Some(2 * GIB + GIB / 2), 12 * GIB + GIB / 2, Some(HELD)),
            "the figure the first ask was weighed by is more than could be asked for, or \
             the room's line doesn't say it was the account's floors that ended the asking"
        );
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.spare = LEAST;
        made(16 * GIB, &mut memory);
        assert_eq!(
            memory.asked,
            [LEAST],
            "the least worth an ask, held by the account above its floors, wasn't asked for"
        );
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.unread_spare = Some("reading memory.low: gone".to_owned());
        let unread = made(16 * GIB, &mut memory);
        assert_eq!(
            (unread.asks, unread.idle, unread.short.as_deref()),
            (
                0,
                None,
                Some("its account's floors not to be read: reading memory.low: gone")
            )
        );
        assert!(
            memory.asked.is_empty(),
            "cache was asked for with the account's floors unknown"
        );
    }

    #[test]
    fn a_floor_other_reclaim_takes_from_between_asks_takes_no_group_out() {
        let mut memory = Stood::with(12 * GIB, 9 * GIB);
        memory.stirs = true;
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.asks, made.short, made.out),
            (4, None, Vec::new()),
            "a count that rose while the kernel was left be was laid on an ask"
        );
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
                waited: Some(0),
                dearest: None,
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
                waited: Some(0),
                dearest: Some(0),
                short: Some("the memory free not to be read: reading /proc/meminfo: gone".into()),
                out: Vec::new()
            },
            "the cache asked for and given isn't said, or the asking went on blind"
        );
    }

    #[test]
    fn asks_that_cost_what_the_user_touches_a_wait_past_the_most_end_there_and_say_it() {
        let mut memory = Stood::with(11 * GIB, 9 * GIB);
        memory.most = Ok(2000);
        memory.waits = 900;
        assert_eq!(
            made(16 * GIB, &mut memory),
            Made {
                asks: 3,
                given: 3 * GIB,
                gave: 1,
                idle: Some(9 * GIB),
                before: 11 * GIB,
                after: 14 * GIB,
                waited: Some(2700),
                dearest: Some(900),
                short: Some(
                    "its asks ended for costing what the user touches more than the 2000 \
                     millionths of a second they may"
                        .to_owned()
                ),
                out: Vec::new()
            },
            "the asking went on past the wait it may cost, or ended before that wait was \
             past it, or didn't say the wait, the most one ask cost or why it ended"
        );
        // The wait under way as the asks begin is nobody's cost here.
        let mut waiting = Stood::with(15 * GIB, 9 * GIB);
        waiting.most = Ok(2000);
        waiting.waited = Ok(Some(1_000_000));
        let made = made(16 * GIB, &mut waiting);
        assert_eq!(
            (made.asks, made.waited, made.short),
            (1, Some(0), None),
            "a wait from before the asks was counted as theirs"
        );
    }

    #[test]
    fn a_wait_within_the_most_or_on_a_machine_that_names_none_ends_no_asking_and_is_said() {
        let mut within = Stood::with(11 * GIB, 9 * GIB);
        within.most = Ok(2000);
        within.waits = 500;
        let made_within = made(16 * GIB, &mut within);
        assert_eq!(
            (made_within.asks, made_within.waited, made_within.short),
            (5, Some(2500), None),
            "a wait of the most and no more ended the asking, or wasn't said whole"
        );
        let mut unheld = Stood::with(11 * GIB, 9 * GIB);
        unheld.waits = 50_000;
        let made_unheld = made(16 * GIB, &mut unheld);
        assert_eq!(
            (made_unheld.asks, made_unheld.waited, made_unheld.short),
            (5, Some(250_000), None),
            "a machine that names no most had its asking ended for a wait, or the wait \
             went unsaid"
        );
        assert_eq!(
            made_unheld.dearest,
            Some(50_000),
            "a machine that names no most read no wait between its asks, so what they \
             all cost was said as one ask's"
        );
        // A read between two asks that fails there ends nothing, and
        // the next read's rise is across two asks: no one ask's cost
        // is said.
        let mut skipped = Stood::with(13 * GIB, 9 * GIB);
        skipped.waits = 700;
        skipped.unread_once = Some(2);
        let made_skipped = made(16 * GIB, &mut skipped);
        assert_eq!(
            (made_skipped.asks, made_skipped.waited, made_skipped.dearest),
            (3, Some(2100), None),
            "a read that failed between two asks ended them, or two asks' cost was said \
             as one's"
        );
    }

    #[test]
    fn a_most_or_a_wait_that_cant_be_read_asks_for_nothing_where_the_asks_are_held_to_one() {
        let unset = "SUMMARIZER_MOST_WAITED says \"2 ms\", no count of millionths of a second";
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.most = Err(unset.to_owned());
        let made_unset = made(16 * GIB, &mut memory);
        assert_eq!(
            (made_unset.asks, made_unset.short, memory.asked.len()),
            (0, Some(unset.to_owned()), 0),
            "cache was asked for held to a most nobody set"
        );
        let unread = "what the user touches' wait for memory not to be read: gone";
        let mut blind = Stood::with(14 * GIB, 9 * GIB);
        blind.most = Ok(2000);
        blind.waited = Err("gone".to_owned());
        let made_blind = made(16 * GIB, &mut blind);
        assert_eq!(
            (made_blind.asks, made_blind.short, blind.asked.len()),
            (0, Some(unread.to_owned()), 0),
            "cache was asked for with no way to tell what it cost what the user touches"
        );
        // Read as the asks began and not before the second, the first
        // being made unread: the asking ends there, with the rise last
        // read.
        let mut lost = Stood::with(14 * GIB, 9 * GIB);
        lost.most = Ok(2000);
        lost.waits = 700;
        lost.unread_waited = Some((1, "gone".to_owned()));
        let made_lost = made(16 * GIB, &mut lost);
        assert_eq!(
            (made_lost.asks, made_lost.waited, made_lost.short),
            (1, None, Some(unread.to_owned())),
            "the asking went on once its cost could no longer be read, made no first \
             ask for a read it had only just made, or said a wait read before its ask"
        );
        // A machine that names no most reads between its asks too, for
        // what each cost, and no read that fails ends them: a wait not
        // read once they're over is said as none, and never as the
        // nothing it had risen before any ask.
        let mut unsaid = Stood::with(14 * GIB, 9 * GIB);
        unsaid.waits = 700;
        unsaid.unread_waited = Some((1, "gone".to_owned()));
        let made_unsaid = made(16 * GIB, &mut unsaid);
        assert_eq!(
            (made_unsaid.asks, made_unsaid.waited, made_unsaid.short),
            (2, None, None),
            "a wait that couldn't be read once the asks were over was said, or ended them"
        );
        // A machine that names no most asks all the same, saying no
        // wait it couldn't read.
        let mut unheld = Stood::with(14 * GIB, 9 * GIB);
        unheld.waited = Err("gone".to_owned());
        let made_unheld = made(16 * GIB, &mut unheld);
        assert_eq!(
            (made_unheld.asks, made_unheld.waited, made_unheld.short),
            (2, None, None),
            "a wait that can't be read held back asks no most holds"
        );
    }

    #[test]
    fn where_no_group_keeps_the_count_of_its_wait_the_asks_are_held_to_none() {
        let mut memory = Stood::with(14 * GIB, 9 * GIB);
        memory.most = Ok(2000);
        memory.waited = Ok(None);
        let made = made(16 * GIB, &mut memory);
        assert_eq!(
            (made.asks, made.waited, made.short),
            (2, None, None),
            "a kernel that counts no waits had no room made on it, or said a wait"
        );
    }

    #[test]
    fn the_most_what_the_user_touches_may_wait_is_the_machines_count_or_none() {
        assert_eq!(
            most_waited_said(None),
            Ok(0),
            "a machine that names none held its asks to a wait"
        );
        assert_eq!(most_waited_said(Some("2000")), Ok(2000));
        assert_eq!(most_waited_said(Some(" 0\n")), Ok(0));
        assert_eq!(
            most_waited_said(Some("2 ms")),
            Err(
                "SUMMARIZER_MOST_WAITED says \"2 ms\", no count of millionths of a second"
                    .to_owned()
            ),
            "a figure that reads as no count was taken for one, or for none"
        );
        let mut kernel = kernel_in(tempfile::tempdir().unwrap().path());
        kernel.most = most_waited_said(Some("2000"));
        assert_eq!(kernel.most_waited(), Ok(2000));
    }

    /// Says in `folder` that some task of its group has waited `some`
    /// millionths of a second for memory, and all of them less.
    fn waited_at(folder: &Path, some: u64) {
        fs::create_dir_all(folder).unwrap();
        fs::write(
            folder.join("memory.pressure"),
            format!(
                "some avg10=0.12 avg60=0.03 avg300=0.00 total={some}\n\
                 full avg10=0.00 avg60=0.00 avg300=0.00 total=7\n"
            ),
        )
        .unwrap();
    }

    #[test]
    fn what_the_user_touches_has_waited_is_the_some_total_of_the_groups_the_asks_leave() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        let group = dir.path().join("group");
        assert_eq!(
            kernel.waited(),
            Ok(None),
            "a user with neither group, or a kernel that counts no waits, said a wait"
        );
        // A kernel that keeps the file and counts no waits answers a
        // read of it with EOPNOTSUPP, 95 on Linux, which is passed by
        // as the missing file is only while it's read as unsupported.
        assert_eq!(
            io::Error::from_raw_os_error(95).kind(),
            io::ErrorKind::Unsupported,
            "a read the kernel doesn't support is no longer told apart from one that failed"
        );
        // A group that ends between its file's being opened and read
        // answers ENODEV, 19, and keeps no count either; a read that
        // is refused (EACCES, 13) is of a count that is kept.
        assert_eq!(
            [19, 95, 2, 13].map(|errno| unkept(&io::Error::from_raw_os_error(errno))),
            [true, true, true, false],
            "a group gone as it was read, or a read refused, was taken for the other"
        );
        waited_at(&group.join("app.slice"), 1200);
        // The work in the background waits too, and isn't what the
        // user touches.
        waited_at(&group.join("agents.slice"), 99_999);
        let users = [group.clone()];
        assert_eq!(
            waits_under(&users),
            Ok(BTreeMap::from([(group.join("app.slice"), 1200)])),
            "the wait of the programs the user opened wasn't read, or another group's \
             or the line for all its tasks was"
        );
        waited_at(&group.join("session.slice"), 300);
        assert_eq!(
            waits_under(&users).map(|waits| waits.into_values().collect::<Vec<_>>()),
            Ok(vec![1200, 300]),
            "the desktop's own wait wasn't read beside the programs'"
        );
        // The kernel's own answer is how much longer since its first
        // read that found a count, which the desktop's came after.
        assert_eq!(kernel.waited(), Ok(Some(0)));
        waited_at(&group.join("app.slice"), 1900);
        waited_at(&group.join("session.slice"), 350);
        assert_eq!(
            kernel.waited(),
            Ok(Some(750)),
            "the rise of both groups since the first read wasn't what the kernel gave"
        );
        let unsaid = group.join("session.slice").join("memory.pressure");
        fs::write(&unsaid, "full avg10=0.00 avg60=0.00 avg300=0.00 total=7\n").unwrap();
        assert_eq!(
            kernel.waited(),
            Err(format!(
                "{} doesn't say how long some of it waited",
                unsaid.display()
            )),
            "a count that says no such line was read as no wait"
        );
    }

    #[test]
    fn a_group_that_ends_or_begins_between_two_reads_hides_no_other_groups_rise() {
        let dir = tempfile::tempdir().unwrap();
        let (first, second) = (dir.path().join("first"), dir.path().join("second"));
        let users = [first.clone(), second.clone()];
        let mut touched = Touched::default();
        assert_eq!(
            touched.read(&users),
            Ok(None),
            "users with no group that keeps a count said a wait"
        );
        waited_at(&first.join("app.slice"), 40_000);
        waited_at(&second.join("app.slice"), 1000);
        assert_eq!(touched.read(&users), Ok(Some(0)));
        // The first user logs out, their count going with their group,
        // while the second's programs wait on.
        fs::remove_dir_all(&first).unwrap();
        waited_at(&second.join("app.slice"), 1600);
        assert_eq!(
            touched.read(&users),
            Ok(Some(600)),
            "a group that ended took its count out of the sum and hid another's rise"
        );
        // And logs in again: the kernel made their new group since the
        // read before, so all it has waited was waited since then.
        waited_at(&first.join("app.slice"), 50);
        assert_eq!(
            touched.read(&users),
            Ok(Some(650)),
            "what a group made between two reads had waited since was left out"
        );
        waited_at(&first.join("app.slice"), 250);
        assert_eq!(touched.read(&users), Ok(Some(850)));
        // A group that ends and begins again between two reads says a
        // count that has fallen, all of it waited since it began.
        waited_at(&first.join("app.slice"), 100);
        waited_at(&second.join("app.slice"), 2500);
        assert_eq!(
            touched.read(&users),
            Ok(Some(1850)),
            "a count that fell was taken from the one before it, or for no wait"
        );
    }

    #[test]
    fn the_group_of_all_each_user_runs_is_found_under_the_trees_user_slice() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            users_in(dir.path()),
            Ok(Vec::new()),
            "a tree nobody has logged in under wasn't read as holding no user's group"
        );
        let slice = dir.path().join("user.slice");
        let first = slice.join("user-1000.slice").join("user@1000.service");
        let second = slice.join("user-1001.slice").join("user@1001.service");
        for folder in [
            &first,
            &second,
            &slice.join("user-1000.slice").join("session-3.scope"),
            &slice.join("other.slice").join("user@7.service"),
            &dir.path().join("system.slice").join("user@8.service"),
        ] {
            fs::create_dir_all(folder).unwrap();
        }
        assert_eq!(
            users_in(dir.path()),
            Ok(vec![first, second]),
            "each user's own group and no other isn't what was found"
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
            own: None,
            proc: dir.to_owned(),
            uncounted: BTreeSet::new(),
            lists: Lists::Generations,
            least: Ok(0),
            counted: Ok(100),
            covered: Ok(0),
            most: Ok(0),
            touched: Touched::default(),
            tree: dir.to_owned(),
        }
    }

    /// Says in `folder` that `idle` bytes of its group's cache are
    /// idle.
    fn idle_at(folder: &Path, idle: u64) {
        let stat = format!("inactive_file {idle}\nfile_mapped 0\nfile_dirty 0\nfile_writeback 0\n");
        fs::write(folder.join("memory.stat"), stat).unwrap();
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
    fn the_least_free_a_making_begins_with_is_the_machines_count_of_mib_or_none() {
        assert_eq!(
            least_free_said(None),
            Ok(0),
            "a machine that names none held a making back"
        );
        assert_eq!(least_free_said(Some("1340")), Ok(1340 * MIB));
        assert_eq!(least_free_said(Some(" 0\n")), Ok(0));
        assert_eq!(
            least_free_said(Some("1.3G")),
            Err("SUMMARIZER_LEAST_FREE says \"1.3G\", no count of MiB".to_owned()),
            "a figure that reads as no count was taken for one, or for none"
        );
        assert_eq!(
            least_free_said(Some(&u64::MAX.to_string())),
            Ok(u64::MAX),
            "a count past what bytes can say wrapped to a small one"
        );
        let mut kernel = kernel_in(tempfile::tempdir().unwrap().path());
        kernel.least = least_free_said(Some("1340"));
        assert_eq!(kernel.least_free(), Ok(1340 * MIB));
    }

    #[test]
    fn the_idle_cache_counted_on_is_the_machines_hundredths_or_all_of_it() {
        assert_eq!(
            idle_counted_said(None),
            Ok(100),
            "a machine that names no share counted on less than all the idle cache"
        );
        assert_eq!(idle_counted_said(Some("80")), Ok(80));
        assert_eq!(idle_counted_said(Some(" 0\n")), Ok(0));
        assert_eq!(idle_counted_said(Some("100")), Ok(100));
        for said in ["101", "0.8", "four fifths", "-1"] {
            assert_eq!(
                idle_counted_said(Some(said)),
                Err(format!(
                    "SUMMARIZER_IDLE_COUNTED says {said:?}, no count of hundredths up to 100"
                )),
                "a share that reads as no hundredths of the whole was taken for one"
            );
        }
        let mut kernel = kernel_in(tempfile::tempdir().unwrap().path());
        assert_eq!(kernel.idle_counted(), Ok(100));
        kernel.counted = idle_counted_said(Some("80"));
        assert_eq!(kernel.idle_counted(), Ok(80));
    }

    #[test]
    fn what_a_load_must_be_covered_by_is_the_machines_count_of_mib_or_none() {
        assert_eq!(
            load_covered_said(None),
            Ok(0),
            "a machine that names none held a making back"
        );
        assert_eq!(load_covered_said(Some("8282")), Ok(8282 * MIB));
        assert_eq!(load_covered_said(Some(" 0\n")), Ok(0));
        assert_eq!(
            load_covered_said(Some("8G")),
            Err("SUMMARIZER_LOAD_COVERED says \"8G\", no count of MiB".to_owned()),
            "a figure that reads as no count was taken for one, or for none"
        );
        assert_eq!(
            load_covered_said(Some(&u64::MAX.to_string())),
            Ok(u64::MAX),
            "a count past what bytes can say wrapped to a small one"
        );
        let mut kernel = kernel_in(tempfile::tempdir().unwrap().path());
        assert_eq!(kernel.load_covered(), Ok(0));
        kernel.covered = load_covered_said(Some("8282"));
        assert_eq!(kernel.load_covered(), Ok(8282 * MIB));
    }

    #[test]
    fn the_machines_inactive_file_cache_is_one_line_of_the_trees_root() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        // The user's own group says another figure, which isn't read.
        idle_at(&dir.path().join("group"), 7);
        fs::write(
            dir.path().join("memory.stat"),
            "anon 5\nfile 900\ninactive_anon 3\nactive_file 600\ninactive_file 300\n\
             file_mapped 250\n",
        )
        .unwrap();
        assert_eq!(
            kernel.machine_inactive(),
            Ok(300),
            "the root's inactive file cache was read from another line or group, or \
             less what is mapped, which isn't the figure the cover was read on"
        );
        fs::write(dir.path().join("memory.stat"), "file 900\n").unwrap();
        assert_eq!(
            kernel.machine_inactive(),
            Err(format!(
                "{} doesn't say its inactive file cache",
                dir.path().join("memory.stat").display()
            ))
        );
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
        group_in(dir.path(), "shared.slice", "20000\n", "13000\n", "16000\n");
        // 2500 above its hard floor, the greater here.
        group_in(dir.path(), "machine.slice", "20000\n", "17500\n", "0\n");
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
                ("background.slice", 9000),
                ("held.service", 0),
                ("init.scope", 9000),
                ("kept.service", 0),
                ("machine.slice", 2500),
                ("shared.slice", 4000),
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
        let statless = group_in(dir.path(), "shared.slice", "50000\n", "0\n", "0\n");
        fs::write(statless.join("memory.stat"), "file 12\ninactive_file 4\n").unwrap();
        // One whose floor's taking can't be told is asked for none.
        let untold = group_in(dir.path(), "probe.slice", "50000\n", "0\n", "0\n");
        fs::write(untold.join("memory.events"), "high 0\nmax 0\n").unwrap();
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[("background.slice", 9000)])),
            "cache a group didn't say is above its floors was counted idle"
        );
        assert_eq!(
            kernel.uncounted.iter().collect::<Vec<_>>(),
            ["jobs.slice", "odd.slice", "probe.slice", "shared.slice"]
        );
        fs::write(floorless.join("memory.low"), "0\n").unwrap();
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[("background.slice", 9000)])),
            "a group the journal said is asked for none was asked once it said its floor"
        );
        assert_eq!(
            above_its_floors(
                &dir.path().join("group").join("odd.slice"),
                Lists::Generations
            ),
            Err(format!(
                "{}/group/odd.slice/memory.current says many, no count of bytes",
                dir.path().display()
            ))
        );
    }

    #[test]
    fn what_the_user_touches_and_the_summarizers_own_group_are_asked_for_none() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        kernel.own = Some("background.slice".to_owned());
        for group in [
            "app.slice",
            "background.slice",
            "jobs.slice",
            "session.slice",
        ] {
            group_in(dir.path(), group, "50000\n", "0\n", "0\n");
        }
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[("jobs.slice", 9000)])),
            "the desktop's cache, of which the load alone takes only a share, or the cache \
             of the summarizer's own group, which may be the model it's about to read, is \
             asked for"
        );
        assert_eq!(
            kernel.uncounted.iter().collect::<Vec<_>>(),
            ["app.slice", "background.slice", "session.slice"]
        );
    }

    #[test]
    fn a_groups_idle_cache_is_its_own_count_less_what_floors_inside_it_keep() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        // A group's count takes in those of the groups inside it, and
        // here 5000 more that units since ended left, under no floor.
        let agents = group_in(dir.path(), "agents.slice", "60000\n", "0\n", "6000\n");
        idle_at(&agents, 2000 + 9000 + 9000 + 7000 + 5000);
        // Under its hard floor: its 2000 idle can't be had.
        let node = group_at(&agents.join("node.service"), "2400\n", "2500\n", "0\n");
        idle_at(&node, 2000);
        // 3000 above its soft floor, so 6000 of its 9000 are kept.
        group_at(&agents.join("a.scope"), "9500\n", "0\n", "6500\n");
        // No floor: all 9000 idle, and a folder inside that counts no
        // memory leaves it the last that does.
        let last = group_at(&agents.join("b.scope"), "9500\n", "0\n", "0\n");
        fs::create_dir(last.join("threads")).unwrap();
        // A floor two groups down keeps 3000 of this one's 7000.
        let unit = group_at(&agents.join("c.service"), "12000\n", "0\n", "0\n");
        idle_at(&unit, 7000);
        let inner = group_at(&unit.join("inner.scope"), "4000\n", "4000\n", "0\n");
        idle_at(&inner, 3000);
        idle_at(
            &group_at(&unit.join("other.scope"), "5000\n", "0\n", "0\n"),
            4000,
        );
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[("agents.slice", 3000 + 9000 + 4000 + 5000)])),
            "cache under a floor inside the group, at any depth, was counted as the \
             group's to give, or cache that units since ended left was left out"
        );
        fs::write(agents.join("memory.low"), "50000\n").unwrap();
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[("agents.slice", 10000)])),
            "more was counted than the group holds above its own floor"
        );
        // A unit listed inside it and gone before it's read keeps none,
        // and the floors of those beside it are kept all the same.
        let ended = unit.join("ended.scope");
        assert_eq!(
            kept_by(&[ended.clone(), inner.clone(), ended], Lists::Generations),
            Ok(3000),
            "a unit that ended as its group was weighed kept the whole group from the \
             asking, or hid what the floors beside it keep"
        );
        // One that can't be looked at isn't known to be gone.
        let hidden = unit.join("memory.stat").join("hidden.scope");
        let why = kept_by(std::slice::from_ref(&hidden), Lists::Generations)
            .expect_err("a group that can't be looked at was read as one that ended");
        assert!(
            why.starts_with(&format!("reading {}/", hidden.display())),
            "said otherwise: {why}"
        );
        // A floor inside it that can't be read may keep anything.
        fs::remove_file(inner.join("memory.min")).unwrap();
        let why = kept_by(std::slice::from_ref(&inner), Lists::Generations)
            .expect_err("a floor that can't be read was read as none");
        assert!(
            why.starts_with(&format!("reading {}/memory.min: ", inner.display())),
            "said otherwise: {why}"
        );
        assert_eq!(kernel.idle(), Ok(Vec::new()));
        assert_eq!(
            kernel.uncounted.iter().collect::<Vec<_>>(),
            ["agents.slice"]
        );
    }

    #[test]
    fn the_account_holds_above_its_floors_the_least_any_of_its_groups_does() {
        let dir = tempfile::tempdir().unwrap();
        let mut kernel = kernel_in(dir.path());
        assert_eq!(kernel.spare(), Ok(100_000));
        floors_in(&dir.path().join("group"), "30000\n", "0\n", "18000\n");
        assert_eq!(
            kernel.spare(),
            Ok(12000),
            "the soft floor of the user's own group, which no ask inside it sees, isn't \
             weighed"
        );
        let over = dir.path().join("over");
        fs::create_dir(&over).unwrap();
        floors_in(&over, "30000\n", "25000\n", "0\n");
        kernel.over = vec![over.clone()];
        assert_eq!(
            kernel.spare(),
            Ok(5000),
            "a group over the user's with less above its floors didn't hold the asking to that"
        );
        floors_in(&over, "30000\n", "0\n", "max\n");
        assert_eq!(kernel.spare(), Ok(0), "a floor of all it holds left some");
        fs::remove_file(over.join("memory.low")).unwrap();
        let why = kernel
            .spare()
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
    fn a_kernel_is_found_by_the_groups_a_process_says_it_runs_in() {
        let root = Path::new(GROUPS);
        let kernel = Kernel::run_under(Ok(
            "0::/user.slice/user-1000.slice/user@1000.service/background.slice/\
             call-transcripts.service\n"
                .to_owned(),
        ));
        assert_eq!(
            kernel.group,
            Ok(root.join("user.slice/user-1000.slice/user@1000.service"))
        );
        assert_eq!(
            kernel.over,
            [
                root.join("user.slice/user-1000.slice"),
                root.join("user.slice")
            ],
            "the groups over the user's, which keep the account's floors, aren't read"
        );
        assert_eq!(kernel.own.as_deref(), Some("background.slice"));
        assert_eq!(kernel.proc, Path::new("/proc"));
        let outside = Kernel::run_under(Ok("0::/system.slice/sshd.service\n".to_owned()));
        assert_eq!(
            outside.group,
            Err("this runs under no group of a user's (0::/system.slice/sshd.service)".to_owned())
        );
        assert!(
            outside.over.is_empty() && outside.own.is_none(),
            "groups were found for a process under no user's"
        );
        let unread = Kernel::run_under(Err("reading /proc/self/cgroup: gone".to_owned()));
        assert_eq!(
            unread.group,
            Err("reading /proc/self/cgroup: gone".to_owned())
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
            own: None,
            proc: PathBuf::from("/proc"),
            uncounted: BTreeSet::new(),
            lists: Lists::Generations,
            least: Ok(0),
            counted: Ok(100),
            covered: Ok(0),
            most: Ok(0),
            touched: Touched::default(),
            tree: PathBuf::from(GROUPS),
        };
        assert_eq!(
            kernel.idle(),
            Err("this runs under no group of a user's".to_owned())
        );
        assert_eq!(
            kernel.spare(),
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
        let why = kernel
            .spare()
            .expect_err("no floor of the group's was read");
        assert!(
            why.starts_with(&format!(
                "reading {}/group/memory.min: ",
                dir.path().display()
            )),
            "said otherwise: {why}"
        );
        fs::remove_dir_all(dir.path().join("group")).unwrap();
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
    fn a_groups_idle_cache_is_its_inactive_less_the_mapped_and_the_being_written() {
        let stat = "anon 100\nfile 12035629056\nfile_mapped 1810448384\nfile_dirty 1048576\n\
                    file_writeback 2097152\nshmem 108380160\ninactive_anon 5\n\
                    inactive_file 9771675648\nactive_file 2155573248\n";
        assert_eq!(
            idle_in(stat, Lists::Generations),
            Some(9_771_675_648 - 1_810_448_384 - 1_048_576 - 2_097_152)
        );
        assert_eq!(
            idle_in(
                "inactive_file 5\nfile_mapped 9\nfile_dirty 0\nfile_writeback 0\n",
                Lists::Generations
            ),
            Some(0),
            "more mapped than inactive is none idle, not a count below nothing"
        );
        assert_eq!(
            idle_in("file 12\ninactive_file 4\n", Lists::Generations),
            None
        );
    }

    #[test]
    fn under_the_older_lists_a_groups_active_cache_is_counted_idle_with_its_inactive() {
        // jobs.slice at home on 15 December 2026, in MiB as bytes here:
        // the generations' count would say 2920 where 6423 is unmapped.
        let stat = "file 6750\nfile_mapped 327\nfile_dirty 0\nfile_writeback 0\n\
                    inactive_file 3247\nactive_file 3503\n";
        assert_eq!(idle_in(stat, Lists::Generations), Some(2920));
        assert_eq!(idle_in(stat, Lists::Older), Some(6423));
        assert_eq!(
            idle_in(
                "inactive_file 4\nfile_mapped 0\nfile_dirty 0\nfile_writeback 0\n",
                Lists::Older
            ),
            None,
            "a group that doesn't say its active cache was counted by its inactive alone"
        );
        assert_eq!(
            idle_in(
                "inactive_file 5\nactive_file 3\nfile_mapped 9\nfile_dirty 0\nfile_writeback 0\n",
                Lists::Older
            ),
            Some(0),
            "more mapped than both lists hold is none idle, not a count below nothing"
        );
    }

    #[test]
    fn the_kernel_ranks_by_generations_only_where_it_says_they_are_on() {
        assert_eq!(Lists::said_by(Some("0x0007\n")), Lists::Generations);
        assert_eq!(Lists::said_by(Some("0x0001\n")), Lists::Generations);
        // The memory module's setting, as the kernel reads it back.
        assert_eq!(Lists::said_by(Some("0x0000\n")), Lists::Older);
        // The first bit is the switch: the others only say how it ages.
        assert_eq!(Lists::said_by(Some("0x0006\n")), Lists::Older);
        // What reads as no mask is counted the smaller way.
        assert_eq!(Lists::said_by(Some("")), Lists::Generations);
        assert_eq!(Lists::said_by(Some("yes")), Lists::Generations);
        // A kernel built without the multi-gen LRU has no such file.
        assert_eq!(Lists::said_by(None), Lists::Older);
    }

    #[test]
    fn the_accounts_asks_weigh_a_group_by_the_lists_its_kernel_ranks_by() {
        let dir = tempfile::tempdir().unwrap();
        let group = group_in(dir.path(), "jobs.slice", "100000", "0", "0");
        fs::write(
            group.join("memory.stat"),
            "inactive_file 3000\nactive_file 4000\nfile_mapped 500\nfile_dirty 0\n\
             file_writeback 0\n",
        )
        .unwrap();
        let mut kernel = kernel_in(dir.path());
        assert_eq!(kernel.idle(), Ok(figures(&[("jobs.slice", 2500)])));
        kernel.lists = Lists::Older;
        assert_eq!(
            kernel.idle(),
            Ok(figures(&[("jobs.slice", 6500)])),
            "under the older lists a group's active cache wasn't weighed as idle"
        );
    }

    #[test]
    fn the_users_group_is_the_one_all_they_run_is_under() {
        let cgroup = "0::/user.slice/user-1000.slice/user@1000.service/background.slice/\
                      call-transcripts.service\n";
        assert_eq!(
            users_group(cgroup),
            Some((
                PathBuf::from("/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"),
                Some("background.slice".to_owned())
            ))
        );
        assert_eq!(
            users_group("0::/user.slice/user-1000.slice/user@1000.service\n"),
            Some((
                PathBuf::from("/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"),
                None
            )),
            "the user's own manager, which runs in no group under its own, has no group"
        );
        assert_eq!(users_group("0::/system.slice/sshd.service\n"), None);
        assert_eq!(
            users_group("0::/user.slice/user-1000.slice/session-2.scope\n"),
            None
        );
    }
}
