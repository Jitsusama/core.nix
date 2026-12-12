//! The fence a hold was started in, as its node says it beside the hold
//! ([`fenced`]): written once the hold stands, read back for as long as
//! it is held, and only ever tightened.

use std::fs;
use std::io;
use std::path::Path;

use super::{fenced, open_small, read_small, said_small};
use crate::declared::Kind;

/// Says the hold `id` in `dir` was started in the fence `kind`, for
/// [`fenced_in`] to read back for as long as it is held. A hold's id is
/// made anew for each start ([`super::new_id`]) and its holder takes the file
/// away before its program first runs, so none says an earlier start's
/// fence; one that can't be written whole is taken away too, so a part
/// of it never says a fence. What is said only ever tightens: a hold
/// said to run stricter already, as by a session that said strict
/// before its start's fence was written, keeps the stricter. The file
/// is its owner's alone to write whatever the node's mask, and is never
/// written through a link. Each fence said first takes away any other
/// left beside no record ([`forget_gone`]).
///
/// # Errors
///
/// When its file can't be written, so nothing says which fence it is in.
pub fn say_fenced(dir: &Path, id: &str, kind: Kind) -> io::Result<()> {
    use rustix::fs::{Mode, OFlags};
    use std::io::Write as _;
    forget_gone(dir, id);
    let kind = fenced_in(dir, id).map_or(kind, |said| said.max(kind));
    let said = serde_json::to_vec(&kind)?;
    let file = fenced(dir, id);
    let flags =
        OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let own = Mode::RUSR | Mode::WUSR;
    let written = rustix::fs::open(&file, flags, own)
        .and_then(|made| rustix::fs::fchmod(&made, own).map(|()| made))
        .map_err(io::Error::from)
        .and_then(|made| fs::File::from(made).write_all(&said));
    if written.is_err() {
        // Gone already, or never made: either way it says nothing.
        let _ = fs::remove_file(&file);
    }
    written
}

/// Takes away each fence said in `dir` of a hold whose record has gone.
/// A holder takes its own files away as it goes, its record first, so a
/// fence said of its hold just after, as by a start that answered as
/// its program ended, would stay beside nothing for good. The fence of
/// `id`, the hold being said, is left, so what is said of it only
/// tightens with its record or without; and so is one whose record
/// can't be looked at, which may stand.
///
/// This sweep lists the folder once for each fence said, which is at
/// most twice in a hold's life: as it starts, and when a session of it
/// first says strict, since the worker socket never says a strict word
/// already there (it reads it back first). Only a strict word that
/// can't be written is tried again, and the folder listed with it, at
/// each presence its session sends. A presence lists the folder as it
/// is, and reads each record in it, to find the hold it comes from;
/// this sweep adds a listing of its own only where a fence is said.
fn forget_gone(dir: &Path, id: &str) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let own = fenced(dir, id);
    for said in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        let left = said != own
            && said.extension().is_some_and(|kind| kind == "fenced")
            && matches!(said.with_extension("json").try_exists(), Ok(false));
        if left {
            let _ = fs::remove_file(&said);
        }
    }
}

/// The fence the node said it started the hold `id` in `dir` in
/// ([`say_fenced`]); none where it said none, as for one held before
/// nodes said it, or said one this build can't read.
#[must_use]
pub fn fenced_in(dir: &Path, id: &str) -> Option<Kind> {
    serde_json::from_str(read_small(&fenced(dir, id))?.trim()).ok()
}

/// [`fenced_in`], taken only from a file that belongs to one of
/// `trusted` and lets no other account write it, by the rule what a
/// machine declares is held to ([`crate::declared::trusted`]), judged
/// of the file as it was opened to be read: so none put in its place
/// between a look at it and the read is taken for the node's word.
///
/// # Errors
///
/// When what stands there is no such file, saying why.
pub fn fenced_by(dir: &Path, id: &str, trusted: &[u32]) -> Result<Option<Kind>, String> {
    let path = fenced(dir, id);
    let file = match open_small(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        // What the system says of a link it was told not to follow
        // reads as a loop of them, which sends its reader looking for one.
        Err(error) if error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error()) => {
            return Err(format!(
                "{} is a link, which is never followed",
                path.display()
            ));
        }
        Err(error) => return Err(format!("{} can't be opened: {error}", path.display())),
    };
    let about = file
        .metadata()
        .map_err(|error| format!("{} can't be looked at: {error}", path.display()))?;
    if !about.is_file() {
        return Err(format!("{} is no plain file", path.display()));
    }
    crate::declared::trusted(&path, &about, trusted)?;
    Ok(said_small(file).and_then(|said| serde_json::from_str(said.trim()).ok()))
}
