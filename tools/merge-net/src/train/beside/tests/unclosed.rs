//! What the ride makes of a run it couldn't close.

use std::os::unix::fs::PermissionsExt;

use super::super::super::tests::{heads, opened, rider};
use super::super::super::{
    Landing, Run, Splitting, after_landing, board, falls_again, fell, landed_closed, riders,
};
use super::*;

/// A train of `name`'s own with `a1` riding a run begun at 100 and
/// `b2` boarded since: its state folder, and what makes its mark one
/// that can be neither taken away nor emptied, or mends it. A user
/// no folder's mode binds can make no such mark, and is told so
/// before a case reads what the ride made of one.
fn stuck(name: &str) -> (PathBuf, impl Fn(bool)) {
    let root = root(name);
    let train = folder(&root);
    fs::create_dir_all(&train).unwrap();
    board(&root, &rider("a1", 10)).unwrap();
    right_of_way::run_begins(&root, 100, &root.join("gate.log"));
    board(&root, &rider("b2", 20)).unwrap();
    let mark = train.join("beside");
    let mends = move |mended: bool| {
        let (of_mark, of_train) = if mended {
            (0o644, 0o755)
        } else {
            (0o444, 0o555)
        };
        fs::set_permissions(&mark, fs::Permissions::from_mode(of_mark)).unwrap();
        fs::set_permissions(&train, fs::Permissions::from_mode(of_train)).unwrap();
        assert!(
            mended || fs::write(train.join("probe"), "").is_err(),
            "this user is bound by no folder's mode, so no mark here stays: the case \
             would show nothing"
        );
    };
    (root, mends)
}

/// What the ride makes of the landing of `a1`'s run under `root`,
/// which it tries to close as the mark stands, `between` done once
/// that is tried and before the ride goes on.
fn rides_on(root: &Path, between: impl FnOnce()) {
    let landing = landed_closed(root, |_| Landing::Moved);
    between();
    let (mergings, merged) = ([opened("a1", 7997, "someone")], heads(&["a1"]));
    let run = Run::of(&mergings, &merged, 100);
    after_landing(root, landing, &run, &mut Splitting::default());
}

/// The heads aboard the train under `root`.
fn heads_aboard(root: &Path) -> Vec<String> {
    riders(root).into_iter().map(|rider| rider.head).collect()
}

/// Whether `told`, what a rider that fell is told, names the mark of
/// the train under `root` and its state folder, and not main.
fn names_the_fault(root: &Path, told: &str) -> bool {
    told.contains(&folder(root).join("beside").display().to_string())
        && told.contains("state folder")
        && told.contains("landed nothing")
        && !told.contains("reach main")
}

// A run that can't be closed to a change beside it lands nothing,
// and what the ride made of that was one line no case drove: read as
// a main that moved, the riders stayed aboard untold and rode a
// whole gate into the same mark, turn after turn, and read as a
// landing they were told they had landed. They fall, as the fault is
// the train's state folder's and no run of theirs cures it: told of
// that folder and the mark, and not that main couldn't be reached,
// which sent whoever read it to GitHub. A rider that boarded since
// stays aboard. And the train gives back the right of way it held:
// read as a main that moved it kept it, and every change boarded
// behind a train that could land nothing. The fault is mended here
// before the ride goes on, as a write that failed once may be.
#[test]
fn a_run_the_ride_cant_close_falls_its_riders_told_of_the_state_folder() {
    let (root, mends) = stuck("beside-unclosed-ride");
    right_of_way::give(&root, crate::state::now());
    mends(false);
    rides_on(&root, || mends(true));
    let told = fell(&root, "a1").unwrap_or_default();
    assert!(
        names_the_fault(&root, &told),
        "a rider of a run the ride couldn't close didn't fall, or wasn't told of the mark \
         and the train's state folder: {told:?}"
    );
    let held = right_of_way::holds(&root, crate::state::now() + 1);
    assert!(
        heads_aboard(&root) == ["b2"] && held.is_none(),
        "a rider that boarded since didn't stay aboard alone, or the train kept the right \
         of way after a run it couldn't close: {:?}, held since {held:?}",
        heads_aboard(&root)
    );
    fs::remove_dir_all(&root).unwrap();
}

// The fault that keeps the mark is the state folder's, and it mostly
// stands while the ride makes what it will of the landing: nothing
// can be written there then, the trace of a fall least of all. A
// rider that left with no trace had nothing to ask again by, so it
// stays aboard, and the ride starts no run while a fall leaves no
// trace: it would spend a gate to meet the same mark. Once the
// folder is mended the fall is tried again and kept, and the rider
// is told of the mark and the folder as before.
#[test]
fn while_the_fault_stands_an_unclosed_runs_rider_stays_aboard_until_its_fall_is_kept() {
    let (root, mends) = stuck("beside-unclosed-stands");
    mends(false);
    rides_on(&root, || ());
    let (waits, stayed, told) = (falls_again(&root), heads_aboard(&root), fell(&root, "a1"));
    mends(true);
    assert!(
        waits && stayed == ["a1", "b2"] && told.is_none(),
        "while nothing could be written, a rider of a run the ride couldn't close left \
         the train, or the ride would start a run: waits {waits}, aboard {stayed:?}, told \
         {told:?}"
    );
    assert!(
        !falls_again(&root),
        "the fall still left no trace once the state folder was mended"
    );
    let told = fell(&root, "a1").unwrap_or_default();
    assert!(
        names_the_fault(&root, &told) && heads_aboard(&root) == ["b2"],
        "once the state folder was mended the rider didn't fall told of the mark and the \
         folder, or took the rider that boarded since with it: {told:?}, aboard {:?}",
        heads_aboard(&root)
    );
    fs::remove_dir_all(&root).unwrap();
}
