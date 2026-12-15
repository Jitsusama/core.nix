//! What a carry asked back listed, kept on disk beside the mark of its
//! handover as taken home.
//!
//! The end of a link holds a carry it asked back in memory, and lets
//! the arrivals that carry listed while the ask is in hand. A link made
//! again between the ask and an arrival has a new end, which holds
//! nothing of the ask, so each arrival was refused: the session had
//! ended on the worker and started nowhere. What the ask listed is kept
//! here too, so the new end can let an arrival it lists.
//!
//! One file a quest and a worker holds each ask that stands: when it was
//! asked, and each session it listed with the name its arrival was let
//! under, none until one is. An ask stands for [`STANDS_FOR`] from when
//! it was asked and no longer, and until its answer reaches the node
//! that asked it. As the end's own memory does, it lets a session's
//! arrival under one name only: the name the newest ask that stands
//! and lists the session holds for it, which each ask that lists it
//! is given as its arrival is let ([`let_under`]). The name is the
//! same for a carry taken again before its session started, so an
//! arrival asked again joins the first in the node's book of the
//! starts it led, and one under another name would be a second
//! arrival of the session. That book is the node's memory alone, so
//! a name an earlier run of the node kept lets no arrival again
//! ([`lets`]): nothing is left for it to join, and it would start
//! the session a second time.
//!
//! An ask its link dropped unanswered stays for its hour, marked as
//! dropped ([`dropped`]): the carry may run on at the worker. An ask
//! kept by an earlier run of the node counts as dropped too, as the
//! end that held it went with that run. The end that held a dropped
//! ask is gone, so a later ask takes no name from it ([`keep`]): a
//! session that arrived, was carried out again and is asked back
//! within the hour arrives under a new name. Nothing a dropped ask
//! listed is taken out of it, so where the later ask is answered
//! with no arrival, as a retry no link takes is, the dropped ask
//! lets what it listed as before.
//!
//! This machine's node and the ends of the links it dials change the
//! file in the node's process, where one lock holds each change
//! apart from the next. The command that takes a quest back from a
//! machine removes the file from a process of its own, which that
//! lock doesn't hold: a change the node makes in the same instant
//! can put back what it read. What is put back lets nothing while
//! the quest's handover isn't marked as taken from that machine, and
//! stands its hour at most. A change is written aside and put in
//! place ([`put_in_place`]), so a reader finds the file as it was or
//! as it is.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// The file's name, in the folder of what stands between this machine
/// and a worker of one quest.
pub const FILE: &str = "asked-back.json";

/// How long an ask kept lets an arrival from when it was asked: the
/// hour the end of a link lets one within of the carry it asked.
pub const STANDS_FOR: Duration = Duration::from_secs(60 * 60);

/// Held over each change of a file, from its reading to its writing.
static CHANGING: Mutex<()> = Mutex::new(());

/// Which run of the node this process is: what each ask it keeps is
/// kept by ([`Ask::in_hand`]). The time it first asked which it is
/// and its process id, never nought, which an ask kept with none
/// reads as.
static RUN: OnceLock<u64> = OnceLock::new();

/// This process's [`RUN`].
fn run() -> u64 {
    *RUN.get_or_init(|| {
        let born = since_epoch(SystemTime::now()) << 22;
        born | u64::from(std::process::id() & 0x003f_ffff) | 1
    })
}

/// Counts what this process put in place ([`put_in_place`]), so each
/// is written aside under a name of its own.
static PUT: AtomicU64 = AtomicU64::new(0);

/// Puts `content` in place as `file`: written aside under a name no
/// other put of this process shares, its bytes synced, and renamed.
/// So whoever reads `file` finds what stood or all of this, two puts
/// at once write apart, and a stop between leaves no half of it in
/// place. What was written aside is taken away where it can't be
/// put in place; a process killed between the two leaves it, a few
/// bytes nothing reads. The folder isn't synced, so after a power
/// loss `file` may read as it stood before. The mark this module's
/// file sits beside is put so too.
///
/// # Errors
///
/// When it can't be written, synced or put in place.
pub fn put_in_place(file: &Path, content: &[u8]) -> io::Result<()> {
    let put = PUT.fetch_add(1, Ordering::Relaxed);
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let aside = file.with_file_name(format!(".{name}.{}.{put}.tmp", std::process::id()));
    let written = fs::File::create(&aside)
        .and_then(|mut to| {
            to.write_all(content)?;
            to.sync_all()
        })
        .and_then(|()| fs::rename(&aside, file));
    if written.is_err() {
        let _ = fs::remove_file(&aside);
    }
    written
}

/// The asks kept of one quest and one worker.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Kept {
    /// Each ask that stood when the file was last changed.
    asks: Vec<Ask>,
}

