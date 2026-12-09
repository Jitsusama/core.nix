//! A stops folder held to one writer, and waited for no longer than
//! its wait when another keeps it.

use super::*;
use std::fs::TryLockError;
use std::time::Duration;

/// Whether `folder` is held now, as another open of it finds it.
fn held_now(folder: &Path) -> bool {
    let other = File::open(folder).expect("the folder opens");
    matches!(other.try_lock(), Err(TryLockError::WouldBlock))
}

/// What is said of `folder` gone on with unheld, for `why`.
fn unheld(folder: &Path, why: &str) -> String {
    format!(
        "the stops' folder {} isn't held, as {why}, so a record is read and placed there \
         without holding it, and may be placed over one another placed since it was read",
        folder.display()
    )
}

#[test]
fn a_folder_another_lets_go_of_in_its_wait_is_held_and_nothing_is_said() {
    let folder = scratch("hold-waits");
    let other = alone(&folder).sure();
    hold::tests::waiting(move || drop(other));
    let (held, said, _) = placing(None, || alone(&folder));
    assert!(
        held.holds() && said.is_empty() && held_now(&folder),
        "one that found the folder held has it once the other lets go, and says \
         nothing: {held:?} {said:?}"
    );
    drop(held);
    assert!(
        !held_now(&folder),
        "and it is held no longer than what was answered is kept"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_still_held_once_its_wait_is_up_is_gone_on_without_which_is_said_once() {
    let folder = scratch("hold-kept");
    let other = alone(&folder).sure();
    let wait = Duration::from_millis(20);
    let (gone_on, said, _) = placing(None, || hold::within(&folder, wait));
    let names = unheld(
        &folder,
        "another still holds it after 20ms, and none is waited for again here for a minute",
    );
    let asked = hold::tests::found_held();
    assert!(
        !gone_on.holds() && said == [names] && asked > 1,
        "what waited out a holder that kept the folder goes on without the hold, \
         having asked more than once, and says so: {gone_on:?} {said:?} {asked}"
    );
    // The next asks on this thread, as for a resume's later records.
    let (again, said, _) = placing(None, || [alone(&folder), alone(&folder)]);
    assert!(
        again.iter().all(|one| !one.holds())
            && said.is_empty()
            && hold::tests::found_held() == asked + 2
            && held_now(&folder),
        "a thread that waited a holder out asks once for each record after, waits \
         for none and says no more: {again:?} {said:?}"
    );
    drop(other);
    assert!(
        !held_now(&folder),
        "and none of them holds a thing, so the next to ask isn't kept waiting"
    );
    let (free, said, _) = placing(None, || alone(&folder));
    assert!(
        free.holds() && said.is_empty(),
        "and it still takes a folder that is free: {free:?} {said:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_that_cant_be_opened_to_hold_is_gone_on_without_which_is_said() {
    let folder = scratch("hold-none").join("none");
    let (held, said, _) = placing(None, || alone(&folder));
    let names = unheld(&folder, "it couldn't be opened: ");
    let names = names
        .split_once(", so a record")
        .map_or(names.as_str(), |(start, _)| start);
    assert!(
        !held.holds() && said.len() == 1 && said[0].starts_with(names),
        "no folder to hold refuses nothing: what asked goes on unheld and says why, \
         naming it: {held:?} {said:?}"
    );
}
