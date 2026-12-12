//! Writing a gate's file, or an outbox's, a worker sent into its quest's
//! scratch: only as a new file, and only through folders that are what
//! they seem.
//!
//! Every folder on the way below the quests' scratch is opened without
//! following a link, and made where it is missing, so nothing planted
//! there turns the write elsewhere. The file is written whole under a
//! hidden name first, which never crosses to another machine, then put
//! in place by a link that fails where any file already stands, and the
//! hidden name taken away, so nobody reads a file half written, and a
//! refusal leaves nothing behind.

use std::fs;
use std::io::Write;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustix::fs::{AtFlags, Mode, OFlags};
use rustix::io::Errno;

use super::{GateFile, Refused, outbox, sent};
use crate::share::ledger::is_quest;

/// Writes `body`, the gate's or outbox's file `key` of quest `id`, into
/// its folder in `scratch`, the quests' scratch folders, answering where
/// it now is.
///
/// # Errors
///
/// When `key` is no file a worker may send, `body` is larger than it may
/// be, a link or a file stands where a folder goes, or a file stands
/// where it goes, the outbox holds as many as it takes, or it can't be
/// written. The quests' scratch is this
/// node's own, so it is made and followed where it is missing or a link;
/// only the folders below it are held to what they seem.
pub fn take(scratch: &Path, id: &str, key: &str, body: &[u8]) -> Result<PathBuf, Refused> {
    let file = sent(key)?;
    // An outbox's file lands in its worker's folder, so with no worker
    // named it has nowhere to land.
    if file.outbox {
        return Err(Refused::Unnamed);
    }
    place(scratch, id, &file, body)
}

/// Writes `body`, the gate's or outbox's file `key` of quest `id` that
/// `worker` sent, as [`take`] does, but an outbox's file in a folder of
/// the worker's own ([`super::sent_by`]), and over the copy of it the
/// worker sent before.
///
/// # Errors
///
/// As [`take`], and where the outbox holds as many as it takes and the
/// file is none it holds already.
pub fn take_from(
    scratch: &Path,
    id: &str,
    key: &str,
    worker: &str,
    body: &[u8],
) -> Result<PathBuf, Refused> {
    let file = super::sent_by(key, worker)?;
    place(scratch, id, &file, body)
}

/// Writes `body` as `file` of quest `id` in `scratch`: a gate's only as
/// a new file, an outbox's as a new file or over the copy it holds.
fn place(scratch: &Path, id: &str, file: &GateFile, body: &[u8]) -> Result<PathBuf, Refused> {
    if !is_quest(id) {
        return Err(Refused::NotGiven);
    }
    if u64::try_from(body.len()).map_or(true, |len| len > file.largest) {
        return Err(Refused::Large);
    }
    fs::create_dir_all(scratch).map_err(|_| Refused::Write)?;
    let mut folder = rustix::fs::open(
        scratch,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|_| Refused::Write)?;
    // A quest given to a worker may have had no scratch here yet.
    for name in [id]
        .into_iter()
        .chain(file.folders.iter().map(String::as_str))
    {
        folder = into(&folder, name)?;
    }
    if file.outbox {
        prune(&folder)?;
        if !holds(&folder, &file.name) && held(&folder)? >= outbox::MOST {
            return Err(Refused::Many);
        }
    }
    let writing = format!(".{}.taking-{}", file.name, std::process::id());
    // One an earlier node of the same number left is this node's own.
    match rustix::fs::unlinkat(&folder, writing.as_str(), AtFlags::empty()) {
        Ok(()) | Err(Errno::NOENT) => {}
        Err(_) => return Err(Refused::Write),
    }
    let made = rustix::fs::openat(
        &folder,
        writing.as_str(),
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o600),
    )
    .map_err(|_| Refused::Write)?;
    let mut made = fs::File::from(made);
    let placed = made
        .write_all(body)
        .and_then(|()| made.sync_all())
        .map_err(|_| Refused::Write)
        .and_then(|()| {
            if file.outbox {
                // A worker sends a page again as it changes, so its new
                // copy replaces the old whole, and a link where it goes
                // is replaced rather than followed.
                return rustix::fs::renameat(
                    &folder,
                    writing.as_str(),
                    &folder,
                    file.name.as_str(),
                )
                .map_err(|_| Refused::Write);
            }
            rustix::fs::linkat(
                &folder,
                writing.as_str(),
                &folder,
                file.name.as_str(),
                AtFlags::empty(),
            )
            .map_err(|error| {
                if error == Errno::EXIST {
                    Refused::Exists
                } else {
                    Refused::Write
                }
            })
        });
    // Gone whether it was placed or not: placed, the link holds it, and
    // renamed, it is gone already.
    let _ = rustix::fs::unlinkat(&folder, writing.as_str(), AtFlags::empty());
    placed?;
    Ok(scratch.join(id).join(file.within()))
}

/// How long a writing's hidden file is left before it is taken for one a
/// killed node left: far past any write of at most [`outbox::LARGEST`].
const ABANDONED: Duration = Duration::from_secs(60 * 60);

/// Takes away the hidden files of writings in `folder` older than
/// [`ABANDONED`], which a node killed mid-write left, so they never fill
/// the disk.
fn prune(folder: &impl AsFd) -> Result<(), Refused> {
    let now = SystemTime::now();
    for entry in rustix::fs::Dir::read_from(folder).map_err(|_| Refused::Write)? {
        let entry = entry.map_err(|_| Refused::Write)?;
        let name = entry.file_name();
        let bytes = name.to_bytes();
        if !bytes.starts_with(b".") || !bytes.windows(8).any(|part| part == b".taking-") {
            continue;
        }
        let Ok(stat) = rustix::fs::statat(folder, name, AtFlags::SYMLINK_NOFOLLOW) else {
            continue;
        };
        let modified = UNIX_EPOCH + Duration::from_secs(u64::try_from(stat.st_mtime).unwrap_or(0));
        if now
            .duration_since(modified)
            .is_ok_and(|age| age > ABANDONED)
        {
            let _ = rustix::fs::unlinkat(folder, name, AtFlags::empty());
        }
    }
    Ok(())
}

/// Whether `folder` holds a file `name` already, which a worker may send
/// again when its outbox is full.
fn holds(folder: &impl AsFd, name: &str) -> bool {
    rustix::fs::statat(folder, name, AtFlags::SYMLINK_NOFOLLOW).is_ok()
}

/// How many files `folder` holds, but a writing's hidden ones, which go
/// once their writing ends.
fn held(folder: &impl AsFd) -> Result<usize, Refused> {
    let mut held = 0;
    for entry in rustix::fs::Dir::read_from(folder).map_err(|_| Refused::Write)? {
        let entry = entry.map_err(|_| Refused::Write)?;
        if !entry.file_name().to_bytes().starts_with(b".") {
            held += 1;
        }
    }
    Ok(held)
}

/// The folder `name` in `folder`, made where it's missing, opened without
/// following a link.
fn into(folder: &impl AsFd, name: &str) -> Result<OwnedFd, Refused> {
    match rustix::fs::mkdirat(folder, name, Mode::from_raw_mode(0o700)) {
        Ok(()) | Err(Errno::EXIST) => {}
        Err(_) => return Err(Refused::Write),
    }
    rustix::fs::openat(folder, name, folder_flags(), Mode::empty()).map_err(|_| Refused::Link)
}

/// How a folder on the way is opened: as a folder, never through a link.
fn folder_flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC
}
