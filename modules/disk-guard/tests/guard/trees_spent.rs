//! Which trees a daemon takes as spent by what names them: one a
//! broker's record names as it stands, and one a README lists only
//! inside a folder walked for builds, wherever its build lies. Linux
//! only, as the daemon's cases are.

use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at, wall};
use crate::quests_unread::{ask_a_survey, begun, said_in, sourced};
use std::fs;

/// Set where a case runs again as a process of its own, whose words
/// the case reads.
const SAYING: &str = "DISK_GUARD_TEST_TREES_SPENT_SAID";

// A tree a broker's record names is the broker's word, and is taken
// as it stands: held to the folders walked for builds as a README's
// entry is, a record that names a walked folder itself would never
// have its builds go as nobody's.
#[test]
fn a_records_tree_that_is_a_walked_folder_itself_is_nobodys_once_its_holder_ends() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let sources = r#""src": { "kind": "cargo", "roots": ["{0}/trees/app"] },
        "workspaces": { "kind": "workspaces", "path": "{0}/workspaces",
                        "quests": "{0}/quests", "trees": "{0}/cut" }"#;
    let mut guard = home.guard(sourced(&home, sources));
    guard.step(&tick(), &CALM).unwrap();
    assert!(built.exists(), "taken while its holder runs");
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(!built.exists(), "kept, its holder gone");
}

// A note of an ended tree outlasts its guard and is resolved again at
// its pass. One that leads above a folder walked for builds, as a
// guard from before trees were held to those folders noted a home
// folder for an idle quest, or as a folder put in a link's place
// since leads, had every folder beneath it walked as an ended tree:
// the survey a tree's own pass exists to spare.
#[test]
fn a_noted_tree_that_leads_above_a_walked_folder_is_left_to_upkeep() {
    let home = Home::new();
    held_tree(&home, 400);
    let memory = disk_guard::state::Memory {
        surveyed: Some((wall(), 3600.0)),
        ended: [home.root.clone()].into(),
        ..Default::default()
    };
    disk_guard::state::save(&home.root.join("state/memory.json"), &memory).unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 0, "it was walked as a tree");
    assert_eq!(home.memory().get("ended"), None, "the note stands");
}

// An entry a README lists that names no tree to clear by is dropped,
// and a concluded quest whose builds never go then looked the same as
// one with none: the log says each once in a daemon's life, however
// many looks and surveys read it, in a line that wants no hand.
#[test]
fn an_entry_a_readme_lists_that_is_no_tree_to_clear_by_is_said_once() {
    if std::env::var_os(SAYING).is_some() {
        let home = Home::new();
        let built = held_tree(&home, 400);
        let readme = home.root.join("quests/ABC123/README.md");
        let listing = format!(
            "---\nstatus: concluded\ntrees:\n  - path: {0}/trees\n  - path: {0}/nowhere\n---\n",
            home.root.display()
        );
        fs::create_dir_all(readme.parent().unwrap()).unwrap();
        fs::write(&readme, listing).unwrap();
        let mut guard = home.guard(owned_trees(&home));
        for at in [0.0, 61.0, 122.0] {
            ask_a_survey(&home);
            guard.step(&tick_at(at), &CALM).unwrap();
        }
        assert!(begun(&home, None) >= 2, "it surveyed once at most");
        assert!(built.exists(), "a held tree's build went");
        return;
    }
    let case = "trees_spent::an_entry_a_readme_lists_that_is_no_tree_to_clear_by_is_said_once";
    let said = said_in(case, SAYING, "1");
    let refused: Vec<&str> = said
        .lines()
        .filter(|line| line.contains("lies in no folder walked for builds"))
        .collect();
    let [line] = refused.as_slice() else {
        panic!("said other than once: {said}");
    };
    assert!(line.starts_with("disk-guard: a quest lists \""), "{line}");
    let names = "/trees\", no tree to clear by: an entry that lies in no folder walked for";
    assert!(line.contains(names), "{line}");
    assert!(
        line.contains("/nowhere\", \""),
        "it names one of two: {line}"
    );
}

// A build is its tree's by its checkout, wherever cargo was told to
// build it, and a tree a README lists is cleared by only inside a
// folder walked for builds. So a concluded quest's tree that lies
// outside them all keeps what it built into a builds folder that is
// walked, on that build's own clocks: the rule fails toward keeping,
// and a README that lists a folder nobody chose to walk spends
// nothing.
#[test]
fn a_concluded_quests_tree_spends_its_build_elsewhere_only_inside_a_walked_folder() {
    for (also_walked, stays) in [("", true), (r#", "{0}/work""#, false)] {
        let home = Home::new();
        let app = crate::discover::checkout(&home.root.join("work"), "app", ".");
        let sources = [app.join("src/lib.rs")];
        // A target is emptied in place, so what it built says whether
        // it went.
        let built = crate::discover::tagged(&home.root.join("builds/ab"), &[&sources[0]])
            .join("debug/deps/app-0123456789abcdef.d");
        let readme = home.root.join("quests/ABC123/README.md");
        let listing = format!(
            "---\nstatus: concluded\ntrees:\n  - path: {}\n---\n",
            app.display()
        );
        fs::create_dir_all(readme.parent().unwrap()).unwrap();
        fs::write(&readme, listing).unwrap();
        fs::create_dir_all(home.root.join("workspaces")).unwrap();
        let sources = format!(
            r#""src": {{ "kind": "cargo", "roots": ["{{0}}/builds"{also_walked}] }},
               "workspaces": {{ "kind": "workspaces", "path": "{{0}}/workspaces",
                               "quests": "{{0}}/quests" }}"#
        );
        let mut guard = home.guard(sourced(&home, &sources));
        guard.step(&tick(), &CALM).unwrap();
        assert_eq!(
            built.exists(),
            stays,
            "the build of a concluded quest's tree, its folder walked too ({}), stayed or \
             went wrongly",
            !also_walked.is_empty()
        );
    }
}
