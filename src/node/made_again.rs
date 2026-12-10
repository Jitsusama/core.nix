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
//! keeps, from the first look that found its folder there, which
//! device the folder it lay in is on and which account owned it
//! ([`Stood`]): asked of the system once and never again while the
//! line stands, since a folder on a mount that stopped answering
//! would hold every look of the node. The folder is made only where
//! it is not there at all, it is the folder the hold's program
//! started in, the folder it lay in is reached through no link and
//! is on that same device still, and this node's own account owned
//! it. A disk laid later in a boot than the node's first look has
//! another device under its place until then, and a folder made
//! there would be hidden by the laying, its session standing where
//! nothing it wrote is seen. No folder above it is ever made, and a
//! line that keeps no such word, as one an older build kept, makes
//! nothing. A make is tried before each ask of the start, and no
//! ask is added for it: where nothing is made the start is refused
//! for want of its folder as it was, and the log says why none was
//! made, once a folder for as long as the node runs, however often
//! a line whose start waits is asked again.

use std::collections::BTreeSet;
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

/// Where a hold's folder stood as a look first found it there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Stood {
    /// The device the folder it lay in is on, as the system numbers
    /// it.
    pub under: u64,
    /// The account that owned it, by number.
    pub owner: u32,
}

/// Where `folder` stands now, for a line to keep: none where it is
/// no folder, or it or the folder it lies in can't be looked at.
pub(super) fn stood(folder: &Path) -> Option<Stood> {
    let own = fs::symlink_metadata(folder).ok()?;
    let under = fs::metadata(folder.parent()?).ok()?.dev();
    own.is_dir().then(|| Stood {
        under,
        owner: own.uid(),
    })
}

/// The folders this process made again, each for as long as it
/// runs: every session begun in one is told ([`Shared::began`]),
/// at the look that made it or a later one, since a start that
/// waits is asked again and finds the folder there. No more than
/// the lines a node keeps, and a node started again tells none:
/// its log said each as it was made.
static MADE: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// The folders this process said it made none again of, so why is
/// said once a folder though its line is asked again at later
/// looks. No more than the lines a node keeps.
static UNMADE_SAID: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// Why a line another account could have written makes no folder.
const OPEN: &str = "its line, or the folder that is kept in, could be written by another \
                    account than this node's";

/// Makes `folder`, which is not there, again: empty, this account's
/// alone, in the folder it lay in, where that is reached through no
/// link, is on the device `stood` says and `stood` says this
/// account owned the one that went. Else why it isn't made.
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
    if found.dev() != stood.under {
        return Err(
            "the folder it lay in is on another device than when its line was kept, so the \
             disk it was on may yet be laid there"
                .to_owned(),
        );
    }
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
/// and remembers it for the telling of each session begun in it
/// ([`Shared::began`]). It is tried only for the folder
/// the hold's program started in, of a line that keeps where
/// that stood and that no other account could have written
/// ([`Kept::own`]), since it makes a folder at a path a line
/// names. The log says the folder made, or, of such a line,
/// why a folder that is gone was not, once a folder
/// ([`UNMADE_SAID`]).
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
            made.insert(folder.to_owned());
            said!("{of}, was gone, so it is made again, empty, for {session} to be begun in");
        }
        Err(why) => {
            let mut said = UNMADE_SAID.lock().unwrap_or_else(PoisonError::into_inner);
            if said.insert(folder.to_owned()) {
                said!("{of}, is gone and isn't made again: {why}");
            }
        }
    }
}

impl<S: Store> Shared<S> {
    /// What the start that began the session of `line` in `folder`
    /// came to, told to that session first where this process made
    /// that folder again ([`made`]), at this look or one before it,
    /// for it or for another line begun there: a finding, which
    /// starts no turn, so it reads it with its next. The log says
    /// a telling that couldn't be sent.
    ///
    /// What it gives: a session begun in an empty folder where its
    /// work was learns from the node that the folder was made
    /// again, and doesn't take what is missing for never begun.
    pub(super) fn began(&self, line: &Line, folder: &Path, started: Started) -> Came {
        let made = (MADE.lock().unwrap_or_else(PoisonError::into_inner)).contains(folder);
        if made {
            let told = format!(
                "Your folder {} was gone when this machine came back from a boot, so its \
                 node made it again, empty, and began you in it. Nothing that was in it is \
                 there: what you kept only there is lost, and work you had under way in it \
                 is neither done nor safe to begin again without looking.",
                shown(folder)
            );
            if let Err(error) = self.tell_found(&line.address, told) {
                said!(
                    "{} can't be told that its folder was made again empty: {error}",
                    line.session.escape_debug()
                );
            }
        }
        Came::Began(started.held)
    }
}
