//! A machine's record taken away: the record alone goes, the marks
//! the node laid under its name stand, and it is told only where a
//! record went. One body of asserts runs over the folders and over
//! the fake, so the fake can't drift from what the folders do.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::Duration;

use crate::store::folders::Folders;
use crate::store::{Change, Store, memory};

/// How long the folders have to tell a change.
const PATIENCE: Duration = Duration::from_secs(5);

/// Takes `machine`'s record away from `store`, as the store's verb
/// does, answering whether one went.
fn taken_away(store: &impl Store, machine: &str) -> io::Result<bool> {
    // The verb comes with the change these tests were written
    // ahead of; until it does, no record goes.
    let _ = (store.machines(), machine);
    Ok(false)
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

/// What a record taken away leaves, over any store: none where none
/// was, the record alone where one was, and a put brings it back.
fn a_record_taken_away_is_the_record_alone(store: &impl Store) {
    let (tern, wren) = (
        crate::placement::tests::machine("tern", "linux", 32, &[]),
        crate::placement::tests::machine("wren", "linux", 32, &[]),
    );
    assert_eq!(
        taken_away(store, "tern").ok(),
        Some(false),
        "a record not there is none that went"
    );
    store.put_machine(&tern).expect("kept");
    store.put_machine(&wren).expect("kept");
    store.mark_worker("tern", true);
    store.mark_admitted("tern", 7).expect("marked");
    assert_eq!(
        taken_away(store, "tern").ok(),
        Some(true),
        "one that is there goes"
    );
    assert_eq!(
        names(store),
        ["wren"],
        "asked at once, the machines name it no more, and any other stands"
    );
    assert_eq!(
        store.machine_said("tern").ok(),
        Some(false),
        "and no machine of that name said what it is"
    );
    assert!(store.is_worker("tern"), "the worker mark stands");
    assert_eq!(
        store.admitted_at("tern"),
        Some(7),
        "and when its link was let in"
    );
    assert_eq!(
        taken_away(store, "tern").ok(),
        Some(false),
        "one gone already is none that went"
    );
    assert_eq!(
        taken_away(store, "../tern").ok(),
        Some(false),
        "nor is a name no record is kept by"
    );
    store.put_machine(&tern).expect("kept");
    assert_eq!(names(store), ["tern", "wren"], "a put brings it back");
}

#[test]
fn a_record_taken_away_from_the_fake_is_the_record_alone() {
    a_record_taken_away_is_the_record_alone(&memory::Memory::default());
}

#[test]
fn a_record_taken_away_from_the_folders_is_the_record_alone() {
    let (dir, store, claims) = folders();
    a_record_taken_away_is_the_record_alone(&store);
    let kept = claims.join("tern.machine");
    assert!(
        kept.exists(),
        "the record the last put brought back lies where the folders keep one"
    );
    // A name that would reach out of the claims folder takes no file
    // away, one lying where it would reach among them.
    let outside = dir.path().join("tern.machine");
    fs::copy(&kept, &outside).expect("a record laid outside the claims");
    assert_eq!(
        taken_away(&store, "../tern").ok(),
        Some(false),
        "a name no record is kept by takes none away"
    );
    assert!(
        outside.exists(),
        "and the file it would reach lies there yet"
    );
}

// The folders tell it by their watch of the claims folder, which sees
// the file go. The changes are asked for after the put, so nothing
// of the put is told and the one change heard is the record's going.
#[tokio::test]
async fn a_record_taken_away_from_the_folders_is_told_by_its_name_once_it_is_gone() {
    let (_dir, store, _claims) = folders();
    let tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    store.put_machine(&tern).expect("its link keeps it");
    let mut changes = store.changes().expect("the store tells its changes");
    assert_eq!(taken_away(&store, "wren").ok(), Some(false));
    assert_eq!(taken_away(&store, "tern").ok(), Some(true));
    let told = tokio::time::timeout(PATIENCE, async {
        loop {
            match changes.changes.recv().await {
                Some(Change::Machine(name)) => return name,
                Some(_) => {}
                None => panic!("the store stopped telling"),
            }
        }
    })
    .await;
    assert_eq!(
        told.ok().as_deref(),
        Some("tern"),
        "the one that went is told, and none that was never there"
    );
    assert_eq!(
        names(&store),
        [""; 0],
        "and a reader it wakes reads no record"
    );
}

#[test]
fn a_record_taken_away_is_told_once_and_only_where_one_went() {
    let store = memory::Memory::default();
    let mut changes = store.changes().expect("a memory store tells its changes");
    let tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    assert_eq!(taken_away(&store, "tern").ok(), Some(false));
    assert!(
        changes.changes.try_recv().is_err(),
        "none went, so nothing is told"
    );
    store.put_machine(&tern).expect("kept");
    while changes.changes.try_recv().is_ok() {}
    assert_eq!(taken_away(&store, "tern").ok(), Some(true));
    assert!(
        matches!(changes.changes.try_recv(), Ok(Change::Machine(name)) if name == "tern"),
        "one went, so its machine's change is told"
    );
    assert!(changes.changes.try_recv().is_err(), "and told once");
    // As the folders answer it: a record not there is none that
    // went, whatever fails, and one there that can't go is an error.
    store.put_machine(&tern).expect("kept");
    store.fail_machines(true);
    assert_eq!(
        taken_away(&store, "wren").ok(),
        Some(false),
        "none is there, so none went and nothing failed"
    );
    assert!(
        taken_away(&store, "tern").is_err(),
        "one is there and can't be taken away"
    );
}
