//! The ways a node holds to machines like its own: for each, the
//! address it is dialled at, the key its links are let in by and the
//! key its host answers with. Machines made beside each other link by
//! what their maker's machine tells each of them, so one made while
//! that machine is out of reach links none of its siblings. A node
//! told its machine's own way keeps it with the ways it holds of
//! others, a file a machine under its own folder, and writes them all
//! to one file, where whatever keeps the machine's links and its
//! let-in keys reads them. Nothing here dials or lets anything in: a
//! way is words until what reads the file acts on it.
//!
//! Two machines that link say the ways they hold to each other
//! ([`Passing`]), so one made while its maker's machine is out of
//! reach of the others is told to them by whichever it does reach. A
//! machine's own word of its way, said over its own link, replaces
//! what is held; a way passed on is kept only from the machine that
//! made this one or from one that has said its own, only where none
//! is held for its name, and never for that maker's name from
//! another, so no machine's way is written over by another's word.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::{self, Write as _};
use std::net::IpAddr;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use super::discovery::{Untaken, read_within};
use crate::share::exchange::Places;
use crate::store::folders::safe;

/// How often a node reads the ways it holds again, as often as it
/// reads the machines it is to link with.
pub const READ_EVERY: Duration = Duration::from_secs(30);

/// How long a way stands unsaid by its own machine: a day, so a machine
/// gone since is dialled and let in no longer than that.
const LAPSES_AFTER: SignedDuration = SignedDuration::from_hours(24);

/// How far ahead of this node's clock a way may be said from. One said
/// from later would outlast its day by as much as its machine's clock
/// ran ahead, or by as much as whoever passed it on chose.
const AHEAD_AT_MOST: SignedDuration = SignedDuration::from_hours(1);

/// How many ways a node holds, its own among them, so what reads its
/// file lets in no more keys than that however many are said.
pub const MOST_HELD: usize = 256;

/// How many bytes a way's file may hold: a way with its line of who
/// said it is under a thousand.
const MOST_SAID: u64 = 4096;

/// How long a key's words may be, which bounds the longest key in use.
const KEY_AT_MOST: usize = 1024;

/// What the line above a way opens with.
const HEARD_FROM: &str = "# heard from ";

/// How much later a way must have been said for it to be said again
/// over a link, and how often a link reads the ways held though
/// nothing seems to have moved: a way's day is kept alive by its own
/// machine saying it, and an hour is small beside a day.
const SAID_AGAIN: SignedDuration = SignedDuration::from_hours(1);

/// How long since the folder of ways last changed before a read of it
/// is taken to have seen all that change: a file's time is told apart
/// no finer than the clock that stamps it ticks.
const SETTLES_IN: Duration = Duration::from_secs(2);

/// How old this machine's own way may grow where its node keeps it for
/// its links to say, before it is written again as said now.
const OWN_AGAIN: SignedDuration = SignedDuration::from_mins(10);

/// How many refusals one link keeps, so each is said once: past them a
/// refusal is let go unsaid, since whoever says ways chooses how many
/// differ.
const MOST_REFUSED: usize = 64;

/// The folder this process's links keep ways in, where it was told one.
pub(super) static KEPT_IN: OnceLock<PathBuf> = OnceLock::new();

/// Tells this process's links that `folder` is where its machine's node
/// keeps the ways it holds, so each says and keeps ways there. Told
/// once, as the process starts: a later word changes nothing.
pub fn keep_in(folder: PathBuf) {
    let _ = KEPT_IN.set(folder);
}

/// A way to a machine, as one line says it: `NAME ADDRESS KIND KEY KIND
/// KEY`, the first key the one its links are let in by and the second
/// its host's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Way {
    /// The machine it is a way to.
    machine: String,
    /// The line whole, its address as its numbers are written plainest.
    line: String,
}

impl Way {
    /// The machine this is a way to.
    #[must_use]
    pub fn machine(&self) -> &str {
        &self.machine
    }
}

impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.line)
    }
}

impl FromStr for Way {
    type Err = String;

    /// The way `line` says, where it is six words with one space between
    /// each and every word is of its shape, so nothing it says reads as
    /// a line or a word of its own where it is written out.
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let words: Vec<&str> = line.split(' ').collect();
        let [machine, address, lets_in_kind, lets_in, host_kind, host] = words[..] else {
            return Err("it isn't six words with one space between each".to_owned());
        };
        let machine = safe(machine).map_err(|error| error.to_string())?;
        let address: IpAddr = address
            .parse()
            .map_err(|_| format!("{address:?} is no address in numbers"))?;
        let lets_in = key(lets_in_kind, lets_in)?;
        let host = key(host_kind, host)?;
        Ok(Self {
            machine: machine.to_owned(),
            line: format!("{machine} {address} {lets_in} {host}"),
        })
    }
}

