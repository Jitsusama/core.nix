//! A hold marked as begun with no tree through the worker socket, by
//! the words that cut a start's tree, run in it: the node writes the
//! mark, in a folder of holds that is its alone, for the hold the
//! kernel shows its asker below.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use serde_json::json;

use super::super::Holdings;
use super::asker::{asked, present};
use super::leases::refuses;
use super::reads::{client_with, worker_below, worker_machine};

// A lead's ruling of 10 December 2026: a session whose tree's cut
// failed began where it stood, and the words that cut a tree can't
// tell a later run of it so themselves, since on a room they run as
// an account that may not write the folder of holds. They ask the
// node, as a seat there asks to be marked parked, and the node writes
// `<id>.stood` for the hold its asker runs in.
#[tokio::test]
async fn a_machines_run_begun_with_no_tree_marks_its_hold_through_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    let mark = held.join("5e551011.stood");
    let others = held.join("b0b0d1ce.stood");
    let asking = json!({"StoodOwn": {}});

    let first = client_with(&machine, &Holdings::default());
    let (_, stood) = asked(first, asking.clone()).await;
    assert_eq!(stood, json!({"Ok": "Stood"}), "its own hold is marked");
    let written = fs::read(&mark).expect("the mark its holder reads");
    assert!(written.is_empty(), "empty, since only its standing is read");
    let mode = fs::metadata(&mark).expect("the mark").permissions().mode();
    assert_eq!(mode & 0o077, 0, "and the node's alone");
    assert!(!others.exists(), "no other hold is marked");

    // Asked again while the mark stands, it is answered the same, and
    // of its asker's own hold whatever the ask goes on to say.
    let naming = json!({"StoodOwn": {"held": "b0b0d1ce"}});
    let (_, stood) = asked(client_with(&machine, &Holdings::default()), naming).await;
    assert_eq!(stood, json!({"Ok": "Stood"}), "a mark that stands is left");
    assert!(mark.exists() && !others.exists(), "its own, and no other's");

    // Asked on the connection that holds a presence, which goes on.
    fs::remove_file(&mark).expect("the mark is taken away");
    let session = present(&machine, &Holdings::default(), "01c3").await;
    let (session, stood) = asked(session, asking.clone()).await;
    assert_eq!(stood, json!({"Ok": "Stood"}), "asked after a presence");
    assert!(mark.exists(), "it is marked again");
    let (_, tidies) = asked(session, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");

    // What can't be a mark is said, never taken as written.
    fs::remove_file(&mark).expect("the mark is taken away");
    fs::create_dir(&mark).expect("a folder stands in its place");
    let (_, refused) = asked(client_with(&machine, &Holdings::default()), asking).await;
    assert!(
        refuses(
            &refused,
            "5e551011 couldn't be marked as begun with no tree: "
        ),
        "no mark is written: {refused}"
    );
}

// The hold is the one the kernel shows the asker below, so a process
// below none marks none.
#[tokio::test]
async fn a_process_in_no_hold_marks_none_as_begun_with_no_tree() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), None, None);
    let held = dir.path().join("held");
    let (_, refused) = asked(
        client_with(&machine, &Holdings::default()),
        json!({"StoodOwn": {}}),
    )
    .await;
    assert!(
        refuses(&refused, "this process runs in no hold here"),
        "below no hold: {refused}"
    );
    for id in ["5e551011", "b0b0d1ce"] {
        assert!(
            !held.join(format!("{id}.stood")).exists(),
            "{id} isn't marked"
        );
    }
}
