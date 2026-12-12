//! The cases of a folder for the boot short of room, and of a plan
//! reading as a guard writes, which no real folder gives on demand.

use super::{Surveyed, load_by, path, save_by};
use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

/// A survey that offered nothing, at `at`.
fn survey(at: f64) -> Surveyed {
    Surveyed {
        version: crate::state::VERSION,
        at,
        offered: Vec::new(),
    }
}

/// The folder for the boot and the one beside the memory, each made.
fn folders(home: &Path) -> (PathBuf, PathBuf) {
    let (boot, state) = (home.join("run"), home.join("state"));
    for folder in [&boot, &state] {
        std::fs::create_dir_all(folder).unwrap();
    }
    (boot, state)
}

// A write is made beside the file it replaces. Let go only after the
// survey was kept beside the memory, the one the folder held freed
// the room the next survey took, whose keeping freed none: the guard
// said a warning and a mended line by turns, one at each whole
// survey, and wrote every other one to the disk.
#[test]
fn a_folder_for_the_boot_with_room_for_one_survey_keeps_each_and_says_nothing() {
    let home = tempfile::tempdir().unwrap();
    let (boot, state) = folders(home.path());
    let held = path(&boot);
    // Room for one: a write is refused while the folder holds one.
    let write = |to: &Path, kept: &Surveyed| {
        if to == held && held.exists() {
            return Err(io::Error::other("No space left on device"));
        }
        crate::state::save(to, kept)
    };
    for at in [1.0, 2.0, 3.0] {
        let kept = save_by(write, Some(&boot), &state, &survey(at));
        assert!(kept.is_ok(), "the survey at {at} was refused: {kept:?}");
        assert!(
            !path(&state).exists(),
            "the survey at {at} went to the disk"
        );
        let read = load_by(
            |folder| crate::state::load(&path(folder)).ok()?,
            Some(&boot),
            &state,
        );
        assert_eq!(
            read,
            Some(survey(at)),
            "the survey at {at} isn't the one read"
        );
    }
}

// What a guard says once rests on the words staying the same from
// one survey to the next while the cause does.
#[test]
fn a_folder_for_the_boot_with_no_room_is_said_in_the_same_words_at_each_survey() {
    let home = tempfile::tempdir().unwrap();
    let (boot, state) = folders(home.path());
    crate::state::save(&path(&boot), &survey(1.0)).unwrap();
    let held = path(&boot);
    let write = |to: &Path, kept: &Surveyed| {
        if to == held {
            return Err(io::Error::other("No space left on device"));
        }
        crate::state::save(to, kept)
    };
    let said: Vec<String> = [2.0, 3.0, 4.0]
        .into_iter()
        .map(|at| {
            let refused = save_by(write, Some(&boot), &state, &survey(at));
            refused.expect_err("a refused survey is kept").to_string()
        })
        .collect();
    let once = format!(
        "{}: No space left on device; kept in {} instead, written to its disk at each whole \
         survey",
        boot.display(),
        state.display()
    );
    assert_eq!(said, [once.clone(), once.clone(), once], "said anew");
    assert!(!held.exists(), "the one the folder took before stayed");
}

// The one the folder for the boot held goes before either write is
// known to land. Where both refuse, as on a machine full everywhere,
// neither holds one: said as a plan reading the last one kept, the
// line named a survey that was no longer there.
#[test]
fn a_survey_neither_folder_takes_once_the_one_before_went_is_said_as_none_kept() {
    let home = tempfile::tempdir().unwrap();
    let (boot, state) = folders(home.path());
    crate::state::save(&path(&boot), &survey(1.0)).unwrap();
    let full = |_: &Path, _: &Surveyed| Err(io::Error::other("No space left on device"));
    let said: Vec<String> = [2.0, 3.0]
        .into_iter()
        .map(|at| {
            let refused = save_by(full, Some(&boot), &state, &survey(at));
            refused
                .expect_err("a survey nothing took is kept")
                .to_string()
        })
        .collect();
    let none = format!(
        "{}: No space left on device; nor in {}: No space left on device; none is kept, so a \
         plan surveys for itself",
        boot.display(),
        state.display()
    );
    assert_eq!(said, [none.clone(), none], "said of a survey that went");
    let read = |folder: &Path| crate::state::load(&path(folder)).ok().flatten();
    assert_eq!(
        load_by(read, Some(&boot), &state),
        None,
        "a plan reads a survey where the line says none is kept"
    );
}

// A guard keeping one writes for the boot before it clears the one
// beside the memory, and where the folder refuses writes beside the
// memory last: a plan that read beside the memory once, and for the
// boot before it, found neither where one was there a moment on.
#[test]
fn a_plan_reads_beside_the_memory_first_and_once_more_where_neither_held_one() {
    let (boot, state) = (Path::new("/run/guard"), Path::new("/state"));
    let asked = RefCell::new(Vec::new());
    // Beside the memory there is none until the folder for the boot
    // was asked, which holds none.
    let kept = |folder: &Path| {
        asked.borrow_mut().push(folder.to_owned());
        (folder == state && asked.borrow().len() > 2).then(|| survey(2.0))
    };
    let read = load_by(kept, Some(boot), state);
    assert_eq!(
        read,
        Some(survey(2.0)),
        "written as it was read, it was missed"
    );
    assert_eq!(
        *asked.borrow(),
        [state, boot, state],
        "read in another order"
    );
    // Where either held one, nothing is read twice.
    asked.borrow_mut().clear();
    let kept = |folder: &Path| {
        asked.borrow_mut().push(folder.to_owned());
        (folder == boot).then(|| survey(3.0))
    };
    assert_eq!(load_by(kept, Some(boot), state), Some(survey(3.0)), "lost");
    assert_eq!(
        *asked.borrow(),
        [state, boot],
        "read once more than it needs"
    );
}