/// The key of the kind `kind` that `words` holds, as its two words,
/// where the kind is a word as SSH names its kinds and the key is in
/// the letters a key is written in.
fn key(kind: &str, words: &str) -> Result<String, String> {
    let named = kind.starts_with(|first: char| first.is_ascii_lowercase())
        && kind.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'.' | b'@')
        });
    if !named || kind.len() > KEY_AT_MOST {
        return Err(format!("{kind:?} is no kind of key"));
    }
    let written = !words.is_empty()
        && words.len() <= KEY_AT_MOST
        && words
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='));
    if !written {
        return Err(format!("its {kind} key isn't written as a key is"));
    }
    Ok(format!("{kind} {words}"))
}

/// A way a node holds, with the machine it heard it from and when that
/// way's own machine said it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    /// The way.
    pub way: Way,
    /// The machine this node heard it from: the way's own, or one that
    /// passed it on.
    pub from: String,
    /// When the way's own machine said it, to the second.
    pub at: Timestamp,
}

impl fmt::Display for Heard {
    /// As its file keeps it and the file of every way says it: who it
    /// was heard from and when on one line, the way on the next.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{HEARD_FROM}{} at {}", self.from, self.at)?;
        writeln!(f, "{}", self.way)
    }
}

impl FromStr for Heard {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.strip_suffix('\n').unwrap_or(text);
        let (heard, way) = text
            .split_once('\n')
            .ok_or("it isn't a line of who said it over a line of the way")?;
        let (from, at) = heard
            .strip_prefix(HEARD_FROM)
            .and_then(|heard| heard.split_once(" at "))
            .ok_or("its first line doesn't say who it was heard from and when")?;
        let from = safe(from).map_err(|error| error.to_string())?;
        let at: Timestamp = at
            .parse()
            .map_err(|error| format!("{at:?} is no time: {error}"))?;
        Ok(Self {
            way: way.parse()?,
            from: from.to_owned(),
            at,
        })
    }
}

/// A way as one end of a link says it to the other: its line, and when
/// its own machine said it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    /// The way, as its one line.
    pub way: String,
    /// When its own machine said it, as RFC 3339 writes a time.
    pub at: String,
}

/// Which machine made this one, as a link that hears ways knows it.
#[derive(Debug)]
pub enum Maker {
    /// The other end's machine.
    TheOther,
    /// Another machine, by the name kept of it.
    Another(String),
    /// None any end has said, or this node keeps no record of one.
    Unknown,
    /// The record of it can't be read, for the reason given.
    Unread(String),
}

impl Maker {
    /// Which machine made this one: the other end's where `made`,
    /// else as the one record of it under `places` says.
    #[must_use]
    pub fn kept(made: bool, places: Option<&Places>) -> Self {
        match places.map(Places::maker) {
            _ if made => Self::TheOther,
            Some(Ok(Some(maker))) => Self::Another(maker),
            Some(Ok(None)) | None => Self::Unknown,
            Some(Err(error)) => Self::Unread(error.to_string()),
        }
    }
}

/// One link's passing of ways between this machine and the other end's.
#[derive(Debug)]
pub struct Passing {
    /// The folder this machine's ways are kept in.
    folder: PathBuf,
    /// This machine's name.
    machine: String,
    /// The other end's machine, by the link's own name for it.
    other: String,
    /// Whether this machine made the other end's.
    made_it: bool,
    /// Whether the link's log was told that ways are let go over it.
    let_go: bool,
    /// The way last said to the other end or heard from it for each
    /// machine, with its time, so none is said back or said twice.
    told: BTreeMap<String, (Way, Timestamp)>,
    /// When the folder had last changed as it was last read, and when
    /// that was.
    read: Option<(Option<SystemTime>, Timestamp)>,
    /// What the log was told of ways let go, each once.
    refused: BTreeSet<String>,
    /// What the other end said while this machine had yet to say what
    /// it declares, where that decides whether they are kept
    /// ([`Self::wait`]): the latest, no more than a node holds.
    waiting: Vec<Said>,
}

