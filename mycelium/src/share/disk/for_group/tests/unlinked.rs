//! The link rule by itself: which folder of a quest gives its group
//! anything, by what leads to it, which named folders of a scratch
//! are links, and what the log is told of one.
//!
//! No case here needs a folder that passes its group on, so each
//! judges on a system that refuses that bit, as a build's sandbox
//! does.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use super::super::{Walked, stands_at, stands_unlinked};
use crate::share::tree::Quest;

/// The mode each folder made here is set to, which no umask gives
/// a folder by itself.
const SET: u32 = 0o750;

/// The folder at `path`, made here with every folder over it, and
/// set to [`SET`].
fn folder_at(path: &Path) -> PathBuf {
    fs::create_dir_all(path).expect("the folder made");
    fs::set_permissions(path, fs::Permissions::from_mode(SET)).expect("its mode set");
    path.to_owned()
}

/// The bits of `mode` that a folder's mode is set by.
const fn bits(mode: u32) -> u32 {
    mode & 0o7777
}

/// A walk that found the named folders `links` to be links.
fn found_links(links: &[&str]) -> Walked {
    Walked {
        links: links.iter().map(|dir| (*dir).to_owned()).collect(),
        ..Walked::default()
    }
}

/// The line the log is told of folder `dir` of quest `id`'s scratch.
fn line(id: &str, dir: &str) -> String {
    format!(
        "{id}'s scratch folder {dir} is a link, so nothing under it is shared or given to \
         its group; lay it as a folder"
    )
}

// A file two names deep lies in a folder of its quest, which stands
// at its own mode where it is a folder.
#[test]
fn a_folder_of_a_quest_stands_at_its_own_mode() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let notes = folder_at(&dir.path().join("quest/notes"));
    assert_eq!(
        bits(stands_unlinked(&notes, 2)),
        SET,
        "a folder that is no link stands at the mode it was set to"
    );
}

// Read through the link, the folder it leads to has a mode: read by
// its name it is a link, and gives nothing.
#[test]
fn a_folder_that_is_a_link_stands_at_no_bit() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let elsewhere = folder_at(&dir.path().join("elsewhere"));
    let notes = folder_at(&dir.path().join("quest")).join("notes");
    symlink(&elsewhere, &notes).expect("the link made");
    assert_eq!(
        bits(stands_at(&notes)),
        SET,
        "the control: through the link, the folder it leads to is read"
    );
    assert_eq!(
        stands_unlinked(&notes, 2),
        0,
        "a folder that is a link stands at no bit, so it gives nothing"
    );
}

// A file three names deep has two folders between it and its
// quest's own, and each is read by its name: counted as two names
// deep, only the folder itself is, and it is a folder.
#[test]
fn a_folder_under_a_link_stands_at_no_bit() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let elsewhere = folder_at(&dir.path().join("elsewhere"));
    folder_at(&elsewhere.join("deep"));
    let quest = folder_at(&dir.path().join("quest"));
    symlink(&elsewhere, quest.join("notes")).expect("the link made");
    let under = quest.join("notes/deep");
    assert_eq!(
        bits(stands_unlinked(&under, 2)),
        SET,
        "the control: with the folder over it unread, it is a folder at its mode"
    );
    assert_eq!(
        stands_unlinked(&under, 3),
        0,
        "a folder under a link stands at no bit, so it gives nothing"
    );
}

// Only the folders below a quest's own are read by name: what leads
// to the quest's own folder is as every reader of the quest finds
// it.
#[test]
fn a_link_over_a_quests_own_folder_takes_no_bit_away() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    folder_at(&dir.path().join("real/quest/notes"));
    symlink(dir.path().join("real"), dir.path().join("via")).expect("the link made");
    let notes = dir.path().join("via/quest/notes");
    assert_eq!(
        bits(stands_unlinked(&notes, 2)),
        SET,
        "a link over the quest's own folder is not looked for"
    );
}

// A file one name deep lies in the quest's own folder, which is
// read as every reader of the quest reads it, a link or not.
#[test]
fn a_quests_own_folder_is_read_through_a_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let real = folder_at(&dir.path().join("real"));
    let own = dir.path().join("own");
    symlink(&real, &own).expect("the link made");
    assert_eq!(
        bits(stands_unlinked(&own, 1)),
        SET,
        "the quest's own folder stands at the mode of what it leads to"
    );
}

#[test]
fn a_folder_that_is_not_there_stands_at_no_bit() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let missing = dir.path().join("quest/notes");
    assert_eq!(
        stands_unlinked(&missing, 2),
        0,
        "a folder that can't be read by its name gives nothing"
    );
}

// A link is one whether or not it leads anywhere; a folder is none,
// and neither is a name with nothing under it.
#[test]
fn the_named_folders_that_are_links_are_found_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let record = folder_at(&dir.path().join("record"));
    let scratch = folder_at(&dir.path().join("scratch"));
    let elsewhere = folder_at(&dir.path().join("elsewhere"));
    folder_at(&scratch.join("notes"));
    symlink(&elsewhere, scratch.join("drafts")).expect("a link made");
    symlink(dir.path().join("nowhere"), scratch.join("plans")).expect("a link made");
    let named = ["drafts", "gone", "notes", "plans"].map(str::to_owned);
    let quest = Quest::new(record, PathBuf::from("/home/person"));
    let quest = quest.sharing(scratch, BTreeSet::from(named));
    assert_eq!(
        quest.linked_named(),
        ["drafts", "plans"],
        "the two links are found, and neither the folder nor the name not there"
    );
}

// What the log was told of is kept while the program runs, so each
// case that says a folder names a quest no other case does.
#[test]
fn a_folder_that_is_a_link_is_said_once_and_whole() {
    let id = "QEST-20261013-TOLD01";
    let walked = found_links(&["drafts"]);
    assert_eq!(
        walked.links_said(id),
        [line(id, "drafts")],
        "the first walk says the folder by its quest and name, with the way to mend it"
    );
    assert_eq!(
        walked.links_said(id),
        Vec::<String>::new(),
        "a walk after it says nothing of a folder the log was told of"
    );
}

#[test]
fn a_second_folder_is_said_beside_one_the_log_was_told_of() {
    let id = "QEST-20261013-TOLD02";
    assert_eq!(
        found_links(&["drafts"]).links_said(id),
        [line(id, "drafts")],
        "the first folder is said"
    );
    assert_eq!(
        found_links(&["drafts", "plans"]).links_said(id),
        [line(id, "plans")],
        "only the folder the log was not told of is said"
    );
}

#[test]
fn a_folder_said_of_one_quest_is_said_of_another() {
    let (one, other) = ("QEST-20261013-TOLD03", "QEST-20261013-TOLD04");
    let walked = found_links(&["drafts"]);
    assert_eq!(
        walked.links_said(one),
        [line(one, "drafts")],
        "the folder is said of the first quest"
    );
    assert_eq!(
        walked.links_said(other),
        [line(other, "drafts")],
        "what the log was told of is kept by quest and folder, so the other's is said"
    );
}
