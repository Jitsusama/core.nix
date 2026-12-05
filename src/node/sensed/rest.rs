//! How what changes hold rests: one file of the receptors' folder.
//!
//! That folder is one other things are kept in, and a cell with no
//! fence runs as the account that owns it, so the file is read and
//! written as the receptors' own records are ([`receptor::owned`]):
//! through a handle on the folder opened as itself, the file made new
//! under another name and moved over the old, and only a file of its
//! own read, without waiting on a writer. A link or a pipe planted at
//! either name is never written through, followed or waited on.

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::os::fd::OwnedFd;
use std::path::Path;

use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;
use serde_json::Value;

use super::{FILE, Held, Kept, LARGEST, MOST_UNITS};
use crate::receptor;
use crate::sense::{changes, sources};

/// The name the file is written under before it is moved over [`FILE`].
const STAGED: &str = "sensed.json.new";

/// The largest count taken up again: half the most a count read as a
/// number holds whole, which no node counting its records reaches, so
/// none counted on from it is past what a number holds. One past it is
/// no node's.
const MOST_COUNT: u64 = 1 << 52;

/// Writes `resting` whole to `file`, for this account alone: beside it
/// first, made new there and never through what stands at that name,
/// then moved over it.
pub(super) fn written(file: &Path, resting: &[u8]) -> io::Result<()> {
    let Some(folder) = file.parent() else {
        return Err(io::Error::other("a tray rests in a folder"));
    };
    let opened = receptor::owned(folder)?;
    match rustix::fs::unlinkat(&opened, STAGED, AtFlags::empty()) {
        Err(Errno::NOENT) | Ok(()) => {}
        Err(error) => return Err(error.into()),
    }
    let mut writing = fs::File::from(rustix::fs::openat(
        &opened,
        STAGED,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o600),
    )?);
    writing.write_all(resting)?;
    writing.sync_all()?;
    drop(writing);
    rustix::fs::renameat(&opened, STAGED, &opened, FILE)?;
    Ok(())
}

/// What stands at [`FILE`] in the folder of `file`, where it is a file
/// of its own of at most [`LARGEST`]; none where nothing is there.
fn read(file: &Path) -> Result<Option<Vec<u8>>, String> {
    let unread = |error: Errno| format!("can't be read: {}", io::Error::from(error));
    let Some(folder) = file.parent() else {
        return Ok(None);
    };
    let folder: OwnedFd = match rustix::fs::open(
        folder,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    ) {
        Ok(folder) => folder,
        Err(Errno::NOENT) => return Ok(None),
        Err(error) => return Err(unread(error)),
    };
    let stat = match rustix::fs::statat(&folder, FILE, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => stat,
        Err(Errno::NOENT) => return Ok(None),
        Err(error) => return Err(unread(error)),
    };
    let own = "is no file of its own";
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(own.to_owned());
    }
    // Asked again of what was opened, and opened without waiting, so
    // one swapped for a pipe meanwhile holds nothing.
    let opened = rustix::fs::openat(
        &folder,
        FILE,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(unread)?;
    let opened = fs::File::from(opened);
    if !opened.metadata().is_ok_and(|opened| opened.is_file()) {
        return Err(own.to_owned());
    }
    let mut resting = Vec::new();
    opened
        .take(LARGEST + 1)
        .read_to_end(&mut resting)
        .map_err(|error| format!("can't be read: {error}"))?;
    Ok(Some(resting))
}

/// What rested in `file`: the count, each change read as a
/// receptor's line is, so one that is none of its source's is left
/// out, and each unit of another source by its shape
/// ([`sources::rested`]); none where no file is there.
///
/// # Errors
///
/// When the file can't be read, is no file of its own, is larger than
/// [`LARGEST`], isn't the object a tray rests as, or counts past
/// [`MOST_COUNT`]. Why names the file and nothing in it.
pub(super) fn rested(file: &Path) -> Result<Option<Held>, String> {
    let unread = |why: &str| {
        format!(
            "what cells were told isn't taken up again: {} {why}",
            file.display()
        )
    };
    let Some(resting) = read(file).map_err(|why| unread(&why))? else {
        return Ok(None);
    };
    let rested: Option<Value> = (resting.len() as u64 <= LARGEST)
        .then(|| serde_json::from_slice(&resting).ok())
        .flatten();
    let (Some(seq), Some(units)) = (
        rested
            .as_ref()
            .and_then(|rested| rested.get("seq")?.as_u64()),
        rested
            .as_ref()
            .and_then(|rested| rested.get("units")?.as_array()),
    ) else {
        return Err(unread("isn't what a node rests there"));
    };
    if seq > MOST_COUNT {
        return Err(unread("counts past what a node reaches"));
    }
    // Each is a receptor's line, with when it was said and whether it
    // ended beside it: a change may have ended by a line that said no
    // state, so that isn't judged again by the state it holds. One
    // with no such time is taken as said long ago, and goes at the
    // next gathering. A unit of another source is read by its shape
    // alone, the table that says it not yet read, and judged by that
    // table once it is ([`Tray::opened`](super::Tray::opened)).
    let units = units
        .iter()
        .take(MOST_UNITS)
        .filter_map(|rested| {
            let mut line = rested.as_object()?.clone();
            let at = line.remove("said").and_then(|at| at.as_i64()).unwrap_or(0);
            let ended = line.remove("ends").and_then(|ends| ends.as_bool());
            let said =
                sources::rested(&line).or_else(|| changes::said(&Value::Object(line)).ok())?;
            let kept = Kept {
                fields: said.fields,
                ended: ended.unwrap_or(said.ends),
                said: at,
            };
            Some((said.unit, kept))
        })
        .collect();
    // Whether lanes said into the tray rests beside them, and is read
    // as set only where it says so: nothing here ever unsets it.
    let lanes = rested
        .as_ref()
        .and_then(|rested| rested.get("lanes")?.as_bool());
    Ok(Some(Held {
        seq,
        units,
        lanes: lanes == Some(true),
        ..Held::default()
    }))
}
