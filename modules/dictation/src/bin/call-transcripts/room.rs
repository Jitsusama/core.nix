//! Makes the summarizer's room out of the whole machine's idle cache,
//! as root, for the account's summarizer, which can't.
//!
//! The account's own asks reach only the groups under its manager
//! (freed.rs). On 15 December 2026, with the laptop as full as a
//! working day keeps it, the two groups they may ask held 8157 MiB of
//! file cache that nothing mapped, and with the summarizer's own group
//! 12893, where the model takes 14626: no asking inside the account
//! made its room, and the memory free had reached the model's size in
//! one hour of the 72 before. Another 7781 MiB of file cache sat at the
//! top of the tree, in the system's groups and in none, where only
//! root may ask. So a summary waited for a room nothing could make.
//!
//! Here root asks the tree's own root for file cache alone, a step at
//! a time with a pause after each, as freed.rs asks a group and with
//! its loop. The asker does that reclaim itself, so no other program
//! waits in it, and the kernel takes from every group by what it holds
//! above its floors, as its own reclaim does through the day: what
//! Joel is using keeps what its floors keep. No more is asked than the
//! cache nothing maps and no floor keeps, weighed again before each
//! ask, and the asking ends the moment any floor at the top of the
//! tree is taken from across one. What it costs is the cache of work
//! in the background, about half of all the machine holds for a model
//! this size, which that work reads back from the disk afterwards.
//! And none is asked for while the memory free is under the least
//! the machine names for a making to begin with, as none of the
//! account's own is (ask.rs says why): it's turned back `short`.
//! So is one the idle cache couldn't make, counted on for the share
//! the machine names: at the one live making read up to 17 December
//! 2026, 14,801 MiB sat idle at the top of the tree, at four fifths
//! 11,841 where the model takes 6234, so the share turns back here
//! only a machine with little idle cache in all, and what root's
//! asks free of what they count has no measure yet. And so is one
//! whose load the memory free and the machine's inactive file cache
//! don't cover, by the figure the machine names, weighed here as the
//! account's summarizer weighs it before it connects (ask.rs says
//! what it guards against, and until when). And the asking ends
//! once it has cost what any user touches a wait for memory past
//! the most the machine names, as the account's own does (freed.rs
//! says how that is read, and what it ends that it shouldn't).
//!
//! It runs for whoever connects to its socket (the machine's
//! modules/call-transcripts/nixos.nix says who may), takes nothing
//! from them but the connection, and answers on it: a line before each
//! ask, and a last line that says how it ended, `made`, or `short` or
//! `spent` with why, as ask.rs ends a load it turns back. The line
//! before each ask is how it knows the summarizer still waits: the
//! daemon ends the summarizer the second a call starts, a line to a
//! closed connection fails, and the asking ends there, having taken no
//! more than the step under way. A round that asked for cache is
//! followed by none for ten minutes, whoever asks, since any program
//! of the account's may connect and each round costs the machine its
//! cache: its time is kept as its first ask is made, so a round ended
//! at its work rests the next as one that ended by itself does. One
//! turned back for that rest is said as `rested`, and the summarizer
//! then asks its own groups as on a machine with no such making. So
//! is one whose time can't be kept or read: it asks for nothing, since
//! nothing would hold the next back, and says `rested` with why.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::ask::{self, Unloaded};
use crate::freed::{self, GROUPS, Lists, Memory, Reclaimed};

/// What the machine's cache is asked as: the one group of this asking.
const MACHINE: &str = "the machine";

/// How long after a round that asked for cache none is begun.
const REST: Duration = Duration::from_mins(10);

/// How long the summarizer waits for the room's making to say how it
/// ended: a round is twice the room's steps at the most, each an ask
/// and a pause, so a few minutes; past this nothing is coming.
const WAIT: Duration = Duration::from_mins(10);

/// How a room's making by the machine ended, as its last line says it.
#[derive(Debug, PartialEq, Eq)]
pub enum Rooted {
    /// The model's size is free.
    Made,
    /// It's short, and nothing was asked for it.
    Short(String),
    /// It's short still, after the kernel took asks for it.
    Spent(String),
    /// The machine makes none now: a round asked too lately, or this
    /// one's time can't be kept or read.
    Rested(String),
    /// The machine wasn't asked, or didn't say how it ended.
    Unasked(String),
}

