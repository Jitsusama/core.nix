use crate::reclaim::Script;
use crate::sandbox::Sandbox;
use disk_guard::activity::Use;
use disk_guard::anchor::Dir;
use disk_guard::pass::Outcome;
use disk_guard::plan::{Candidate, Class};
use disk_guard::reclaim::entry;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn candidate(path: &Path) -> Candidate {
    Candidate {
        path: path.to_owned(),
        class: Class::Scratch { healthy: None },
        idle: 0.0,
        size: 0,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    }
}

fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name());
    let mut names: Vec<String> = entries.map(|n| n.to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// A scratch directory holding a run, with a read-only part as Go's module
/// cache leaves, beside a file and a sibling run.
fn scratch(root: &Path) -> PathBuf {
    let dir = root.join("tmp");
    fs::create_dir_all(dir.join("run-1/locked/inner")).unwrap();
    fs::write(dir.join("run-1/locked/inner/f"), "x").unwrap();
    for path in ["run-1/locked/inner", "run-1/locked"] {
        fs::set_permissions(dir.join(path), fs::Permissions::from_mode(0o555)).unwrap();
    }
    fs::create_dir_all(dir.join("run-2")).unwrap();
    fs::write(dir.join("notes.txt"), "n").unwrap();
    dir
}

fn reclaimed(script: &mut Script, name: &str) -> (Sandbox, PathBuf, Outcome) {
    let root = Sandbox::new();
    let dir = scratch(root.path());
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&dir.join(name)),
        script,
        &mut || {},
    );
    (root, dir, outcome)
}

#[test]
fn every_entry_the_trash_loses_is_told_so_a_pacer_can_rest() {
    let root = Sandbox::new();
    let dir = scratch(root.path());
    let anchor = Dir::open(root.path()).unwrap();
    let mut unlinked = 0;
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&dir.join("run-1")),
        &mut Script::default(),
        &mut || unlinked += 1,
    );
    assert_eq!(outcome, Outcome::Reclaimed);
    // The file, the two directories above it, and the trash that held them.
    assert_eq!(unlinked, 4);
}

#[test]
fn an_idle_directory_goes_whole_and_alone() {
    let mut script = Script::default();
    let (_root, dir, outcome) = reclaimed(&mut script, "run-1");
    assert_eq!(outcome, Outcome::Reclaimed);
    assert_eq!(names(&dir), ["notes.txt", "run-2"]);
    // Told of the move before judging again, so it looks afresh.
    assert_eq!(script.heard, ["judge", "moved", "judge"]);
}

// On 10 November two quest workspaces had been reclaimed 269 times
// each: a trash from 26 October sat inside, holding files the account
// couldn't remove, and each pass emptied only its own.
#[test]
fn the_trash_an_earlier_pass_left_inside_goes_with_it() {
    let root = Sandbox::new();
    let dir = scratch(root.path());
    fs::create_dir_all(dir.join("run-1/.disk-guard-trash-1-2/old")).unwrap();
    fs::write(dir.join("run-1/.disk-guard-trash-1-2/old/f"), "x").unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&dir.join("run-1")),
        &mut Script::default(),
        &mut || {},
    );
    assert_eq!(outcome, Outcome::Reclaimed);
    assert_eq!(names(&dir), ["notes.txt", "run-2"]);
}

// On 16 November pnpm installed a worktree's node_modules again while the
// guard emptied what it had moved aside, and the pass read as the guard
// failing, though the owner had only written it again.
#[test]
fn an_entry_written_again_while_it_empties_is_kept_for_its_owner() {
    let root = Sandbox::new();
    let dir = scratch(root.path());
    let anchor = Dir::open(root.path()).unwrap();
    let again = dir.join("run-1/again");
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&dir.join("run-1")),
        &mut Script::default(),
        &mut || {
            let _ = fs::write(&again, "y");
        },
    );
    assert!(matches!(outcome, Outcome::Kept(_)), "{outcome:?}");
    assert_eq!(names(&dir.join("run-1")), ["again"]);
}

