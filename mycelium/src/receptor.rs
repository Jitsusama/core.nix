//! Receptors: the cells that sense one outside source each, such as Slack
//! or mail, and bring what happens there in, intake only. Nothing here
//! ever sends, replies or marks anything read at a source.
//!
//! Each receptor says how it stands in one file of the receptors' folder,
//! `<state>/receptors/<source>.json`, written whole under a dot-name and
//! renamed into place, as a presence is. The file holds counts and times
//! alone: never a message's text, its sender, its subject or the channel
//! it came from, since the node serves it to every reader and across
//! links. So the file's shape is an allow-list: a field it doesn't name,
//! or a word outside the ones each field takes, is refused as it is
//! written, and a file holding one is dropped as it is read.
//!
//! The node judges what each file says rather than believing it: one of
//! another realm is dropped, and one whose process is gone, or late past
//! three of its rounds, reads `off` or `failing`, so a receptor that died
//! never reads `reading`.
//!
//! A receptor is of one of seven sources that count for its person, of
//! `changes`, or of a source its node's table of senses says
//! ([`Source::of`]). The node serves, of the last, only one its table
//! says, and says in each record it serves its own counts of the cells
//! that want that source ([`records`], [`fed`]), which no file can say.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use notify::Watcher as _;
use rustix::fd::{AsFd, OwnedFd};
use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{Notify, mpsc};

pub mod fed;

/// The kind of a receptor's records in the daemon interface.
pub const KIND: &str = "receptor";

/// The network every receptor of `source` joins is `outside.<source>`.
pub const OUTSIDE: &str = "outside";

/// How many of its rounds a receptor may miss before it reads `failing`.
pub(crate) const LATE_AFTER_ROUNDS: u32 = 3;

/// The longest round a receptor may say it reads on: a day.
const LONGEST_ROUND_SECS: u32 = 86_400;

/// Mode of the receptors' folder: its owner's alone. A raw mode is as
/// wide as the platform's `mode_t`, which is 16 bits on macOS.
const FOLDER_MODE: rustix::fs::RawMode = 0o700;

/// Mode of a receptor's file: its owner's alone.
const FILE_MODE: rustix::fs::RawMode = 0o600;

/// The most a receptor's file may hold. Its fields take under 300 bytes,
/// so anything larger was put there by something else.
const LARGEST_FILE: u64 = 4096;

/// The file the tray of what cells are told rests in, in the receptors'
/// folder beside their records (`node::sensed`), so no receptor is of
/// the source it would be named for.
pub(crate) const RESTED: &str = "sensed.json";

/// The most receptors of `changes` and of sources a table says that a
/// node holds: each source a table may say, and `changes`.
const MOST_SAID: usize = crate::sense::sources::MOST_SOURCES + 1;

/// The name of a source a table of senses says, or of `changes`: 1 to
/// 16 lowercase letters, as a unit opens with, held in place so a
/// [`Source`] stays one that is copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Name {
    /// Its letters, and nothing after them but zeroes.
    letters: [u8; Self::LONGEST],
    /// How many of them there are.
    length: u8,
}

impl Name {
    /// The most letters a source's name has, as a unit's does.
    const LONGEST: usize = crate::sense::LONGEST_SOURCE;

    /// `name` held, or none where it is no source's name: the one rule
    /// a unit's source is read by ([`crate::sense::source`]), so a
    /// receptor is of what a unit may open with and of nothing else.
    fn of(name: &str) -> Option<Self> {
        crate::sense::source(name).ok()?;
        let mut letters = [0; Self::LONGEST];
        letters
            .get_mut(..name.len())?
            .copy_from_slice(name.as_bytes());
        Some(Self {
            letters,
            length: u8::try_from(name.len()).ok()?,
        })
    }

    /// Its letters.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.letters
            .get(..usize::from(self.length))
            .and_then(|letters| std::str::from_utf8(letters).ok())
            .unwrap_or_default()
    }
}

/// What a receptor senses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// Slack: mentions and messages to its person.
    Slack,
    /// Mail to its person.
    Mail,
    /// Its person's calendar.
    Calendar,
    /// What a call leaves behind: its transcript and summary.
    Calls,
    /// Reviews and proposals asked of its person.
    Reviews,
    /// GitHub: reviews asked of and mentions of its person.
    Github,
    /// Instant messages to its person.
    Messages,
    /// `changes`, or a source a table of senses says: one read for
    /// what cells want of it, which counts nothing for its person, so
    /// it never speaks and feeds no cell an item.
    Said(Name),
}

impl Serialize for Source {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Source {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        Self::of(&name)
            .ok_or_else(|| serde::de::Error::custom(format!("{name:?} is no receptor's source")))
    }
}

impl Source {
    /// Each, in the order they are drawn.
    pub const EACH: [Self; 7] = [
        Self::Slack,
        Self::Mail,
        Self::Calendar,
        Self::Calls,
        Self::Reviews,
        Self::Github,
        Self::Messages,
    ];

    /// Its name, as its file and its network are named.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Said(name) => name.as_str(),
            Self::Slack => "slack",
            Self::Mail => "mail",
            Self::Calendar => "calendar",
            Self::Calls => "calls",
            Self::Reviews => "reviews",
            Self::Github => "github",
            Self::Messages => "messages",
        }
    }

    /// How a person reads its name.
    #[must_use]
    pub fn title(&self) -> &str {
        match self {
            Self::Said(name) => name.as_str(),
            Self::Slack => "Slack",
            Self::Mail => "Mail",
            Self::Calendar => "Calendar",
            Self::Calls => "Calls",
            Self::Reviews => "Reviews",
            Self::Github => "GitHub",
            Self::Messages => "Messages",
        }
    }

    /// The source `name` names of the seven that count for a person,
    /// or none: the ones that may speak, and that a name is read as a
    /// receptor's by.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::EACH.into_iter().find(|each| each.name() == name)
    }

    /// The source `name` names: one of the seven, or else `changes` or
    /// any name a table of senses could say, 1 to 16 lowercase letters.
    /// None where it is neither, or is a name no source goes by
    /// ([`NOT_SOURCES`](crate::sense::NOT_SOURCES)): the one the tray
    /// rests under ([`RESTED`]), whose file a record of it would be
    /// written over, and those the node itself speaks as, whose
    /// receptor would be a cell named as its node is. Whether this
    /// node's table says it isn't asked here: the node asks that as it
    /// serves the record ([`records`]).
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        if RESTED.strip_suffix(".json") == Some(name) || crate::sense::NOT_SOURCES.contains(&name) {
            return None;
        }
        Self::named(name).or_else(|| Name::of(name).map(Self::Said))
    }

    /// The network its receptors join, such as `outside.slack`.
    #[must_use]
    pub fn network(self) -> String {
        format!("{OUTSIDE}.{}", self.name())
    }
}

/// How a receptor stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// It reads its source, and its last round found something.
    Reading,
    /// It reads its source, and its last round found nothing new.
    Quiet,
    /// It can't read its source, or is late past three of its rounds.
    Failing,
    /// It isn't running.
    Off,
}

/// What a receptor brought in, counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    /// Signals in the last hour.
    pub hour: u32,
    /// Signals today.
    pub today: u32,
    /// Of today's, those addressed to its person.
    pub addressed: u32,
}

/// How one receptor stands, as its file says it: counts and times alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// What it senses, which names its file.
    pub source: Source,
    /// The realm it reads for, whose node alone serves it.
    pub realm: String,
    /// How it stands, as it says.
    pub state: State,
    /// When it began reading.
    pub since: Timestamp,
    /// When it last read its source.
    pub read_at: Timestamp,
    /// How often it reads, in seconds.
    pub every: u32,
    /// The process that keeps it, so the node marks it off once that's
    /// gone.
    pub pid: u32,
    /// When that process started, as [`started_at`] tells it where the
    /// system says, so a pid used again isn't taken for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started: Option<u64>,
    /// What it brought in.
    pub counts: Counts,
}

/// The receptors' folder within mycelium's own folder, `state`.
#[must_use]
pub fn folder(state: &Path) -> PathBuf {
    state.join("receptors")
}

/// The file of `source`'s receptor in `folder`.
#[must_use]
pub fn file(folder: &Path, source: Source) -> PathBuf {
    folder.join(format!("{}.json", source.name()))
}

/// Why a record can't be written.
fn refused(why: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why.into())
}

/// Whether `record` keeps every bound its fields have: a round of a
/// second to a day, and no count past today's. Held as a record is
/// written and again as it is read, so a file written by hand keeps them
/// too.
///
/// # Errors
///
/// When the record reads more often than it could or less than daily,
/// or counts more in an hour, or addressed, than today.
pub fn sound(record: &Record) -> io::Result<()> {
    if record.every == 0 || record.every > LONGEST_ROUND_SECS {
        return Err(refused(format!(
            "a receptor reads every 1 to {LONGEST_ROUND_SECS} seconds, not {}",
            record.every
        )));
    }
    if record.counts.addressed > record.counts.today || record.counts.hour > record.counts.today {
        return Err(refused(
            "a receptor counts no more in an hour, or addressed, than today",
        ));
    }
    Ok(())
}

