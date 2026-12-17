//! What the markers of parked sessions say where their folder's
//! listing is short: nothing, so no session a record names is ruled
//! out as parked by a reading that reached no marker.

#[cfg(target_os = "linux")]
use crate::daemon::{CALM, Home, held_tree, tick, tick_at};
use crate::discover::{dir, file};
use crate::parked::{going, left_lately};
#[cfg(target_os = "linux")]
use crate::quests_unread::{begun, sourced};
use crate::survey::{config, now, offers, real};
use disk_guard::clock::Awake;
use disk_guard::parks::Token;
use disk_guard::snapshots::Boot;
use disk_guard::workspaces::{
    Quests, held_trees, idle_trees, session_trees, unheld_trees, worked_on,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Lays under `root` two hyphae going, the record of a session on one
/// whose process has ended, as a park leaves it, the records of a
/// tree cut for that session and of one cut for a session gone, and a
/// file and a link to a folder gone, each to stand where the markers'
/// folder goes.
fn laid(root: &Path) {
    let at = |name: &str| root.join(name);
    for (id, tree) in [("ABC123", "/t/lived"), ("DEF456", "/t/idle")] {
        let front = format!("id: {id}\nstatus: active\ntrees:\n  - path: {tree}\n");
        let readme = format!("---\n{front}---\n\n# A Quest\n\nstatus: active\n");
        file(&at("quests").join(id).join("README.md"), &readme);
    }
    let process = r#""process":{"pid":1,"bootToken":"boot","startTicks":1}"#;
    let record = format!(r#"{{"quest":"ABC123",{process}}}"#);
    file(&at("sessions/s-parked.json"), &record);
    for (key, session) in [("parked", "s-parked"), ("ended", "s-gone")] {
        let owners = r#""owners":[{"pid":200,"startedAt":1000000}]"#;
        let record = format!(r#"{{"path":"/r/{key}",{owners},"sessions":["{session}"]}}"#);
        file(&at("cut").join(format!("{key}.json")), &record);
    }
    file(&at("parked/s-parked.json"), "{}");
    file(&at("a-file"), "a file\n");
    std::os::unix::fs::symlink(at("nowhere"), at("a-link")).unwrap();
}

// A parked session runs no process, and no host's roster need hold
// it: its marker alone says it goes on. A daemon holds what its
// readings before held while the markers' folder won't list, but a
// reading with none before it held nothing: a guard started under
// the fault, a session parked during it and every command of an
// account read each parked session as ended, so its hypha's trees
// were idle, its scratch went by age and the tree cut for it was
// nobody's. A listing that is short reached no marker and says
// nothing, a link to a folder gone among them: no tree is idle or
// nobody's, any hypha may be worked on, every hypha going is lived
// on, and a tree a record names is held, with why told by the
// folder. No folder holds no marker, as where no session ever parks.
#[test]
fn a_markers_folder_that_wont_list_rules_no_session_out_as_parked() {
    let root = tempfile::tempdir().unwrap();
    let root = real(root.path());
    laid(&root);
    let at = |name: &str| root.join(name);
    let (sessions, quests, records) = (at("sessions"), at("quests"), at("cut"));
    let read = Quests::read(&quests, true);
    let boot = Boot {
        wall: 0.0,
        ticks: 100.0,
    };
    let found = |parked: &Path| {
        let clock = (0.0, now());
        let parks =
            disk_guard::parks::read(parked, &quests, clock, &Token::Unasked, &Awake::default());
        let rests = (None, &parks);
        let idle = idle_trees(&read, &sessions, rests, "boot", |_, _| false);
        let worked = worked_on(&sessions, rests, &[], &boot);
        let lived = session_trees(&read, Some(&sessions), rests, "boot", |_, _| false);
        let unheld = unheld_trees(&records, &read, rests, |_, _| false);
        let held = held_trees(&records, rests, |_, _| false).map(|mut held| {
            held.sort();
            held
        });
        (idle, worked, (lived.trees, lived.unlisted), (unheld, held))
    };
    let tree = |tree: &str| PathBuf::from(tree);
    let going = || vec![tree("/t/idle"), tree("/t/lived")];
    let both = || vec![tree("/r/ended"), tree("/r/parked")];
    let why = |folder: &Path, fault: &str| format!("{}: {fault}", disk_guard::quoted(folder));
    assert_eq!(
        found(&at("parked")),
        (
            vec![tree("/t/idle")],
            Some(HashSet::from(["ABC123".to_owned()])),
            (vec![tree("/t/lived")], None),
            (vec![tree("/r/ended")], Ok(vec![tree("/r/parked")])),
        ),
        "read whole, a marker didn't keep its session's hypha's tree from the idle, \
         name the hypha as worked on and lived on, and hold the tree cut for its \
         session"
    );
    // A link to a folder that is there hides nothing: what isn't in
    // that folder isn't there.
    std::os::unix::fs::symlink(at("quests"), at("linked")).unwrap();
    for absent in ["absent", "absent/parked", "linked/parked"] {
        let mut unheld = found(&at(absent)).3;
        unheld.0.sort();
        assert_eq!(
            unheld,
            (both(), Ok(vec![])),
            "with no folder of markers at {absent}, a tree cut for a session whose \
             process ended was held"
        );
    }
    // A folder past a link to one that is gone is there as the link
    // is, as a state folder kept on a volume that isn't mounted.
    for (folder, fault) in [
        (at("a-file"), "Not a directory (os error 20)"),
        (at("a-link"), "No such file or directory (os error 2)"),
        (
            at("a-link/state/parked"),
            "No such file or directory (os error 2)",
        ),
    ] {
        assert_eq!(
            found(&folder),
            (
                vec![],
                None,
                (going(), Some(why(&folder, fault))),
                (vec![], Ok(both())),
            ),
            "with markers that are there and won't list ({fault}), a tree was idle \
             or nobody's, or the hyphae worked on or lived on were told from the \
             rest, or a tree a record names wasn't held, or why wasn't told by the \
             folder"
        );
    }
}

// A survey reads the markers once as it begins, and a guard's first
// does with no reading before it. With the markers' folder there and
// not listing, the scratch of a hypha whose session's process ended
// went by the windows of one nobody works on: that session may be
// parked, so no hypha gives anything up until the folder lists, with
// the sessions' records named or not.
#[test]
fn a_survey_takes_no_hyphas_scratch_while_the_markers_wont_list() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, workspaces) = (dir(&home.join("quests")), dir(&home.join("workspaces")));
    let (sessions, parked) = (dir(&home.join("sessions")), home.join("parked"));
    let id = "QEST-20200101-ENDEDA";
    going(&quests, id);
    let record = format!(r#"{{"quest":"{id}","process":{{"pid":42,"startTicks":500}}}}"#);
    file(&sessions.join("s-ended.json"), &record);
    let left = left_lately(&dir(&workspaces.join(id)));
    let given = |records: &str| {
        let source = format!(
            r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
                {records} "parked": "{}" }}"#,
            workspaces.display(),
            quests.display(),
            parked.display()
        );
        let found = offers(&config(&source), &[], &|_| false);
        let offered = |path: &&PathBuf| found.iter().any(|offer| &offer.candidate.path == *path);
        left.iter().filter(offered).count()
    };
    let there = format!(r#""sessions": "{}","#, sessions.display());
    let none_parked = [given(&there), given("")];
    fs::write(&parked, "a file\n").unwrap();
    let wont_list = [given(&there), given("")];
    assert_eq!(
        (none_parked, wont_list),
        ([2, 2], [0, 0]),
        "a hypha whose session ended kept what it left with no folder of markers, \
         or gave it up while the markers' folder wouldn't list, with its sessions' \
         records named and with none"
    );
}

// With what says which sessions go on read short no tree is nobody's
// or idle, so a look under the fault found none spent, and the look
// after it read each tree spent long before as ended anew: every one
// still there was walked again, for a folder that failed one look.
// What was found spent before stays as found until the folder lists,
// the markers' as the hosts' rosters', a tree nobody holds as one an
// idle hypha lists: under the fault every hypha going is lived on,
// which says of no tree that it was taken up.
#[cfg(target_os = "linux")]
#[test]
fn a_tree_spent_before_the_parked_went_unlisted_is_not_walked_again_once_they_list() {
    for (folder, idle) in [("parked", false), ("rosters", false), ("parked", true)] {
        let home = Home::new();
        held_tree(&home, 400);
        let tree = home.root.join("trees/app").display().to_string();
        fs::create_dir_all(home.root.join("sessions")).unwrap();
        if idle {
            let front = format!("id: ABC123\nstatus: active\ntrees:\n  - path: {tree}\n");
            let readme = format!("---\n{front}---\n\n# A Hypha\n\nstatus: active\n");
            fs::create_dir_all(home.root.join("quests/ABC123")).unwrap();
            fs::write(home.root.join("quests/ABC123/README.md"), readme).unwrap();
        }
        let sources = r#""src": { "kind": "cargo", "roots": ["{0}/trees"] },
            "workspaces": { "kind": "workspaces", "path": "{0}/workspaces",
                            "quests": "{0}/quests", "trees": "{0}/cut",
                            "sessions": "{0}/sessions", "rosters": "{0}/rosters",
                            "parked": "{0}/parked" }"#;
        let mut guard = home.guard(sourced(&home, sources));
        guard.step(&tick(), &CALM).unwrap();
        fs::remove_dir_all(home.root.join("proc/400")).unwrap();
        guard.step(&tick_at(3661.0), &CALM).unwrap();
        let found = |home: &Home| {
            let spent = home.memory()["owners"]["spent"].clone();
            (spent, begun(home, Some("ended")))
        };
        let before = found(&home);
        assert_eq!(
            before.0,
            serde_json::json!([tree]),
            "the tree is spent as the fault begins, an idle hypha's ({idle})"
        );
        let stands = home.root.join(folder);
        fs::write(&stands, "a file\n").unwrap();
        guard.step(&tick_at(3722.0), &CALM).unwrap();
        let under = found(&home);
        fs::remove_file(&stands).unwrap();
        guard.step(&tick_at(3783.0), &CALM).unwrap();
        assert_eq!(
            (under, found(&home)),
            (before.clone(), before),
            "a tree spent before {folder} wouldn't list is spent no longer under the \
             fault, or was walked as ended again, under it and once it listed, an \
             idle hypha's ({idle})"
        );
    }
}