impl Rooted {
    /// The last line a making says on its connection.
    fn line(&self) -> String {
        match self {
            Self::Made => "made".to_owned(),
            Self::Short(why) | Self::Unasked(why) => format!("short {why}"),
            Self::Spent(why) => format!("spent {why}"),
            Self::Rested(why) => format!("rested {why}"),
        }
    }

    /// What a making whose last line was `last` came to; unasked where
    /// it said none, or one that says no ending.
    fn said_as(last: Option<&str>) -> Self {
        match last.map(|line| line.split_once(' ').unwrap_or((line, ""))) {
            Some(("made", "")) => Self::Made,
            Some(("short", why)) if !why.is_empty() => Self::Short(why.to_owned()),
            Some(("spent", why)) if !why.is_empty() => Self::Spent(why.to_owned()),
            Some(("rested", why)) if !why.is_empty() => Self::Rested(why.to_owned()),
            Some(_) => Self::Unasked(
                "the machine's making of its room ended without saying how".to_owned(),
            ),
            None => Self::Unasked("the machine's making of its room said nothing".to_owned()),
        }
    }
}

/// Asks the machine, at `socket`, to make the summarizer's room, waits
/// for it, and gives how it ended.
pub fn asked_at(socket: &Path) -> Rooted {
    let unasked = |why: io::Error| Rooted::Unasked(format!("{}: {why}", socket.display()));
    let stream = match UnixStream::connect(socket) {
        Ok(stream) => stream,
        Err(why) => return unasked(why),
    };
    if let Err(why) = stream.set_read_timeout(Some(WAIT)) {
        return unasked(why);
    }
    let mut last = None;
    for line in BufReader::new(stream).lines() {
        match line {
            Ok(line) => last = Some(line),
            Err(why) => return unasked(why),
        }
    }
    Rooted::said_as(last.as_deref())
}

/// The whole machine's memory, asked at the root of its tree of groups.
pub struct Machine<W: Write> {
    /// The root of the tree of groups.
    groups: PathBuf,
    /// Where the kernel says its memory, `/proc` but in a case.
    proc: PathBuf,
    /// The lists the kernel ranks pages by, which say what is idle.
    lists: Lists,
    /// Whoever waits for the room, told of each ask before it is made.
    waits: W,
    /// The file whose time says when a round last asked for cache,
    /// until this round's first ask has written it.
    stamp: Option<PathBuf>,
    /// Why this round's time wasn't kept, where an ask was turned back
    /// for that.
    unmarked: Option<String>,
    /// How often each group at the top of the tree had said its floors
    /// were taken from, as last read; none before the first read.
    floors: Option<BTreeMap<PathBuf, u64>>,
    /// How often a floor has been taken from since the first read.
    rose: u64,
    /// The least memory free a making begins with, or why what the
    /// machine names for it isn't read.
    least: Result<u64, String>,
    /// The hundredths of the idle cache a making is counted on to
    /// free, or why what the machine names for it isn't read.
    counted: Result<u64, String>,
    /// What a making's load must be covered by before it begins, or
    /// why what the machine names for it isn't read.
    covered: Result<u64, String>,
    /// The most what a user touches may wait across a making's asks,
    /// or why what the machine names for it isn't read.
    most: Result<u64, String>,
    /// How long what every user touches has waited, as last read.
    touched: freed::Touched,
}

impl<W: Write> Machine<W> {
    /// The machine this runs on, for whoever `waits`, its round's time
    /// kept in `stamp`.
    fn here(waits: W, stamp: &Path) -> Self {
        Self {
            least: freed::least_free_here(),
            counted: freed::idle_counted_here(),
            covered: freed::load_covered_here(),
            most: freed::most_waited_here(),
            ..Self::in_tree(
                Path::new(GROUPS),
                Path::new("/proc"),
                Lists::here(),
                waits,
                stamp,
            )
        }
    }

