//! Which changes were open in each repository at the last reading, kept
//! so that one which has since merged or closed is read once more and a
//! cell sensing its repository hears how it ended.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The most numbers kept of one repository: the greatest, which are the
/// newest.
const MOST: usize = 500;

/// The numbers last seen open, by the repository's unit.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Open(BTreeMap<String, BTreeSet<u64>>);

impl Open {
    /// Where it is kept in the program's state `folder`.
    pub fn file(folder: &Path) -> PathBuf {
        folder.join("open.json")
    }

    /// What `file` keeps.
    pub fn read(file: &Path) -> Self {
        // A file that isn't there or can't be read keeps nothing, so each
        // change open now is read as newly so: the cost is one that ended
        // since, unheard, and no reading is lost over it.
        std::fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// The numbers last seen open in `repository`.
    pub fn of(&self, repository: &str) -> BTreeSet<u64> {
        self.0.get(repository).cloned().unwrap_or_default()
    }

    /// Adds `numbers` to those open in `repository`, keeping the newest.
    pub fn add(&mut self, repository: &str, numbers: impl IntoIterator<Item = u64>) {
        let open = self.0.entry(repository.to_owned()).or_default();
        open.extend(numbers);
        while open.len() > MOST {
            open.pop_first();
        }
    }

    /// Keeps it at `file`, whole or not at all, for its owner alone.
    pub fn keep(&self, file: &Path) -> io::Result<()> {
        repos::kept::write(file, &serde_json::to_vec(self).map_err(io::Error::other)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TERN: &str = "changes/github.com/jsama/tern";

    #[test]
    fn what_was_open_is_kept_and_read_back() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = Open::file(folder.path());
        let mut open = Open::default();
        open.add(TERN, [12, 7]);
        open.add(TERN, [13]);
        open.keep(&file).expect("it is kept");
        let read = Open::read(&file);
        assert_eq!(read, open);
        assert_eq!(read.of(TERN), BTreeSet::from([7, 12, 13]));
        assert_eq!(read.of("changes/github.com/jsama/skiff"), BTreeSet::new());
    }

    #[test]
    fn a_file_that_isnt_there_or_isnt_ours_keeps_nothing() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = Open::file(folder.path());
        assert_eq!(Open::read(&file), Open::default());
        std::fs::write(&file, "not json").expect("the file is written");
        assert_eq!(Open::read(&file), Open::default());
    }

    #[test]
    fn only_the_newest_numbers_of_a_repository_are_kept() {
        let mut open = Open::default();
        open.add(TERN, 1..=600);
        let kept = open.of(TERN);
        assert_eq!(
            (kept.len(), kept.first(), kept.last()),
            (500, Some(&101), Some(&600))
        );
    }
}
