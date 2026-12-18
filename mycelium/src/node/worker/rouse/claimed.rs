//! A parked hold its node claimed for a carry, as the node's own looks
//! read it. A carry that packs a session at rest starts no program
//! for it, and from the claim until the carry ends its hold is the
//! carry's: a wake written meanwhile starts nothing, its holder
//! keeping it until the mark goes, and a line settled here as the
//! one that woke its session would be told to the machine it lands
//! on as one it took. So a look passes a claimed hold over, for a
//! line that lands and for its own time alike, settles nothing for
//! it, and what its session is owed stays owed: to be woken for
//! here once the claim is lifted, or where the session lands, by the
//! link that sends its lines after it.

use std::path::Path;

/// Whether a claim's mark stands beside the hold `id` in `folder`:
/// one look at the file, so each look of the node's may ask it of
/// every parked hold.
pub(in crate::node) fn stands(folder: &Path, id: &str) -> bool {
    folder
        .join(format!("{id}.claimed"))
        .symlink_metadata()
        .is_ok()
}

/// Whether a claim's mark stands beside the hold that `wake` wakes.
pub(super) fn holds(wake: &str) -> bool {
    let wake = Path::new(wake);
    let id = wake.file_stem().and_then(|id| id.to_str());
    (wake.parent().zip(id)).is_some_and(|(folder, id)| stands(folder, id))
}