impl Passing {
    /// The passing of ways over a link between `machine`, this one, and
    /// `other`, which this one made where `made_it`; none where this
    /// process's links were told no folder to keep ways in.
    #[must_use]
    pub fn over(machine: &str, other: &str, made_it: bool) -> Option<Self> {
        Some(Self {
            folder: KEPT_IN.get()?.clone(),
            machine: machine.to_owned(),
            other: other.to_owned(),
            made_it,
            let_go: false,
            told: BTreeMap::new(),
            read: None,
            refused: BTreeSet::new(),
            waiting: Vec::new(),
        })
    }

    /// Whether this machine made the other end's.
    #[must_use]
    pub const fn made_it(&self) -> bool {
        self.made_it
    }

    /// Whether the link's log is yet to be told that ways are let go
    /// over it, which it then is; those that waited go with them.
    pub fn lets_go(&mut self) -> bool {
        self.waiting.clear();
        !std::mem::replace(&mut self.let_go, true)
    }

    /// Keeps `said` until this machine says what it declares, to be
    /// heard then ([`Self::hear`]) or let go: the latest, no more than
    /// a node holds. Answers whether they are the first that wait, so
    /// the link's log is told once of those that do.
    pub fn wait(&mut self, said: Vec<Said>) -> bool {
        let first = self.waiting.is_empty();
        self.waiting.extend(said);
        let over = self.waiting.len().saturating_sub(MOST_HELD);
        self.waiting.drain(..over);
        first && !self.waiting.is_empty()
    }

    /// Whether any the other end said wait on what this machine
    /// declares.
    #[must_use]
    pub const fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// The ways to say to the other end as of `now`: each this machine
    /// holds, its own first, that the other end neither said nor is the
    /// machine of, and that differs from what was last said or was said
    /// by its machine an hour or more after. The folder is read only
    /// where it changed since, or an hour on.
    pub fn say(&mut self, now: Timestamp) -> Vec<Said> {
        let changed = fs::metadata(&self.folder)
            .and_then(|folder| folder.modified())
            .ok();
        if let Some((read, at)) = self.read
            && read == changed
            && now.duration_since(at) < SAID_AGAIN
        {
            return Vec::new();
        }
        // One changed this very moment may change again within what
        // its time can tell apart, so it is read at the next look too.
        let settled = changed
            .is_none_or(|changed| (changed.elapsed()).is_ok_and(|since| since >= SETTLES_IN));
        self.read = settled.then_some((changed, now));
        // What can't be held is the node's to say, which keeps them all.
        let Ok(mut held) = held_in(&self.folder, None, now, &mut BTreeMap::new()) else {
            return Vec::new();
        };
        held.sort_by_key(|heard| heard.way.machine != self.machine);
        let mut says = Vec::new();
        for heard in held {
            let name = &heard.way.machine;
            if *name == self.other || heard.from == self.other {
                continue;
            }
            let said = self.told.get(name).is_some_and(|(way, at)| {
                *way == heard.way && heard.at.duration_since(*at) < SAID_AGAIN
            });
            if !said {
                says.push(Said {
                    way: heard.way.to_string(),
                    at: heard.at.to_string(),
                });
                self.told.insert(name.clone(), (heard.way, heard.at));
            }
        }
        says
    }

    /// Keeps what the other end `said` as of `now`, this machine made
    /// by `maker`, the first as many as a node holds, after what it
    /// said that waited ([`Self::wait`]), and tells the log once of
    /// each way let go.
    pub fn hear(&mut self, said: Vec<Said>, now: Timestamp, maker: &Maker) {
        let waited = std::mem::take(&mut self.waiting);
        for said in waited.into_iter().chain(said.into_iter().take(MOST_HELD)) {
            if let Err(why) = self.hear_one(&said, now, maker) {
                self.tell(format!("a way {} said is let go: {why}", self.other));
            }
        }
    }

    /// Tells the log `line` where it wasn't told it over this link,
    /// the first [`MOST_REFUSED`] such lines.
    fn tell(&mut self, line: String) {
        if self.refused.len() < MOST_REFUSED && !self.refused.contains(&line) {
            said!("{line}");
            self.refused.insert(line);
        }
    }

