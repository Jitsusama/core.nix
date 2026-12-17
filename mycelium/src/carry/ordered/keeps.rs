//! A line kept in a machine's record of carries: added as a line of
//! its own, to a file its own account alone reads and writes.

use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::Value;

/// The one lock each line kept in a record of carries is written
/// under ([`holding`]).
static KEEPING: Mutex<()> = Mutex::new(());

/// Holds the lock every line kept in a record of carries is written
/// under, until what it gives is dropped: for a trim, which writes
/// the record again beside itself and moves that into its place, so
/// a line added meanwhile would go to the file moved away and be
/// lost with it. Every writer of a record is a task of its node, so
/// a lock in the node's process holds them all.
pub(in crate::carry) fn holding() -> MutexGuard<'static, ()> {
    KEEPING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The mode a record of carries is made with ([`keep`]): its own
/// account's to read and write, and no other's.
pub(in crate::carry) const OWN_ALONE: u32 = 0o600;

/// Shuts `kept`, a record of carries as it is written again
/// ([`keep`]), to every account but its own, where others may read it
/// and none of them write it: one made before 9 December 2026 took
/// its maker's mask. One another account could write is left as it
/// stands: shut, a node would believe what was written into it while
/// it stood open, which it refuses for as long as the file shows it
/// could be. One that can't be shut is kept as it is, the line
/// written all the same.
pub(in crate::carry) fn shut_to_others(kept: &fs::File) {
    use std::os::unix::fs::PermissionsExt as _;
    let Ok(mode) = kept.metadata().map(|held| held.permissions().mode()) else {
        return;
    };
    if mode & 0o077 != 0 && mode & 0o022 == 0 {
        let _ = kept.set_permissions(fs::Permissions::from_mode(mode & 0o700));
    }
}

/// Keeps `line`, one carry ordered, as a line of its own in `file`,
/// making its folder where it isn't yet; after a line a write cut short,
/// it starts a line of its own, so it is never lost with that one. The
/// file is made for its own account alone ([`OWN_ALONE`]), whatever
/// mask the node runs under, and one others may read is shut to them
/// ([`shut_to_others`]) (a lead's order of 9 December 2026).
///
/// What it gives: who may read or write the record of who asked each
/// carry no longer hangs on how the node was started.
///
/// # Errors
///
/// When the file can't be written.
pub fn keep(file: &Path, line: &Value) -> io::Result<()> {
    kept_in(file, line, true)
}

/// Keeps `line` as a line of its own in `file` as [`keep`] does, but
/// for the file's mode: made, it takes its maker's mask, and standing,
/// it is left as it is. For the carries asked, which that order
/// doesn't name and whose keeping writes them again with the mode
/// they have.
///
/// # Errors
///
/// When the file can't be written.
pub(in crate::carry) fn keep_as_it_stands(file: &Path, line: &Value) -> io::Result<()> {
    kept_in(file, line, false)
}

/// Keeps `line` as a line of its own in `file` ([`keep`]), made and
/// shut for its own account alone where `own_alone`.
fn kept_in(file: &Path, line: &Value, own_alone: bool) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt as _;
    let _keeping = holding();
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut opening = OpenOptions::new();
    opening.create(true).read(true).append(true);
    if own_alone {
        opening.mode(OWN_ALONE);
    }
    let mut kept = opening.open(file)?;
    if own_alone {
        shut_to_others(&kept);
    }
    let after = if crate::carry::kept::cut_short(&mut kept)? {
        "\n"
    } else {
        ""
    };
    // One write a line, so two carries kept at once never interleave.
    kept.write_all(format!("{after}{line}\n").as_bytes())
}
