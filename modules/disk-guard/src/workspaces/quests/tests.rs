//! The cases of a folder of quests whose entries won't all list,
//! which no real folder gives on demand.

use super::{among, as_far_as_each_goes, stood};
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
// is would say a tree the lost one lists had ended by the others,
// while the guard, clearing by what listed, keeps what those list.
#[test]
fn an_entry_that_wont_list_ends_the_accounts_read_with_the_first_why_and_loses_the_guard_none() {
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
    let read: Vec<(String, bool)> = as_far_as_each_goes(among(entries(root.path())))
        .into_iter()
        .map(|(id, _, over)| (id, over))
        .collect();
    let both = [("AAAAAA".to_owned(), false), ("BBBBBB".to_owned(), true)];
    assert_eq!(read, both, "the guard clears by the quests that did list");
}