    /// Keeps the one way `said`, or says why it is let go.
    fn hear_one(&mut self, said: &Said, now: Timestamp, maker: &Maker) -> Result<(), String> {
        let way: Way = said.way.parse()?;
        let name = way.machine.clone();
        // This machine's own way is the one it is told, never one heard.
        if name == self.machine {
            return Ok(());
        }
        let file = self.folder.join(&name);
        let written = |error: io::Error| format!("its way to {name} can't be kept: {error}");
        if name == self.other {
            // Its own word of its own way, as of when it was heard.
            self.told.insert(name.clone(), (way.clone(), now));
            let heard = Heard {
                way,
                from: name.clone(),
                at: now,
            };
            return keep_one(&file, &heard).map_err(written);
        }
        // The maker's way is its own word alone: what lets keys in by
        // these ways would let in, as the maker, a key said under it.
        if let Maker::Another(by) = maker
            && *by == name
        {
            return Err(format!(
                "it is a way to {name}, the machine that made this one, kept only as its own word"
            ));
        }
        if let Maker::Unread(why) = maker {
            return Err(format!(
                "it is a way to {name}, passed on while the maker's record can't be read: {why}"
            ));
        }
        if !matches!(maker, Maker::TheOther) && !self.vouched(now) {
            return Err(format!(
                "it is a way to {name}, and one passed on is kept only from the machine that \
                 made this one or from one that has said its own way over its own link"
            ));
        }
        if matches!(maker, Maker::Unknown) {
            self.tell(format!(
                "{} passes ways on while no machine is kept as the one that made this one",
                self.other
            ));
        }
        let at: Timestamp = (said.at.parse())
            .map_err(|_| format!("its way to {name} says no time its machine said it"))?;
        if at.duration_since(now) > AHEAD_AT_MOST {
            return Err(format!(
                "its way to {name} is said from more than an hour to come"
            ));
        }
        if now.duration_since(at) > LAPSES_AFTER {
            return Ok(());
        }
        let held = match kept(&file, &name, now) {
            Ok(held) => held,
            Err(Unkept::None) => None,
            Err(Unkept::Refused(why)) => {
                return Err(format!("the way held to {name} stands unread: {why}"));
            }
        };
        match held {
            Some(held) if held.way != way => Err(format!(
                "its way to {name} differs from the one held, heard from {}",
                held.from
            )),
            Some(held) => {
                self.told.insert(name.clone(), (way, at.max(held.at)));
                if at > held.at {
                    keep_one(&file, &Heard { at, ..held }).map_err(written)?;
                }
                Ok(())
            }
            None => {
                let holds = fs::read_dir(&self.folder).map_or(0, Iterator::count);
                if holds >= MOST_HELD {
                    return Err(format!(
                        "its way to {name} is one more than the {MOST_HELD} a node holds"
                    ));
                }
                self.told.insert(name.clone(), (way.clone(), at));
                let heard = Heard {
                    way,
                    from: self.other.clone(),
                    at,
                };
                keep_one(&file, &heard).map_err(written)
            }
        }
    }

    /// Whether the other end's machine has said its own way over its own
    /// link with this machine, and that way stands as of `now`.
    fn vouched(&self, now: Timestamp) -> bool {
        kept(&self.folder.join(&self.other), &self.other, now)
            .is_ok_and(|held| held.is_some_and(|held| held.from == self.other))
    }
}

/// How many ways this process has written, which tells the file each
/// is written to beside its place from every other's.
static WRITTEN: AtomicUsize = AtomicUsize::new(0);

/// Keeps `heard` in `file`, the account's alone, written beside it and
/// then put in its place, in a folder made the account's alone where
/// there is none.
fn keep_one(file: &Path, heard: &Heard) -> io::Result<()> {
    let folder = file.parent().unwrap_or(Path::new("."));
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    // Named as no machine is, so it is read as no way, and by the
    // process and how many it wrote before, so two links' writes
    // never share one, a node's own, which run in its process, either.
    let nth = WRITTEN.fetch_add(1, Ordering::Relaxed);
    let staged = folder.join(format!(
        ".{}.{}.{nth}",
        heard.way.machine,
        std::process::id()
    ));
    let written = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&staged)
        .and_then(|mut staged| staged.write_all(heard.to_string().as_bytes()))
        .and_then(|()| fs::rename(&staged, file));
    if written.is_err() {
        let _ = fs::remove_file(&staged);
    }
    written
}

/// What a node is told of the ways it keeps.
#[derive(Debug)]
pub struct Given {
    /// This machine's name.
    pub machine: String,
    /// The file holding this machine's own way, if it is told one.
    pub own: Option<PathBuf>,
    /// The folder the ways it holds of other machines are kept in, a
    /// file a machine under the machine's name.
    pub folder: PathBuf,
    /// The file it writes every way it holds to, if it is told one.
    pub told: Option<PathBuf>,
}

