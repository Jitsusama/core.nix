//! Which of the trees a README lists the guard clears by, and what a
//! folder of quests that won't list, or isn't there, holds.

use disk_guard::parks::Parks;
use disk_guard::workspaces::{Quests, unheld_trees};
use std::fs;
use std::path::{Path, PathBuf};

// A README is text a session wrote, and a build is a spent tree's by
// lying under it: an entry left empty, the root, a home folder, or a
// link or a way round to one made every build beneath it its quest's.
#[test]
fn a_tree_a_readme_lists_is_cleared_by_only_inside_a_folder_walked_for_builds() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().canonicalize().unwrap();
    let (src, cache) = (home.join("src"), home.join("cache"));
    let nested = cache.join("workspaces");
    fs::create_dir_all(src.join("app/inner")).unwrap();
    fs::create_dir_all(nested.join("quest")).unwrap();
    std::os::unix::fs::symlink(&home, src.join("up")).unwrap();
    std::os::unix::fs::symlink(src.join("app"), src.join("same")).unwrap();
    let roots = [src.clone(), cache.clone(), nested.clone()];
    let cut = |tree: &str| disk_guard::workspaces::cut_under(&home.join(tree), &roots);
    let taken: Vec<&str> = [
        "src/app",
        "src/app/inner",
        "src/gone",
        "src/same",
        "cache/workspaces/quest",
        "cache/other",
    ]
    .into_iter()
    .filter(|tree| !cut(tree))
    .collect();
    assert_eq!(
        taken, [""; 0],
        "left out, each inside a root and holding none"
    );
    let left: Vec<&str> = [
        "",
        "src",
        "cache",
        "cache/workspaces",
        "elsewhere",
        "src/app/..",
        "src/gone/../..",
        "src/up",
    ]
    .into_iter()
    .filter(|tree| cut(tree))
    .collect();
    assert_eq!(
        left, [""; 0],
        "taken, each a root, above one or outside them"
    );
    for tree in ["", "/", "/.", "src/app", "/.."] {
        let cut = disk_guard::workspaces::cut_under(Path::new(tree), &roots);
        assert!(!cut, "{tree:?} was taken, which names no folder in a root");
    }
}

// A folder of quests that is a link to one gone is there and holds
// quests nobody can read, where one that isn't there holds none. One
// whose parent is gone too, as a volume that didn't mount leaves it,
// held quests the harness wrote there: on an account it never worked
// on the folder was never made, and nothing waits on a hand.
#[test]
fn a_folder_of_quests_that_wont_list_clears_no_tree_and_one_not_there_holds_no_quest() {
    let root = tempfile::tempdir().unwrap();
    let (records, quests) = (root.path().join("cut"), root.path().join("quests"));
    fs::create_dir_all(&records).unwrap();
    let body = r#"{"identity":{"key":"other"},"path":"/t/other","owners":[]}"#;
    fs::write(records.join("other.json"), body).unwrap();
    let adrift = root.path().join("volume/quests");
    let lost = |worked: bool| {
        let read = Quests::read(&adrift, worked);
        let whys: Vec<String> = read.unread().iter().map(|at| at.why.clone()).collect();
        (
            unheld_trees(&records, &read, (None, &Parks::default()), |_, _| false),
            whys,
        )
    };
    let parentless = format!("{}: its parent isn't there", disk_guard::quoted(&adrift));
    assert_eq!(
        lost(true),
        (Vec::new(), vec![parentless]),
        "where it worked"
    );
    let all = (vec![PathBuf::from("/t/other")], Vec::new());
    assert_eq!(lost(false), all, "where the harness never worked");
    assert!(
        disk_guard::workspaces::worked(Some(&records), None),
        "by its records"
    );
    assert!(
        disk_guard::workspaces::worked(None, Some(&records)),
        "by its sessions"
    );
    let nowhere = root.path().join("sessions");
    let never = disk_guard::workspaces::worked(Some(&nowhere), Some(&nowhere));
    assert!(!never, "worked, with neither folder there");
    let unheld = || {
        let read = Quests::read(&quests, true);
        let rests = (None, &Parks::default());
        let unheld = unheld_trees(&records, &read, rests, |_, _| false);
        let unread: Vec<String> = read
            .unread()
            .iter()
            .map(|quest| quest.why.clone())
            .collect();
        (unheld, unread)
    };
    assert_eq!(unheld(), all, "with no folder of quests");
    std::os::unix::fs::symlink(root.path().join("gone"), &quests).unwrap();
    let why = format!(
        "{}: No such file or directory (os error 2)",
        disk_guard::quoted(&quests)
    );
    assert_eq!(unheld(), (Vec::new(), vec![why]), "with a link to one gone");
}
