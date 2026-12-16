//! A folder a boot took, made again for the session that ran in it.
//!
//! A session is begun again after a boot in the folder its hold's
//! program started in ([`super::begins_again`]). Where that folder
//! is gone its start is refused for good, and until 10 December 2026
//! such a session stayed ended for a hand: a folder a boot empties,
//! as one under a machine's temporary folder, took its session with
//! it at every boot. So the node makes the folder again, empty,
//! begins the session in it, and tells the session so.
//!
//! It makes one only where that is no guess. The line of a hold
//! keeps where its folder stood ([`Stood`]): of the folder it lay
//! in, the device it is on, the number it goes by there, the kind
//! of filesystem that is and that filesystem's own id, and which
//! account owned the folder itself. The system is asked that once
//! a folder for as long as this process runs, and never on the
//! node's own thread ([`stands`]): a folder on a mount that stopped
//! answering is asked by a thread that waits alone, and no look
//! waits with it. The folder is made only where it is not there at
//! all, it is the folder the hold's program started in, the folder
//! it lay in is reached through no link and is that same folder
//! still ([`same_place`]), and this node's own account owned the
//! one that went. A disk laid later in a boot than the node's first
//! look has another folder under its place until then, and a folder
//! made there would be hidden by the laying, its session standing
//! where nothing it wrote is seen. A device's number alone is no
//! lasting name of a disk, since a boot may number its disks anew,
//! so the folder is known by its own number and its filesystem's
//! id; and a filesystem a boot makes anew ([`ANEW`]) has another id
//! at every boot, so there it is known by its number and its kind.
//! No folder above it is ever made, a line that keeps no such word
//! makes nothing, and one that keeps only the device and the
//! account, as a build before this kept, makes by the device alone.
//! A make is tried before each ask of the start, and no ask is
//! added for it: where nothing is made the start is refused for
//! want of its folder as it was, and the log says why none was
//! made, once a folder and once more where why has changed.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rustix::fs::{Mode, OFlags};
use serde::{Deserialize, Serialize};

use super::Shared;
use super::begins_again::Came;
use super::comes_back::{Kept, Line};
use crate::store::Store;
use crate::wire::Started;

/// Where a hold's folder stood as a look found it there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Stood {
    /// The device the folder it lay in is on, as the system numbers
    /// it.
    pub under: u64,
    /// The account that owned it, by number.
    pub owner: u32,
    /// The number the folder it lay in goes by on its filesystem:
    /// none on a line of a build that asked for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inode: Option<u64>,
    /// The kind of filesystem that folder is on, as the system
    /// numbers kinds, and 0 on a system that says none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<i64>,
    /// That filesystem's own id, and 0 where it says none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filesystem: Option<u64>,
}

/// The kinds of filesystem a boot makes anew, with another id and
/// often another device each time: a tmpfs and a ramfs, as Linux
/// numbers them. A folder kept on one is known after a boot by its
/// number and its kind alone.
const ANEW: [i64; 2] = [0x0102_1994, 0x8584_58f6];

/// The kind of filesystem `opened` is on, as the system numbers it.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn kind_of(opened: &fs::File) -> io::Result<i64> {
    Ok(rustix::fs::fstatfs(opened)?.f_type)
}

/// The kind of filesystem `opened` is on: 0 on a system whose
/// folders say none this build reads, which is no kind a boot makes
/// anew, so a folder there is known by its filesystem's id or its
/// device.
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn kind_of(_opened: &fs::File) -> io::Result<i64> {
    Ok(0)
}

/// How the folder a folder lies in is opened to be asked where it
/// stands: looked at and never read, so one this account may pass
/// through and not list, as another account's often is, is asked
/// all the same.
#[cfg(target_os = "linux")]
const LOOKED: OFlags = OFlags::PATH.union(OFlags::DIRECTORY).union(OFlags::CLOEXEC);

