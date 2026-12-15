//! What a file gives the group of the folder it lands in.
//!
//! The mode another machine says of a file is of its own accounts.
//! On a worker machine the node lays the file and the sessions that
//! write it are another account, of the folder's group: laid at
//! home's mode they read it and can't write it where it stands. So
//! in a folder that gives its group write and passes its group on
//! to what is made in it, a file is laid giving that group what its
//! mode gives its owner.
//!
//! A file crosses again only as it changes, so one an older build
//! laid would stay its owner's alone to write until then. A node
//! gives it the same where it stands as a link first says its
//! quest ([`Quest::give_group`]): a change of mode alone, with no
//! byte written and no time of writing moved, so nothing crosses
//! for it.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};

use super::{PERMISSIONS, Quest};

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

impl Quest {
    /// Gives its folder's group what its mode gives its owner to
    /// each file of this quest this machine carries that lies in a
    /// folder its group works in and lacks it, and answers how many
    /// it gave. One stat a folder, and one open and one stat a file
    /// in a folder its group works in. A file this account may not
    /// open or change, as one a session wrote, is passed over, and
    /// is tried again as the next link first says the quest. It
    /// holds neither the quest's lock nor its ledger: it reads and
    /// writes no byte of a file.
    ///
    /// # Errors
    ///
    /// Where a folder of the quest can't be walked.
    pub fn give_group(&self) -> io::Result<usize> {
        let mut stand: BTreeMap<PathBuf, u32> = BTreeMap::new();
        let mut given = 0;
        self.each_file(&mut |shared| {
            let path = self.path_of(&shared)?;
            let Some(folder) = path.parent() else {
                return Ok(());
            };
            let known = stand.get(folder).copied();
            let stands = known.unwrap_or_else(|| stands_at(folder));
            stand.insert(folder.to_path_buf(), stands);
            if worked_in(stands) && gave(&path, stands) {
                given += 1;
            }
            Ok(())
        })?;
        Ok(given)
    }
}

/// Whether the file at `path`, in a folder whose mode is `folder`,
/// lacked what its group is given there and was given it. It is
/// opened never through a link, and what was opened is what is
/// judged and changed, so a link put in a file's place meanwhile
/// gives nothing to what it points at. A file with more names than
/// one is passed over: a mode changed by one name is changed under
/// every other, wherever those are.
fn gave(path: &Path, folder: u32) -> bool {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let Ok(opened) = rustix::fs::open(path, flags, Mode::empty()) else {
        return false;
    };
    let file = fs::File::from(opened);
    let Ok(held) = file.metadata() else {
        return false;
    };
    let mode = held.permissions().mode() & PERMISSIONS;
    let wanted = laid_in(folder, mode);
    let lacks = held.is_file() && held.nlink() == 1 && wanted != mode;
    lacks
        && file
            .set_permissions(fs::Permissions::from_mode(wanted))
            .is_ok()
}
