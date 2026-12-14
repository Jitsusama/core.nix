//! What a node told where its sessions' harness keeps its state
//! opens of that harness's records as a run is judged, once each, and
//! how much of them it reads.
//!
//! The folder the records lie in, the root the trees are cut under
//! and the folder of pi's records are each opened once, with no link
//! followed at its name, and what is asked or read of one is asked or
//! read of the folder opened: its owner, its mode, its list, and each
//! record or tree in it by its one name. So a name the sessions'
//! account lays anew between two looks moves nothing. The folders
//! above the three are followed by name at that one opening.

use std::cell::Cell;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::io::Read as _;
use std::os::fd::OwnedFd;
use std::path::{Component, Path, PathBuf};

use rustix::fs::{FileType, Mode, OFlags};

use crate::share::ledger::is_quest;

use super::opening::{OPENED_AS, path_of};
use super::said::{Fault, Of, Unread};
use super::whose::plain;
use super::{Session, Trees};

/// The most of a record another account writes that is read, in
/// bytes: a longer one names nothing.
pub(super) const MOST: u64 = 1 << 20;

/// The most names the records' folder may list: past it, no record
/// there names anything.
pub(super) const NAMES_MOST: usize = 16_384;

/// The most records the folder may hold: past it, none names
/// anything.
pub(super) const RECORDS_MOST: usize = 8_192;

/// The most the records read may hold together, in bytes: past it,
/// none names anything.
pub(super) const HELD_MOST: u64 = 16 << 20;

/// The most sessions a record may name as holding its tree: one
/// naming more names its tree and no session.
pub(super) const HOLDERS_MOST: usize = 64;

/// The most bytes of a session's id: a longer one is no plain name.
const ID_MOST: usize = 128;

/// The most sessions holding one tree whose quests are read as a
/// run in it is judged: a tree more hold is refused with none of
/// pi's records of them read.
pub(super) const SESSIONS_MOST: usize = 64;

/// How a record is opened: to read, by its one name with no link
/// followed there, without waiting, as a pipe laid there would have
/// it wait, and never as a terminal the node would come to hold.
const READ_AS: OFlags = OFlags::RDONLY
    .union(OFlags::NONBLOCK)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::NOCTTY)
    .union(OFlags::CLOEXEC);

/// A folder opened, and the account that owns it as opened.
struct Folder {
    opened: OwnedFd,
    owner: u32,
}

impl Folder {
    /// `opened`, with the account that owns it and the mode it has,
    /// each asked of the folder opened. No name is in reach here, so
    /// none can be asked in its place: asked by its name a second
    /// time, a folder is whatever was laid there since.
    fn asked(opened: OwnedFd) -> rustix::io::Result<(Self, Mode)> {
        let stat = rustix::fs::fstat(&opened)?;
        let (owner, mode) = (stat.st_uid, Mode::from_raw_mode(stat.st_mode));
        Ok((Self { opened, owner }, mode))
    }
}

/// `folder`, opened once as `how` with no link followed at its name,
/// and the mode the opened folder has.
fn once(folder: &Path, how: OFlags) -> rustix::io::Result<(Folder, Mode)> {
    // A slash left at the end of a name has a link there followed.
    let folder: PathBuf = folder.components().collect();
    let flags = how | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::NOCTTY | OFlags::CLOEXEC;
    Folder::asked(rustix::fs::open(folder.as_path(), flags, Mode::empty())?)
}

/// Whether `folder` didn't open, for `fault`, since a name above it
/// is no folder.
fn under_none(folder: &Path, fault: rustix::io::Errno) -> bool {
    let above = |error: std::io::Error| error.kind() == std::io::ErrorKind::NotADirectory;
    fault == rustix::io::Errno::NOTDIR && fs::symlink_metadata(folder).is_err_and(above)
}