/// How the folder a folder lies in is opened to be asked where it
/// stands, on a system with no way to open one only to look at it:
/// for reading, so one this account can't list keeps no word.
#[cfg(not(target_os = "linux"))]
const LOOKED: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::CLOEXEC);

/// Where `folder` stands now, for a line to keep: none where it is
/// no folder, or it or the folder it lies in can't be looked at.
/// It asks the system, which a mount that stopped answering never
/// answers, so it is called on no thread a look waits on
/// ([`stands`]).
pub(super) fn stood(folder: &Path) -> Option<Stood> {
    let own = fs::symlink_metadata(folder).ok()?;
    let lay_in = rustix::fs::open(folder.parent()?, LOOKED, Mode::empty())
        .map(fs::File::from)
        .ok()?;
    let found = lay_in.metadata().ok()?;
    let kind = kind_of(&lay_in).ok()?;
    let filesystem = rustix::fs::fstatvfs(&lay_in).ok()?.f_fsid;
    own.is_dir().then(|| Stood {
        under: found.dev(),
        owner: own.uid(),
        inode: Some(found.ino()),
        kind: Some(kind),
        filesystem: Some(filesystem),
    })
}

/// What this process asked of where a folder stands.
#[derive(Clone, Copy)]
enum Asked {
    /// Asked, and not answered yet.
    Out,
    /// What the system said, none where it said nothing a line
    /// keeps.
    Said(Option<Stood>),
}

/// How many folders' words this process keeps before it lets the
/// answered ones go, to be asked again: as many as the lines a node
/// keeps.
const ASKED_MOST: usize = 1024;

/// Where each folder this process asked of stands, each asked once
/// for as long as the process runs ([`stands`]).
static ASKED: Mutex<BTreeMap<PathBuf, Asked>> = Mutex::new(BTreeMap::new());

/// Where `folder` stands, as this process learned it: asked of the
/// system once a folder, by a thread of its own, and none until
/// that thread has its answer, or where the system said nothing a
/// line keeps. It never waits: the look that finds the answer in
/// takes it, and a folder whose ask is still out is asked no second
/// time. Past [`ASKED_MOST`] folders the answered ones are let go,
/// which only asks them once more; with that many still out, none
/// is asked.
///
/// What it gives: a node started again asks once more, so a line
/// whose device a boot numbered anew is mended at the next start;
/// and a folder on a mount that stopped answering holds one thread
/// that nothing waits on, where asked on the node's own thread it
/// would hold every look for good.
pub(super) fn stands(folder: &Path) -> Option<Stood> {
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    match asked.get(folder) {
        Some(Asked::Said(said)) => return *said,
        Some(Asked::Out) => return None,
        None => {}
    }
    if asked.len() >= ASKED_MOST {
        asked.retain(|_, one| matches!(one, Asked::Out));
    }
    if asked.len() >= ASKED_MOST {
        return None;
    }
    asked.insert(folder.to_owned(), Asked::Out);
    drop(asked);
    let asking = folder.to_owned();
    let begun = std::thread::Builder::new()
        .name("stood".to_owned())
        .spawn(move || {
            let said = stood(&asking);
            let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
            asked.insert(asking, Asked::Said(said));
        });
    if begun.is_err() {
        // No thread to ask on: it isn't out, so a later look asks.
        let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
        asked.remove(folder);
    }
    None
}

/// The folders this process made again and when it made each, for
/// as long as it runs: every session begun in one is told
/// ([`Shared::began`]), at the look that made it or a later one,
/// since a start that waits is asked again and finds the folder
/// there. No more than the lines a node keeps, and a node started
/// again tells none: its log said each as it was made.
static MADE: Mutex<BTreeMap<PathBuf, String>> = Mutex::new(BTreeMap::new());

/// Why this process last said it made no folder again, by folder,
/// so why is said once a folder though its line is asked again at
/// later looks, and once more where it has changed. No more than
/// the lines a node keeps.
static UNMADE_SAID: Mutex<BTreeMap<PathBuf, String>> = Mutex::new(BTreeMap::new());

