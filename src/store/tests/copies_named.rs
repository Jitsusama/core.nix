//! The name a node is told the machine that keeps copies of the
//! quests this machine shares says, as the store keeps it: kept,
//! read back and taken away, no machine's record and no change told,
//! and what is kept that can't be read as a name is an error, never
//! no name. One body of asserts runs over the folders and the fake.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::Duration;

use crate::store::folders::Folders;
use crate::store::{Change, Store, memory};

/// How long the folders have to tell a change.
const PATIENCE: Duration = Duration::from_secs(5);

/// What the folders keep the name in, in their claims folder.
const KEPT_IN: &str = ".copies-named";

/// Keeps `name` in `store` as the name the node is told, or takes
/// it away, as the store's verb does.
fn kept(store: &impl Store, name: Option<&str>) -> io::Result<()> {
    store.keep_copies_named(name)
}

/// The name `store` keeps, as the store's verb reads it.
fn named(store: &impl Store) -> io::Result<Option<String>> {
    store.copies_named()
}

/// Has the fake fail each read of the name, or read it again.
fn unread(store: &memory::Memory, failing: bool) {
    store.fail_copies_named(failing);
}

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

/// The machines `store` holds a record of, by name.
fn names(store: &impl Store) -> Vec<String> {
    (store.machines().into_iter()).map(|one| one.name).collect()
}

/// What the store keeps of the name over any store: none until one
/// is told, the one told until it is taken away, and nothing of it
/// in what the store says of machines.
fn a_told_name_is_kept_apart_from_every_machine(store: &impl Store) {
    let told = || named(store).ok();
    assert_eq!(told(), Some(None), "none is kept until one is told");
    kept(store, Some("tern")).expect("a name the store keeps");
    assert_eq!(
        told(),
        Some(Some("tern".to_owned())),
        "the one told is read"
    );
    for unkept in ["", "../tern", ".copies-named", "tern.machine"] {
        assert!(
            kept(store, Some(unkept)).is_err(),
            "{unkept:?} is no name the store keeps"
        );
    }
    assert_eq!(
        told(),
        Some(Some("tern".to_owned())),
        "and the one kept stands"
    );
    // A machine whose name spells the file's but for its dot, and
    // one of the told name itself, are records apart from it.
    for machine in ["copies-named", "tern"] {
        let said = crate::placement::tests::machine(machine, "linux", 32, &[]);
        store.put_machine(&said).expect("kept");
    }
    assert_eq!(
        names(store),
        ["copies-named", "tern"],
        "no record is the name's"
    );
    for machine in ["copies-named", "tern"] {
        assert_eq!(store.remove_machine(machine).ok(), Some(true), "one went");
    }
    assert_eq!(
        told(),
        Some(Some("tern".to_owned())),
        "nor is the name a record's"
    );
    assert_eq!(
        store.machine_said("tern").ok(),
        Some(false),
        "and it says no machine said what it is"
    );
    kept(store, Some("wren")).expect("another told since");
    assert_eq!(
        told(),
        Some(Some("wren".to_owned())),
        "the last told is kept"
    );
    kept(store, None).expect("taken away");
    assert_eq!(told(), Some(None), "and none is kept once it is");
    kept(store, None).expect("taking none away is no error");
}

#[test]
fn a_told_name_is_kept_in_the_fake_apart_from_every_machine() {
    a_told_name_is_kept_apart_from_every_machine(&memory::Memory::default());
}

#[test]
fn a_told_name_is_kept_in_the_folders_apart_from_every_machine() {
    let (_dir, store, claims) = folders();
    a_told_name_is_kept_apart_from_every_machine(&store);
    assert!(!claims.join(KEPT_IN).exists(), "its file is gone with it");
}

// The name is one file in the claims folder, under a name no
// machine's name can make and no reader of that folder takes: its
// writing and its going tell no change and make no machine.
#[tokio::test]
async fn a_told_name_kept_in_the_folders_tells_no_change_and_is_no_machine() {
    let (_dir, store, claims) = folders();
    let mut changes = store.changes().expect("the store tells its changes");
    kept(&store, Some("tern")).expect("kept");
    assert!(
        claims.join(KEPT_IN).is_file(),
        "it is kept as one file beside the claims"
    );
    assert_eq!(names(&store), [""; 0], "which is no machine's record");
    kept(&store, None).expect("taken away");
    let wren = crate::placement::tests::machine("wren", "linux", 32, &[]);
    store.put_machine(&wren).expect("its link keeps it");
    let told = tokio::time::timeout(PATIENCE, changes.changes.recv()).await;
    assert!(
        matches!(&told, Ok(Some(Change::Machine(name))) if name == "wren"),
        "the first change told is the record's, none of the name's: {told:?}"
    );
}

// What lies in the name's place and can't be read as a name is an
// error naming where it is kept, never read as no name kept: a
// spoiled file would else take the refusal away without a word.
#[test]
fn what_cant_be_read_as_a_told_name_is_an_error_and_never_no_name() {
    let (_dir, store, claims) = folders();
    let file = claims.join(KEPT_IN);
    let long = format!("\"{}\"", "n".repeat(300));
    for spoiled in [
        "",
        "tern",
        "\"\"",
        "\"../tern\"",
        "[\"tern\"]",
        long.as_str(),
    ] {
        fs::write(&file, spoiled).expect("laid in its place");
        let read = named(&store);
        let why = read.err().map(|error| error.to_string());
        assert!(
            why.as_ref().is_some_and(|why| why.contains(KEPT_IN)),
            "{spoiled:?} is an error naming the file: {why:?}"
        );
    }
    fs::remove_file(&file).expect("taken out again");
    fs::create_dir(&file).expect("a folder in its place");
    assert!(named(&store).is_err(), "and so is what is no plain file");
}

// The fake fails the read by a switch of its own, so a test can have
// the name unread while every record is still written.
#[test]
fn the_fake_fails_the_read_of_a_told_name_and_nothing_else() {
    let store = memory::Memory::default();
    kept(&store, Some("tern")).expect("kept");
    unread(&store, true);
    assert!(named(&store).is_err(), "the read fails while it is told to");
    let wren = crate::placement::tests::machine("wren", "linux", 32, &[]);
    store
        .put_machine(&wren)
        .expect("a record is written all the same");
    unread(&store, false);
    assert_eq!(
        named(&store).ok(),
        Some(Some("tern".to_owned())),
        "and reads again"
    );
}

// Our council on the change that kept the name (000061): a link to
// nothing in the name's place read as no name kept, the one spoiled
// shape the read did not tell from no file.
#[test]
fn a_link_to_nothing_in_a_told_names_place_is_an_error_and_never_no_name() {
    let (_dir, store, claims) = folders();
    let file = claims.join(KEPT_IN);
    std::os::unix::fs::symlink(claims.join("gone"), &file).expect("a link to nothing");
    let why = named(&store).err().map(|error| error.to_string());
    assert!(
        why.as_ref().is_some_and(|why| why.contains(KEPT_IN)),
        "it is an error naming the file: {why:?}"
    );
    kept(&store, None).expect("and the link itself is taken away");
    assert_eq!(named(&store).ok(), Some(None), "none is kept once it is");
}

/// A store over folders of its own whose node is told `name` is the
/// machine that keeps copies, and its claims folder.
fn told(name: Option<&str>) -> (tempfile::TempDir, Folders, PathBuf) {
    let (dir, store, claims) = folders();
    kept(&store, name).expect("the name is held");
    (dir, store, claims)
}

/// The name `store` says its node is told, none where it says none.
fn says(store: &impl Store) -> Option<String> {
    named(store).ok().flatten()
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
