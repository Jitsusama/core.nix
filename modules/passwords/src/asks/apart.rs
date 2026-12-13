//! Where an ask from another machine runs: a folder made for it alone,
//! its home too, and what of the fence's list still needs hiding once
//! the account's home is emptied whole.
//!
//! Such an ask was written by what reads another machine's text, so its
//! command gets nothing of this account's to read or write. Its folder
//! is in the daemon's own folder of the runtime folder, which no fenced
//! command writes, so none can lay a link there for a release to write
//! through. That is memory, which suits a command that calls a service
//! and keeps little.

use std::ffi::OsString;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use super::{is_folder, real};

/// The folder, in the daemon's own of the runtime folder, holding each
/// such ask's folder, named by the ask's id.
const APART: &str = "apart";

/// The folder of the ask with this id, under the runtime folder.
fn folder(runtime: &Path, id: &str) -> PathBuf {
    runtime.join("passwords").join(APART).join(id)
}

/// Makes the ask's folder, empty and the account's alone, and says
/// where it is.
///
/// # Errors
///
/// Where it can't be made.
pub(super) fn made(runtime: &Path, id: &str) -> std::io::Result<PathBuf> {
    let folder = folder(runtime, id);
    // An id is random, so a folder is met again only where an ask is
    // put up twice under one id, and what the first left is cleared. A
    // daemon that stopped as a command ran leaves that ask's folder
    // until the runtime folder itself goes, when the session ends.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)?;
    Ok(folder)
}

/// Removes the ask's folder with all its command left there, telling the
/// journal where it can't; one never made is nothing to remove.
pub(super) fn removed(runtime: &Path, id: &str) {
    let folder = folder(runtime, id);
    if let Err(why) = std::fs::remove_dir_all(&folder)
        && why.kind() != std::io::ErrorKind::NotFound
    {
        eprintln!("<4>passwords: can't remove {}: {why}", folder.display());
    }
}

/// bubblewrap's arguments emptying what the fence's list and the
/// machine's own rows name from `home` that lies outside it, a link's
/// target that leads there: all that still needs hiding once the home is
/// emptied whole. A folder is made empty and anything else read as
/// empty, and a row under a folder already made empty is passed by,
/// since bubblewrap can't make a place to mount on inside it.
pub(super) fn hiding_outside(home: &Path, listed: &[String]) -> Vec<OsString> {
    let within = real(home).unwrap_or_else(|| home.to_owned());
    let mut args: Vec<OsString> = Vec::new();
    let mut emptied: Vec<PathBuf> = Vec::new();
    for listed in listed {
        let named = listed.strip_suffix('/').unwrap_or(listed);
        let Some(over) = real(&home.join(named)).filter(|over| !over.starts_with(&within)) else {
            continue;
        };
        if emptied
            .iter()
            .any(|folder| over != *folder && over.starts_with(folder))
        {
            continue;
        }
        if is_folder(&over) {
            args.extend(["--tmpfs".into(), over.clone().into()]);
            args.extend(["--remount-ro".into(), over.clone().into()]);
            emptied.push(over);
        } else {
            args.extend(["--ro-bind".into(), "/dev/null".into(), over.into()]);
        }
    }
    args
}
