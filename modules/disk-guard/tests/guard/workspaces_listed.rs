//! Which of the trees a README lists the guard clears by, and what a
//! folder of quests that won't list, or isn't there, holds.

use disk_guard::parks::Parks;
use disk_guard::workspaces::{Quests, unheld_trees};
use std::fs;
use std::path::{Path, PathBuf};

// A README is text a session wrote, and a build is a spent tree's by
// lying under it: an entry left empty, the root, a home folder, or a
// link or a way round to one made every build beneath it its quest's.
#[test]
fn a_tree_a_readme_lists_is_cleared_by_only_inside_a_folder_walked_for_builds() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().canonicalize().unwrap();
    let (src, cache) = (home.join("src"), home.join("cache"));
    let nested = cache.join("workspaces");
    fs::create_dir_all(src.join("app/inner")).unwrap();
    fs::create_dir_all(nested.join("quest")).unwrap();
    std::os::unix::fs::symlink(&home, src.join("up")).unwrap();
    std::os::unix::fs::symlink(src.join("app"), src.join("same")).unwrap();
    // One link for each half of what a tree must be: inside a root,
    // and holding none.
    fs::create_dir_all(home.join("elsewhere")).unwrap();
    std::os::unix::fs::symlink(&src, src.join("self")).unwrap();
    std::os::unix::fs::symlink(&cache, src.join("across")).unwrap();
    std::os::unix::fs::symlink(home.join("elsewhere"), src.join("out")).unwrap();
    std::os::unix::fs::symlink(src.join("app"), home.join("elsewhere/in")).unwrap();
    std::os::unix::fs::symlink(src.join("loop"), src.join("loop")).unwrap();
    // The folders walked, as they resolve, and one as a config
    // spells it through a link.
    std::os::unix::fs::symlink(&src, home.join("linked")).unwrap();
    let roots = [
        src.clone(),
        cache.clone(),
        nested.clone(),
        home.join("linked"),
    ];
    let led = |tree: &str| disk_guard::workspaces::cut_under(&home.join(tree), &roots);
    let cut = |tree: &str| led(tree).is_some();
    let taken: Vec<&str> = [
        "src/app",
        "src/app/inner",
        "src/gone",
        "src/same",
        "cache/workspaces/quest",
        "cache/other",
    ]
    .into_iter()
    .filter(|tree| !cut(tree))
    .collect();
    assert_eq!(
        taken, [""; 0],
        "left out, each inside a root and holding none"
    );
    let left: Vec<&str> = [
        "",
        "src",
        "cache",
        "cache/workspaces",
        "elsewhere",
        "src/app/..",
        "src/gone/../..",
        "src/up",
        "src/self",
        "src/across",
        "src/out",
        "src/loop",
    ]
    .into_iter()
    .filter(|tree| cut(tree))
    .collect();
    assert_eq!(
        left, [""; 0],
        "taken, each a root, above one or outside them"
    );
    for tree in ["", "/", "/.", "src/app", "/.."] {
        let cut = disk_guard::workspaces::cut_under(Path::new(tree), &roots);
        assert_eq!(cut, None, "{tree:?} names no folder in a root");
    }
    // An entry that isn't whole leads from wherever the guard stands,
    // which no README means: judged by where it leads alone, one
    // that led inside a walked folder from there was a tree, as one
    // written under a root that isn't whole either would be.
    let here = std::env::current_dir().unwrap().canonicalize().unwrap();
    let inside = here.join("src/daemon");
    assert!(inside.is_dir(), "the cases run outside the crate");
    assert_eq!(
        disk_guard::workspaces::cut_under(Path::new("src/daemon"), &[here, "src".into()]),
        None,
        "an entry that isn't a whole path is a tree by where the guard stands"
    );
    // Each is handed on as it leads, which is how a build's checkout
    // is named, and one that is gone as what is left of its way
    // leads: a tree removed from a home reached through a link was
    // held to its spelling, and refused.
    assert_eq!(led("src/same"), Some(src.join("app")), "through a link");
    assert_eq!(led("linked/app"), Some(src.join("app")), "by a root's link");
    assert_eq!(led("src/gone"), Some(src.join("gone")), "one that is gone");
    let gone = Some(src.join("gone/deep"));
    assert_eq!(led("linked/gone/deep"), gone, "one gone, by a root's link");
    assert_eq!(led("linked"), None, "a root as it is spelled");
    // The disk is asked only of an entry written under a walked
    // folder, as spelled or as it resolves: one written elsewhere
    // is refused wherever it leads.
    assert_eq!(led("elsewhere/in"), None, "written outside, leading in");
    // What keeps is held to the same folders, and one that won't
    // say where it leads keeps as it is spelled, where one to clear
    // by is refused.
    let kept = |tree: &str| disk_guard::workspaces::kept_under(&home.join(tree), &roots);
    assert_eq!(
        kept("src/same"),
        Some(src.join("app")),
        "kept through a link"
    );
    assert_eq!(kept("src/loop"), Some(src.join("loop")), "one that loops");
    assert_eq!(led("src/loop"), None, "one that loops, to clear by");
    for tree in ["", "src", "src/up", "src/out", "elsewhere/in", "src/app/.."] {
        assert_eq!(
            kept(tree),
            None,
            "{tree:?} keeps as a tree a session works in"
        );
    }
}

