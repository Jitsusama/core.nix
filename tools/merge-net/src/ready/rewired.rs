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
//! One that reaches nothing is said as passed over, so a red main can
//! be traced to a head that merged past it.
//!
//! Still not seen is whatever crate-reach doesn't read as one crate
//! reading another, which any manifest's move stood behind for a stale
//! head until 9 December: a path in single quotes, or after a key
//! whose name holds the word; one only a workspace's manifest names;
//! and a file in no crate that a crate reads, Markdown or data, where
//! main makes another crate read it. No manifest in the tree spells a
//! path either way on 9 December, and its one workspace names none. A
//! head whose files main left alone merges past each on its pass, and
//! the net runs every check after the merge.

use super::overlap::Here;

/// How many of the files passed over are named in what is said.
const NAMED: usize = 3;

/// What main moved since a pass, beside the change that passed.
pub struct Since<'a> {
    /// Each file main moved since the pass.
    pub moved: &'a [String],
    /// Those main moved beside the change's crates, with each file
    /// both moved (`earlier`).
    pub shared: &'a [String],
    /// The change's own files.
    pub files: &'a [String],
}

impl Since<'_> {
    /// Each crate's manifest or lock main moved that can reach the
    /// change, in main's order.
    pub fn rewired(&self) -> Vec<String> {
        let reaches = |file: &&String| manifest(file) && self.reaches(file);
        self.moved.iter().filter(reaches).cloned().collect()
    }

    /// What is said of the manifests and locks main moved that reach
    /// nothing of the change, where there is one.
    pub fn passed_over(&self) -> Option<String> {
        let far = |file: &&str| manifest(file) && !self.reaches(file);
        let moved = self.moved.iter().map(String::as_str);
        let far: Vec<&str> = moved.filter(far).collect();
        let more = match far.len().saturating_sub(NAMED) {
            0 => String::new(),
            more => format!(" and {more} more"),
        };
        let named = far.iter().take(NAMED).copied().collect::<Vec<_>>();
        (!far.is_empty()).then(|| {
            format!(
                "main has moved {}{more} since the pass, in no crate this change's crates \
                 are in, read or are read by, and over none of its files, so it turns no \
                 head from the merge",
                super::plainly(&named.join(", "))
            )
        })
    }

    /// [`Self::rewired`], once what was passed over is said.
    pub fn told(&self) -> Vec<String> {
        if let Some(said) = self.passed_over() {
            eprintln!("merge-net: {said}");
        }
        self.rewired()
    }

    /// Whether `file`, a manifest or lock main moved, can reach the
    /// change: it is among `shared`, or its folder holds a file of
    /// the change's.
    fn reaches(&self, file: &str) -> bool {
        let folder = file.rsplit_once('/').map_or("", |(folder, _)| folder);
        self.shared.iter().any(|shared| shared == file)
            || self.files.iter().any(|own| under(folder, own))
    }
}

/// The manifests and locks that can reach the change `asked` names,
/// of `moved`, the files main moved since its pass, once what was
/// passed over is said.
pub fn of(asked: &Here, moved: &[String]) -> Vec<String> {
    let since = Since {
        moved,
        shared: asked.shared,
        files: asked.files,
    };
    since.told()
}

/// Whether `file` is a crate's manifest or lock, by its name.
pub(super) fn manifest(file: &str) -> bool {
    matches!(file.rsplit('/').next(), Some("Cargo.toml" | "Cargo.lock"))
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
    fn a_far_crates_manifest_or_lock_reaches_no_change_and_is_said_as_passed_over() {
        let moved = files(&[
            "modules/far/Cargo.lock",
            "modules/far/Cargo.toml",
            "modules/near/src/lib.rs",
            "docs/Cargo.toml.md",
            "modules/ne/Cargo.lock",
            "modules/near/below\n/Cargo.toml",
        ]);
        let since = Since {
            moved: &moved,
            shared: &files(&["modules/near/src/lib.rs"]),
            files: &files(&["modules/near/Shown.qml", "docs/near.md"]),
        };
        assert_eq!(
            since.rewired(),
            Vec::<String>::new(),
            "a manifest or lock of a crate the change's crates aren't in, don't read and \
             aren't read by, one whose folder's name only begins as the change's does, one \
             below the change's folder, or a file that is neither, was said to reach the \
             change"
        );
        assert_eq!(
            since.passed_over().as_deref(),
            Some(
                "main has moved modules/far/Cargo.lock, modules/far/Cargo.toml, \
                 modules/ne/Cargo.lock and 1 more since the pass, in no crate this \
                 change's crates are in, read or are read by, and over none of its files, \
                 so it turns no head from the merge"
            ),
            "the manifests and locks passed over weren't said, the first three by name, \
             or a file that is neither was counted among them"
        );
    }

    #[test]
    fn one_beside_the_changes_crates_or_over_its_files_reaches_it() {
        let moved = files(&[
            "modules/reads/Cargo.toml",
            "modules/set/Cargo.lock",
            "caf\u{e9}\n/Cargo.toml",
            "Cargo.lock",
        ]);
        let shared = files(&["modules/reads/Cargo.toml", "modules/reads/src/lib.rs"]);
        let since = Since {
            moved: &moved,
            shared: &shared,
            files: &files(&["modules/set/member/src/main.rs"]),
        };
        assert_eq!(
            since.rewired(),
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
        let unread = Since {
            shared: &moved,
            files: &files(&["docs/near.md"]),
            ..since
        };
        assert_eq!(
            (unread.rewired(), unread.passed_over()),
            (moved.clone(), None),
            "a manifest or lock among files all taken to reach the change was left out, \
             or said as passed over"
        );
    }
}
