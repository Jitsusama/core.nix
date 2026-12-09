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

#[test]
fn a_folder_another_lets_go_of_in_its_wait_is_held_and_nothing_is_said() {
    let folder = scratch("hold-waits");
    let other = alone(&folder).expect("the folder is held");
    hold::tests::waiting(move || drop(other));
    let (held, said, _) = placing(None, || alone(&folder));
    assert!(
        held.is_ok() && said.is_empty() && held_now(&folder),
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
fn a_folder_still_held_once_its_wait_is_up_is_gone_on_without_which_is_said() {
    let folder = scratch("hold-kept");
    let other = alone(&folder).expect("the folder is held");
    let wait = Duration::from_millis(20);
    let (unheld, said, _) = placing(None, || hold::within(&folder, wait));
    let names = format!(
        "the stops' folder {} is still held by another after 20ms, so a record is read \
         and placed there without holding it, and may be placed over one another placed \
         since it was read",
        folder.display()
    );
    assert!(
        unheld.is_ok() && said == [names],
        "what waited out a holder that kept the folder is answered all the same, and \
         says that it goes on without the hold: {unheld:?} {said:?}"
    );
    drop(other);
    assert!(
        !held_now(&folder),
        "and it holds nothing, so the next to ask isn't kept waiting by it"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_that_cant_be_opened_to_hold_is_answered_naming_it() {
    let folder = scratch("hold-none").join("none");
    let (held, said, _) = placing(None, || alone(&folder));
    let why = held.map_or_else(|why| why.to_string(), |_| String::new());
    let names = format!("couldn't hold the stops' folder {}: ", folder.display());
    assert!(
        why.starts_with(&names) && said.is_empty(),
        "no folder to hold is answered as that, naming it, and nothing is said: {why}"
    );
}
