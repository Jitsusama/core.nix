//! A file given a new time and nothing else: how it is given one,
//! and the stamp it is found at after.

use std::fs;
use std::io;
use std::time::SystemTime;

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

    /// Whether `after` is what the file this is of is found at once
    /// it is given another written time and nothing else of it moves
    /// ([`Self::at_times_of`]). One whose written time stands, as a
    /// file given another owner is, isn't.
    #[must_use]
    pub fn retimed_as(&self, after: &Self) -> bool {
        self.modified != after.modified && self.at_times_of(after) == *after
    }
}

/// Gives `file` the time `at`, as when it was last written and when
/// it was last read both. The system tells a watch of a file given
/// both as of one whose standing changed (`IN_ATTRIB`), and of one
/// given the written time alone as of one written (`IN_MODIFY`),
/// which a watch can't tell from a write in place: tried on a Linux
/// 7.3 with `futimens`. So whoever watches the file knows by the
/// word itself that no byte of it moved.
pub(super) fn retime(file: &fs::File, at: SystemTime) -> io::Result<()> {
    file.set_times(fs::FileTimes::new().set_accessed(at).set_modified(at))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::super::{Folder, stamp_at};
    use super::*;

    // Its own fault: a stamp taken for one given a time alone though
    // its written time stands, as a file given another owner is, or
    // though its length, mode, inode or count of names moved with
    // it, as a file written or replaced is.
    #[test]
    fn a_stamp_is_retimed_as_another_only_where_its_written_time_alone_moved() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::write(dir.path().join("one.json"), "{}").expect("laid");
        let one = (stamp_at(&dir.path().join("one.json")).expect("looked at")).expect("there");
        let retimed = Stamp {
            modified: one.modified + 1,
            changed: one.changed + 1,
            ..one
        };
        assert!(one.retimed_as(&retimed), "its times alone moved");
        assert!(!one.retimed_as(&one), "nothing moved");
        let changed = Stamp {
            changed: one.changed + 1,
            ..one
        };
        assert!(!one.retimed_as(&changed), "its written time stands");
        let others = [
            Stamp {
                len: one.len + 1,
                ..retimed
            },
            Stamp {
                mode: one.mode ^ 0o100,
                ..retimed
            },
            Stamp {
                inode: one.inode + 1,
                ..retimed
            },
            Stamp {
                names: 2,
                ..retimed
            },
        ];
        for other in others {
            assert!(!one.retimed_as(&other), "more than its times: {other:?}");
        }
    }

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
