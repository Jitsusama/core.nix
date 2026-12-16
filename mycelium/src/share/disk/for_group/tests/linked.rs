//! A quest's folder and what leads to it: the walk that gives
//! files an older build laid to their folder's group goes down
//! through a quest's own folders, and through no link.
//!
//! These walk a whole quest, so each needs a folder that passes
//! its group on, and says that it judged nothing where a system
//! refuses that bit, as a build's sandbox does.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::judged::{QUEST, file_at, judged_nothing, mode_at};
use crate::share::tree::Quest;

/// The folder of its scratch a quest here names.
const NAMED: &str = "notes";

/// A quest under `dir` that shares the folder [`NAMED`] of its
/// scratch, with where that scratch is.
fn quest_under(dir: &Path) -> (Quest, PathBuf) {
    let (record, scratch) = (dir.join("record"), dir.join("scratch"));
    for folder in [&record, &scratch] {
        fs::create_dir_all(folder).expect("the quest's folders");
    }
    let named = BTreeSet::from([NAMED.to_owned()]);
    let quest = Quest::new(record, PathBuf::from("/home/person"));
    (quest.sharing(scratch.clone(), named), scratch)
}

/// Whether the folder at `path`, made here, is one its group works
/// in: not where this system refuses the bit that passes a folder's
/// group on, which the case given then says it judged nothing by.
fn works<C: Fn() + Copy>(path: &Path, case: C) -> bool {
    fs::create_dir_all(path).expect("the folder made");
    let passed_on = fs::Permissions::from_mode(0o2770);
    let Err(refused) = fs::set_permissions(path, passed_on) else {
        return true;
    };
    assert_eq!(
        refused.kind(),
        io::ErrorKind::PermissionDenied,
        "a folder's mode is set, or the bit is refused: {refused}"
    );
    judged_nothing(case, "this system refuses the setgid bit on a folder");
    false
}

// The control of the case beside it: a named folder of the scratch
// that is a folder of its own is walked, and its files are given
// to its group.
#[test]
fn a_named_folder_of_the_scratch_gives_its_files_to_its_group() {
    let case = a_named_folder_of_the_scratch_gives_its_files_to_its_group;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (quest, scratch) = quest_under(dir.path());
    let named = scratch.join(NAMED);
    if !works(&named, case) {
        return;
    }
    let file = file_at(&named, "note.md", 0o644);
    let whole = format!(
        "{QUEST}: the folder's group is now given what the owner has on 1 of the files \
         laid here earlier"
    );
    assert_eq!(
        quest.give_group().said(QUEST),
        Some(whole),
        "the walk gives the one file of the named folder, and says so whole"
    );
    assert_eq!(mode_at(&file), 0o664, "its group has what its owner has");
}

// A link may lead anywhere on this machine, and nothing that
// crosses is read or written through one: a named folder that is a
// link gives nothing to the files it leads to, though the folder
// it leads to is one its group works in.
#[test]
fn a_named_folder_that_is_a_link_gives_nothing_to_the_files_it_leads_to() {
    let case = a_named_folder_that_is_a_link_gives_nothing_to_the_files_it_leads_to;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (quest, scratch) = quest_under(dir.path());
    let elsewhere = dir.path().join("elsewhere");
    if !works(&elsewhere, case) {
        return;
    }
    let file = file_at(&elsewhere, "note.md", 0o644);
    std::os::unix::fs::symlink(&elsewhere, scratch.join(NAMED)).expect("the link made");
    let mut listed = Vec::new();
    let walked = quest.each_file(&mut |shared| {
        listed.push(shared.path);
        Ok(())
    });
    walked.expect("the quest's files listed");
    assert_eq!(
        listed,
        [format!("{NAMED}/note.md")],
        "the control: the quest's walk lists the file through the link"
    );
    assert_eq!(
        quest.give_group().said(QUEST),
        None,
        "wanted nothing given, and nothing said, through a link"
    );
    assert_eq!(
        mode_at(&file),
        0o644,
        "wanted the file the link leads to left as it stood"
    );
}