    /// A machine whose tree of groups is in `groups` and whose kernel
    /// says its memory in `proc`, ranking pages by `lists`, a making
    /// beginning with any memory free, counted on to free all the
    /// idle cache, its load held to no cover and its asks to no wait.
    fn in_tree(groups: &Path, proc: &Path, lists: Lists, waits: W, stamp: &Path) -> Self {
        Self {
            groups: groups.to_owned(),
            proc: proc.to_owned(),
            lists,
            waits,
            stamp: Some(stamp.to_owned()),
            unmarked: None,
            floors: None,
            rose: 0,
            least: Ok(0),
            counted: Ok(100),
            covered: Ok(0),
            most: Ok(0),
            touched: freed::Touched::default(),
        }
    }
}

impl<W: Write> Memory for Machine<W> {
    fn free(&mut self) -> Result<u64, String> {
        freed::free_by(&self.proc)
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
        freed::inactive_in(&self.groups)
    }

    fn available(&mut self) -> Result<u64, String> {
        freed::available_by(&self.proc)
    }

    /// The cache in the whole tree that nothing maps and no write
    /// holds, less what the floors of the groups at its top keep, each
    /// worked out as freed.rs works out a group's.
    fn idle(&mut self) -> Result<Vec<(String, u64)>, String> {
        let all = freed::idle_of(&self.groups, self.lists)?;
        let kept = freed::kept_by(&freed::inside(&self.groups)?, self.lists)?;
        Ok(vec![(MACHINE.to_owned(), all.saturating_sub(kept))])
    }

    /// Everything: the root of the tree keeps no floor of its own.
    fn spare(&mut self) -> Result<u64, String> {
        Ok(u64::MAX)
    }

    /// How often a soft floor anywhere has been taken from since this
    /// was first read, by the count of each group at the top of the
    /// tree, which takes in those inside it; none where none of them
    /// says. Each group is held to its own count at the read before,
    /// so one that ended between two reads hides no other's rise, and
    /// one that began between them counts whole.
    fn taken(&mut self, _: &str) -> Option<u64> {
        let now: BTreeMap<PathBuf, u64> = freed::inside(&self.groups)
            .ok()?
            .into_iter()
            .filter_map(|group| {
                let count = freed::floor_taken_from(&group).ok()?;
                Some((group, count))
            })
            .collect();
        if now.is_empty() {
            return None;
        }
        if let Some(before) = &self.floors {
            self.rose += now
                .iter()
                .map(|(group, count)| count.saturating_sub(before.get(group).copied().unwrap_or(0)))
                .sum::<u64>();
        }
        self.floors = Some(now);
        Some(self.rose)
    }

    fn ask(&mut self, _: &str, bytes: u64) -> io::Result<()> {
        // Said first: where nobody hears it, nobody waits for the room.
        // Of no kind of the write's own, as the stamp's below.
        writeln!(self.waits, "asks for {} MiB", bytes >> 20)
            .and_then(|()| self.waits.flush())
            .map_err(|_| io::Error::other("nobody waits for its room any more"))?;
        // The round's time is kept before its first ask, not at its
        // end: one ended at its work has cost the machine cache too. A
        // round that can't be marked asks for nothing: the next would
        // be held back by nothing, and a folder that takes no write is
        // a machine that can least spare its cache.
        if let Some(stamp) = &self.stamp {
            if let Err(why) = fs::write(stamp, "") {
                let why = format!("the round's time isn't kept in {}: {why}", stamp.display());
                self.unmarked = Some(why.clone());
                // Of no kind of the write's own: freed.rs reads one
                // kind as an ask the kernel met in part.
                return Err(io::Error::other(why));
            }
            self.stamp = None;
            self.unmarked = None;
        }
        freed::asked_in(&self.groups, bytes)
    }

    fn pause(&mut self, time: Duration) {
        std::thread::sleep(time);
    }

    fn reclaimed(&mut self) -> Result<Reclaimed, String> {
        freed::reclaimed_by(&self.proc)
    }

    /// What every user touches, since root's asks take from all of
    /// them: each one's groups as the account's own asks read theirs.
    fn waited(&mut self) -> Result<Option<u64>, String> {
        let users = freed::users_in(&self.groups)?;
        self.touched.read(&users)
    }