/// Whether `folder` didn't open, for `fault`, as one not there: none
/// stands at its name, or a name above it is no folder and the
/// folder `told` is none either, which the node said as it was
/// made. A name that is no folder between a folder told and
/// `folder` is a fault, since nothing else says it.
fn absent(folder: &Path, fault: rustix::io::Errno, told: Option<&Path>) -> bool {
    fault == rustix::io::Errno::NOENT
        || (under_none(folder, fault) && !told.is_some_and(Path::is_dir))
}

/// Why `folder` didn't open, for `fault`, as the log is told it: of
/// one under a name that is no folder in words of the node's own,
/// the system's being of what stands at a folder's own name.
fn shut(folder: &Path, fault: rustix::io::Errno) -> Unread {
    if under_none(folder, fault) {
        return Unread::Shut(std::io::Error::other("a name above it is no folder"));
    }
    Unread::Shut(fault.into())
}

/// Whether a folder of `mode` is one its group or anyone may write,
/// so what lies in it is no one account's word. On Linux a list of
/// who else may write shows in the group's bits; a Mac's doesn't.
fn shared(mode: Mode) -> bool {
    mode.intersects(Mode::WGRP | Mode::WOTH)
}

/// `name` in the opened `folder`, opened by that one name
/// ([`READ_AS`]), and how many bytes what was opened says it holds,
/// which costs no read of it. What opened as no plain file is read
/// nowhere: a pipe says it holds nothing and feeds whatever its
/// writer likes.
fn opened_in(folder: &OwnedFd, name: &str) -> Result<(fs::File, u64), Fault> {
    let unread = |fault: rustix::io::Errno| Fault::Unread(fault.into());
    let opened = rustix::fs::openat(folder, name, READ_AS, Mode::empty()).map_err(unread)?;
    let stat = rustix::fs::fstat(&opened).map_err(unread)?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(Fault::Unplain);
    }
    Ok((
        fs::File::from(opened),
        u64::try_from(stat.st_size).unwrap_or(0),
    ))
}

/// How many bytes of `file` were read, and what it holds where that
/// is `most` at most: read one byte past it and no further, so one
/// that grew since it was asked its length is long all the same, and
/// what was read of it is counted whether or not it is kept.
fn read_of(file: fs::File, most: u64) -> (u64, Result<Vec<u8>, Fault>) {
    let mut held = Vec::new();
    let read = file.take(most + 1).read_to_end(&mut held);
    let took = u64::try_from(held.len()).unwrap_or(u64::MAX);
    let whole = |_| {
        if took <= most {
            Ok(held)
        } else {
            Err(Fault::Long)
        }
    };
    (took, read.map_err(Fault::Unread).and_then(whole))
}

/// What `name` in the opened `folder` holds, opened by that one name
/// and read no further than [`MOST`]. One that says it holds more is
/// long with nothing of it read.
fn read_in(folder: &OwnedFd, name: &str) -> Result<Vec<u8>, Fault> {
    let (file, size) = opened_in(folder, name)?;
    if size > MOST {
        return Err(Fault::Long);
    }
    read_of(file, MOST).1
}

/// How many names the opened `folder` lists and, in the order of
/// their names, those of its records, or why none names anything.
fn named(folder: &OwnedFd) -> Result<(usize, Vec<String>), Unread> {
    let unlisted = |fault: rustix::io::Errno| Unread::Unlisted(fault.into());
    let (mut listed, mut records) = (0_usize, Vec::new());
    for entry in rustix::fs::Dir::read_from(folder).map_err(unlisted)? {
        let entry = entry.map_err(unlisted)?;
        let name = entry.file_name().to_bytes();
        if name == b"." || name == b".." {
            continue;
        }
        listed += 1;
        if listed > NAMES_MOST {
            return Err(Unread::Names);
        }
        // A name that is no text is counted, and is no record's.
        let Ok(name) = std::str::from_utf8(name) else {
            continue;
        };
        if Path::new(name).extension() == Some(OsStr::new("json")) {
            records.push(name.to_owned());
        }
    }
    if records.len() > RECORDS_MOST {
        return Err(Unread::Records);
    }
    records.sort_unstable();
    Ok((listed, records))
}

