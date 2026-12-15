//! What `mycelium holds` lists, and what it says where it can't: a
//! folder of holds that is there and can't be read ends the listing
//! as refused, said on stderr, rather than as one that lists none.
//!
//! [`super::held`] answers none for a folder it can't list or search,
//! as for one that holds none, so nothing left there holds a reader
//! up. Whoever begins a session by that answer, as a launcher does a
//! start pressed again, read none held where the truth was that
//! nothing could be told, and began a second beside the first (a
//! council, 2026-12-15). The listing asked for by name says which of
//! the two it is, by how it ends and in words.

use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;

/// Why what is held in `dir` can't be read, where the folder is
/// there: it doesn't list, or it lists and can't be searched, as
/// [`super::can_be_read`] judges. None of a folder that reads, and
/// none of one that isn't there, which holds nothing.
#[must_use]
pub fn unread(dir: &Path) -> Option<io::Error> {
    match std::fs::read_dir(dir) {
        Err(why) if why.kind() == io::ErrorKind::NotFound => None,
        Err(why) => Some(why),
        Ok(_) => std::fs::symlink_metadata(dir.join(".")).err(),
    }
}

/// Who asks for a listing, which decides what a refusal says and
/// whether a list of none ends well. Being on a worker machine and
/// having a line printed first are two facts: one flag for both told
/// a worker's session whose node gave no record to ask as another
/// account, of a folder that is its own (a council, 2026-12-15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// One that reads the folder of holds alone, as off a worker
    /// machine, where another account may hold them.
    Plain,
    /// A worker machine's session, the hold it runs in printed first
    /// as its node answered it.
    WorkerListed,
    /// A worker machine's session whose node gave no record of the
    /// hold it runs in, which its caller said.
    WorkerUnlisted,
}

/// What the listing says of `realm`'s folder of holds, `dir`, that
/// it couldn't read for `why`: that it lists nothing, that this says
/// nothing of whether anything is held, and who can read it. A
/// worker machine's session is named nobody to ask as, the folder
/// there being its own account's; and where the hold it runs in was
/// printed first it is told that one line stands alone, since told
/// it lists nothing, a caller written to these words threw away the
/// one record that was read well (a council, 2026-12-15).
#[must_use]
pub fn unread_said(realm: &str, dir: &Path, why: &io::Error, asker: Asker) -> String {
    let told = match asker {
        Asker::WorkerListed => {
            "so this lists the hold it runs in alone and says nothing of whether its account \
             holds another"
        }
        Asker::WorkerUnlisted => {
            "so this lists nothing and says nothing of whether anything is held"
        }
        Asker::Plain => {
            "so this lists nothing and says nothing of whether anything is held; ask as the \
             account that holds them"
        }
    };
    format!(
        "mycelium: what is held in {realm} can't be read ({}: {why}), {told}",
        dir.display()
    )
}

/// Lists what is held in `dir`, `realm`'s folder of holds: each a
/// JSON line on stdout, oldest first. Where the folder is there and
/// can't be read it lists nothing of it, says so on stderr
/// ([`unread_said`]) and ends as `refused`, the code the command's
/// table gives a thing not done on purpose, so a caller tells none
/// held from nothing told by how it ends. The lines alone don't say
/// it: behind a worker's own line a refusal leaves stdout as a whole
/// listing of one would.
///
/// # Errors
///
/// When a line can't be written, as where the reader left.
pub fn told(realm: &str, dir: &Path, refused: u8) -> io::Result<ExitCode> {
    listed(realm, dir, refused, Asker::Plain)
}

/// Lists as [`told`] does, for a worker machine's session, by
/// whether the hold it runs in was printed first (`own_listed`). A
/// refusal behind that line leaves it standing, and says it is all
/// that is listed. One whose node gave no record of that hold, and
/// whose account holds none, ends as `refused` too with nothing more
/// said: it runs in a hold, since a node names its worker socket
/// only to what it began in one, so a list of none that ended well
/// would say nothing is held, falsely.
///
/// # Errors
///
/// When a line can't be written, as where the reader left.
pub fn told_after(realm: &str, dir: &Path, refused: u8, own_listed: bool) -> io::Result<ExitCode> {
    let asker = if own_listed {
        Asker::WorkerListed
    } else {
        Asker::WorkerUnlisted
    };
    listed(realm, dir, refused, asker)
}

/// Lists what is held in `dir` for `asker`, or refuses, as [`told`]
/// and [`told_after`] say.
fn listed(realm: &str, dir: &Path, refused: u8, asker: Asker) -> io::Result<ExitCode> {
    if let Some(why) = unread(dir) {
        crate::lines::tell(&unread_said(realm, dir, &why, asker));
        return Ok(ExitCode::from(refused));
    }
    let held = super::held(dir);
    if asker == Asker::WorkerUnlisted && held.is_empty() {
        return Ok(ExitCode::from(refused));
    }
    let mut out = io::stdout().lock();
    for one in held {
        serde_json::to_writer(&mut out, &one).map_err(io::Error::from)?;
        writeln!(out)?;
    }
    Ok(ExitCode::SUCCESS)
}
