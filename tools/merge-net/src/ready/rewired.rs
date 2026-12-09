//! Which of the manifests and locks main moved since a pass can make a
//! check read the change that the pass never named.
//!
//! A crate comes to read another by its manifest, so a check of a
//! crate that newly reads the change's was named by no pass, and a
//! head main moved such a file under takes main in (`overlap.rs`).
//! Until 9 December any crate's manifest or lock did that, wherever
//! it was: #9070 moved modules/cadence/Cargo.lock, and `ready` turned
//! #9075 and #9067 from the merge for it, two changes to QML files of
//! Slack's and the launcher's, each sent to take main in and run whole
//! again.
//!
//! One reaches the change where it is among what main moved in a crate
//! the change's crates are in, read or are read by. That is read from
//! the head's manifests, main's, and the two taken as one tree's, so a
//! crate main made read the change's is seen by main's, and where git
//! couldn't read the crates it is every file main moved (`earlier`).
//! Or where its folder holds a file of the change's: a workspace's own
//! manifest and lock are in no crate, and one at the tree's top is
//! over every crate.
//!
//! Still not seen: a crate that comes to read the change's through a
//! dependency only its workspace's manifest names a path for, since
//! crate-reach reads the paths a crate's own manifest names. The one
//! workspace in the tree on 9 December names none. The net runs every
//! check after the merge.

/// Each of `moved`, the files main moved since the pass, that is a
/// crate's manifest or lock and can reach the change whose files are
/// `files`: one among `shared`, what main moved beside the change's
/// crates, or one whose folder holds a file of the change's.
pub fn rewired(moved: &[String], shared: &[String], files: &[String]) -> Vec<String> {
    moved
        .iter()
        .filter(|file| {
            let (folder, name) = file.rsplit_once('/').unwrap_or(("", file.as_str()));
            matches!(name, "Cargo.toml" | "Cargo.lock")
                && (shared.contains(file) || files.iter().any(|own| under(folder, own)))
        })
        .cloned()
        .collect()
}

/// Whether `file` is under `folder`, which is the tree's top where it
/// has no name.
fn under(folder: &str, file: &str) -> bool {
    folder.is_empty()
        || file
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(files: &[&str]) -> Vec<String> {
        files.iter().map(|&file| file.to_owned()).collect()
    }

    #[test]
    fn a_far_crates_manifest_or_lock_reaches_no_change() {
        let moved = files(&[
            "modules/far/Cargo.lock",
            "modules/far/Cargo.toml",
            "modules/near/src/lib.rs",
            "docs/Cargo.toml.md",
            "modules/ne/Cargo.lock",
        ]);
        let own = files(&["modules/near/Shown.qml", "docs/near.md"]);
        assert_eq!(
            rewired(&moved, &files(&["modules/near/src/lib.rs"]), &own),
            Vec::<String>::new(),
            "a manifest or lock of a crate the change's crates aren't in, don't read and \
             aren't read by, one whose folder's name only begins as the change's does, or a \
             file that is neither, was said to reach the change"
        );
    }

    #[test]
    fn one_beside_the_changes_crates_or_over_its_files_reaches_it() {
        let moved = files(&[
            "modules/reads/Cargo.toml",
            "modules/far/Cargo.lock",
            "modules/set/Cargo.lock",
            "caf\u{e9}\n/Cargo.toml",
            "Cargo.lock",
        ]);
        let shared = files(&["modules/reads/Cargo.toml", "modules/reads/src/lib.rs"]);
        let own = files(&["modules/set/member/src/main.rs"]);
        assert_eq!(
            rewired(&moved, &shared, &own),
            files(&[
                "modules/reads/Cargo.toml",
                "modules/set/Cargo.lock",
                "Cargo.lock"
            ]),
            "a manifest main moved in a crate beside the change's, a workspace's lock over \
             a file of the change's, and a lock at the tree's top weren't each said to \
             reach it, in main's order, or one that reaches nothing was"
        );
        // Where git couldn't read the crates, every file main moved is
        // shared, and each manifest and lock among them reaches.
        assert_eq!(
            rewired(&moved, &moved, &files(&["docs/near.md"])),
            moved,
            "a manifest or lock among files all taken to reach the change was left out"
        );
    }
}
