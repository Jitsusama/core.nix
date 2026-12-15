//! A file laid in a folder its group works in, one that gives its
//! group write and passes its group on to what is made in it: the
//! group is given what the file's mode gives its owner. On a worker
//! machine the node lays a file and its sessions, another account
//! of the folder's group, write it.
//!
//! A build's sandbox refuses the bit that passes a folder's group
//! on, so a case that needs such a folder says there that it judged
//! nothing, and the rule is held apart from any folder by a case
//! over its table.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::super::Quest;
use super::super::for_group::laid_in;
use super::record;

/// A quest whose record's folder, under `dir`, stands at `mode`,
/// read back so a system that takes a bit away fails here; none
/// where this system refuses the bit that passes a folder's group
/// on, which the case given, named as its build names it, then says
/// it judged nothing by: past what a test's run holds back of a
/// case that passes, so every log of a run in such a system shows
/// it.
fn quest_in<C: Fn() + Copy>(dir: &Path, mode: u32, _case: C) -> Option<Quest> {
    let folder = dir.join("record");
    fs::create_dir_all(&folder).expect("the record's folder");
    let set = fs::set_permissions(&folder, fs::Permissions::from_mode(mode));
    let refused = |error: &io::Error| error.kind() == io::ErrorKind::PermissionDenied;
    if mode & 0o2000 != 0 && set.as_ref().is_err_and(refused) {
        let case = std::any::type_name::<C>();
        let said =
            format!("{case} judged nothing: this system refuses the setgid bit on a folder\n");
        io::stderr().write_all(said.as_bytes()).expect("said aloud");
        return None;
    }
    set.expect("its mode set");
    let stands = fs::metadata(&folder).expect("the folder read");
    assert_eq!(
        stands.permissions().mode() & 0o7777,
        mode,
        "the control: the folder stands at the mode set"
    );
    Some(Quest::new(folder, PathBuf::from("/home/person")))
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
    let case = a_file_laid_in_a_folder_its_group_doesnt_work_in_lands_at_the_mode_given;
    for folder in [0o770, 0o755, 0o2750] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let Some(quest) = quest_in(dir.path(), folder, case) else {
            continue;
        };
        assert_eq!(
            laid_at(&quest, "notes.md", Some(0o644)),
            Some(0o644),
            "wanted the mode given, in a folder at {folder:o}"
        );
    }
}

// The mode the other machine said is of its own accounts: here the
// node lays the file and a session of the folder's group writes it.
// The group is given each of the owner's three bits and no more,
// and what the mode gives every other account is as it was said.
#[test]
fn a_file_laid_in_a_folder_its_group_works_in_gives_the_group_what_its_owner_has() {
    let case = a_file_laid_in_a_folder_its_group_works_in_gives_the_group_what_its_owner_has;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let Some(quest) = quest_in(dir.path(), 0o2770, case) else {
        return;
    };
    for (said, wanted) in [
        (0o644, 0o664),
        (0o600, 0o660),
        (0o755, 0o775),
        (0o400, 0o440),
        (0o700, 0o770),
        (0o000, 0o000),
        (0o604, 0o664),
        (0o647, 0o667),
    ] {
        assert_eq!(
            laid_at(&quest, "notes.md", Some(said)),
            Some(wanted),
            "wanted a file said at {said:o} laid at {wanted:o}"
        );
    }
}

// A write that gives no mode keeps the file's own, and a file laid
// with its group given nothing is given it by that write.
#[test]
fn a_write_that_gives_no_mode_gives_the_group_what_the_files_owner_has() {
    let case = a_write_that_gives_no_mode_gives_the_group_what_the_files_owner_has;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let Some(quest) = quest_in(dir.path(), 0o2770, case) else {
        return;
    };
    let held = quest.record.join("notes.md");
    fs::write(&held, "laid before").expect("a file laid");
    fs::set_permissions(&held, fs::Permissions::from_mode(0o644)).expect("its mode set");
    assert_eq!(
        laid_at(&quest, "notes.md", None),
        Some(0o664),
        "wanted the file's own mode kept, with its group given what its owner has"
    );
}

// The rule itself, apart from any folder on disk, so that it is
// judged where a system refuses the bit a folder needs: a folder's
// mode alone says whether a file's group is given what its owner
// has, each of the owner's three bits and no more, and one that
// lacks either bit gives it nothing.
#[test]
fn a_folders_mode_alone_says_whether_a_files_group_is_given_what_its_owner_has() {
    let folders = [
        (0o2770, true),
        (0o2775, true),
        (0o770, false),
        (0o2750, false),
        (0o755, false),
    ];
    let modes = [
        (0o644, 0o664),
        (0o600, 0o660),
        (0o640, 0o660),
        (0o755, 0o775),
        (0o400, 0o440),
        (0o700, 0o770),
        (0o000, 0o000),
        (0o604, 0o664),
        (0o647, 0o667),
    ];
    for (folder, worked) in folders {
        for (said, given) in modes {
            let wanted = if worked { given } else { said };
            assert_eq!(
                laid_in(folder, said),
                wanted,
                "wanted a file said at {said:o} laid at {wanted:o} in a folder at {folder:o}"
            );
        }
    }
}
