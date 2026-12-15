//! A file laid in a folder its group works in, one that gives its
//! group write and passes its group on to what is made in it: the
//! group is given what the file's mode gives its owner. On a worker
//! machine the node lays a file and its sessions, another account
//! of the folder's group, write it.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::super::Quest;
use super::record;

/// A quest whose record's folder, under `dir`, stands at `mode`,
/// read back so a system that takes a bit away fails here.
fn quest_in(dir: &Path, mode: u32) -> Quest {
    let folder = dir.join("record");
    fs::create_dir_all(&folder).expect("the record's folder");
    fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).expect("its mode set");
    let stands = fs::metadata(&folder).expect("the folder read");
    assert_eq!(
        stands.permissions().mode() & 0o7777,
        mode,
        "the control: the folder stands at the mode set"
    );
    Quest::new(folder, PathBuf::from("/home/jitsusama"))
}

/// The mode `file` of `quest`'s record lands at, sent at `mode`.
fn laid_at(quest: &Quest, file: &str, mode: Option<u32>) -> Option<u32> {
    let shared = record(file);
    let written = quest.write(&shared, Some(b"words"), mode);
    written.expect("written");
    quest.mode_of(&shared).expect("its mode read")
}

// A folder that gives its group no write, or passes its group on
// to nothing made in it, is one a file lands in at the mode given.
#[test]
fn a_file_laid_in_a_folder_its_group_doesnt_work_in_lands_at_the_mode_given() {
    for folder in [0o770, 0o2750, 0o755] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = quest_in(dir.path(), folder);
        assert_eq!(
            laid_at(&quest, "notes.md", Some(0o644)),
            Some(0o644),
            "wanted the mode given, in a folder at {folder:o}"
        );
    }
}