/// Why a line another account could have written makes no folder.
const OPEN: &str = "its line, or the folder that is kept in, could be written by another \
                    account than this node's";

/// Whether `opened`, which the system says is `found`, is the very
/// folder `stood` says the one that went lay in; else why it isn't
/// taken for it. Its number there must be the kept one. Where the
/// kept kind is one a boot makes anew ([`ANEW`]) the kind must be
/// that still, and neither id nor device is asked, since the id is
/// another's at every boot and the device may be. Else the
/// filesystem's id must be the kept one, or, where the filesystem
/// said none, the device. A line that keeps the device and the
/// account alone, as a build before this kept it, is judged by the
/// device alone; one that keeps some of the rest and not all, or a
/// number of 0, is taken for no place at all.
///
/// What it gives: a folder is never made under where a disk is yet
/// to be laid, and a boot that numbers its disks anew, or makes a
/// temporary filesystem anew, no longer leaves a session's folder
/// unmade for good.
fn same_place(stood: Stood, opened: &fs::File, found: &fs::Metadata) -> Result<(), String> {
    let device = || {
        if found.dev() == stood.under {
            return Ok(());
        }
        Err(
            "the folder it lay in is on another device than when its line was kept, so the \
             disk it was on may yet be laid there"
                .to_owned(),
        )
    };
    let (inode, kind, filesystem) = match (stood.inode, stood.kind, stood.filesystem) {
        (None, None, None) => return device(),
        (Some(inode), Some(kind), Some(filesystem)) if inode != 0 => (inode, kind, filesystem),
        _ => {
            return Err("its line keeps only part of where the folder it lay in stood".to_owned());
        }
    };
    if found.ino() != inode {
        return Err(
            "the folder it lay in is another folder than when its line was kept, by the \
             number it goes by, so the disk it was on may yet be laid there"
                .to_owned(),
        );
    }
    if ANEW.contains(&kind) {
        let now = kind_of(opened).map_err(|error| {
            format!("the kind of filesystem the folder it lay in is on can't be asked: {error}")
        })?;
        if now == kind {
            return Ok(());
        }
        return Err(
            "the folder it lay in is on another kind of filesystem than when its line was \
             kept, so the one it was on may yet be laid there"
                .to_owned(),
        );
    }
    if filesystem == 0 {
        return device();
    }
    let now = rustix::fs::fstatvfs(opened).map_err(|error| {
        let error = io::Error::from(error);
        format!("the filesystem the folder it lay in is on can't be asked: {error}")
    })?;
    if now.f_fsid == filesystem {
        return Ok(());
    }
    Err(
        "the folder it lay in is on another filesystem than when its line was kept, so the \
         disk it was on may yet be laid there"
            .to_owned(),
    )
}

/// Makes `folder`, which is not there, again: empty, this account's
/// alone, in the folder it lay in, where that is reached through no
/// link, is the folder `stood` says ([`same_place`]) and `stood`
/// says this account owned the one that went. Else why it isn't
/// made.
///
/// What it gives: a folder is made only in the very place the one
/// that went lay, never under where a disk is yet to be laid, never
/// through a link to somewhere else, and never as a folder the
/// session's own account couldn't stand in.
fn make(folder: &Path, stood: Stood) -> Result<(), String> {
    let (Some(lay_in), Some(name)) = (folder.parent(), folder.file_name()) else {
        return Err("it names no folder within another".to_owned());
    };
    let whole = fs::canonicalize(lay_in)
        .map_err(|error| format!("the folder it lay in can't be read: {error}"))?;
    if whole != lay_in {
        return Err("the folder it lay in is reached through a link".to_owned());
    }
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let opened = rustix::fs::open(lay_in, flags, Mode::empty())
        .map(fs::File::from)
        .map_err(|error| {
            let error = io::Error::from(error);
            format!("the folder it lay in can't be opened: {error}")
        })?;
    let found = (opened.metadata())
        .map_err(|error| format!("the folder it lay in can't be looked at: {error}"))?;
    same_place(stood, &opened, &found)?;
    if stood.owner != rustix::process::geteuid().as_raw() {
        return Err(
            "it was another account's than this node's, whose own the one made would be".to_owned(),
        );
    }
    rustix::fs::mkdirat(&opened, name, Mode::from_raw_mode(0o700))
        .map_err(|error| format!("it can't be made: {}", io::Error::from(error)))
}