#[test]
fn an_entry_that_outlives_its_reclaim_is_never_said_reclaimed() {
    let root = Sandbox::new();
    let dir = scratch(root.path());
    // Named as a trash, so it's never moved aside, but not one to empty.
    fs::write(dir.join("run-1/.disk-guard-trash-1-2"), "x").unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&dir.join("run-1")),
        &mut Script::default(),
        &mut || {},
    );
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert_eq!(names(&dir.join("run-1")), [".disk-guard-trash-1-2"]);
}

#[test]
fn an_idle_file_goes() {
    let mut script = Script::default();
    let (_root, dir, outcome) = reclaimed(&mut script, "notes.txt");
    assert_eq!(outcome, Outcome::Reclaimed);
    assert_eq!(names(&dir), ["run-1", "run-2"]);
    assert_eq!(script.heard, ["judge"]);
}

#[test]
fn an_entry_directly_in_its_root_goes() {
    // As a temp leftover lies straight in the temp directory.
    let root = Sandbox::new();
    let dir = scratch(root.path());
    let anchor = Dir::open(&dir).unwrap();
    for name in ["run-1", "notes.txt"] {
        let outcome = entry(
            &anchor,
            &dir,
            &candidate(&dir.join(name)),
            &mut Script::default(),
            &mut || {},
        );
        assert_eq!(outcome, Outcome::Reclaimed, "{name}");
    }
    assert_eq!(names(&dir), ["run-2"]);
}

#[test]
fn a_symlink_goes_and_what_it_names_stays() {
    let root = Sandbox::new();
    let dir = scratch(root.path());
    std::os::unix::fs::symlink(dir.join("run-2"), dir.join("link")).unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&dir.join("link")),
        &mut Script::default(),
        &mut || {},
    );
    assert_eq!(outcome, Outcome::Reclaimed);
    assert_eq!(names(&dir), ["notes.txt", "run-1", "run-2"]);
}

#[test]
fn an_entry_in_use_is_never_touched() {
    for used in [Use::Busy(7), Use::Unknown(7), Use::Occupied(7)] {
        let mut script = Script {
            uses: [used].into(),
            ..Default::default()
        };
        let (_root, dir, outcome) = reclaimed(&mut script, "run-1");
        assert!(matches!(outcome, Outcome::Kept(_)), "{outcome:?}");
        assert_eq!(names(&dir), ["notes.txt", "run-1", "run-2"]);
        assert_eq!(names(&dir.join("run-1")), ["locked"]);
    }
}

#[test]
fn a_process_arriving_as_it_moved_gets_it_back_intact() {
    let mut script = Script {
        uses: [Use::Free, Use::Busy(9)].into(),
        ..Default::default()
    };
    let (_root, dir, outcome) = reclaimed(&mut script, "run-1");
    assert!(matches!(outcome, Outcome::Kept(_)), "{outcome:?}");
    assert_eq!(names(&dir.join("run-1")), ["locked"]);
    assert_eq!(
        fs::read_to_string(dir.join("run-1/locked/inner/f")).unwrap(),
        "x"
    );
}

#[test]
fn an_entry_reached_through_a_symlink_fails_untouched() {
    let root = Sandbox::new();
    let dir = scratch(root.path());
    std::os::unix::fs::symlink(&dir, root.path().join("via")).unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let through = root.path().join("via/run-1");
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&through),
        &mut Script::default(),
        &mut || {},
    );
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert_eq!(names(&dir.join("run-1")), ["locked"]);
}

#[test]
fn an_entry_outside_the_root_fails_untouched() {
    let root = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    fs::write(elsewhere.path().join("keep"), "").unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&elsewhere.path().join("keep")),
        &mut Script::default(),
        &mut || {},
    );
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert!(
        elsewhere.path().join("keep").exists(),
        "the entry outside the root is gone"
    );
}
