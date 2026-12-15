//! What a file gives the group of the folder it lands in.
//!
//! The mode another machine says of a file is of its own accounts.
//! On a worker machine the node lays the file and the sessions that
//! write it are another account, of the folder's group: laid at
//! home's mode they read it and can't write it where it stands. So
//! in a folder that gives its group write and passes its group on
//! to what is made in it, a file is laid giving that group what its
//! mode gives its owner.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// The bits of a folder's mode that say its group writes in it and
/// that what is made in it is that group's too.
const GROUP_WORKS: u32 = 0o2020;

/// The mode a file sent at `mode` is laid at in `folder`
/// ([`laid_in`]), by one stat of the folder a file laid.
pub(super) fn for_its_group(folder: &Path, mode: u32) -> u32 {
    laid_in(stands_at(folder), mode)
}

/// The mode `folder` stands at: no bit of it where it can't be read,
/// so such a folder gives its group nothing.
fn stands_at(folder: &Path) -> u32 {
    fs::metadata(folder).map_or(0, |held| held.permissions().mode())
}

/// The mode a file sent at `mode` is laid at in a folder whose own
/// mode is `folder`: `mode`, with its group given what it gives its
/// owner where the folder is one its group works in.
pub(super) const fn laid_in(folder: u32, mode: u32) -> u32 {
    if worked_in(folder) {
        mode | ((mode & 0o700) >> 3)
    } else {
        mode
    }
}

/// Whether a folder whose mode is `folder` gives its group write
/// and passes its group on ([`GROUP_WORKS`]).
const fn worked_in(folder: u32) -> bool {
    folder & GROUP_WORKS == GROUP_WORKS
}
