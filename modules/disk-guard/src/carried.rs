//! The quests a carry took a session of to another machine, by the
//! marks the carry left in each one's scratch.

use std::fs;
use std::io::{Error, ErrorKind};
use std::path::Path;

/// The endings of the files a carry leaves in `handover/MACHINE/` of a
/// quest's scratch, after the name of the session carried, or of the
/// quest where no session ran: the mark the node leaves as it takes a
/// session to a machine, and the done file the session writes as it
/// hands over, before it ends. They are `GOING` and `DONE` of
/// `mycelium/src/carry/through.rs`, tied to them by these words alone.
const MARKS: [&str; 2] = [".going", ".done.json"];

/// Whether a carry's mark stands in the quest's `workspace`, so a
/// session of the quest was carried to another machine and the quest
/// is worked there: one that keeps here what it left beside its
/// `tmp/`. On 15 December a laptop's guard took six entries a quest
/// had left there, three minutes after its session was carried to
/// another machine: a carried session leaves no process, record or
/// roster behind, so its quest read as nobody's. A mark holds for as
/// long as it stands, whatever its age and through any boot, since a
/// carry outlives both and only whoever carried the session knows it
/// came back or ended; it's the name that marks, read for nothing it
/// holds. A link by a mark's name is no mark, and none is looked for
/// through a link where the folder of handovers or a machine's goes:
/// a link leads where a session pointed it, to marks of another quest
/// or a tree to list with no end. What can't be read holds: the folder
/// of handovers or a machine's in it that can't be looked at or won't
/// list, or lists part way, and a mark listed that can't be looked at.
#[must_use]
pub fn holds(workspace: &Path) -> bool {
    let marked = |machine: &Path| any(machine, stands).unwrap_or(true);
    any(&workspace.join("handover"), marked).unwrap_or(true)
}

/// Whether any entry of `folder` `holds`: none where it isn't there or
/// is no folder, a link to one among them, and nothing where it can't
/// be looked at or listed whole before one holds.
fn any(folder: &Path, holds: impl Fn(&Path) -> bool) -> Option<bool> {
    let absent = |error: &Error| {
        let kind = error.kind();
        matches!(kind, ErrorKind::NotFound | ErrorKind::NotADirectory)
    };
    match fs::symlink_metadata(folder) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Some(false),
        Err(error) if absent(&error) => return Some(false),
        Err(_) => return None,
    }
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if absent(&error) => return Some(false),
        Err(_) => return None,
    };
    for entry in entries {
        if holds(&entry.ok()?.path()) {
            return Some(true);
        }
    }
    Some(false)
}

/// Whether `path` is a carry's mark: a file named by one of their
/// endings after a name, or one so named that can't be looked at. One
/// gone since it was listed is none.
fn stands(path: &Path) -> bool {
    let named = path.file_name().is_some_and(|name| {
        let name = name.as_encoded_bytes();
        let ends = |mark: &&str| name.len() > mark.len() && name.ends_with(mark.as_bytes());
        MARKS.iter().any(ends)
    });
    named
        && match fs::symlink_metadata(path) {
            Ok(meta) => meta.is_file(),
            Err(error) => error.kind() != ErrorKind::NotFound,
        }
}
