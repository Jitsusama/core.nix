//! What a worker's node keeps of the quests it read from the machine
//! it hangs from, so a session reads them again while that machine
//! gives no answer.
//!
//! Nothing keeps a copy at this commit: what stands here is the
//! shape the cases below hold it to, and each fails until a copy
//! is kept.

use std::io;
use std::path::Path;

/// A quest's README, without which nothing of the quest is read.
const README: &str = "README.md";

/// The size of the disk a folder lies on and how much of it is left
/// to write, in bytes.
type Disk = fn(&Path) -> io::Result<(u64, u64)>;

/// Whether a disk of `size` bytes with `free` of them left to write
/// is too full to take one more copy. No disk is said to be, at this
/// commit.
pub(in crate::node) const fn full(size: u64, free: u64) -> bool {
    let _ = (size, free);
    false
}

/// The disk `folder` lies on, as the system counts it for the
/// account that asks.
fn disk_of(folder: &Path) -> io::Result<(u64, u64)> {
    let disk = rustix::fs::statvfs(folder)?;
    let bytes = |blocks: u64| blocks.saturating_mul(disk.f_frsize);
    Ok((bytes(disk.f_blocks), bytes(disk.f_bavail)))
}

/// What a node keeps of the quests it read from the machine it
/// hangs from.
pub(in crate::node) struct Keep {
    /// How its disk is asked how full it is.
    disk: Disk,
}

impl Keep {
    /// What the node of the machine `here`, of `realm`, keeps under
    /// `state`, its own folder, of the quests it read from `lender`.
    pub(in crate::node) fn of(
        state: &Path,
        (here, lender): (&str, &str),
        realm: &str,
    ) -> Option<Self> {
        let _ = (state, here, lender, realm);
        Some(Self { disk: disk_of })
    }

    /// Keeps `text` as the document `name` of the quest `id`: not
    /// at this commit, which keeps nothing.
    ///
    /// # Errors
    ///
    /// Why it isn't kept, where something keeps it from being.
    pub(in crate::node) fn keep(&self, id: &str, name: &str, text: &str) -> Result<(), String> {
        let _ = (id, name, text, self.disk);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{Keep, README, disk_of, full};

    /// A quest's id.
    const OSPREY: &str = "QEST-20261101-OSPREY";

    // KP0L6A's term for the kept store, 18 December: «the keep stops
    // taking at 63% of the machine's disk», the mark his disks are
    // held under with room to spare.
    #[test]
    fn a_disk_at_its_fill_takes_no_more_copies() {
        let gib = 1024 * 1024 * 1024_u64;
        assert!(
            !full(1000 * gib, 371 * gib),
            "a disk 62.9% used takes a copy"
        );
        assert!(
            full(1000 * gib, 370 * gib),
            "a disk 63% used takes none: nothing is kept past it"
        );
        assert!(full(1000 * gib, 0), "nor does one with nothing left");
        assert!(full(0, 0), "nor one of no size, which is no disk to fill");
    }

    #[test]
    fn nothing_is_kept_on_a_disk_at_its_fill_and_what_was_kept_stands() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (size, free) = disk_of(dir.path()).expect("the disk the folder lies on");
        assert!(
            size > 0 && free <= size,
            "a disk says its size and what is left of it: {size}, {free}"
        );
        let mut keep = Keep::of(dir.path(), ("skiff", "osprey"), "w").expect("a store");
        keep.disk = |_| Ok((1000, 1000));
        let kept = keep.keep(OSPREY, README, "# Osprey Fishes the Bay\n");
        assert_eq!(kept, Ok(()), "kept while the disk has room");
        keep.disk = |_| Ok((1000, 370));
        let refused = keep.keep(OSPREY, "JOURNEY.md", "- cast\n");
        assert_eq!(
            refused.as_ref().map_err(String::as_str),
            Err("its disk is 63 parts in a hundred used, or more"),
            "a full disk takes no more"
        );
        let store = dir.path().join("kept-of").join("osprey");
        let folder = store.join(OSPREY);
        assert!(
            folder.join(README).is_file() && !folder.join("JOURNEY.md").exists(),
            "and what was kept before stands"
        );
        let left = fs::read_dir(store.join(".laying")).map_or(0, Iterator::count);
        assert_eq!(left, 0, "nothing is left where a file is made");
    }

    #[test]
    fn a_document_is_kept_only_beside_its_quests_readme_and_under_a_plain_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let keep = Keep::of(dir.path(), ("skiff", "osprey"), "w").expect("a store");
        let folder = dir.path().join("kept-of").join("osprey").join(OSPREY);
        let day = "attachments/journey/2026-11-01-osprey.md";
        let _ = keep.keep(OSPREY, "JOURNEY.md", "- cast\n");
        assert!(
            !folder.exists(),
            "no document of a quest whose README isn't kept"
        );
        let _ = keep.keep(OSPREY, README, "# Osprey Fishes the Bay\n");
        for name in ["attachments", "../README.md", ".hidden", "a/b/c/d.md", "", day] {
            let _ = keep.keep(OSPREY, name, "- cast\n");
        }
        assert!(
            folder.join(day).is_file(),
            "a day of its journey is kept, two folders below its quest's"
        );
        let mut held: Vec<_> = fs::read_dir(&folder)
            .expect("the quest's folder")
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        held.sort();
        assert_eq!(
            held,
            ["README.md", "attachments"],
            "and nothing under a name no document has"
        );
        assert!(
            Keep::of(dir.path(), ("skiff", "../osprey"), "w").is_none(),
            "nor anything of a machine no folder is named by"
        );
    }
}