/// `folder` opened as itself, never through a link, or an error where it
/// isn't a folder of its own.
fn opened_folder(folder: &Path) -> io::Result<OwnedFd> {
    rustix::fs::open(
        folder,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|_| refused(format!("{} isn't a folder of its own", folder.display())))
}

/// `folder` made where it isn't there and opened as itself, its mode set
/// on it and on nothing a link points at. What is done in it after is
/// done through the handle, so a folder swapped for a link meanwhile
/// takes nothing.
///
/// # Errors
///
/// When the folder can't be made, is a link, or its mode can't be set.
pub fn owned(folder: &Path) -> io::Result<OwnedFd> {
    fs::create_dir_all(folder)?;
    let opened = opened_folder(folder)?;
    rustix::fs::fchmod(&opened, Mode::from_raw_mode(FOLDER_MODE))?;
    Ok(opened)
}

/// Whether `record` may be written for `realm`, as [`write`] judges it
/// before writing anything, so a caller writing beside it can judge it
/// first and leave everything as it was when it's refused.
///
/// # Errors
///
/// When the record is of another realm, reads more often than it could
/// or less than daily, counts more addressed than it has, or names a
/// process `living` says isn't running.
pub fn admits(record: &Record, realm: &str, living: &impl Living) -> io::Result<()> {
    if record.realm != realm {
        return Err(refused(format!(
            "a receptor of realm {:?} can't be written in realm {realm:?}",
            record.realm
        )));
    }
    sound(record)?;
    if !living.lives(record.pid, record.started) {
        return Err(refused(format!(
            "process {} isn't running, so it can't keep a receptor",
            record.pid
        )));
    }
    Ok(())
}

/// `record` written whole to its file in `folder`, for `realm`, under a
/// dot-name renamed into place, the folder its owner's alone and the file
/// too. Its `since` stays the one its file already holds while the same
/// process keeps it.
///
/// # Errors
///
/// When the record is of another realm, reads more often than it could
/// or less than daily, counts more addressed than it has, names a process
/// `living` says isn't running, or the file can't be written.
pub fn write(
    folder: &Path,
    realm: &str,
    mut record: Record,
    living: &impl Living,
) -> io::Result<PathBuf> {
    admits(&record, realm, living)?;
    let opened = owned(folder)?;
    let name = format!("{}.json", record.source.name());
    if let Some(was) = read_at(&opened, &name)
        && was.pid == record.pid
        && was.started == record.started
    {
        record.since = was.since;
    }
    let body = serde_json::to_vec(&record).map_err(io::Error::other)?;
    placed(&opened, &format!(".{}", record.source.name()), &name, &body)?;
    Ok(file(folder, record.source))
}

/// How long a staged name stands before a write takes it for one a
/// writer that is gone left: a write is over in moments, and what runs
/// one stops it within seconds where it isn't.
const STAGED_FOR: Duration = Duration::from_secs(10 * 60);

/// `body` written whole as the file `name` of the folder `opened`:
/// staged under the dot-name `stem` and this process's number, and
/// renamed into place. A write that fails takes its staged name with
/// it. One stopped part way can't, so each write first removes the
/// names staged in the folder longer ago than [`STAGED_FOR`], which no
/// writer still at work holds; one whose name went so fails at its
/// rename, saying so, and what stood before it stands.
///
/// # Errors
///
/// When the file can't be staged, written or renamed into place.
pub(crate) fn placed(opened: &OwnedFd, stem: &str, name: &str, body: &[u8]) -> io::Result<()> {
    sweep(opened);
    let staged = format!("{stem}.{}", std::process::id());
    // Whatever stands at the staged name, a link among them, is removed
    // rather than written through, and the file is made new or not at
    // all, so nothing a link points at is ever truncated.
    match rustix::fs::unlinkat(opened, &staged, AtFlags::empty()) {
        Err(rustix::io::Errno::NOENT) | Ok(()) => {}
        Err(error) => return Err(error.into()),
    }
    let out = fs::File::from(rustix::fs::openat(
        opened,
        &staged,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(FILE_MODE),
    )?);
    // Only from here is the staged name this call's own to remove: one
    // it couldn't make, as where another thread of this process made it
    // first, is that writer's.
    let written = kept(out, body).and_then(|()| into_place(opened, &staged, name));
    if written.is_err() {
        // A name that won't go is left to a later write's sweep; the
        // write's own failure is the one worth saying.
        let _ = rustix::fs::unlinkat(opened, &staged, AtFlags::empty());
    }
    written
}

/// `body` written to the new file `out`, and kept.
fn kept(mut out: fs::File, body: &[u8]) -> io::Result<()> {
    out.write_all(body)?;
    out.sync_all()
}

/// The file `staged` of the folder `opened` renamed to `name`. One
/// gone by then was taken by another write to the folder, its sweep
/// or its own staging under the same process's number, which is said
/// in place of a bare "no such file"; which of the two it was isn't
/// known here.
fn into_place(opened: &OwnedFd, staged: &str, name: &str) -> io::Result<()> {
    rustix::fs::renameat(opened, staged, opened, name).map_err(|error| match error {
        rustix::io::Errno::NOENT => io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "{staged} was gone before it could be renamed to {name}: another write \
                 to the folder took it, as one does a name staged over {} minutes ago \
                 or under its own process's number",
                STAGED_FOR.as_secs() / 60
            ),
        ),
        error => error.into(),
    })
}

/// Whether `name` is one a writer of the receptors folder stages: a
/// dot, a source's name of lowercase letters, [`crate::feed::ITEMS`]
/// where it is staged for its items or [`crate::feed::DESKED`] where
/// a node staged it for what it fed its desks, a dot and a process's
/// number.
/// Whether any build reads the source isn't asked, so what a source no
/// longer read left is a staged name too.
fn is_staged(name: &str) -> bool {
    let Some((stem, pid)) = name
        .strip_prefix('.')
        .and_then(|rest| rest.rsplit_once('.'))
    else {
        return false;
    };
    let source = stem
        .strip_suffix(crate::feed::ITEMS)
        .or_else(|| stem.strip_suffix(crate::feed::DESKED))
        .unwrap_or(stem);
    !source.is_empty()
        && source.bytes().all(|byte| byte.is_ascii_lowercase())
        && !pid.is_empty()
        && pid.bytes().all(|byte| byte.is_ascii_digit())
}

/// The names staged in the folder `opened` longer ago than
/// [`STAGED_FOR`], removed, whichever file each was staged for
/// ([`is_staged`]), since a source no longer read is never written
/// again to take its own. A file or a link is removed, the link
/// itself and never what it points at. A folder there is left, as is
/// a name that can't be read or removed, and one written ahead of
/// this clock, which stands until the clock is ten minutes past it:
/// the write this runs before rests on none of them. Between a name's
/// age being read and its removal, a writer given the same process
/// number could stage anew under it; that writer then fails at its
/// rename, as any whose name is taken.
fn sweep(opened: &OwnedFd) {
    let Ok(files) = rustix::fs::Dir::read_from(opened) else {
        return;
    };
    let now = SystemTime::now();
    for entry in files.flatten() {
        let Ok(name) = entry.file_name().to_str() else {
            continue;
        };
        if !is_staged(name) {
            continue;
        }
        let Ok(stat) = rustix::fs::statat(opened, name, AtFlags::SYMLINK_NOFOLLOW) else {
            continue;
        };
        let written = UNIX_EPOCH + Duration::from_secs(u64::try_from(stat.st_mtime).unwrap_or(0));
        if now
            .duration_since(written)
            .is_ok_and(|stood| stood > STAGED_FOR)
        {
            // Left where it can't be removed, as said above.
            let _ = rustix::fs::unlinkat(opened, name, AtFlags::empty());
        }
    }
}