/// `folder` as a log's line or a session is told it: each control
/// character, quote and backslash in it escaped, since it is a
/// line's word and may hold a line's end.
fn shown(folder: &Path) -> String {
    folder.display().to_string().escape_debug().to_string()
}

/// Makes again `folder`, which the session of `line` is about
/// to be begun in, where it is gone and may be made ([`make`]),
/// and remembers it, and when, for the telling of each session
/// begun in it ([`Shared::began`]). It is tried only for the folder
/// the hold's program started in, of a line that keeps where
/// that stood and that no other account could have written
/// ([`Kept::own`]), since it makes a folder at a path a line
/// names. The log says the folder made, or, of such a line,
/// why a folder that is gone was not, once a folder and once more
/// where why has changed ([`UNMADE_SAID`]).
///
/// What it gives: a session whose folder a boot took comes back
/// after that boot, where until now it stayed ended for a hand.
pub(super) fn made(kept: &Kept, line: &Line, folder: &Path) {
    let gone = |error: io::Error| error.kind() == io::ErrorKind::NotFound;
    let Some(stood) = line.stood.filter(|_| folder == line.folder) else {
        return;
    };
    if !fs::symlink_metadata(folder).err().is_some_and(gone) {
        return;
    }
    let made = if kept.own(&line.id) {
        make(folder, stood)
    } else {
        Err(OPEN.to_owned())
    };
    let session = line.session.escape_debug();
    let of = format!(
        "the folder {} of {session}, which the boot before this one ended in the hold {}",
        shown(folder),
        line.id
    );
    match made {
        Ok(()) => {
            let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
            made.insert(folder.to_owned(), jiff::Timestamp::now().to_string());
            said!("{of}, was gone, so it is made again, empty, for {session} to be begun in");
        }
        Err(why) => {
            let mut said = UNMADE_SAID.lock().unwrap_or_else(PoisonError::into_inner);
            if said.insert(folder.to_owned(), why.clone()).as_ref() != Some(&why) {
                said!("{of}, is gone and isn't made again: {why}");
            }
        }
    }
}

impl<S: Store> Shared<S> {
    /// What the start that began the session of `line` in `folder`
    /// came to, told to that session first where this process made
    /// that folder again ([`made`]), at this look or one before it,
    /// for it or for another line begun there, with when it was
    /// made, since a start that waited may begin long after: a
    /// finding, which starts no turn, so it reads it with its next.
    /// The log says a telling that couldn't be sent.
    ///
    /// What it gives: a session begun in an empty folder where its
    /// work was learns from the node that the folder was made
    /// again, and doesn't take what is missing for never begun.
    pub(super) fn began(&self, line: &Line, folder: &Path, started: Started) -> Came {
        let made = (MADE.lock().unwrap_or_else(PoisonError::into_inner))
            .get(folder)
            .cloned();
        if let Some(at) = made {
            let told = format!(
                "Your folder {} was gone when this machine came back from a boot, so its \
                 node made it again, empty, at {at}, and began you in it. Nothing that was \
                 in it is there: what you kept only there is lost, and work you had under \
                 way in it is neither done nor safe to begin again without looking.",
                shown(folder)
            );
            if let Err(error) = self.tell_found(&line.address, told) {
                said!(
                    "{} can't be told that its folder was made again empty: {error}",
                    line.session.escape_debug()
                );
            }
        }
        Came::Began(Box::new(started))
    }
}