/// One carry asked back.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Ask {
    /// What its answer names it by ([`answered`]).
    id: u64,
    /// When it was asked, in milliseconds since the epoch.
    at: u64,
    /// Each session it listed, and the name its arrival was let under.
    lets: BTreeMap<String, Option<String>>,
    /// Whether its link dropped it unanswered ([`dropped`]).
    #[serde(default)]
    dropped: bool,
    /// Which run of the node kept it ([`run`]).
    #[serde(default)]
    by: u64,
    /// Which run kept the name of a session's arrival, where another
    /// than the one that kept the ask ([`let_under`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    named: BTreeMap<String, u64>,
}

impl Ask {
    /// Whether this ask stands at `now`: asked no later than now, and
    /// no longer before than [`STANDS_FOR`]. One asked later than now,
    /// as one kept before the clock stepped back reads, lets nothing.
    fn stands(&self, now: u64) -> bool {
        self.at <= now && !self.apart(now)
    }

    /// Whether this ask is more than its hour from `now`, before or
    /// after. One asked a little later than now isn't, though it
    /// stands at no time before its own: it may be one kept a moment
    /// ago by an ask that read its clock after this one did. One
    /// asked more than the hour later is one of a clock since
    /// stepped back.
    fn apart(&self, now: u64) -> bool {
        now.abs_diff(self.at) > millis(STANDS_FOR)
    }

    /// Whether an end of this run of the node may hold this ask in
    /// hand yet: this run kept it, and no link dropped it. One that
    /// isn't is held by no end, and gives a later ask no name.
    fn in_hand(&self) -> bool {
        !self.dropped && self.by == run()
    }

    /// Whether this run of the node kept the name this ask holds for
    /// the arrival of `session`: it kept the ask, or the name alone.
    fn named_here(&self, session: &str) -> bool {
        self.named.get(session).copied().unwrap_or(self.by) == run()
    }
}

/// `span` in milliseconds.
fn millis(span: Duration) -> u64 {
    u64::try_from(span.as_millis()).unwrap_or(u64::MAX)
}

/// `at` in milliseconds since the epoch; a time before it counts as it.
fn since_epoch(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH).map_or(0, millis)
}

/// `error` as one of its kind that also says which file or folder
/// it is of and what couldn't be `done` with it, so a refusal or a
/// log line that carries it names what to mend.
fn of(at: &Path, done: &str, error: &io::Error) -> io::Error {
    let why = format!("{} can't be {done}: {error}", at.display());
    io::Error::new(error.kind(), why)
}

/// What `file` keeps: nothing where there is no file.
fn read(file: &Path) -> io::Result<Kept> {
    match fs::read(file) {
        Ok(kept) => serde_json::from_slice(&kept).map_err(|error| {
            // Where it stops reading as one and in which way, and
            // no word of the reader's own, which can quote what the
            // file holds.
            let how = match error.classify() {
                serde_json::error::Category::Eof => "it ends early",
                serde_json::error::Category::Syntax => "it is no JSON",
                _ => "it holds another thing",
            };
            let (line, column) = (error.line(), error.column());
            let stops = format!("{how}, read to line {line} column {column}");
            let error = io::Error::new(io::ErrorKind::InvalidData, stops);
            of(file, "read as what a carry asked back listed", &error)
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Kept::default()),
        Err(error) => Err(of(file, "read", &error)),
    }
}

/// Keeps `kept` as `file`, or takes the file away where no ask is left.
fn write(file: &Path, kept: &Kept) -> io::Result<()> {
    if kept.asks.is_empty() {
        return match fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(of(file, "removed", &error))
            }
            _ => Ok(()),
        };
    }
    put_in_place(file, &serde_json::to_vec(kept)?).map_err(|error| of(file, "written", &error))
}

/// Keeps in `file` a carry asked back at `now` that listed `listed`,
/// beside each ask kept there that stands yet, and answers what its
/// answer is to name it by ([`answered`]). A session the newest ask
/// in hand that lists it let already ([`Ask::in_hand`]) is kept
/// under that name, so a second ask lets its arrival under no
/// other; a name only an ask held by no end let isn't taken over.
/// An ask more than its hour from now goes, and so does a file
/// that can't be read as one of these: what it kept lets nothing.
/// An ask reads its clock before it waits its turn here, so one
/// kept before it can be of a later clock, and stays.
///
/// # Errors
///
/// When the file can't be read or written, in words that name it.
pub fn keep(file: &Path, listed: &BTreeSet<String>, now: SystemTime) -> io::Result<u64> {
    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
    let now = since_epoch(now);
    let mut kept = match read(file) {
        Err(error) if error.kind() == io::ErrorKind::InvalidData => Kept::default(),
        read => read?,
    };
    kept.asks.retain(|ask| !ask.apart(now));
    // Past every ask kept, and by the clock no ask dropped had it.
    let last = kept.asks.iter().map(|ask| ask.id).max();
    let id = last.map_or(now, |last| now.max(last.saturating_add(1)));
    let under = |one: &String| {
        let mut in_hand = kept.asks.iter().rev().filter(|ask| ask.in_hand());
        in_hand.find_map(|ask| ask.lets.get(one)).cloned().flatten()
    };
    let lets = listed.iter().map(|one| (one.clone(), under(one))).collect();
    kept.asks.push(Ask {
        id,
        at: now,
        lets,
        dropped: false,
        by: run(),
        named: BTreeMap::new(),
    });
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder).map_err(|error| of(folder, "made", &error))?;
    }
    write(file, &kept)?;
    Ok(id)
}