    fn most_waited(&mut self) -> Result<u64, String> {
        self.most.clone()
    }
}

/// Makes the room of the model in `dir` out of the machine's idle
/// cache, for whoever is on this process's standing output, and says
/// there how it ended. `stamp` is the file whose time says when a round
/// last asked for cache. It fails in no way: a room it couldn't make is
/// said on the connection, and the journal has why.
pub fn serve(dir: &Path, stamp: &Path) {
    let ended = match ask::size_of(dir) {
        Ok(size) => rested(stamp, SystemTime::now())
            .unwrap_or_else(|| Machine::here(io::stdout(), stamp).round(size)),
        Err(why) => Rooted::Short(format!("its model's size isn't read: {why}")),
    };
    eprintln!(
        "call-transcripts: the machine's making ended: {}",
        ended.line()
    );
    // Nobody left to hear it is no failure of the making.
    let _ = writeln!(io::stdout(), "{}", ended.line());
}

impl<W: Write> Machine<W> {
    /// Makes a model of `size` bytes its room out of this machine and
    /// gives how that ended: as [`made`] does, but that a round whose
    /// time wasn't kept, which so asked for nothing however it ended,
    /// is said as one the machine doesn't make, so the summarizer asks
    /// its own groups and the machine's cache isn't counted as asked.
    fn round(&mut self, size: u64) -> Rooted {
        let ended = made(size, self);
        match self.unmarked.take() {
            Some(why) => Rooted::Rested(format!("{why}, so the machine asks for nothing")),
            None => ended,
        }
    }
}

/// Why no round is begun at `now`: one asked for cache within [`REST`]
/// of it by `stamp`'s time, or that time can't be read, which would
/// hold no round back. None where the stamp isn't there, or where its
/// time is ahead of `now`: a clock set back costs one round, whose
/// first ask sets the stamp right.
fn rested(stamp: &Path, now: SystemTime) -> Option<Rooted> {
    let asked = match fs::metadata(stamp).and_then(|stamp| stamp.modified()) {
        Ok(asked) => asked,
        Err(why) if why.kind() == io::ErrorKind::NotFound => return None,
        Err(why) => {
            return Some(Rooted::Rested(format!(
                "when a round last asked for its room isn't read in {}: {why}, so none is begun",
                stamp.display()
            )));
        }
    };
    let ago = now.duration_since(asked).ok()?;
    (ago < REST).then(|| {
        Rooted::Rested(format!(
            "a round asked for its room {} s ago, and none is begun within {} min of one",
            ago.as_secs(),
            REST.as_secs() / 60
        ))
    })
}

/// Makes a model of `size` bytes its room out of `memory`, as ask.rs
/// makes one before a load and with its lines, and gives how that
/// ended.
fn made(size: u64, memory: &mut dyn Memory) -> Rooted {
    let unread = |why: String| Rooted::Short(format!("the memory free isn't read: {why}"));
    let room = size + ask::SPARE;
    let free = match memory.free() {
        Ok(free) => free,
        Err(why) => return unread(why),
    };
    if free >= room {
        eprintln!("call-transcripts: {}", ask::room_free(room, free));
        return Rooted::Made;
    }
    if let Err(short) = ask::free_to_begin(free, memory) {
        return turned_back(short);
    }
    if let Err(short) = ask::load_covered(free, memory) {
        return turned_back(short);
    }
    if let Err(short) = ask::within_reach(size, free, memory) {
        return turned_back(short);
    }
    let asked = ask::make_room(room, free, memory);
    match memory.free() {
        Ok(free) if free >= size => Rooted::Made,
        Ok(free) => turned_back(ask::short_of_the_model(size, free, asked)),
        Err(why) => unread(why),
    }
}

/// How a making ended that ask.rs's gates turned back as `unloaded`.
fn turned_back(unloaded: Unloaded) -> Rooted {
    match unloaded {
        Unloaded::Short(why) | Unloaded::Failed(why) => Rooted::Short(why),
        Unloaded::Spent(why) => Rooted::Spent(why),
    }
}

#[cfg(test)]
#[path = "room_tests.rs"]
mod tests;
