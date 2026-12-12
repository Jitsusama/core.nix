//! The cases of a folder of quests whose entries won't all list,
//! which no real folder gives on demand.

use super::{Quests, among, stood};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// A folder's entries: a quest going, an entry that wouldn't list,
/// a quest over, and another that wouldn't.
fn entries(quests: &Path) -> impl Iterator<Item = io::Result<(OsString, PathBuf)>> {
    let quest = |id: &str| Ok((OsString::from(id), quests.join(id)));
    let lost = |why: &str| Err(io::Error::other(why.to_owned()));
    [
        quest("AAAAAA"),
        lost("lost"),
        quest("BBBBBB"),
        lost("later"),
    ]
    .into_iter()
}

// An account that read the entries that did list as every quest there
// is would say a tree the lost one lists had ended by the others. The
// guard takes the lost one for a quest that says nothing, which may be
// going and list any tree, and goes on ending what a quest over lists.
#[test]
fn an_entry_that_wont_list_ends_the_accounts_read_and_is_a_quest_unread_to_the_guard() {
    let root = tempfile::tempdir().unwrap();
    let readme = |id: &str, status: &str| {
        fs::create_dir_all(root.path().join(id)).unwrap();
        let text = format!("---\nstatus: {status}\n---\n");
        fs::write(root.path().join(id).join("README.md"), text).unwrap();
    };
    readme("AAAAAA", "active");
    readme("BBBBBB", "concluded");
    let why = stood(among(entries(root.path()))).err();
    assert_eq!(
        why.map(|why| why.to_string()).as_deref(),
        Some("lost"),
        "the account reads no quest of a folder an entry of which won't list"
    );
    let found = Quests::of(root.path(), among(entries(root.path())));
    let read: Vec<(&str, bool)> = found
        .read
        .iter()
        .map(|(id, quest)| (id.as_str(), quest.over))
        .collect();
    let both = [("AAAAAA", false), ("BBBBBB", true)];
    assert_eq!(read, both, "the guard reads the quests that did list");
    let why = format!("{}: lost", crate::quoted(root.path()));
    assert_eq!(
        found.unread,
        [why],
        "and holds the folder unread by the first"
    );
}
