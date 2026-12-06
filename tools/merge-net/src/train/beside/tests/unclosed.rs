//! What the ride makes of a run it couldn't close.

use std::os::unix::fs::PermissionsExt;

use super::super::super::tests::{heads, opened, rider};
use super::super::super::{Landing, Run, Splitting, after_landing, board, fell, landed_closed};
use super::*;

// A run that can't be closed to a change beside it lands nothing,
// and what the ride made of that was one line no case drove: read as
// a main that moved, the riders stayed aboard untold and rode a
// whole gate into the same mark, turn after turn, and read as a
// landing they were told they had landed. They fall, as the fault is
// the train's state folder's and no run of theirs cures it: told of
// that folder and the mark, and not that main couldn't be reached,
// which sent whoever read it to GitHub. A rider that boarded since
// stays aboard, and the train holds no right of way.
#[test]
fn a_run_the_ride_cant_close_falls_its_riders_told_of_the_state_folder() {
    let root = root("beside-unclosed-ride");
    let train = folder(&root);
    fs::create_dir_all(&train).unwrap();
    board(&root, &rider("a1", 10)).unwrap();
    right_of_way::run_begins(&root, 100, &root.join("gate.log"));
    board(&root, &rider("b2", 20)).unwrap();
    let mark = train.join("beside");
    let takes = |change: bool| {
        let (of_mark, of_train) = if change {
            (0o644, 0o755)
        } else {
            (0o444, 0o555)
        };
        fs::set_permissions(&mark, fs::Permissions::from_mode(of_mark)).unwrap();
        fs::set_permissions(&train, fs::Permissions::from_mode(of_train)).unwrap();
    };
    takes(false);
    let landing = landed_closed(&root, |_| Landing::Moved);
    takes(true);
    let (mergings, merged) = ([opened("a1", 7997, "someone")], heads(&["a1"]));
    let run = Run::of(&mergings, &merged, 100);
    after_landing(&root, landing, &run, &mut Splitting::default());
    let told = fell(&root, "a1").unwrap_or_default();
    assert!(
        told.contains(&mark.display().to_string())
            && told.contains("state folder")
            && told.contains("landed nothing")
            && !told.contains("reach main"),
        "a rider of a run the ride couldn't close didn't fall, or wasn't told of the mark \
         and the train's state folder: {told:?}"
    );
    let aboard: Vec<String> = crate::train::riders(&root)
        .into_iter()
        .map(|rider| rider.head)
        .collect();
    assert!(
        aboard == ["b2"] && right_of_way::holds(&root, 160).is_none(),
        "a rider that boarded since didn't stay aboard alone, or the train was given the \
         right of way for a run it couldn't close: {aboard:?}"
    );
    fs::remove_dir_all(&root).unwrap();
}