/// The record the file `name` in the folder `opened` holds, or none where
/// it holds none or a malformed one: a field it doesn't name, a word a
/// field doesn't take, a bound broken, or a file named for another
/// source. Only a regular file of at most [`LARGEST_FILE`] is read: its
/// type is asked before it is opened, never through a link, and asked
/// again of what was opened, which is opened without waiting on a writer,
/// so nothing planted in the folder can hold or flood its reader.
fn read_at(opened: impl AsFd, name: &str) -> Option<Record> {
    let stat = rustix::fs::statat(&opened, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return None;
    }
    let opened = rustix::fs::openat(
        &opened,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .ok()?;
    let file = fs::File::from(opened);
    if !file.metadata().ok()?.file_type().is_file() {
        return None;
    }
    let mut text = Vec::new();
    file.take(LARGEST_FILE + 1).read_to_end(&mut text).ok()?;
    if u64::try_from(text.len()).ok()? > LARGEST_FILE {
        return None;
    }
    let record: Record = serde_json::from_slice(&text).ok()?;
    sound(&record).ok()?;
    let named = name.strip_suffix(".json")?;
    (named == record.source.name()).then_some(record)
}

/// Whether a process lives, as the node can tell.
pub trait Living {
    /// Whether process `pid`, started at `started` where that's known,
    /// still runs.
    fn lives(&self, pid: u32, started: Option<u64>) -> bool;
}

/// This machine's processes, as its kernel tells them.
pub struct Here;

impl Living for Here {
    fn lives(&self, pid: u32, started: Option<u64>) -> bool {
        let Some(id) = i32::try_from(pid)
            .ok()
            .and_then(rustix::process::Pid::from_raw)
        else {
            return false;
        };
        if rustix::process::test_kill_process(id) == Err(rustix::io::Errno::SRCH) {
            return false;
        }
        same_start(started, started_at(pid))
    }
}

/// Whether a living process whose start is `is` now, where that can be
/// read, is the one a receptor said started at `said`. A start said but
/// unreadable now may be another account's process holding the pid, as
/// macOS keeps some processes' starts from other accounts, so it isn't
/// taken as the receptor. Where no start was said, as on a system that
/// can't say one, its living is all that is known.
fn same_start(said: Option<u64>, is: Option<u64>) -> bool {
    match (said, is) {
        (Some(said), Some(is)) => said == is,
        (Some(_), None) => false,
        (None, _) => true,
    }
}

/// When process `pid` started, or None where it's gone or the system
/// can't say. On Linux it's in clock ticks since boot, as its `stat`
/// tells it: the twentieth field after its name, which is in brackets
/// and may hold spaces or brackets itself. On macOS it's in seconds since
/// the epoch, as libproc tells it.
#[must_use]
pub fn started_at(pid: u32) -> Option<u64> {
    if cfg!(target_os = "linux") {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let (_, after) = stat.rsplit_once(')')?;
        after.split_whitespace().nth(19)?.parse().ok()
    } else {
        started_as_libproc_says(pid)
    }
}

/// When process `pid` started, in seconds since the epoch, as libproc's
/// BSD information for it says, or None where it's gone. `ps` would say
/// the same, but it is setuid and can't run inside a Nix build.
#[cfg(target_os = "macos")]
fn started_as_libproc_says(pid: u32) -> Option<u64> {
    let pid = libc::c_int::try_from(pid).ok()?;
    let size = libc::c_int::try_from(size_of::<libc::proc_bsdinfo>()).ok()?;
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::zeroed();
    #[expect(
        unsafe_code,
        reason = "macOS says when a process started only through libproc"
    )]
    // SAFETY: the buffer is a proc_bsdinfo of exactly the size given, and
    // it is read only once proc_pidinfo says it filled all of it.
    let filled = unsafe {
        let wrote = libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        );
        if wrote == size {
            Some(info.assume_init())
        } else {
            None
        }
    };
    filled.map(|info| info.pbi_start_tvsec)
}

/// None: this system says nowhere when a process started, so its living
/// is all that is known.
#[cfg(not(target_os = "macos"))]
fn started_as_libproc_says(_pid: u32) -> Option<u64> {
    None
}

/// Every receptor `folder` holds for `realm`, by source, each judged as
/// of `now`: one whose process is gone reads `off`, and one late past
/// three of its rounds `failing`. A file of another realm, a malformed
/// one or one being written is left out, and a folder that is a link is
/// left unread. Of `changes` and the sources a table could say, no more
/// are held than a node could ever serve, [`MOST_SAID`]: any name of a
/// source's letters is a file's, so without a bound whatever writes to
/// the folder could have the node hold, judge and tell of as many as
/// there are names. Those `serves` says the node serves are held
/// first, then the first of the rest by name, so files of names its
/// table doesn't say never crowd out a receptor it does serve. What
/// the bound cuts is the keeper's to say ([`keep`]).
pub fn judged(
    folder: &Path,
    realm: &str,
    now: Timestamp,
    living: &impl Living,
    serves: &impl Fn(&Source) -> bool,
) -> BTreeMap<Source, Record> {
    judged_and_cut(folder, realm, now, living, serves).0
}

/// The receptors [`judged`] holds, and the sources its bound cut, in
/// the order it would hold them: none where the folder couldn't be
/// opened or listed whole, which says nothing of what is written
/// there. A file that can't be read is no receptor, whatever kept it
/// from being read, so a judging that read some files and not others
/// cuts as though the others weren't written.
fn judged_and_cut(
    folder: &Path,
    realm: &str,
    now: Timestamp,
    living: &impl Living,
    serves: &impl Fn(&Source) -> bool,
) -> (BTreeMap<Source, Record>, Option<Vec<Source>>) {
    let unread = || (BTreeMap::new(), None);
    let Ok(opened) = opened_folder(folder) else {
        return unread();
    };
    let listed = rustix::fs::Dir::read_from(&opened).and_then(Iterator::collect);
    let Ok::<Vec<_>, _>(files) = listed else {
        return unread();
    };
    let mut held: BTreeMap<Source, Record> = files
        .iter()
        .filter_map(|entry| entry.file_name().to_str().ok().map(str::to_owned))
        .filter(|name| {
            // A JSON file not being staged under a dot-name; each read
            // holds its name to its record's source.
            name.strip_suffix(".json").is_some() && !name.starts_with('.')
        })
        .filter_map(|name| read_at(&opened, &name))
        .filter(|record| record.realm == realm)
        .map(|mut record| {
            record.state = judged_state(&record, now, living);
            (record.source, record)
        })
        .collect();
    let (first, rest): (Vec<Source>, Vec<Source>) = held
        .keys()
        .filter(|source| matches!(source, Source::Said(_)))
        .copied()
        .partition(serves);
    let cut: Vec<Source> = first.into_iter().chain(rest).skip(MOST_SAID).collect();
    for source in &cut {
        held.remove(source);
    }
    (held, Some(cut))
}

/// How many of the sources a bound cut a line names, so whatever
/// writes files to the folder can't lengthen it.
const CUT_NAMED: usize = 3;

/// How long after a line of what the bound cuts the next is said, so
/// whatever writes files to the folder adds the log this line once
/// an hour at most.
const CUT_SAID_EVERY: Duration = Duration::from_secs(60 * 60);

/// What a keeper last said its bound cuts, and when.
#[derive(Debug, Default)]
struct Cuts {
    /// The line last said, until a judging cuts none.
    line: Option<String>,
    /// When a line was last said.
    at: Option<tokio::time::Instant>,
}

impl Cuts {
    /// The line to say `now` of the `cut` a judging made beside the
    /// `held`, where one is due: where it cut any, the line isn't the
    /// one last said since a judging cut none, and none was said
    /// within a [`CUT_SAID_EVERY`]. So a cut that stands is said once,
    /// one that moves or comes again is said as it stands once that
    /// long is by, and a line kept back is said by the first judging
    /// after.
    fn due(
        &mut self,
        held: &BTreeMap<Source, Record>,
        cut: &[Source],
        now: tokio::time::Instant,
    ) -> Option<String> {
        if cut.is_empty() {
            self.line = None;
            return None;
        }
        let line = cut_said(held, cut);
        let rested = (self.at).is_none_or(|at| now.duration_since(at) >= CUT_SAID_EVERY);
        if !rested || self.line.as_ref() == Some(&line) {
            return None;
        }
        self.at = Some(now);
        self.line = Some(line.clone());
        Some(line)
    }
}

