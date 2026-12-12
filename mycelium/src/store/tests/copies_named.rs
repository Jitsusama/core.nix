//! The name a node is told the machine that keeps copies of the
//! quests this machine shares says, as the store over folders holds
//! it: given as the store is opened, said by it and by each clone of
//! it, and written nowhere.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use crate::store::Store;
use crate::store::folders::Folders;

/// A store over folders of its own, and its claims folder.
fn folders() -> (tempfile::TempDir, Folders, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    let presence = mesh.join("presence");
    fs::create_dir_all(&presence).expect("the presence folder");
    fs::create_dir_all(&claims).expect("the claims");
    // This account's alone to write in, whatever this run's mask.
    for own in [&presence, &mesh, &claims] {
        fs::set_permissions(own, fs::Permissions::from_mode(0o755)).expect("its own");
    }
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    (dir, store, claims)
}

/// A store over folders of its own whose node is told `name` is the
/// machine that keeps copies, and its claims folder.
fn told(name: Option<&str>) -> (tempfile::TempDir, Folders, PathBuf) {
    let (dir, store, claims) = folders();
    (dir, store.told_copies(name), claims)
}

/// The name `store` says its node is told, none where it says none.
fn says(store: &impl Store) -> Option<String> {
    store.copies_named()
}

// A link that comes in asks its node where it keeps its folders
// before it can say hello, so the node says the name with them and
// each process's store holds it: a file beside the claims had no
// reader left, and every way it could be spoiled, swapped or taken
// away went with it (the design row of 9 December 2026).
#[test]
fn a_name_for_copies_is_held_by_the_store_over_folders_and_written_nowhere() {
    let (_dir, store, claims) = told(Some("tern"));
    assert_eq!(
        says(&store).as_deref(),
        Some("tern"),
        "the store says the name its node is told"
    );
    assert_eq!(
        says(&store.clone()).as_deref(),
        Some("tern"),
        "and each clone of it says it too"
    );
    let written: Vec<_> = fs::read_dir(&claims)
        .expect("the claims folder is read")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert!(
        written.is_empty(),
        "nothing of the name is written beside the claims: {written:?}"
    );
    let (_dir, store, _) = told(None);
    assert_eq!(says(&store), None, "and one told no name says none");
}
