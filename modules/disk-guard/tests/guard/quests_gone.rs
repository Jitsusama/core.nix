//! What a daemon does where a folder of quests isn't there: one a
//! quest was made in was lost, as a volume that didn't mount or a
//! folder taken away leaves it, and keeps every tree's builds as one
//! that won't list does, saying what to do; one no quest was ever
//! made in holds none, and nothing waits on a hand. Linux only, as
//! the daemon's cases are.

use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at};
use crate::quests_unread::{said_in, sourced};
use std::fs;
use std::path::PathBuf;

/// Set where a case runs again as a process of its own, to how far it
/// goes there, as `quests_unread`'s cases do.
const SAYING: &str = "DISK_GUARD_TEST_QUESTS_GONE_SAID";

/// The steps of a guard whose folder of quests listed a quest once,
/// or none where `far` is "none", and is taken away under a parent
/// that stands, as far as `far` says: its tree's holder ends, a
/// guard started since looks too, and at the last the folder is
/// made again, empty.
fn steps_beside_a_folder_taken_away(far: &str) {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let quests = home.root.join("quests");
    if far != "none" {
        fs::create_dir_all(quests.join("ABC123")).unwrap();
        fs::write(
            quests.join("ABC123/README.md"),
            "---\nstatus: active\n---\n",
        )
        .unwrap();
    }
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(&quests).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    if far == "none" {
        assert!(!built.exists(), "kept, where the folder never held a quest");
        let listed = home.memory()["quests_listed"].clone();
        let noted = listed.as_array().is_some_and(|noted| !noted.is_empty());
        assert!(!noted, "a folder that listed no quest is noted: {listed}");
        return;
    }
    assert!(built.exists(), "taken with the folder of quests gone");
    let listed = home.memory()["quests_listed"].clone();
    let noted = serde_json::json!([quests.to_str().unwrap()]);
    assert_eq!(
        listed, noted,
        "the folder it listed, as its memory keeps it"
    );
    if far == "look" {
        return;
    }
    drop(guard);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    assert!(built.exists(), "taken by a guard started since");
    fs::create_dir_all(&quests).unwrap();
    guard.step(&tick_at(3783.0), &CALM).unwrap();
    assert!(!built.exists(), "kept once it is made again and holds none");
}

// A folder of quests that listed once and isn't there, as a volume
// that didn't mount or a folder taken away leaves it, held quests:
// read as a folder never made wherever its parent stood, every tree
// its records name was nobody's. The guard notes each folder that
// lists a quest, and keeps the note for a guard started with the
// folder gone.
#[test]
fn a_folder_of_quests_that_listed_once_and_is_gone_keeps_a_build_whose_holder_ended() {
    steps_beside_a_folder_taken_away("all");
}

// A folder that listed no quest says none was made in it: noted all
// the same, one made ahead and taken away again, on an account whose
// records name trees and no quest, waited on a hand for good, by a
// line that said a quest was made there once. Its tree is nobody's
// once its holder ends, as on an account that never had the folder:
// what a going quest's listing would keep of it is given up only
// where nothing ever said a quest was made
// (`workspaces::names_a_quest`).
#[test]
fn a_folder_of_quests_that_listed_none_and_is_gone_waits_on_no_hand() {
    steps_beside_a_folder_taken_away("none");
}

// The line asks for a hand and no quest's README reading again ends
// it, so it says what to do: mount what holds the folder, or make it
// again where its quests are gone for good.
#[test]
fn a_daemon_says_that_a_folder_of_quests_is_gone_and_what_to_do_about_it() {
    if std::env::var_os(SAYING).is_some() {
        return steps_beside_a_folder_taken_away("look");
    }
    let case = "quests_gone::a_daemon_says_that_a_folder_of_quests_is_gone_and_what_to_do_about_it";
    let said = said_in(case, SAYING, "look");
    let gone: Vec<&str> = said
        .lines()
        .filter(|line| line.contains("so no tree's builds are cleared"))
        .collect();
    let [line] = gone.as_slice() else {
        panic!("said other than once: {said}");
    };
    let asks_a_hand = format!("{}disk-guard: ", disk_guard::WARNING_LEVEL);
    assert!(line.starts_with(&asks_a_hand), "{line}");
    let what_to_do = "quests\": it isn't there, where a hypha was made once: mount what holds \
                      it, or make it again, empty, where its hyphae are gone for good, so no";
    assert!(line.contains(what_to_do), "{line}");
    let until = "until every hypha's README reads and every folder of them lists";
    assert!(line.ends_with(until), "{line}");
}

/// A guard beside a tree whose holder, a session whose record is
/// `session`, has ended, on an account whose folder of quests was
/// never made, nor the folder above it unless `parent`: the guard,
/// and the build.
fn beside_no_folder_of_quests(
    home: &Home,
    session: &str,
    parent: bool,
) -> (disk_guard::daemon::Guard, PathBuf) {
    let built = held_tree(home, 400);
    if parent {
        fs::create_dir_all(home.root.join("volume")).unwrap();
    }
    fs::create_dir_all(home.root.join("sessions")).unwrap();
    fs::write(home.root.join("sessions/a.json"), session).unwrap();
    let sources = r#""src": { "kind": "cargo", "roots": ["{0}/trees"] },
        "workspaces": { "kind": "workspaces", "path": "{0}/workspaces",
                        "quests": "{0}/volume/quests", "trees": "{0}/cut",
                        "sessions": "{0}/sessions" }"#;
    let mut guard = home.guard(sourced(home, sources));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    (guard, built)
}

// An account that has cut trees and run sessions and never started a
// quest has no folder of quests, nor the folder above it, which the
// harness makes with the first quest. Read as lost by its parent
// alone, it cleared no tree as nobody's and asked for a hand at
// every look, for good.
#[test]
fn an_account_that_never_had_a_quest_clears_a_build_whose_holder_ended() {
    let home = Home::new();
    let on_none = r#"{"process":{"pid":400,"bootToken":"test","startTicks":9000}}"#;
    let (_guard, built) = beside_no_folder_of_quests(&home, on_none, false);
    assert!(!built.exists(), "kept, where no quest was ever made");
    let dated = home.memory()["quests_unread"].clone();
    assert!(dated.is_null(), "a folder never made is dated: {dated}");
}

// A guard that never listed the folder, as one first started with
// its volume not mounted, knows of a quest by a session's record
// that names one: every session that keeps a quest's tree has such
// a record, so where none names a quest a lost folder keeps no tree
// from the idle that one read would have. Whether the folder above
// it stands says nothing: one that stood read the folder as never
// made, whatever a session's record named.
#[test]
fn a_folder_of_quests_never_listed_keeps_a_build_where_a_session_names_a_quest() {
    for parent in [false, true] {
        let home = Home::new();
        let on_one =
            r#"{"quest":"ABC123","process":{"pid":400,"bootToken":"test","startTicks":9000}}"#;
        let (mut guard, built) = beside_no_folder_of_quests(&home, on_one, parent);
        assert!(
            built.exists(),
            "taken with a session's record of a quest, the folder above standing ({parent})"
        );
        fs::create_dir_all(home.root.join("volume/quests")).unwrap();
        guard.step(&tick_at(3722.0), &CALM).unwrap();
        assert!(
            !built.exists(),
            "kept once the folder is there and holds none"
        );
    }
}