/// The line said of what the bound cuts: how many receptors of
/// `changes` and of sources a table could say are written, the `held`
/// and the `cut`, how many of them are left out and the first few by
/// name. Those a node serves are held first and are never more than
/// it holds, so once its table is read each one cut is of a source
/// the table doesn't say, which held would have a line of its own.
fn cut_said(held: &BTreeMap<Source, Record>, cut: &[Source]) -> String {
    let said = (held.keys())
        .filter(|source| matches!(source, Source::Said(_)))
        .count();
    let named: Vec<&str> = cut.iter().take(CUT_NAMED).map(Source::name).collect();
    let more = match cut.len().saturating_sub(CUT_NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let left = if cut.len() == 1 {
        "is left out with no line of its own"
    } else {
        "are left out with no line of their own"
    };
    format!(
        "mycelium: {} receptors of changes and of sources a table could say are written \
         here, more than the {MOST_SAID} a node holds, so {} the table doesn't say {left}: \
         {}{more}",
        said + cut.len(),
        cut.len(),
        named.join(", "),
    )
}

/// The daemon interface's records of `receptors`, those of `machine`,
/// by key, each heard when it last read its source and saying what
/// `counted` says of it: the node's own words, which no file can say.
#[must_use]
pub fn records(
    receptors: &BTreeMap<Source, Record>,
    machine: &str,
    counted: impl Fn(&Source) -> serde_json::Map<String, Value>,
) -> BTreeMap<String, Value> {
    receptors
        .values()
        .map(|record| {
            let mut fields = serde_json::to_value(record).unwrap_or_default();
            fields["machine"] = machine.into();
            if let Value::Object(own) = &mut fields {
                own.extend(counted(&record.source));
            }
            let id = record.source.name();
            let heard = record.read_at.as_millisecond();
            (
                crate::daemon::key(KIND, id),
                crate::daemon::record(KIND, id, heard, fields),
            )
        })
        .collect()
}

/// The receptors a node holds, judged, kept as they change.
pub type Held = Arc<Mutex<BTreeMap<Source, Record>>>;

/// How often a node judges its receptors again with nothing written, so
/// one whose process died or that fell late reads so within this.
const JUDGED_EVERY: Duration = Duration::from_secs(30);

/// How long after a change the node waits for more before reading, so a
/// burst of writes is read once.
const SETTLED_AFTER: Duration = Duration::from_millis(20);

/// Keeps `held` as the receptors of `folder` stand for `realm`, judged
/// each time a file there changes and every [`JUDGED_EVERY`] besides,
/// calling `tell` each time they differ. The folder is made, its owner's
/// alone, where it isn't there, so it can be watched from the start. Each
/// judging reads the disk off the runtime, so a slow disk holds only
/// this. A receptor `serves` says the node serves is held ahead of the
/// others ([`judged`]), asked anew at each judging, and they are judged
/// at once each time `anew` is told, as the node is as it reads its
/// table, so one it comes to serve then is held from then. Files the
/// bound cuts are said in one line of the log: a file past the bound
/// is in no record and has no line of its own, so its reader would
/// else make its rounds unseen. None is said while `table_read` says
/// the node's table isn't, since until then a node serves no source
/// it says, and would name those it goes on to hold. It is asked
/// before and after each judging, and a judging the table was read
/// during is made again, so each is made wholly before the reading
/// or wholly after: the one that first holds what the table says is
/// the one that says what it cuts. The line is said again where it
/// has changed or a judging has cut none since, and never within a
/// [`CUT_SAID_EVERY`] of the last, so whatever writes files adds the
/// log this line no oftener ([`Cuts::due`]). A judging that couldn't
/// open the folder or list it whole says nothing of what is cut and
/// unsays nothing. The line names those cut as that judging found
/// them, which each file's coming and going may move, and what comes
/// and goes between two lines is said by neither.
pub async fn keep(
    folder: PathBuf,
    realm: String,
    held: Held,
    serves: impl Fn(&Source) -> bool + Send + Sync + 'static,
    table_read: impl Fn() -> bool + Send + Sync + 'static,
    anew: Arc<Notify>,
    tell: impl Fn() + Send + 'static,
) {
    let (serves, table_read) = (Arc::new(serves), Arc::new(table_read));
    let making = folder.clone();
    let made = tokio::task::spawn_blocking(move || owned(&making).map(drop))
        .await
        .unwrap_or_else(|_| Err(io::Error::other("making the folder panicked")));
    let (heard, mut changed) = mpsc::unbounded_channel();
    // Without a watch, as on a folder that can't be made, the receptors
    // are still judged each round. The watch lasts as long as this does.
    let _watching = made.ok().and_then(|()| {
        let mut watcher = crate::watching::watcher(move |_: notify::Result<notify::Event>| {
            // Nothing hears this once the node has stopped.
            let _ = heard.send(());
        })
        .ok()?;
        watcher
            .watch(&folder, notify::RecursiveMode::NonRecursive)
            .ok()?;
        Some(watcher)
    });
    // The first judging is the loop's own and the table's reading asks
    // the next, so the first round falls due a whole [`JUDGED_EVERY`]
    // on: one due at once would be a third judging as a node starts,
    // run beside the table's reading.
    let first = tokio::time::Instant::now() + JUDGED_EVERY;
    let mut rounds = tokio::time::interval_at(first, JUDGED_EVERY);
    let mut cuts = Cuts::default();
    loop {
        let (reading, of, serves) = (folder.clone(), realm.clone(), Arc::clone(&serves));
        let asked = Arc::clone(&table_read);
        let read = tokio::task::spawn_blocking(move || {
            let before = asked();
            let judged = judged_and_cut(&reading, &of, Timestamp::now(), &Here, &*serves);
            (judged, before, asked())
        });
        // A judging that panicked leaves the receptors as last judged,
        // to be judged again next round.
        if let Ok(((now, cut), before, after)) = read.await {
            if before != after {
                continue;
            }
            let cut = cut.filter(|_| after);
            let due = cut.and_then(|cut| cuts.due(&now, &cut, tokio::time::Instant::now()));
            if let Some(line) = due {
                said!("{line}");
            }
            let mut held = held.lock().unwrap_or_else(PoisonError::into_inner);
            if *held != now {
                *held = now;
                tell();
            }
        }
        tokio::select! {
            _ = rounds.tick() => {}
            () = anew.notified() => {}
            Some(()) = changed.recv() => {
                tokio::time::sleep(SETTLED_AFTER).await;
                while changed.try_recv().is_ok() {}
            }
        }
    }
}

/// How `record` stands as of `now`, whatever it says.
fn judged_state(record: &Record, now: Timestamp, living: &impl Living) -> State {
    if !living.lives(record.pid, record.started) {
        return State::Off;
    }
    let late = i64::from(record.every) * i64::from(LATE_AFTER_ROUNDS);
    if now.as_second() - record.read_at.as_second() > late {
        return State::Failing;
    }
    record.state
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    /// Every process lives, or none does.
    struct Lives(bool);

    impl Living for Lives {
        fn lives(&self, _: u32, _: Option<u64>) -> bool {
            self.0
        }
    }

    fn at(text: &str) -> Timestamp {
        text.parse().expect("a time")
    }

    /// `record` written as one whose process lives.
    fn write(folder: &Path, realm: &str, record: Record) -> io::Result<PathBuf> {
        super::write(folder, realm, record, &Lives(true))
    }

    /// What `folder` holds as a node whose table says no source judges
    /// it: one that serves `changes` alone of those a table could say.
    fn judged(
        folder: &Path,
        realm: &str,
        now: Timestamp,
        living: &impl Living,
    ) -> BTreeMap<Source, Record> {
        super::judged(folder, realm, now, living, &|source| {
            source.name() == "changes"
        })
    }

    /// What `folder` holds for the work realm, judged in a thread of its
    /// own, or none where that doesn't end within a few seconds.
    fn judged_soon(folder: &Path) -> Option<BTreeMap<Source, Record>> {
        let (done, ended) = std::sync::mpsc::channel();
        let folder = folder.to_owned();
        std::thread::spawn(move || {
            // Nothing hears this once the test has given up waiting.
            let _ = done.send(judged(
                &folder,
                "work",
                at("2026-11-15T19:11:00Z"),
                &Lives(true),
            ));
        });
        ended.recv_timeout(Duration::from_secs(5)).ok()
    }

    fn slack() -> Record {
        Record {
            source: Source::Slack,
            realm: "work".to_owned(),
            state: State::Reading,
            since: at("2026-11-15T19:00:00Z"),
            read_at: at("2026-11-15T19:10:00Z"),
            every: 300,
            pid: 4242,
            started: Some(700),
            counts: Counts {
                hour: 2,
                today: 5,
                addressed: 1,
            },
        }
    }

    /// A record as [`slack`]'s, of the source `name` names.
    fn of(name: &str) -> Record {
        Record {
            source: Source::of(name).expect("a receptor's source"),
            ..slack()
        }
    }

    #[test]
    fn a_receptor_may_be_of_changes_or_of_a_source_a_table_could_say() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        for name in ["changes", "threads"] {
            let path = write(&folder, "work", of(name)).expect("written");
            assert_eq!(path, folder.join(format!("{name}.json")));
        }
        let read = judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true));
        let sources: Vec<String> = read.keys().map(|each| each.name().to_owned()).collect();
        assert_eq!(
            sources,
            ["changes", "threads"],
            "each is read back by its own name"
        );
        assert_eq!(
            Source::of("slack"),
            Some(Source::Slack),
            "one of the seven is itself"
        );
        for none in [
            "",
            "Threads",
            "thread-s",
            "threads2",
            "abcdefghijklmnopq",
            "sensed",
        ] {
            assert_eq!(Source::of(none), None, "{none:?} is no receptor's source");
        }
        assert_eq!(
            Source::named("changes"),
            None,
            "and only the seven are named as sources that speak"
        );
    }

    #[test]
    fn a_source_is_named_as_a_unit_s_is_and_never_as_the_node_speaks() {
        for name in [
            "a",
            "abcdefghijklmnop",
            "threads",
            "changes",
            "",
            "Threads",
            "thread-s",
            "abcdefghijklmnopq",
        ] {
            assert_eq!(
                Source::of(name).is_some(),
                crate::sense::source(name).is_ok(),
                "{name:?}: a receptor is of what a unit may open with, and of nothing else"
            );
        }
        for own in ["sensed", "mycelium", "node"] {
            assert_eq!(
                Source::of(own),
                None,
                "{own} is where the tray rests or a name the node itself speaks as"
            );
        }
    }

    #[test]
    fn no_more_receptors_of_said_sources_are_held_than_a_table_could_say() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        write(&folder, "work", slack()).expect("written");
        // The most a node could serve: each source its table may say,
        // and `changes`.
        let most = crate::sense::sources::MOST_SOURCES + 1;
        let names: Vec<String> = ('a'..='z')
            .map(|letter| format!("pigeon{letter}"))
            .collect();
        for name in &names {
            write(&folder, "work", of(name)).expect("written");
        }
        let read = judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true));
        let held: Vec<&str> = read.keys().map(Source::name).collect();
        let kept: Vec<&str> = std::iter::once("slack")
            .chain(names.iter().take(most).map(|name| &name[..]))
            .collect();
        assert_eq!(
            held, kept,
            "so files planted in the folder hold the node to no more than that, the first by \
             name kept, and one of the seven is held whatever is planted beside it"
        );
        let last = Source::of("pigeonz").expect("a receptor's source");
        let read = super::judged(
            &folder,
            "work",
            at("2026-11-15T19:11:00Z"),
            &Lives(true),
            &|source| *source == last,
        );
        let held: Vec<&str> = read.keys().map(Source::name).collect();
        let kept: Vec<&str> = std::iter::once("slack")
            .chain(names.iter().take(most - 1).map(|name| &name[..]))
            .chain(["pigeonz"])
            .collect();
        assert_eq!(
            held, kept,
            "one the node serves is held ahead of the rest, however late its name sorts, \
             and no more are held for it"
        );
        // Another folder: as many names ahead of `changes` as a node
        // holds, then it, and two that sort after every other.
        let state = tempfile::tempdir().expect("a folder");
        let folder = super::folder(state.path());
        let ahead: Vec<String> = ('a'..='z')
            .map(|letter| format!("a{letter}"))
            .take(most)
            .collect();
        let after = ["changes", "pigeony", "pigeonz"];
        for name in ahead.iter().map(|name| &name[..]).chain(after) {
            write(&folder, "work", of(name)).expect("written");
        }
        let held = |serves: &dyn Fn(&Source) -> bool| -> Vec<String> {
            let now = at("2026-11-15T19:11:00Z");
            super::judged(&folder, "work", now, &Lives(true), &serves)
                .keys()
                .map(|source| source.name().to_owned())
                .collect()
        };
        let first = |served: &[&str]| -> Vec<String> {
            let room = most - served.len();
            let mut kept: Vec<String> = ahead[..room].to_vec();
            kept.extend(served.iter().map(|&name| name.to_owned()));
            kept
        };
        assert_eq!(
            judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true))
                .keys()
                .map(Source::name)
                .collect::<Vec<_>>(),
            first(&["changes"]),
            "a node whose table says no source holds its own, `changes`, whatever is \
             named ahead of it"
        );
        assert_eq!(
            held(&|source| after.contains(&source.name())),
            first(&after),
            "each of several it serves is held, and the rest only in the room they leave"
        );
        let unserved = &ahead[..after.len()];
        assert_eq!(
            held(&|source| !unserved.iter().any(|name| name == source.name())),
            ahead[after.len()..]
                .iter()
                .cloned()
                .chain(after.map(str::to_owned))
                .collect::<Vec<_>>(),
            "where it serves as many as it holds, none it doesn't serve is held at all"
        );
        assert_eq!(
            held(&|_| true),
            ahead,
            "and were it to serve more than it could hold, the first of those by name are \
             held and no more, so the bound stands whatever is served"
        );
    }

    /// Waits, a telling at a time, until `held` holds just `these`.
    async fn holds(held: &Held, told: &mut mpsc::UnboundedReceiver<()>, these: &[String]) {
        loop {
            let names: Vec<String> = (held.lock().expect("the receptors").keys())
                .map(|source| source.name().to_owned())
                .collect();
            if names == these {
                return;
            }
            let heard = tokio::time::timeout(Duration::from_secs(5), told.recv()).await;
            assert_eq!(
                heard,
                Ok(Some(())),
                "the keeper comes to hold {these:?}, holding {names:?}"
            );
        }
    }

    /// A keeper's node as to its table: what has the keeper judge
    /// anew, and whether the table is read.
    #[derive(Clone, Default)]
    struct Table {
        anew: Arc<Notify>,
        read: Arc<std::sync::atomic::AtomicBool>,
    }

    impl Table {
        /// Has the keeper judge its receptors again.
        fn again(&self) {
            self.anew.notify_one();
        }

        /// As a node reads its table: it is read from here on, and
        /// the receptors are judged again.
        fn read(&self) {
            self.read.store(true, std::sync::atomic::Ordering::SeqCst);
            self.anew.notify_one();
        }

        /// Whether it is read.
        fn is_read(&self) -> bool {
            self.read.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    /// What a keeper holds, its node's table, what hears each telling,
    /// and the keeper.
    type Kept = (
        Held,
        Table,
        mpsc::UnboundedReceiver<()>,
        tokio::task::JoinHandle<()>,
    );

    /// A keeper over `folder` that serves no source.
    fn kept(folder: &Path) -> Kept {
        kept_serving(folder, &[])
    }

    /// A keeper over `folder` that serves the sources `named` once its
    /// table is read.
    fn kept_serving(folder: &Path, named: &'static [&'static str]) -> Kept {
        let (held, table) = (Held::default(), Table::default());
        let (tells, told) = mpsc::unbounded_channel();
        let serving = table.clone();
        let keeping = tokio::spawn(keep(
            folder.to_owned(),
            "work".to_owned(),
            Arc::clone(&held),
            move |source| serving.is_read() && named.contains(&source.name()),
            {
                let table = table.clone();
                move || table.is_read()
            },
            Arc::clone(&table.anew),
            move || {
                // Nothing hears this once the case is over.
                let _ = tells.send(());
            },
        ));
        (held, table, told, keeping)
    }

    /// The lines said of what the bound cuts.
    fn cut_lines() -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.contains("more than the 17 a node holds"))
            .collect()
    }

    /// The names `pigeona` to `pigeonz`, and how many of them a node
    /// holds.
    fn pigeons() -> (Vec<String>, usize) {
        let names = ('a'..='z').map(|letter| format!("pigeon{letter}"));
        (names.collect(), crate::sense::sources::MOST_SOURCES + 1)
    }

    /// The names `ahead`, then `rest`.
    fn with(ahead: &[&str], rest: &[String]) -> Vec<String> {
        (ahead.iter().map(|name| (*name).to_owned()))
            .chain(rest.iter().cloned())
            .collect()
    }

    /// Takes the receptor of `name` out of `folder`.
    fn gone(folder: &Path, name: &str) {
        fs::remove_file(file(folder, Source::of(name).expect("a source"))).expect("gone");
    }

    /// The sources `names` name.
    fn sources(names: &[&str]) -> Vec<Source> {
        (names.iter())
            .map(|name| Source::of(name).expect("a source"))
            .collect()
    }

    /// A receptor of each of `names`, as a judging holds them.
    fn held_of(names: &[String]) -> BTreeMap<Source, Record> {
        (names.iter())
            .map(|name| of(name))
            .map(|record| (record.source, record))
            .collect()
    }

    /// Has an hour go by on the keeper's clock, with no waiting. The
    /// keeper then makes at once the rounds that fell due in it, so a
    /// case says nothing of which judging says a line after.
    async fn an_hour_on() {
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(60 * 60)).await;
        tokio::time::resume();
    }

    /// A keeper over a folder of the first `written` pigeons, once it
    /// has first judged them, its table unread, with the folder and
    /// the place that holds it, which goes when dropped.
    async fn kept_over(written: usize) -> (tempfile::TempDir, PathBuf, Kept) {
        let (names, most) = pigeons();
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        for name in &names[..written] {
            write(&folder, "work", of(name)).expect("written");
        }
        let (held, table, mut told, keeping) = kept(&folder);
        holds(&held, &mut told, &names[..most]).await;
        (state, folder, (held, table, told, keeping))
    }

    #[tokio::test]
    async fn files_the_bound_cuts_are_said_once_the_node_has_read_its_table() {
        let (names, most) = pigeons();
        // Two more than a node holds, written before it first judges,
        // the last two of sources its table says.
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        for name in &names[..most + 2] {
            write(&folder, "work", of(name)).expect("written");
        }
        let (held, table, mut told, keeping) = kept_serving(&folder, &["pigeonr", "pigeons"]);
        holds(&held, &mut told, &names[..most]).await;
        // Its table unread yet, a file goes and the keeper is told to
        // judge again, and the file comes back.
        gone(&folder, "pigeona");
        table.again();
        holds(&held, &mut told, &names[1..=most]).await;
        write(&folder, "work", of("pigeona")).expect("written");
        holds(&held, &mut told, &names[..most]).await;
        assert_eq!(
            cut_lines(),
            Vec::<String>::new(),
            "its table unread, a node says nothing of the files past the most it holds, \
             whatever has them judged again: it would name those it goes on to serve"
        );
        // As a node reads its table: it serves the two from here on,
        // and has its receptors judged again.
        table.read();
        let served: Vec<String> = (names[..most - 2].iter())
            .chain(&names[most..most + 2])
            .cloned()
            .collect();
        holds(&held, &mut told, &served).await;
        assert_eq!(
            cut_lines(),
            [
                "mycelium: 19 receptors of changes and of sources a table could say are \
                 written here, more than the 17 a node holds, so 2 the table doesn't say \
                 are left out with no line of their own: pigeonp, pigeonq"
            ],
            "its table read, the files it leaves out are said, how many and which, and \
             none of them is one it serves"
        );
        keeping.abort();
    }

    #[tokio::test]
    async fn what_the_bound_cuts_is_said_at_most_once_an_hour_however_files_come_and_go() {
        let (names, most) = pigeons();
        let (_state, folder, (held, table, mut told, keeping)) = kept_over(most + 2).await;
        // Its table read, and one more written that sorts ahead of
        // every other, so the judging the reading asks for is told of.
        table.read();
        write(&folder, "work", of("aa")).expect("written");
        holds(&held, &mut told, &with(&["aa"], &names[..most - 1])).await;
        let first = "mycelium: 20 receptors of changes and of sources a table could say are \
                     written here, more than the 17 a node holds, so 3 the table doesn't \
                     say are left out with no line of their own: pigeonq, pigeonr, pigeons";
        assert_eq!(
            cut_lines(),
            [first],
            "three left out are each named, and none counted beside them"
        );
        // What is cut moves: one held goes, so one fewer is cut.
        gone(&folder, "aa");
        table.again();
        holds(&held, &mut told, &names[..most]).await;
        // Two more go, so nothing is cut, and one comes, so one is.
        for name in &names[..2] {
            gone(&folder, name);
        }
        table.again();
        holds(&held, &mut told, &names[2..most + 2]).await;
        write(&folder, "work", of("aa")).expect("written");
        table.again();
        holds(&held, &mut told, &with(&["aa"], &names[2..=most])).await;
        assert_eq!(
            cut_lines(),
            [first],
            "within the hour nothing more is said, however what is cut moves and however \
             often the folder goes within the bound and past it again, so what writes \
             files there adds this line no oftener"
        );
        keeping.abort();
    }

    #[test]
    fn a_cut_that_stands_is_said_once_and_one_that_comes_again_is_said_again() {
        let (names, most) = pigeons();
        let (held, cut) = (held_of(&names[..most]), sources(&["pigeonr", "pigeons"]));
        let (mut cuts, began) = (Cuts::default(), tokio::time::Instant::now());
        let line = cuts.due(&held, &cut, began);
        assert_eq!(
            line.as_deref(),
            Some(
                "mycelium: 19 receptors of changes and of sources a table could say are \
                 written here, more than the 17 a node holds, so 2 the table doesn't say \
                 are left out with no line of their own: pigeonr, pigeons"
            ),
            "the first cut a judging makes is said"
        );
        let later = began + CUT_SAID_EVERY;
        assert_eq!(
            cuts.due(&held, &cut, later),
            None,
            "a cut that stands is said once, however long it stands"
        );
        assert_eq!(
            cuts.due(&held, &[], later),
            None,
            "a judging that cut none says nothing"
        );
        assert_eq!(
            cuts.due(&held, &cut, later),
            line,
            "the same cut come again once a judging cut none is said again, as it was"
        );
    }

    #[test]
    fn no_line_is_said_within_an_hour_of_the_last_and_one_kept_back_is_said_after() {
        let (names, most) = pigeons();
        let held = held_of(&names[..most]);
        let cut = sources(&["pigeonr", "pigeons", "pigeont"]);
        let (mut cuts, began) = (Cuts::default(), tokio::time::Instant::now());
        let (hour, short) = (CUT_SAID_EVERY, Duration::from_millis(1));
        let mut said = |many: usize, at| cuts.due(&held, &cut[..many], at).is_some();
        assert!(said(1, began), "the first cut is said");
        assert!(
            !said(2, began + hour - short),
            "a cut that moved isn't said within an hour of the last line"
        );
        assert!(
            said(2, began + hour),
            "the line kept back is said by the first judging an hour on"
        );
        assert!(
            !said(3, began + hour + short),
            "the hour runs from the line last said, so a third isn't said just after it"
        );
        assert!(
            !said(3, began + hour + hour - short),
            "nor at any time within an hour of the second"
        );
        assert!(
            said(3, began + hour + hour),
            "and is said an hour after the second"
        );
    }

    #[test]
    fn the_line_counts_receptors_of_changes_and_of_table_sources_and_no_other() {
        let mut held = held_of(&["changes".to_owned(), "pigeona".to_owned()]);
        for source in [Source::Mail, Source::Slack] {
            held.insert(source, Record { source, ..slack() });
        }
        assert_eq!(
            cut_said(&held, &sources(&["pigeonq"])),
            "mycelium: 3 receptors of changes and of sources a table could say are written \
             here, more than the 17 a node holds, so 1 the table doesn't say is left out \
             with no line of its own: pigeonq",
            "the one of changes and the one a table could say are counted with the one \
             cut, and those of mail and of Slack aren't"
        );
    }

    #[test]
    fn a_folder_that_isnt_there_is_judged_unread_and_one_within_the_bound_cuts_none() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        let cut = || {
            let now = at("2026-11-15T19:11:00Z");
            judged_and_cut(&folder, "work", now, &Lives(true), &|_| false).1
        };
        assert_eq!(
            cut(),
            None,
            "a folder that can't be opened says nothing of what is cut"
        );
        write(&folder, "work", of("pigeona")).expect("written");
        assert_eq!(
            cut(),
            Some(Vec::new()),
            "one read whole and within the bound cuts none"
        );
    }

    #[tokio::test]
    async fn a_folder_that_cant_be_read_unsays_nothing_of_what_the_bound_cuts() {
        let (names, most) = pigeons();
        let (state, folder, (held, table, mut told, keeping)) = kept_over(most + 3).await;
        table.read();
        write(&folder, "work", of("aa")).expect("written");
        let all = with(&["aa"], &names[..most - 1]);
        holds(&held, &mut told, &all).await;
        let line = "mycelium: 21 receptors of changes and of sources a table could say are \
                    written here, more than the 17 a node holds, so 4 the table doesn't \
                    say are left out with no line of their own: pigeonq, pigeonr, pigeons \
                    and 1 more";
        assert_eq!(
            cut_lines(),
            [line],
            "a line names three of those left out and counts the rest, so what writes \
             files can't lengthen it"
        );
        // The folder goes, so a judging reads none, and an hour on it
        // is back as it was.
        let away = state.path().join("away");
        fs::rename(&folder, &away).expect("moved away");
        table.again();
        holds(&held, &mut told, &[]).await;
        an_hour_on().await;
        fs::rename(&away, &folder).expect("moved back");
        table.again();
        holds(&held, &mut told, &all).await;
        assert_eq!(
            cut_lines(),
            [line],
            "a judging that read no folder isn't one that left none out, so what was \
             said isn't said again for it"
        );
        keeping.abort();
    }

    #[test]
    fn a_record_says_how_many_units_are_wanted_of_it_by_the_nodes_count_alone() {
        let mail = Record {
            source: Source::Mail,
            ..slack()
        };
        let receptors = BTreeMap::from([(Source::Slack, slack()), (Source::Mail, mail)]);
        let wanted = |source: &Source| match source {
            Source::Slack => [("wanted".to_owned(), 2.into())].into_iter().collect(),
            _ => serde_json::Map::new(),
        };
        let served = records(&receptors, "kestrel", wanted);
        let said: Vec<(&str, Option<&Value>)> = served
            .iter()
            .map(|(key, record)| (key.as_str(), record.get("wanted")))
            .collect();
        assert_eq!(
            said,
            [
                ("receptor:mail", None),
                ("receptor:slack", Some(&Value::from(2)))
            ],
            "the node's count is said where it has one, and no count where it has none"
        );
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        write(&folder, "work", slack()).expect("written");
        assert_eq!(
            judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true)).len(),
            1,
            "the record as its receptor writes it is read"
        );
        let mut planted = serde_json::to_value(slack()).expect("json");
        planted["wanted"] = 9.into();
        fs::write(folder.join("slack.json"), planted.to_string()).expect("planted");
        assert!(
            judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true)).is_empty(),
            "a file that says the count itself is malformed"
        );
    }

    #[test]
    fn a_receptor_is_written_its_owners_alone_and_read_back_as_it_stands() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        let path = write(&folder, "work", slack()).expect("written");
        assert_eq!(path, folder.join("slack.json"));
        let mode = |path: &Path| fs::metadata(path).expect("there").permissions().mode() & 0o777;
        assert_eq!(mode(&folder), 0o700, "the folder is its owner's alone");
        assert_eq!(mode(&path), 0o600, "the file is its owner's alone");
        let read = judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true));
        assert_eq!(read.get(&Source::Slack), Some(&slack()));
        let left: Vec<_> = fs::read_dir(&folder).expect("listed").flatten().collect();
        assert_eq!(left.len(), 1, "nothing staged is left behind");
    }

    #[test]
    fn a_field_the_record_doesnt_name_is_refused_as_it_is_read() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        write(&folder, "work", slack()).expect("written");
        let mut planted: Value =
            serde_json::from_slice(&fs::read(folder.join("slack.json")).expect("read"))
                .expect("json");
        planted["channel"] = "#kestrel-talk".into();
        fs::write(folder.join("slack.json"), planted.to_string()).expect("planted");
        assert!(
            judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true)).is_empty(),
            "a channel's name planted in the file drops it"
        );
        let mut subject = serde_json::to_value(slack()).expect("json");
        subject["counts"]["subject"] = "Your sign-in code".into();
        fs::write(folder.join("slack.json"), subject.to_string()).expect("planted");
        assert!(
            judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true)).is_empty(),
            "a subject planted among the counts drops it"
        );
    }

    #[test]
    fn a_word_no_field_takes_is_refused_as_it_is_read() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        fs::create_dir_all(&folder).expect("made");
        for (field, word) in [("source", "#kestrel-talk"), ("state", "from Skiff")] {
            let mut bad = serde_json::to_value(slack()).expect("json");
            bad[field] = word.into();
            fs::write(folder.join("slack.json"), bad.to_string()).expect("planted");
            assert!(
                judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true)).is_empty(),
                "{field} {word:?} drops it"
            );
        }
    }

    #[test]
    fn a_file_named_for_another_source_or_being_written_is_left_out() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        fs::create_dir_all(&folder).expect("made");
        let text = serde_json::to_string(&slack()).expect("json");
        fs::write(folder.join("mail.json"), &text).expect("written");
        fs::write(folder.join(".slack.json"), &text).expect("written");
        assert!(judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true)).is_empty());
    }

    #[test]
    fn another_realms_receptor_is_refused_as_written_and_dropped_as_read() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        let mut personal = slack();
        personal.realm = "personal".to_owned();
        let refused = write(&folder, "work", personal.clone()).expect_err("refused");
        assert_eq!(refused.kind(), io::ErrorKind::InvalidInput);
        fs::create_dir_all(&folder).expect("made");
        fs::write(
            folder.join("slack.json"),
            serde_json::to_string(&personal).expect("json"),
        )
        .expect("planted");
        assert!(
            judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true)).is_empty(),
            "the work realm's node serves no personal receptor"
        );
        assert_eq!(
            judged(
                &folder,
                "personal",
                at("2026-11-15T19:11:00Z"),
                &Lives(true)
            )
            .len(),
            1,
            "its own realm's does"
        );
    }

    #[test]
    fn counts_that_cant_be_and_rounds_out_of_reach_are_refused() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        let mut more = slack();
        more.counts.addressed = 9;
        assert!(
            write(&folder, "work", more).is_err(),
            "more addressed than today"
        );
        let mut never = slack();
        never.every = 0;
        assert!(write(&folder, "work", never).is_err(), "a round of no time");
        let mut rarely = slack();
        rarely.every = LONGEST_ROUND_SECS + 1;
        assert!(
            write(&folder, "work", rarely).is_err(),
            "a round past a day"
        );
    }

    #[test]
    fn counts_that_cant_be_and_rounds_out_of_reach_are_dropped_as_read() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        fs::create_dir_all(&folder).expect("made");
        for (field, value) in [
            ("/counts/addressed", 9),
            ("/counts/hour", 9),
            ("/every", 0),
            ("/every", LONGEST_ROUND_SECS + 1),
        ] {
            let mut bad = serde_json::to_value(slack()).expect("json");
            *bad.pointer_mut(field).expect("a field") = value.into();
            fs::write(folder.join("slack.json"), bad.to_string()).expect("planted");
            assert!(
                judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true)).is_empty(),
                "{field} {value} drops it"
            );
        }
    }

    #[test]
    fn a_process_that_isnt_running_is_refused_as_written() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        let refused = super::write(&folder, "work", slack(), &Lives(false)).expect_err("refused");
        assert_eq!(refused.kind(), io::ErrorKind::InvalidInput);
        assert!(
            !file(&folder, Source::Slack).exists(),
            "nothing was written"
        );
    }

    #[test]
    fn a_file_linked_from_elsewhere_is_dropped() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        let elsewhere = state.path().join("elsewhere.json");
        fs::create_dir_all(&folder).expect("made");
        fs::write(&elsewhere, serde_json::to_vec(&slack()).expect("json")).expect("written");
        std::os::unix::fs::symlink(&elsewhere, folder.join("slack.json")).expect("linked");
        assert_eq!(judged_soon(&folder), Some(BTreeMap::new()));
    }

    #[test]
    fn a_pipe_is_dropped_without_waiting_on_it() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        fs::create_dir_all(&folder).expect("made");
        // The program rather than rustix's mknodat, which macOS doesn't
        // have, and libc's mkfifo would need the unsafe code this crate
        // denies.
        let made = std::process::Command::new("mkfifo")
            .arg(folder.join("slack.json"))
            .status()
            .expect("mkfifo ran");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        assert_eq!(
            judged_soon(&folder),
            Some(BTreeMap::new()),
            "judged at once, and without it"
        );
    }

    #[test]
    fn a_file_larger_than_a_record_could_be_is_dropped() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        fs::create_dir_all(&folder).expect("made");
        let mut text = serde_json::to_vec(&slack()).expect("json");
        text.resize(8192, b' ');
        fs::write(folder.join("slack.json"), text).expect("written");
        assert_eq!(judged_soon(&folder), Some(BTreeMap::new()));
    }

    #[test]
    fn a_staged_name_linked_elsewhere_isnt_written_through() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        let elsewhere = state.path().join("elsewhere");
        fs::create_dir_all(&folder).expect("made");
        fs::write(&elsewhere, "kept").expect("written");
        let staged = folder.join(format!(".slack.{}", std::process::id()));
        std::os::unix::fs::symlink(&elsewhere, &staged).expect("linked");
        write(&folder, "work", slack()).expect("written");
        assert_eq!(fs::read_to_string(&elsewhere).expect("read"), "kept");
        assert!(!staged.exists(), "nothing staged is left behind");
    }

    #[test]
    fn a_folder_linked_from_elsewhere_is_refused_and_left_unread() {
        let state = tempfile::tempdir().expect("a folder");
        let elsewhere = state.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("made");
        fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o755)).expect("opened");
        fs::write(
            elsewhere.join("slack.json"),
            serde_json::to_vec(&slack()).expect("json"),
        )
        .expect("written");
        let folder = folder(state.path());
        std::os::unix::fs::symlink(&elsewhere, &folder).expect("linked");
        assert!(write(&folder, "work", slack()).is_err(), "refused");
        let mode = fs::metadata(&elsewhere)
            .expect("there")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o755, "its mode is left as it was");
        assert_eq!(judged_soon(&folder), Some(BTreeMap::new()));
    }

    #[test]
    fn a_receptor_whose_process_is_gone_reads_off_and_one_late_failing() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        write(&folder, "work", slack()).expect("written");
        let state_at = |now: &str, lives: bool| {
            judged(&folder, "work", at(now), &Lives(lives))[&Source::Slack].state
        };
        assert_eq!(state_at("2026-11-15T19:11:00Z", false), State::Off);
        assert_eq!(
            state_at("2026-11-15T19:24:00Z", true),
            State::Reading,
            "two rounds late"
        );
        assert_eq!(
            state_at("2026-11-15T19:26:00Z", true),
            State::Failing,
            "past three"
        );
    }

    #[test]
    fn its_since_stays_while_one_process_keeps_it_and_starts_again_with_another() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        write(&folder, "work", slack()).expect("written");
        let mut next = slack();
        next.since = at("2026-11-15T19:15:00Z");
        next.read_at = at("2026-11-15T19:15:00Z");
        write(&folder, "work", next.clone()).expect("written");
        let since = |folder: &Path| {
            judged(folder, "work", at("2026-11-15T19:16:00Z"), &Lives(true))[&Source::Slack].since
        };
        assert_eq!(since(&folder), at("2026-11-15T19:00:00Z"));
        next.pid = 4343;
        write(&folder, "work", next).expect("written");
        assert_eq!(since(&folder), at("2026-11-15T19:15:00Z"));
    }

    #[test]
    fn a_process_gone_has_no_start_and_lives_no_more() {
        let mut child = std::process::Command::new("true")
            .spawn()
            .expect("a process to end");
        let pid = child.id();
        let started = started_at(pid);
        child.wait().expect("it ends");
        assert_eq!(started_at(pid), None, "a pid gone has no start");
        assert!(!Here.lives(pid, started), "a pid gone lives no more");
    }

    #[test]
    fn this_process_lives_here_and_one_started_otherwise_doesnt() {
        let me = std::process::id();
        if cfg!(any(target_os = "linux", target_os = "macos")) {
            assert!(started_at(me).is_some(), "this process's start is known");
        }
        assert!(Here.lives(me, started_at(me)));
        if let Some(started) = started_at(me) {
            assert!(!Here.lives(me, Some(started + 1)), "a pid used again");
        }
    }

    #[test]
    fn a_start_said_is_held_to_the_start_read_and_one_unreadable_isnt_the_receptor() {
        assert!(same_start(Some(700), Some(700)), "the same start");
        assert!(!same_start(Some(700), Some(701)), "another start");
        assert!(
            !same_start(Some(700), None),
            "a start said but unreadable now may be another account's process"
        );
        assert!(
            same_start(None, Some(700)) && same_start(None, None),
            "no start said leaves living all that is known"
        );
    }

    /// A file `name` planted in `folder`, last written `ago` before now.
    fn planted(folder: &Path, name: &str, ago: Duration) -> PathBuf {
        let path = folder.join(name);
        fs::write(&path, "half").expect("planted");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(SystemTime::now() - ago))
            .expect("aged");
        path
    }

    /// `path` itself, a link or a folder too, made to read as last
    /// written in 1970.
    fn long_ago(path: &Path) {
        let then = rustix::fs::Timespec {
            tv_sec: 1,
            tv_nsec: 0,
        };
        let times = rustix::fs::Timestamps {
            last_access: then,
            last_modification: then,
        };
        rustix::fs::utimensat(rustix::fs::CWD, path, &times, AtFlags::SYMLINK_NOFOLLOW)
            .expect("aged");
    }

    #[test]
    fn a_write_takes_the_names_writers_stopped_long_ago_staged_and_no_other() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        fs::create_dir_all(&folder).expect("made");
        let minute = Duration::from_secs(60);
        let me = std::process::id();
        // Either side of the ten minutes a staged name stands for.
        let stopped = planted(&folder, &format!(".slack.{}", me + 1), 11 * minute);
        let at_work = planted(&folder, &format!(".slack.{}", me + 2), 9 * minute);
        // Staged for a file this write isn't of: a source no longer
        // read is never written again to take its own.
        let anothers = planted(&folder, &format!(".mail.{}", me + 1), 60 * minute);
        let its_items = planted(
            &folder,
            &format!(".slack.items.json.{}", me + 1),
            60 * minute,
        );
        // No staged name: a kept file, and a dot-name ending in no
        // process's number.
        let kept = planted(&folder, "mail.json", 60 * minute);
        let unstaged = planted(&folder, ".slack.kept", 60 * minute);
        // A link at a staged name, itself staged long ago, to a file
        // outside the folder written just now; and one made just now
        // to a file written long ago: a link's own age decides.
        let elsewhere = planted(state.path(), "elsewhere", Duration::ZERO);
        let linked = folder.join(format!(".slack.{}", me + 3));
        std::os::unix::fs::symlink(&elsewhere, &linked).expect("linked");
        long_ago(&linked);
        let long_written = planted(state.path(), "long-written", 60 * minute);
        let new_link = folder.join(format!(".slack.{}", me + 6));
        std::os::unix::fs::symlink(&long_written, &new_link).expect("linked");
        // A folder at one, which no writer makes.
        let a_folder = folder.join(format!(".slack.{}", me + 4));
        fs::create_dir(&a_folder).expect("made");
        long_ago(&a_folder);
        // One written an hour ahead of this clock, as after a clock set
        // back.
        let ahead = planted(&folder, &format!(".slack.{}", me + 5), Duration::ZERO);
        let now = fs::metadata(&ahead)
            .and_then(|file| file.modified())
            .expect("read");
        fs::File::options()
            .write(true)
            .open(&ahead)
            .and_then(|file| file.set_modified(now + 60 * minute))
            .expect("set ahead");

        write(&folder, "work", slack()).expect("written");
        assert!(
            !stopped.exists(),
            "a name staged eleven minutes ago was left"
        );
        assert!(at_work.exists(), "a name staged nine minutes ago was taken");
        assert!(
            !anothers.exists(),
            "a name staged long ago for another file was left"
        );
        assert!(
            !its_items.exists(),
            "a name staged long ago for its items was left"
        );
        assert!(kept.exists(), "a kept file was taken");
        assert!(unstaged.exists(), "a name no writer stages was taken");
        assert!(
            fs::symlink_metadata(&linked).is_err(),
            "a link staged long ago was left"
        );
        assert_eq!(
            fs::read_to_string(&elsewhere).expect("there"),
            "half",
            "what a staged link named was touched"
        );
        assert!(
            fs::symlink_metadata(&new_link).is_ok(),
            "a link staged just now was taken for the age of what it names"
        );
        assert!(a_folder.is_dir(), "a folder at a staged name was taken");
        assert!(
            ahead.exists(),
            "a name written ahead of the clock was taken"
        );
        let read = judged(&folder, "work", at("2026-11-15T19:11:00Z"), &Lives(true));
        assert_eq!(read.get(&Source::Slack), Some(&slack()));
    }

    #[test]
    fn a_write_takes_only_the_shapes_a_writer_stages() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        fs::create_dir_all(&folder).expect("made");
        let hour = Duration::from_secs(3600);
        // Both shapes, of a source no build reads any longer.
        let staged =
            [".retired.71", ".retired.items.json.71"].map(|name| planted(&folder, name, hour));
        // As old, and no shape a writer stages: no dot before, no
        // source, no number or not a number, a word between, and a
        // source that isn't lowercase letters alone.
        let others = [
            "slack.71",
            "..71",
            "..items.json.71",
            ".slack.",
            ".slack.7a",
            ".slack.old.71",
            ".slack.items.71",
            ".items.json.71",
            ".Slack.71",
            ".slack-old.71",
            ".slack2.71",
        ]
        .map(|name| planted(&folder, name, hour));

        write(&folder, "work", slack()).expect("written");
        for path in &staged {
            assert!(!path.exists(), "{} was left", path.display());
        }
        for path in &others {
            assert!(path.exists(), "{} was taken", path.display());
        }
    }

    #[test]
    fn a_write_whose_staged_name_was_taken_says_so_and_leaves_what_stood() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        let kept = write(&folder, "work", slack()).expect("written");
        // Another write's taking of this process's staged name, again
        // and again, until one falls between a write's staging and its
        // rename.
        let staged = folder.join(format!(".slack.{}", std::process::id()));
        let taking = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let taker = {
            let taking = Arc::clone(&taking);
            std::thread::spawn(move || {
                while taking.load(std::sync::atomic::Ordering::Relaxed) {
                    // Gone already, most times.
                    let _ = fs::remove_file(&staged);
                }
            })
        };
        let lost = (0..1_000_000).find_map(|_| {
            let stood = fs::read(&kept).expect("read");
            write(&folder, "work", slack())
                .err()
                .map(|error| (error, stood))
        });
        taking.store(false, std::sync::atomic::Ordering::Relaxed);
        taker.join().expect("the taker ended");
        let (error, stood) = lost.expect("no write lost its staged name");
        assert_eq!(error.kind(), io::ErrorKind::NotFound, "{error}");
        assert!(
            error
                .to_string()
                .contains("was gone before it could be renamed to slack.json: another write"),
            "a write whose staged name was taken said only: {error}"
        );
        assert_eq!(
            fs::read(&kept).expect("read"),
            stood,
            "what stood before the write that failed was touched"
        );
    }

    #[test]
    fn a_write_that_fails_leaves_no_staged_name() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = folder(state.path());
        // A folder that isn't empty stands where the record goes, so no
        // file can be renamed over it.
        let held = folder.join("slack.json");
        fs::create_dir_all(&held).expect("made");
        fs::write(held.join("kept"), "").expect("written");
        let refused = write(&folder, "work", slack()).expect_err("written over a folder");
        // The rename's own refusal, so the write got as far as staging.
        assert_eq!(refused.kind(), io::ErrorKind::IsADirectory, "{refused}");
        let left: Vec<_> = fs::read_dir(&folder)
            .expect("listed")
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(left, ["slack.json"], "a staged name was left");
    }

    /// Placing a file whole, as every receptor writes.
    mod placed_whole {
        use std::fs;
        use std::os::unix::fs::MetadataExt as _;
        use std::path::Path;

        use crate::receptor::placed;

        const STEM: &str = ".refs.items.json";
        const NAME: &str = "refs.items.json";

        /// The inode and the bytes of [`NAME`] in `folder`, never through
        /// a link.
        fn standing(folder: &Path) -> (u64, Vec<u8>) {
            let path = folder.join(NAME);
            let inode = fs::symlink_metadata(&path).expect("stands").ino();
            (inode, fs::read(&path).expect("read"))
        }

        // A receptor writes its items whole at each round, so one that read
        // nothing new rewrote the same bytes every half minute, wearing the
        // disk by megabytes a minute.
        #[test]
        fn only_bytes_the_file_does_not_already_hold_are_written() {
            let state = tempfile::tempdir().expect("a folder");
            let opened = crate::receptor::owned(state.path()).expect("opened");
            placed(&opened, STEM, NAME, b"[1]").expect("written");
            let (was, _) = standing(state.path());

            placed(&opened, STEM, NAME, b"[1]").expect("kept");
            assert_eq!(
                standing(state.path()),
                (was, b"[1]".to_vec()),
                "the file that held those bytes left as it stood, never staged anew"
            );

            placed(&opened, STEM, NAME, b"[2]").expect("written");
            assert_eq!(
                standing(state.path()).1,
                b"[2]".to_vec(),
                "a change its length doesn't show written all the same"
            );

            let elsewhere = state.path().join("elsewhere");
            fs::write(&elsewhere, b"[3]").expect("written");
            fs::remove_file(state.path().join(NAME)).expect("removed");
            std::os::unix::fs::symlink(&elsewhere, state.path().join(NAME)).expect("linked");
            placed(&opened, STEM, NAME, b"[3]").expect("written");
            assert!(
                fs::symlink_metadata(state.path().join(NAME))
                    .expect("stands")
                    .file_type()
                    .is_file(),
                "a link to those bytes, read never through, replaced by a file of its own"
            );
        }
    }
}
