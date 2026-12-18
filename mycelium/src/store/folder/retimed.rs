//! A stamp at another's times: what a file given a new time, and
//! nothing else, is found at after.

use super::Stamp;

impl Stamp {
    /// This stamp at the times of `after`: what the file this is of
    /// is found at once it is given those times and nothing else of
    /// it moves. One replaced since, or given another length, mode
    /// or count of names, is found at another.
    #[must_use]
    pub fn at_times_of(self, after: &Self) -> Self {
        Self {
            modified: after.modified,
            changed: after.changed,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{Duration, SystemTime};

    use super::super::Folder;

    // Its own fault: a file given its written time alone, which the
    // system tells a watch of as of a write.
    #[test]
    fn a_file_touched_is_given_both_its_times() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("one.json");
        fs::write(&file, "{}").expect("laid");
        let folder = Folder::open(dir.path(), &[]).expect("the folder opens");
        let at = SystemTime::UNIX_EPOCH + Duration::from_secs(86_400);
        folder.touch("one.json", at).expect("touched");
        let found = fs::metadata(&file).expect("looked at");
        assert_eq!(
            (found.modified().ok(), found.accessed().ok()),
            (Some(at), Some(at)),
            "when it was written and when it was read"
        );
    }
}