// A folder of quests that is a link to one gone is there and holds
// quests nobody can read, where one that isn't there holds none. One
// that isn't there where a quest is known to have been made, as a
// volume that didn't mount or a folder taken away leaves it, held
// quests: whether its parent stands says neither, since an account
// that never had a quest has no parent either, and it waited on a
// hand for good where the parent alone was asked.
#[test]
fn a_folder_of_quests_that_wont_list_clears_no_tree_and_one_not_there_holds_no_quest() {
    let root = tempfile::tempdir().unwrap();
    let (records, quests) = (root.path().join("cut"), root.path().join("quests"));
    fs::create_dir_all(&records).unwrap();
    let body = r#"{"identity":{"key":"other"},"path":"/t/other","owners":[]}"#;
    fs::write(records.join("other.json"), body).unwrap();
    let lost = |adrift: &Path, known: bool| {
        let read = Quests::read(adrift, known);
        assert!(!read.listed(), "a folder that isn't there listed");
        let whys: Vec<String> = read.unread().iter().map(|at| at.why.clone()).collect();
        (
            unheld_trees(&records, &read, (None, &Parks::default()), |_, _| false),
            whys,
        )
    };
    let all = (vec![PathBuf::from("/t/other")], Vec::new());
    // Under a parent that is gone too, and under one that stands.
    for adrift in ["volume/quests", "quests"] {
        let adrift = root.path().join(adrift);
        let why = format!(
            "{}: it isn't there, where a hypha was made once: mount what holds it, or make it \
             again, empty, where its hyphae are gone for good",
            disk_guard::quoted(&adrift)
        );
        let held = (Vec::new(), vec![why]);
        assert_eq!(lost(&adrift, true), held, "where a hypha was made");
        assert_eq!(lost(&adrift, false), all, "where none is known of");
    }
    let unheld = || {
        let read = Quests::read(&quests, false);
        let rests = (None, &Parks::default());
        let unheld = unheld_trees(&records, &read, rests, |_, _| false);
        let unread: Vec<String> = read
            .unread()
            .iter()
            .map(|quest| quest.why.clone())
            .collect();
        (unheld, unread)
    };
    assert_eq!(unheld(), all, "with no folder of quests");
    std::os::unix::fs::symlink(root.path().join("gone"), &quests).unwrap();
    let why = format!(
        "{}: No such file or directory (os error 2)",
        disk_guard::quoted(&quests)
    );
    assert_eq!(unheld(), (Vec::new(), vec![why]), "with a link to one gone");
    fs::remove_file(&quests).unwrap();
    fs::create_dir_all(&quests).unwrap();
    assert!(Quests::read(&quests, false).listed(), "one there to list");
    assert_eq!(unheld(), all, "made again, empty, it holds none");
}

// What says a quest was made on an account, where its folder of
// quests isn't there: a session's record or a host's conversation
// that names one. A folder of records or of sessions being there
// said so before, and an account that had cut trees and never
// started a quest then waited on a hand at every look.
#[test]
fn a_quest_is_known_of_by_a_sessions_record_or_a_hosts_roster_that_names_one() {
    use disk_guard::workspaces::names_a_quest;
    let root = tempfile::tempdir().unwrap();
    let (sessions, rosters) = (root.path().join("sessions"), root.path().join("hosts"));
    let both = || names_a_quest(Some(&sessions), Some(&rosters));
    assert!(!both(), "with neither folder there");
    assert!(!names_a_quest(None, None), "with neither folder named");
    fs::create_dir_all(&sessions).unwrap();
    fs::create_dir_all(&rosters).unwrap();
    assert!(!both(), "with both there and empty");
    let process = r#""process":{"pid":1,"bootToken":"b","startTicks":1}"#;
    fs::write(sessions.join("a.json"), format!("{{{process}}}")).unwrap();
    fs::write(sessions.join("torn.json"), "{\"quest\":").unwrap();
    let unquested = r#"{"sessions":[{"sessionId":"s"}]}"#;
    fs::write(rosters.join("host.json"), unquested).unwrap();
    assert!(!both(), "with a session and a conversation on no quest");
    let on_a_quest = format!(r#"{{"quest":"ABC123",{process}}}"#);
    fs::write(sessions.join("b.json"), on_a_quest).unwrap();
    assert!(
        names_a_quest(Some(&sessions), None),
        "by a session's record"
    );
    assert!(!names_a_quest(None, Some(&rosters)), "by a roster of none");
    fs::remove_file(sessions.join("b.json")).unwrap();
    let quested = r#"{"sessions":[{"sessionId":"s","quest":"ABC123"}]}"#;
    fs::write(rosters.join("host.json"), quested).unwrap();
    assert!(names_a_quest(None, Some(&rosters)), "by a host's roster");
    assert!(both(), "by either");
    // A folder of sessions that won't list may hold such a record.
    let file = root.path().join("a-file");
    fs::write(&file, "").unwrap();
    assert!(names_a_quest(Some(&file), None), "one that won't list");
}