/// Whether `file` lets the arrival of `session` asked under the name
/// `once` at `now`: an ask kept there stands and listed that session,
/// and the newest such holds no name for its arrival, or holds that
/// name as this run of the node kept it. A name an earlier run kept
/// lets nothing: the arrival it was let for may have started, and
/// this run's node holds nothing to join one asked again to.
///
/// # Errors
///
/// When the file can't be read, in words that name it: it lets
/// nothing.
pub fn lets(file: &Path, (session, once): (&str, &str), now: SystemTime) -> io::Result<bool> {
    let now = since_epoch(now);
    let kept = read(file)?;
    let mut standing = kept.asks.iter().rev().filter(|ask| ask.stands(now));
    let held = standing.find_map(|ask| Some((ask.lets.get(session)?, ask.named_here(session))));
    Ok(
        held.is_some_and(|(under, ours)| {
            under.as_deref().is_none_or(|under| ours && under == once)
        }),
    )
}

/// Keeps `once` as the name the arrival of `session` was let under,
/// with each ask in `file` that listed it and is within its hour of
/// `now`, an older one that held another name among them: the
/// newest holds the session's name. One asked a little later than
/// now is among them, as an ask kept while this waited its turn
/// here is. With an ask an earlier run of the node kept,
/// it keeps that this run kept the name, so the same arrival asked
/// again is let and joins. No file, or no such ask, keeps nothing.
///
/// # Errors
///
/// When the newest ask that stands and listed it let that arrival
/// under another name already, or the file can't be read or
/// written, in words that name it: the name isn't kept.
pub fn let_under(file: &Path, (session, once): (&str, &str), now: SystemTime) -> io::Result<()> {
    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
    let now = since_epoch(now);
    let mut kept = read(file)?;
    let mut standing = kept.asks.iter().rev().filter(|ask| ask.stands(now));
    let held = standing.find_map(|ask| ask.lets.get(session));
    if let Some(Some(under)) = held.filter(|under| under.as_deref() != Some(once)) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("its arrival was let under the name {under} already"),
        ));
    }
    let mut changed = false;
    for ask in kept.asks.iter_mut().filter(|ask| !ask.apart(now)) {
        let Some(under) = ask.lets.get_mut(session) else {
            continue;
        };
        if under.as_deref() != Some(once) {
            *under = Some(once.to_owned());
            if ask.by != run() {
                ask.named.insert(session.to_owned(), run());
            }
            changed = true;
        }
    }
    if changed {
        write(file, &kept)?;
    }
    Ok(())
}

/// Whether the ask `ask` kept in `file` stands at `now`: kept there
/// yet, and asked within the hour ([`Ask::stands`]), so it lets
/// what it listed ([`lets`]). Never where the file can't be read.
#[must_use]
pub fn stands(file: &Path, ask: u64, now: SystemTime) -> bool {
    let now = since_epoch(now);
    read(file).is_ok_and(|kept| kept.asks.iter().any(|one| one.id == ask && one.stands(now)))
}

/// Takes the ask `ask` out of `file`, now its answer reached the node
/// that asked it, and the file with the last of them.
///
/// # Errors
///
/// When the file can't be read or written.
pub fn answered(file: &Path, ask: u64) -> io::Result<()> {
    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut kept = match read(file) {
        Err(error) if error.kind() == io::ErrorKind::InvalidData => Kept::default(),
        read => read?,
    };
    kept.asks.retain(|kept| kept.id != ask);
    write(file, &kept)
}

/// Marks the ask `ask` in `file` as one its link dropped unanswered:
/// it stands for the rest of its hour, as the carry may run on at
/// the worker, and gives no later ask the names it let ([`keep`]).
/// An ask kept there no longer is marked nowhere.
///
/// # Errors
///
/// When the file can't be read or written.
pub fn dropped(file: &Path, ask: u64) -> io::Result<()> {
    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut kept = read(file)?;
    let Some(one) = kept
        .asks
        .iter_mut()
        .find(|one| one.id == ask && !one.dropped)
    else {
        return Ok(());
    };
    one.dropped = true;
    write(file, &kept)
}

/// Takes `file` away whole, with every ask it keeps.
///
/// # Errors
///
/// When it stands and can't be removed.
pub fn ended(file: &Path) -> io::Result<()> {
    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
    write(file, &Kept::default())
}
