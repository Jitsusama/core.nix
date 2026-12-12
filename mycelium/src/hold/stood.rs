//! The mark that a hold's run began with no tree.
//!
//! A start that carries a zone has a tree cut for it before each run
//! of its command, and a cut that fails leaves the person's own to
//! begin where its holder stands. Its session's log is then kept
//! under that folder, so a later run that resumes it must begin there
//! too: in a tree cut since, pi would ask whether to fork the session
//! into it, of a terminal nobody may be at. The words that cut a tree
//! can't know how an earlier run began, so the first that begins with
//! no tree has the hold marked, `<id>.stood`, and its holder tells
//! each start after so ([`STOOD_SAID`]): told, the words cut nothing
//! and run the command where they stand. The mark is never taken back
//! while the hold lasts, so a hold marked gets no tree for a command
//! named afresh later either; it goes with the hold's other files.
//! (A lead's ruling of 10 December 2026.)

use std::io;
use std::path::{Path, PathBuf};

/// What a held program is told in where its hold is marked as begun
/// with no tree ([`stood`]): `1`, and nothing at all where it isn't,
/// whatever the person's environment holds under the name.
pub const STOOD_SAID: &str = "MYCELIUM_STOOD";

/// The file that marks the hold `id` in `dir` as one whose run began
/// with no tree, written once by its node or, where the folder is its
/// account's own, by `holds self stood`, and read by its holder alone,
/// before each start.
#[must_use]
pub fn stood(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.stood"))
}

/// Writes the mark at `mark`: empty, over nothing, so one that stands
/// is left, a link there isn't followed and nothing waits on a pipe
/// in its place.
///
/// # Errors
///
/// When the mark can't be written.
pub fn mark(mark: &Path) -> io::Result<()> {
    use rustix::fs::{Mode, OFlags};
    let marking = OFlags::WRONLY
        | OFlags::CREATE
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::NOCTTY
        | OFlags::CLOEXEC;
    rustix::fs::open(mark, marking, Mode::RUSR | Mode::WUSR)?;
    Ok(())
}

/// Marks the hold of the program running this as begun with no tree,
/// beside the parked mark its holder named it
/// ([`super::PARKED_SAID`]) and under the same name, where the folder
/// of holds is this account's own. False where no holder named it
/// one, as a program in no hold is named none.
///
/// # Errors
///
/// When the mark can't be written.
pub fn say_stood() -> io::Result<bool> {
    let parked = std::env::var_os(super::PARKED_SAID).map(PathBuf::from);
    let Some(parked) = parked.filter(|parked| parked.extension().is_some_and(|is| is == "parked"))
    else {
        return Ok(false);
    };
    mark(&parked.with_extension("stood")).map(|()| true)
}