/// A node's keeping of its ways from one read to the next.
#[derive(Debug)]
struct Keeper {
    /// What it was told.
    given: Given,
    /// What it last said of each file it passed over or couldn't write,
    /// so each is said once for as long as it stands.
    refused: BTreeMap<PathBuf, String>,
    /// The ways it last wrote, each with who it was heard from, and
    /// the file as it wrote it: the file is written again only where
    /// the ways differ or it no longer reads so.
    wrote: Option<(Vec<(Way, String)>, String)>,
}

impl Keeper {
    /// Reads this machine's own way and the ways it holds as of `now`,
    /// and writes them where it is told to if they differ from what it
    /// wrote last.
    fn round(&mut self, now: Timestamp) {
        let mut refused = BTreeMap::new();
        let machine = Some(self.given.machine.as_str());
        let mut held = match held_in(&self.given.folder, machine, now, &mut refused) {
            Ok(held) => held,
            Err(error) => {
                // Nothing says which ways stand, so what was written
                // does until the folder lists again.
                let said = format!(
                    "the ways kept in {} can't be listed, so those written stand: {error}",
                    self.given.folder.display()
                );
                self.say(BTreeMap::from([(self.given.folder.clone(), said)]));
                return;
            }
        };
        if let Some(file) = &self.given.own {
            match own(file, &self.given.machine) {
                Ok(way) => {
                    let own = Heard {
                        way,
                        from: self.given.machine.clone(),
                        at: now,
                    };
                    if let Err(error) = self.keep_own(&own) {
                        let kept = self.given.folder.join(&self.given.machine);
                        let said = format!(
                            "this machine's own way can't be kept in {} for its links to \
                             say: {error}",
                            kept.display()
                        );
                        refused.insert(kept, said);
                    }
                    held.push(own);
                }
                Err(why) => {
                    let said = format!(
                        "this machine's own way in {} is passed over: {why}",
                        file.display()
                    );
                    refused.insert(file.clone(), said);
                }
            }
        }
        held.sort_by(|one, other| one.way.machine.cmp(&other.way.machine));
        if let Some(told) = &self.given.told {
            let ways: Vec<_> = held
                .iter()
                .map(|heard| (heard.way.clone(), heard.from.clone()))
                .collect();
            // Written again too where it was taken away or changed by
            // another hand, which nothing else would mend.
            let stands = self.wrote.as_ref().is_some_and(|(wrote, text)| {
                *wrote == ways && fs::read_to_string(told).is_ok_and(|read| read == *text)
            });
            if !stands {
                match write(told, &held) {
                    Ok(text) => self.wrote = Some((ways, text)),
                    Err(error) => {
                        let said = format!(
                            "the ways this machine holds can't be written to {}: {error}",
                            told.display()
                        );
                        refused.insert(told.clone(), said);
                    }
                }
            }
        }
        self.say(refused);
    }

    /// Tells the log of each of `refused` it wasn't told of at the last
    /// read, and keeps them as what it was told.
    fn say(&mut self, refused: BTreeMap<PathBuf, String>) {
        for (file, said) in &refused {
            if self.refused.get(file) != Some(said) {
                said!("{said}");
            }
        }
        self.refused = refused;
    }

    /// Keeps `own`, this machine's own way, among those its node holds,
    /// where each of its links reads it to say: written where none is
    /// kept, where it differs, and again every ten minutes, so the way
    /// stands for a day past the node's last.
    fn keep_own(&self, own: &Heard) -> io::Result<()> {
        let file = self.given.folder.join(&self.given.machine);
        let stands = kept(&file, &self.given.machine, own.at).is_ok_and(|held| {
            held.is_some_and(|held| {
                held.way == own.way
                    && held.from == own.from
                    && own.at.duration_since(held.at) < OWN_AGAIN
            })
        });
        if stands { Ok(()) } else { keep_one(&file, own) }
    }
}

/// This machine's own way, as the file at `file` says it in one line:
/// refused as a links file is where another account could have written
/// it, and where it names another machine than `machine`, since a node
/// says no way but its own as its own.
fn own(file: &Path, machine: &str) -> Result<Way, String> {
    let text = read_within(file, MOST_SAID).map_err(|why| why.to_string())?;
    let way: Way = text.strip_suffix('\n').unwrap_or(&text).parse()?;
    if way.machine != machine {
        return Err(format!(
            "it names {}, and this machine is {machine}",
            way.machine
        ));
    }
    Ok(way)
}

