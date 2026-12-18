//! What a walk says of the folders it passed by: those reached again,
//! those gone since they were listed, and those met with as much in
//! mind as it keeps.

use super::{Folders, MINDFUL, Walk};
use std::path::{Path, PathBuf};

/// Counts one more folder a walk passed by, and keeps the first.
pub(super) fn passed(met: &mut (u64, Option<PathBuf>), path: &Path) {
    met.0 += 1;
    met.1.get_or_insert_with(|| path.to_owned());
}

/// What a walk says of the folders it didn't walk again, and of what
/// it met with as much in mind as it keeps.
pub(super) fn passed_by<F: Folders>(walk: &Walk<'_, F>) -> Vec<String> {
    let mut notes = Vec::new();
    if let (met, Some(first)) = &walk.again {
        notes.push(format!(
            "{met} of the folders beneath the roots have the number of one walked before \
             and weren't walked again, the first {}: a folder mounted at two places is \
             counted where it was first met, and one that only shares a number is in no \
             class",
            crate::said(first)
        ));
    }
    if let (met @ 1.., Some(first)) = &walk.gone {
        notes.push(format!(
            "{met} of the folders beneath the roots were gone when they were opened or \
             listed, the first {}: one deleted holds nothing, and one moved meanwhile is \
             counted where it lies now only if the walk came there after",
            crate::said(first)
        ));
    }
    if let (met @ 1.., bytes) = walk.forgot {
        notes.push(format!(
            "{met} times a file of several names or a clone's copy was met with {} files, \
             clones and folders in mind, as many as a walk keeps: up to {} that such a \
             file holds or such a copy shares is laid to no class, since one forgotten \
             could be counted twice",
            walk.most.minded,
            crate::units::shown(bytes)
        ));
    }
    if let (met @ 1.., Some(first)) = &walk.unwalked {
        notes.push(format!(
            "{met} of the folders beneath the roots weren't walked into, the first {}: \
             {MINDFUL}",
            crate::said(first)
        ));
    }
    if let (met @ 1.., Some(first)) = &walk.unlisted {
        notes.push(format!(
            "{met} of the folders beneath the roots weren't listed, the first {}: each \
             holds more entries than the walk had room left to list at once, the folders \
             above it held listed",
            crate::said(first)
        ));
    }
    notes
}