/// `ids`, each once, in the order they were first named.
pub(super) fn each_once(ids: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let first = |id: &String| seen.insert(id.clone());
    ids.into_iter().filter(first).collect()
}

/// The sessions among `named` that a record another account writes
/// is believed to name: each once, where its id is a plain name of
/// [`ID_MOST`] bytes at most.
pub(super) fn believed(named: Vec<String>) -> Vec<String> {
    let kept = |id: &String| plain(id) && id.len() <= ID_MOST;
    each_once(named.into_iter().filter(kept).collect())
}

/// Another account's records, as opened for one run's judging.
pub(super) struct Theirs {
    /// The folder the broker's records lie in, opened to read: none
    /// where it didn't open, or its group or anyone may write it.
    recorded: Option<Folder>,
    /// Whether the records are there and unread: their folder isn't
    /// believed, or lists, holds or would have read more than a
    /// bound. Who holds a tree is then not known.
    unread: Cell<bool>,
    /// The root the trees are cut under, opened, and the path the
    /// kernel has for it: none where it didn't open, or its group or
    /// anyone may write it.
    rooted: Option<(Folder, PathBuf)>,
    /// The folder of pi's records of its sessions, opened by its
    /// path alone, as the root is, since nothing lists it: none
    /// where it didn't open, its group or anyone may write it, or an
    /// account other than the broker's records' owns it.
    sessions: Option<OwnedFd>,
    /// Whether pi's folder is there and not believed, so what quest
    /// a session works is not known.
    unquested: bool,
}

impl Theirs {
    /// The three folders of `trees`, each opened once, the log told
    /// as `of` says where one is not believed.
    pub(super) fn opened(trees: &Trees, of: &Of<'_>) -> Self {
        let unread = Cell::new(false);
        let told = trees.told.as_deref();
        let unbelieved = |why: Unread| {
            of.unread(&why);
            unread.set(true);
            None
        };
        let recorded = match once(&trees.records, OFlags::RDONLY) {
            Ok((_, mode)) if shared(mode) => unbelieved(Unread::Written(mode)),
            Ok((folder, _)) => Some(folder),
            // None there is no fault: no tree was cut here yet.
            Err(fault) if absent(&trees.records, fault, told) => None,
            Err(fault) => unbelieved(shut(&trees.records, fault)),
        };
        let rooted = match once(&trees.root, OPENED_AS) {
            Ok((_, mode)) if shared(mode) => {
                of.unrooted(&Unread::Written(mode));
                None
            }
            Ok((folder, _)) => path_of(&folder.opened).ok().map(|real| (folder, real)),
            // None there is no fault, and binds no tree.
            Err(fault) if absent(&trees.root, fault, told) => None,
            Err(fault) => {
                of.unrooted(&shut(&trees.root, fault));
                None
            }
        };
        let anothers = |folder: &Folder| {
            let recorded = recorded.as_ref();
            recorded.is_some_and(|records| records.owner != folder.owner)
        };
        let disbelieved = |why: Unread| {
            of.unquested(&why);
            (None, true)
        };
        let (sessions, unquested) = match once(&trees.sessions, OPENED_AS) {
            Ok((_, mode)) if shared(mode) => disbelieved(Unread::Written(mode)),
            Ok((folder, _)) if anothers(&folder) => disbelieved(Unread::Anothers),
            Ok((folder, _)) => (Some(folder.opened), false),
            // None there is no fault: no session worked a quest yet.
            Err(fault) if absent(&trees.sessions, fault, told) => (None, false),
            Err(fault) => disbelieved(shut(&trees.sessions, fault)),
        };
        Self {
            recorded,
            unread,
            rooted,
            sessions,
            unquested,
        }
    }

    /// Whether the records are there and unread, so who holds a
    /// tree is not known.
    pub(super) fn unread(&self) -> bool {
        self.unread.get()
    }

    /// Whether pi's folder is there and not believed, so what quest
    /// a session works is not known.
    pub(super) const fn unquested(&self) -> bool {
        self.unquested
    }

