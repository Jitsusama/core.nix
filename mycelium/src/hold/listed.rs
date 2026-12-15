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

/// What the listing says of `realm`'s folder of holds, `dir`, that
/// it couldn't read for `why`: that it lists nothing, that this says
/// nothing of whether anything is held, and who can read it. Where
/// the hold its asker runs in was printed first (`own_listed`), as a
/// worker machine's node answers it ahead of what the asker's own
/// account holds, it says that one line stands alone, and names
/// nobody to ask as: the folder there is the asker's own account's,
/// and said to list nothing, a caller written to these words threw
/// away the one record that was read well (a council, 2026-12-15).
#[must_use]
pub fn unread_said(realm: &str, dir: &Path, why: &io::Error, own_listed: bool) -> String {
    let told = if own_listed {
        "so this lists the hold it runs in alone and says nothing of whether its account \
         holds another"
    } else {
        "so this lists nothing and says nothing of whether anything is held; ask as the \
         account that holds them"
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
/// table gives a thing not done on purpose, so a caller that reads
/// the lines alone can tell none held from nothing told.
///
/// # Errors
///
/// When a line can't be written, as where the reader left.
pub fn told(realm: &str, dir: &Path, refused: u8) -> io::Result<ExitCode> {
    told_after(realm, dir, refused, false)
}

/// Lists as [`told`] does, behind the hold the asker runs in where
/// that was printed first (`own_listed`): a refusal then leaves that
/// one line standing, and says it is all that is listed.
///
/// # Errors
///
/// When a line can't be written, as where the reader left.
pub fn told_after(realm: &str, dir: &Path, refused: u8, own_listed: bool) -> io::Result<ExitCode> {
    if let Some(why) = unread(dir) {
        crate::lines::tell(&unread_said(realm, dir, &why, own_listed));
        return Ok(ExitCode::from(refused));
    }
    let mut out = io::stdout().lock();
    for one in super::held(dir) {
        serde_json::to_writer(&mut out, &one).map_err(io::Error::from)?;
        writeln!(out)?;
    }
    Ok(ExitCode::SUCCESS)
}
