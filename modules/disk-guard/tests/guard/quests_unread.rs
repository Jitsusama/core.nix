//! What a daemon does beside a quest whose README won't read: it keeps
//! a build whose holder ended, since the quest may list its tree, and
//! its log says one line when one stops reading and one when every one
//! reads again. Linux only, as the daemon's cases are.

use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at};
use std::fs;
use std::process::{Command, Stdio};

/// Set where the case runs again as a process of its own: a guard says
/// its log's lines on its process's standard error, which only another
/// process can read.
const SAYING: &str = "DISK_GUARD_TEST_QUESTS_SAID";

/// Three surveys of a guard: two beside a quest whose README is cut
/// short, and one once it reads. The tree's holder ends after the
/// first, so each step after it surveys for what the tree leaves:
/// nothing while the quest is unread, and its build once it reads.
fn surveys_beside_a_quest_cut_short() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let readme = home.root.join("quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, "---\nstatus: active\n").unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(built.exists(), "kept while a quest's README is cut short");
    fs::write(&readme, "---\nstatus: active\n---\n").unwrap();
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    assert!(!built.exists(), "gone once every quest reads");
}

// The guard's own pass clears by the same reading as the plan's: a
// tree nobody holds may be one the quest that won't read lists.
#[test]
fn a_build_whose_holder_ended_stays_until_every_quest_reads() {
    surveys_beside_a_quest_cut_short();
}

#[test]
fn a_daemon_says_once_that_a_quest_wont_read_and_once_that_all_read_again() {
    if std::env::var_os(SAYING).is_some() {
        return surveys_beside_a_quest_cut_short();
    }
    let case =
        "quests_unread::a_daemon_says_once_that_a_quest_wont_read_and_once_that_all_read_again";
    let ran = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--test-threads=1", case])
        .env(SAYING, "1")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let (told, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert!(ran.status.success(), "{told}\n{said}");
    assert!(told.contains("1 passed"), "the case didn't run: {told}");
    let wont: Vec<&str> = said
        .lines()
        .filter(|line| line.contains("so no tree's builds are cleared"))
        .collect();
    let [wont] = wont.as_slice() else {
        panic!("said other than once that a quest won't read: {said}");
    };
    let asks_a_hand = format!("{}disk-guard: ", disk_guard::WARNING_LEVEL);
    assert!(wont.starts_with(&asks_a_hand), "{wont}");
    assert!(wont.contains("quests/DEF456/README.md"), "{wont}");
    let again = said
        .lines()
        .filter(|line| line.starts_with("disk-guard: every quest's README reads again"))
        .count();
    assert_eq!(again, 1, "said other than once that all read again: {said}");
}
