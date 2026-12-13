//! The list of the machines made for agents to share
//! ([`super::Book::agent_machines`]), by either of its names: how one
//! list is read, and how it is written again.
//!
//! The list is a file beside the book, named by an earlier word
//! ([`EARLIER`]), and is to be [`LATER`]. More than the node
//! reads and writes it: a provider's program adds the machines it
//! makes and takes out those it releases, a program of a machine's own
//! reads it each minute, and a hand may write a line placement trusts.
//! A machine is also stepped back to an older build as well as on to
//! a newer. So the name moves in steps, readers first. Every build
//! from this one reads both lists as one, a machine named in either
//! being one; it writes a machine to the earlier, as each build before
//! it and each of those programs does; and it takes a machine out of
//! each list that stands, so no list keeps a name the other let go.
//! A later build writes the later, only once nothing runs that reads
//! the earlier alone. A list is never made for the taking out of a
//! name, and neither is ever removed.
//!
//! Each list is written under a lock of its own, the list's name and
//! `.lock`, and put in place whole from the list's name and `.next`,
//! so the earlier's are what they were, and what else writes a list
//! holds the lock every build before this one held.

use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::io::{self, Read as _, Write as _};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::LIST_AT_MOST;

/// The name the list has: the file beside the book that names the
/// machines made for agents to share ([`super::Book::agent_machines`]).
pub const EARLIER: &str = "agent-rooms";

/// The name the list is to have.
pub(super) const LATER: &str = "agent-machines";

/// How long a rewrite of a list waits for its lock, a try each
/// [`LOCK_EVERY`], before it gives up: the node holds it only while it
/// writes the list, so one held longer is held by something else, and
/// a node waiting on it would answer nothing meanwhile.
const LOCK_TRIES: u32 = 20;

/// How long a rewrite waits between tries of a list's lock.
const LOCK_EVERY: Duration = Duration::from_millis(50);

/// The machines the list at `path` names: a machine's name a line,
/// what follows a `#` and blank lines passed over. One that isn't
/// there names none, and so does one that can't be read or isn't a
/// plain file, said in the node's journal once each time that
/// changes, `last` holding why it couldn't be at the last read. Only
/// its first [`LIST_AT_MOST`] bytes are read.
pub(super) fn named_at(path: &Path, last: &Mutex<Option<String>>) -> BTreeSet<String> {
    let read = said_at(path);
    let unread = read
        .as_ref()
        .err()
        .filter(|error| error.kind() != io::ErrorKind::NotFound)
        .map(ToString::to_string);
    let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
    if *last != unread {
        match (&unread, &read) {
            (Some(why), _) => {
                said!(
                    "{} names no rooms, as it can't be read: {why}",
                    path.display()
                );
            }
            (None, Ok(_)) => said!("{} can be read again", path.display()),
            (None, Err(_)) => said!("{} is gone, so it names no rooms", path.display()),
        }
        last.clone_from(&unread);
    }
    drop(last);
    read.unwrap_or_default()
        .lines()
        .filter_map(machine_of)
        .map(str::to_owned)
        .collect()
}

/// Writes the list at `path` again as `change` leaves its lines, each
/// with its own ending as it stood, where it says it changed them,
/// holding the lock beside it meanwhile, and putting the new file in
/// place whole and synced, so a placement never reads half of one. A
/// list of [`LIST_AT_MOST`] bytes or more is refused, read or to be
/// written, since what lay past it would be lost or cut, and so is a
/// link, which a rewrite would replace with a file.
pub(super) fn rewrite_at(
    path: &Path,
    change: impl FnOnce(&mut Vec<String>) -> bool,
) -> io::Result<bool> {
    use std::os::unix::fs::OpenOptionsExt as _;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let lock_name = format!("{name}.lock");
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_file_name(&lock_name))?;
    let mut tries = 0;
    loop {
        match rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => break,
            Err(rustix::io::Errno::WOULDBLOCK) if tries < LOCK_TRIES => {
                tries += 1;
                std::thread::sleep(LOCK_EVERY);
            }
            Err(rustix::io::Errno::WOULDBLOCK) => {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    format!(
                        "{lock_name} beside it is held by something else, so it isn't \
                         written: ask again"
                    ),
                ));
            }
            Err(error) => return Err(error.into()),
        }
    }
    let found = std::fs::symlink_metadata(path);
    if found.is_ok_and(|found| found.is_symlink()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "it is a link, so it isn't written again: change what it leads to by hand",
        ));
    }
    let said = match said_at(path) {
        Ok(said) => said,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    if said.len() as u64 >= LIST_AT_MOST {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("it holds {LIST_AT_MOST} bytes or more, so it isn't written again"),
        ));
    }
    let mut lines: Vec<String> = said.split_inclusive('\n').map(str::to_owned).collect();
    if !change(&mut lines) {
        return Ok(false);
    }
    let text = lines.concat();
    if text.len() as u64 >= LIST_AT_MOST {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("it would hold {LIST_AT_MOST} bytes or more, past what is read"),
        ));
    }
    let next = path.with_file_name(format!("{name}.next"));
    if let Err(error) = std::fs::remove_file(&next)
        && error.kind() != io::ErrorKind::NotFound
    {
        return Err(error);
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o644)
        .open(&next)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    std::fs::rename(&next, path)?;
    Ok(true)
}

/// The machine a line of a list names, if any: what precedes a `#`,
/// trimmed.
pub(super) fn machine_of(line: &str) -> Option<&str> {
    line.split('#')
        .next()
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// What the list at `path` says, read only where it is a plain file,
/// so a pipe or a device left there never holds a placement, and only
/// so far as [`LIST_AT_MOST`].
fn said_at(path: &Path) -> io::Result<String> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "it isn't a plain file",
        ));
    }
    let mut said = String::new();
    std::fs::File::open(path)?
        .take(LIST_AT_MOST)
        .read_to_string(&mut said)?;
    Ok(said)
}
