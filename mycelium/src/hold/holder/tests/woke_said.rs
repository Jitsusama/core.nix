//! What a holder says in its log as a parked program is to start
//! again: one line a start, naming its hold and what woke it, a key
//! or a focus, its wake file or a steer, or that nothing did where
//! its holder tries it again by itself.
//!
//! A hold's files are written again at its next park and its wake is
//! taken away as it is spent, so once the program runs nothing else
//! says why it started.

use super::super::super::{wake, watch};
use super::{Joined, WINDOW, holding_sh, listed_parked, socket};

/// What the log said of the parked program of the hold `id`.
fn said_of(id: &str) -> Vec<String> {
    crate::lines::said_holding(&format!("hold {id}'s parked program"))
}

#[tokio::test]
async fn a_key_that_wakes_a_parked_program_is_said_as_what_woke_it() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window.types("exit 75\r").await;
    listed_parked(&dir, &mut changes, true).await;
    let said = said_of(&held.id);
    assert!(said.is_empty(), "parked, nothing has woken it: {said:?}");

    window.types("x").await;
    listed_parked(&dir, &mut changes, false).await;
    let said = said_of(&held.id);
    assert_eq!(said.len(), 1, "wanted: one line for its one wake: {said:?}");
    assert!(
        said[0].contains("is woken by a key or a focus in a joined window"),
        "wanted: the key named as what woke it: {said:?}"
    );
}

#[tokio::test]
async fn a_wake_file_that_wakes_a_parked_program_is_said_as_what_woke_it() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window.types("exit 75\r").await;
    listed_parked(&dir, &mut changes, true).await;

    std::fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
    listed_parked(&dir, &mut changes, false).await;
    let said = said_of(&held.id);
    assert_eq!(said.len(), 1, "wanted: one line for its one wake: {said:?}");
    assert!(
        said[0].contains("is woken by its wake file or a steer"),
        "wanted: its wake file named as what woke it, with no key typed: {said:?}"
    );
}

#[tokio::test]
async fn a_start_nothing_woke_is_said_as_one_nothing_woke() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window
        .types("echo \"$$ away\" > \"$MYCELIUM_GONE\"; exit 69\r")
        .await;
    listed_parked(&dir, &mut changes, true).await;

    // No key and no wake: its holder tries again once its pause is up.
    listed_parked(&dir, &mut changes, false).await;
    let said = said_of(&held.id);
    assert_eq!(said.len(), 1, "wanted: one line for the start: {said:?}");
    assert!(
        said[0].contains("starts again with nothing having woken it"),
        "wanted: the start said as one nothing woke: {said:?}"
    );
}