    /// The tree `real`, the path of a folder opened, stands in under
    /// the root: the first folder below it, opened from the opened
    /// root by its one name with no link followed there, where the
    /// account that owns the root owns it. So a root laid as a link
    /// to the root of the machine makes no folder there a work tree.
    pub(super) fn rooted(&self, real: &Path) -> Option<PathBuf> {
        let (root, at) = self.rooted.as_ref()?;
        let Component::Normal(name) = real.strip_prefix(at).ok()?.components().next()? else {
            return None;
        };
        let flags = OPENED_AS | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let tree = rustix::fs::openat(&root.opened, name, flags, Mode::empty()).ok()?;
        let owner = rustix::fs::fstat(&tree).ok()?.st_uid;
        (owner == root.owner).then(|| at.join(name))
    }

    /// The path of the work tree a record makes of `tree`, or none
    /// where it makes none: only of a folder at that very name, with
    /// no link followed there, owned by the account that owns the
    /// opened folder the records lie in, named by the path of the
    /// folder that was opened and asked for its owner. So a record
    /// naming the root of the machine makes no folder a work tree, a
    /// link is never bound, whoever owns what it points at, and a
    /// name laid as a link since names nothing else. A path not whole
    /// from the root names nothing: it would be opened from wherever
    /// the node was started.
    pub(super) fn bound(&self, tree: &Path) -> Option<PathBuf> {
        if !tree.is_absolute() {
            return None;
        }
        let account = self.recorded.as_ref()?.owner;
        let (folder, _) = once(tree, OPENED_AS).ok()?;
        let real = || path_of(&folder.opened).ok();
        (folder.owner == account).then(real).flatten()
    }

    /// The records in the folder, each by its name with what it
    /// holds, in the order of their names: none where the folder
    /// lists, holds or would have read more than a bound, which the
    /// log is told as `of` says, as it is of a record's own fault and
    /// of a listing past half of a bound. Each record is asked its
    /// length as opened before it is read, so a long one costs no
    /// read, and each is read no further than a byte past what is
    /// left of [`HELD_MOST`], every byte read counting toward it
    /// whether or not its record is kept: so a listing reads that
    /// much and a byte at most, whatever grows under it.
    ///
    /// `unnamed` is set where a record was there and wasn't read.
    pub(super) fn listed(&self, of: &Of<'_>, unnamed: &Cell<bool>) -> Vec<(String, Vec<u8>)> {
        let Some(folder) = &self.recorded else {
            return Vec::new();
        };
        let unread = |why: Unread| {
            of.unread(&why);
            self.unread.set(true);
            Vec::new()
        };
        let (count, records) = match named(&folder.opened) {
            Ok(listed) => listed,
            Err(why) => return unread(why),
        };
        let (found, mut held, mut read) = (records.len(), 0_u64, Vec::new());
        for name in records {
            let left = HELD_MOST - held;
            let text = match opened_in(&folder.opened, &name) {
                Ok((_, size)) if size > MOST => Err(Fault::Long),
                Ok((file, _)) => {
                    let (took, text) = read_of(file, left.min(MOST));
                    held += took;
                    if took > left {
                        return unread(Unread::Bytes);
                    }
                    text
                }
                Err(fault) => Err(fault),
            };
            match text {
                Ok(text) => read.push((name, text)),
                Err(fault) if fault.gone() => {}
                Err(fault) => {
                    of.record(&name, fault);
                    unnamed.set(true);
                }
            }
        }
        of.half(count, found, held);
        read
    }

    /// The quest `session`, a plain name, works, as pi's record of it
    /// in the opened folder says: none where it can't be read as
    /// [`read_in`] reads or names what is no quest's id. Its caller
    /// asks of [`SESSIONS_MOST`] sessions a run at most.
    pub(super) fn quest_of(&self, session: &str) -> Option<String> {
        let folder = self.sessions.as_ref()?;
        // One unread names no quest, which refuses its tree's run.
        let text = read_in(folder, &format!("{session}.json")).ok()?;
        let quest = serde_json::from_slice::<Session>(&text).ok()?.quest?;
        is_quest(&quest).then_some(quest)
    }
}