/// The ways kept in `folder` that stand as of `now`, but `own`'s where
/// one is named: one fewer than a node may hold, the first by name
/// where more are kept, so a node's own always has a place. A way a
/// day unsaid has its file removed; what the log is to say of any
/// other that isn't held is put in `refused` under its file. A file
/// whose name is no machine's is passed over unsaid. `own` is this
/// machine, as its node names it: the way its node writes out for it
/// is the one it is told, and the file kept under its name is for its
/// links to say. A folder that isn't there keeps none; one that can't
/// be listed is an error, since it may keep any.
fn held_in(
    folder: &Path,
    own: Option<&str>,
    now: Timestamp,
    refused: &mut BTreeMap<PathBuf, String>,
) -> io::Result<Vec<Heard>> {
    let listed = match fs::read_dir(folder) {
        Ok(listed) => listed.collect::<io::Result<Vec<_>>>()?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error),
    };
    let mut names: Vec<String> = listed
        .into_iter()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| safe(name).is_ok() && Some(name.as_str()) != own)
        .collect();
    names.sort_unstable();
    let mut held = Vec::new();
    for name in names {
        if held.len() == MOST_HELD - 1 {
            break;
        }
        let file = folder.join(&name);
        match kept(&file, &name, now) {
            Ok(Some(heard)) => held.push(heard),
            Ok(None) => {
                // Gone already, it is as well; kept still, it lapses
                // again at the next read.
                let _ = fs::remove_file(&file);
            }
            // Taken away since it was listed.
            Err(Unkept::None) => {}
            Err(Unkept::Refused(why)) => {
                let said = format!("the way kept in {} is passed over: {why}", file.display());
                refused.insert(file, said);
            }
        }
    }
    Ok(held)
}

/// Why a file keeps no way that can be read.
pub(super) enum Unkept {
    /// There is no such file.
    None,
    /// It is there and isn't taken, for this reason.
    Refused(String),
}

/// The way the file at `file` keeps for the machine `name` as of `now`,
/// or none where a day has passed since its machine said it.
pub(super) fn kept(file: &Path, name: &str, now: Timestamp) -> Result<Option<Heard>, Unkept> {
    let text = read_within(file, MOST_SAID).map_err(|why| match why {
        Untaken::Unread(error) if error.kind() == io::ErrorKind::NotFound => Unkept::None,
        why => Unkept::Refused(why.to_string()),
    })?;
    let heard: Heard = text.parse().map_err(Unkept::Refused)?;
    if heard.way.machine != name {
        return Err(Unkept::Refused(format!("it names {}", heard.way.machine)));
    }
    if heard.at.duration_since(now) > AHEAD_AT_MOST {
        let why = "it is said from more than an hour to come";
        return Err(Unkept::Refused(why.to_owned()));
    }
    Ok((now.duration_since(heard.at) <= LAPSES_AFTER).then_some(heard))
}

/// Writes `held` to `file` whole, beside it and then in its place, so
/// a reader never sees half of them, and gives back what it wrote.
fn write(file: &Path, held: &[Heard]) -> io::Result<String> {
    let mut staged = file.as_os_str().to_owned();
    staged.push(".new");
    let text: String = held.iter().map(Heard::to_string).collect();
    fs::write(&staged, &text)?;
    fs::rename(&staged, file)?;
    Ok(text)
}

/// The time now, to the second, as a way's time is written.
#[must_use]
pub fn now() -> Timestamp {
    let now = Timestamp::now();
    Timestamp::from_second(now.as_second()).unwrap_or(now)
}

/// Keeps the ways the node of `given`'s machine holds: every thirty
/// seconds its own is read again, those a day unsaid lapse, and the
/// file of them all is written again where they changed. It ends only
/// with the node.
pub async fn keep(given: Given) {
    let mut keeper = Keeper {
        given,
        refused: BTreeMap::new(),
        wrote: None,
    };
    loop {
        let now = now();
        let round = tokio::task::spawn_blocking(move || {
            keeper.round(now);
            keeper
        });
        match round.await {
            Ok(kept) => keeper = kept,
            Err(error) => {
                said!("the ways this machine holds are kept no longer: {error}");
                return;
            }
        }
        tokio::time::sleep(READ_EVERY).await;
    }
}
