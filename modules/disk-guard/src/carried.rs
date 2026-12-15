//! The quests a carry took a session of to another machine, by the
//! marks the carry left in each one's scratch on the machine it left.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The endings of the files a carry leaves in `handover/MACHINE/` of a
/// quest's scratch on the machine it leaves, each named for the session
/// carried, or for the quest where no session ran: the one the node
/// writes before it shares the quest for the carry, and the one the
/// harness writes once the carry is whole.
const MARKS: [&str; 2] = [".going", ".done.json"];

/// Whether a carry's mark stands in the quest's `workspace`, so a
/// session of the quest was carried from this machine to another and
/// the quest is worked there: one whose scratch here is kept as a live
/// session's is. On 15 December a laptop's guard took six entries a
/// quest had left beside its `tmp/`, three minutes after its session
/// was carried to another machine: a carried session leaves no process,
/// record or roster behind, so its quest read as nobody's. A mark holds
/// for as long as it stands, whatever its age and through any boot,
/// since a carry outlives both and only whoever carried the session
/// knows it came back or ended; it's the name that marks, read for
/// nothing it holds. A link or a folder by a mark's name is no mark.
/// What can't be read holds: the folder of handovers or a machine's in
/// it that won't list, or lists part way, and a mark listed that can't
/// be looked at.
#[must_use]
pub fn holds(workspace: &Path) -> bool {
    let Some(machines) = listed(&workspace.join("handover")) else {
        return true;
    };
    machines
        .iter()
        .any(|machine| listed(machine).is_none_or(|left| left.iter().any(|path| stands(path))))
}

/// The entries of `folder`: none of them where it isn't there or is no
/// folder, and nothing where it can't be listed whole.
fn listed(folder: &Path) -> Option<Vec<PathBuf>> {
    match fs::read_dir(folder) {
        Ok(entries) => entries
            .map(|entry| entry.map(|entry| entry.path()).ok())
            .collect(),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Some(Vec::new())
        }
        Err(_) => None,
    }
}

/// Whether `path` is a carry's mark: a file by one of their names, or
/// one by such a name that can't be looked at. One gone since it was
/// listed is none.
fn stands(path: &Path) -> bool {
    let named = path.file_name().is_some_and(|name| {
        let name = name.as_encoded_bytes();
        MARKS.iter().any(|mark| name.ends_with(mark.as_bytes()))
    });
    named
        && match fs::symlink_metadata(path) {
            Ok(meta) => meta.is_file(),
            Err(error) => error.kind() != ErrorKind::NotFound,
        }
}
