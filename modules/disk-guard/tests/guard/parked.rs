//! What a parked session still holds, by the marker it left: its quest's
//! scratch, its quest's trees and its own. On 10 December a guard took
//! 2,511 entries a quest had left beside its `tmp/` while its session was
//! parked, since a parked session runs no process and no host's roster
//! need hold it.

#[cfg(target_os = "linux")]
use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at, touch};
use crate::discover::{dir, file};
use crate::survey::{DAY, config, now, offers, real, written_ago};
#[cfg(target_os = "linux")]
use disk_guard::config::Config;
use disk_guard::workspaces::{Parks, held_trees, idle_trees, parks, unheld_trees};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The marker session `name` leaves in `parked` as it parks with `quest`
/// loaded, as the harness writes one.
fn marker(parked: &Path, name: &str, quest: &str) -> PathBuf {
    let path = parked.join(format!("{name}.json"));
    let said = format!(
        r#"{{"session":"{name}","sessionFile":"/log","cwd":"/","addresses":[],"quest":"{quest}",
            "parkedAt":"2026-12-10T14:00:00.000Z","afterMs":1800000,"pid":7,"wake":"/run/wake"}}"#
    );
    file(&path, &said);
    path
}

/// A quest still going, by its README in `quests`.
fn going(quests: &Path, id: &str) {
    file(
        &quests.join(format!("{id}/README.md")),
        &format!("---\nid: {id}\nstatus: active\nupdated: 2020-01-01\n---\n# At work\n"),
    );
}

/// What a quest left in its `workspace`: a script in `tmp/` written a
/// day and a half ago, and a lab beside `tmp/` written eight days ago.
pub(crate) fn left_lately(workspace: &Path) -> [PathBuf; 2] {
    let script = workspace.join("tmp/splice.sh");
    file(&script, "x");
    written_ago(&script, 1.5 * DAY);
    let lab = dir(&workspace.join("lab"));
    file(&lab.join("run.log"), "x");
    written_ago(&lab.join("run.log"), 8.0 * DAY);
    written_ago(&lab, 8.0 * DAY);
    [script, lab]
}

fn set(names: &[&str]) -> HashSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

// A quest whose session is parked keeps what a quest a live session works
// on keeps: all it left beside tmp/, and in tmp/ what it wrote within two
// days. One parked over a week ago, or whose session ended with no marker,
// gives both up, as a quest nobody works on does.
#[test]
fn a_quest_whose_session_is_parked_keeps_what_it_left() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    let workspaces = dir(&home.join("workspaces"));
    let sessions = dir(&home.join("sessions"));
    let parked = dir(&home.join("parked"));
    let left = |id: &str| {
        going(&quests, id);
        // Its record names a process that has ended, as a park leaves it.
        file(
            &sessions.join(format!("{id}.json")),
            &format!(r#"{{"quest":"{id}","process":{{"pid":42,"startTicks":500}}}}"#),
        );
        left_lately(&dir(&workspaces.join(id)))
    };
    let resting = left("QEST-20200101-PARKED");
    marker(&parked, "s-parked", "QEST-20200101-PARKED");
    let forgotten = left("QEST-20200101-FORGOT");
    let old = marker(&parked, "s-forgot", "QEST-20200101-FORGOT");
    written_ago(&old, 7.5 * DAY);
    let ended = left("QEST-20200101-ENDEDA");
    let config = config(&format!(
        r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
            "sessions": "{}", "parked": "{}" }}"#,
        workspaces.display(),
        quests.display(),
        sessions.display(),
        parked.display()
    ));
    let found = offers(&config, &[], &|_| false);
    let offered: Vec<_> = found.iter().map(|offer| &offer.candidate.path).collect();
    for path in &resting {
        assert!(
            !offered.contains(&path),
            "a parked session's quest gave up {}: {offered:?}",
            path.display()
        );
    }
    for path in forgotten.iter().chain(&ended) {
        assert!(
            offered.contains(&path),
            "a quest nobody is parked on, or was within a week, kept {}: {offered:?}",
            path.display()
        );
    }
}

// A marker holds from the boot it was written in and for a week, names
// its session and its quest, and is counted where it tells less than it
// should: torn, or naming a quest there's no README of, which is held all
// the same since holding more loses nothing. A link is no marker, and
// only a `.json` file is one.
#[test]
fn a_marker_holds_for_its_boot_and_a_week_and_is_counted_where_it_tells_less() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    let parked = dir(&home.join("parked"));
    let at = now();
    for id in ["QEST-20200101-HELDAA", "HELDBB", "QEST-20200101-BEFORE"] {
        going(&quests, id);
    }
    marker(&parked, "s-held", "QEST-20200101-HELDAA");
    marker(&parked, "s-bare", "HELDBB");
    written_ago(
        &marker(&parked, "s-week", "QEST-20200101-HELDAA"),
        6.9 * DAY,
    );
    written_ago(&marker(&parked, "s-old", "QEST-20200101-BEFORE"), 7.1 * DAY);
    file(
        &parked.join("s-unloaded.json"),
        r#"{"session":"s-unloaded","wake":"/run/wake"}"#,
    );
    let lost = marker(&parked, "s-lost", "QEST-20200101-NOREAD");
    let odd = marker(&parked, "s-odd", "../quests/HELDBB");
    let torn = parked.join("s-torn.json");
    file(&torn, r#"{"session":"s-torn","quest":"#);
    file(
        &parked.join("s-held.json.clearing"),
        r#"{"session":"s-aside","quest":"HELDBB"}"#,
    );
    let elsewhere = marker(&home, "s-linked", "QEST-20200101-BEFORE");
    std::os::unix::fs::symlink(&elsewhere, parked.join("s-linked.json")).unwrap();
    // Booted eight days ago, so the week is what ends the oldest.
    let found = parks(&parked, &quests, at - 8.0 * DAY, at);
    assert_eq!(
        found,
        Parks {
            sessions: set(&[
                "s-held",
                "s-bare",
                "s-week",
                "s-unloaded",
                "s-lost",
                "s-odd"
            ]),
            quests: set(&[
                "QEST-20200101-HELDAA",
                "HELDBB",
                "QEST-20200101-NOREAD",
                "../quests/HELDBB"
            ]),
            untold: vec![lost, odd, torn],
        },
        "the markers of this boot and week weren't read as they say"
    );
    let before = parks(&parked, &quests, at + 60.0, at + 120.0);
    assert_eq!(
        before,
        Parks::default(),
        "a marker from before the machine booted held something"
    );
}

// No folder of markers is a machine whose sessions never park; one that
// can't be read holds what a guard that read none held, and is counted.
#[test]
fn a_folder_of_markers_that_cannot_be_read_is_counted_and_one_not_there_is_not() {
    use std::os::unix::fs::PermissionsExt;
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    let at = now();
    assert_eq!(
        parks(&home.join("absent"), &quests, 0.0, at),
        Parks::default(),
        "a folder of markers not there told something"
    );
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    marker(&parked, "s-held", "QEST-20200101-HELDAA");
    fs::set_permissions(&parked, fs::Permissions::from_mode(0o000)).unwrap();
    let found = parks(&parked, &quests, 0.0, at);
    fs::set_permissions(&parked, fs::Permissions::from_mode(0o755)).unwrap();
    let untold = Parks {
        untold: vec![parked],
        ..Parks::default()
    };
    assert_eq!(
        found, untold,
        "an unreadable folder of markers wasn't counted"
    );
}

// A tree cut for a parked session is held as one a host's roster holds
// is, and the trees a quest lists stay while a session parked on it.
#[test]
fn a_parked_sessions_trees_and_its_quests_are_held() {
    let root = tempfile::tempdir().unwrap();
    let (records, quests, sessions) = (
        dir(&root.path().join("cut")),
        dir(&root.path().join("quests")),
        dir(&root.path().join("sessions")),
    );
    for (key, session) in [("resting", "s-parked"), ("ended", "s-gone")] {
        let body = format!(
            r#"{{"path":"/t/{key}","owners":[{{"pid":200,"startedAt":1000000}}],"sessions":["{session}"]}}"#
        );
        file(&records.join(format!("{key}.json")), &body);
    }
    for (id, tree) in [
        ("QEST-20261115-AAA111", "listed"),
        ("QEST-20261115-BBB222", "idle"),
    ] {
        file(
            &quests.join(format!("{id}/README.md")),
            &format!("---\nstatus: active\ntrees:\n  - path: /t/{tree}\n---\n"),
        );
        file(
            &sessions.join(format!("{id}.json")),
            &format!(
                r#"{{"quest":"{id}","process":{{"pid":200,"bootToken":"this","startTicks":5}}}}"#
            ),
        );
    }
    let resting = Parks {
        sessions: set(&["s-parked"]),
        quests: set(&["QEST-20261115-AAA111"]),
        untold: Vec::new(),
    };
    let ended = |_: u32, _: f64| false;
    assert_eq!(
        unheld_trees(&records, &quests, (None, &resting), ended),
        [PathBuf::from("/t/ended")],
        "a parked session's tree read as nobody's"
    );
    assert_eq!(
        held_trees(&records, (None, &resting), ended),
        [PathBuf::from("/t/resting")],
        "a parked session's tree wasn't held"
    );
    assert_eq!(
        idle_trees(&quests, &sessions, (None, &resting), "this", |_, _| false),
        [PathBuf::from("/t/idle")],
        "the trees of a quest a session parked on read as idle"
    );
}

/// Dates `marker` a minute before this machine booted.
#[cfg(target_os = "linux")]
fn before_boot(marker: &Path) {
    let boot = disk_guard::sys::boot(Path::new("/proc/stat")).unwrap();
    touch(marker, crate::whole_seconds(boot.wall) - 60);
}

// A survey's line in the journal counts the quests its markers held and
// the markers that told less, so a marker nobody could read shows; one
// from before this boot is neither.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_counts_in_the_journal_what_the_markers_held_and_which_told_less() {
    let home = Home::new();
    let (quests, parked) = (
        dir(&home.root.join("quests")),
        dir(&home.root.join("parked")),
    );
    dir(&home.root.join("workspaces"));
    going(&quests, "QEST-20200101-HELDAA");
    marker(&parked, "s-held", "QEST-20200101-HELDAA");
    for torn in ["s-torn", "s-cut"] {
        file(&parked.join(format!("{torn}.json")), r#"{"session":"#);
    }
    going(&quests, "QEST-20200101-BEFORE");
    before_boot(&marker(&parked, "s-before", "QEST-20200101-BEFORE"));
    let (config, _) = home.replaced_build("0%");
    let mut config = config;
    let source = format!(
        r#"{{ "kind": "workspaces", "path": "{0}/workspaces", "quests": "{0}/quests",
              "sessions": "{0}/sessions", "parked": "{0}/parked" }}"#,
        home.root.display()
    );
    config.sources.insert(
        "workspaces".to_owned(),
        serde_json::from_str(&source).unwrap(),
    );
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    let surveys: Vec<_> = home
        .journal()
        .into_iter()
        .filter(|line| line["event"] == "survey")
        .collect();
    assert_eq!(
        (&surveys[0]["parked"], &surveys[0]["parked_untold"]),
        (&serde_json::json!(1), &serde_json::json!(2)),
        "a survey's line didn't count what its markers held and which told less: {surveys:?}"
    );
}

/// As `owned_trees`, its sessions' records in `sessions` and the markers
/// of those parked in `parked`.
#[cfg(target_os = "linux")]
fn parking(home: &Home) -> Config {
    let mut config = owned_trees(home);
    let source = format!(
        r#"{{ "kind": "workspaces", "path": "{0}/workspaces", "quests": "{0}/quests",
              "trees": "{0}/cut", "sessions": "{0}/sessions", "parked": "{0}/parked" }}"#,
        home.root.display()
    );
    config.sources.insert(
        "workspaces".to_owned(),
        serde_json::from_str(&source).unwrap(),
    );
    config
}

/// The record of the tree `held_tree` builds, cut for session `session`
/// by a process that has ended.
#[cfg(target_os = "linux")]
fn cut_for(home: &Home, session: &str) {
    let record = format!(
        r#"{{"path":"{}","owners":[{{"pid":400,"startedAt":1000000}}],"sessions":["{session}"]}}"#,
        home.root.join("trees/app").display()
    );
    file(&home.root.join("cut/app.json"), &record);
}

// The minute's look at who holds each tree reads the markers too: a tree
// whose session parks keeps its build as its process ends, and gives it
// up within a minute of the marker going with nothing else holding it.
#[cfg(target_os = "linux")]
#[test]
fn a_tree_keeps_its_build_while_its_session_is_parked() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let mut guard = home.guard(parking(&home));
    guard.step(&tick(), &CALM).unwrap();
    cut_for(&home, "s-parked");
    let parked = marker(
        &home.root.join("parked"),
        "s-parked",
        "QEST-20200101-ABSENT",
    );
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(built.exists(), "a parked session's tree lost its build");
    fs::remove_file(parked).unwrap();
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a tree nobody holds kept its build once its session's marker went"
    );
}

// What would wake a parked session goes with the machine, so a marker
// from before this boot holds no tree.
#[cfg(target_os = "linux")]
#[test]
fn a_marker_from_before_this_boot_holds_no_tree() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let mut guard = home.guard(parking(&home));
    guard.step(&tick(), &CALM).unwrap();
    cut_for(&home, "s-parked");
    before_boot(&marker(
        &home.root.join("parked"),
        "s-parked",
        "QEST-20200101-ABSENT",
    ));
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a marker from before this boot held its session's tree"
    );
}

// A survey holds a parked session's tree as it holds one a process runs
// in: whatever its quest says, a tree held is never finished.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_takes_no_build_of_a_parked_sessions_tree_though_its_quest_is_over() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    cut_for(&home, "s-parked");
    marker(
        &home.root.join("parked"),
        "s-parked",
        "QEST-20200101-ABSENT",
    );
    let over = format!(
        "---\nstatus: concluded\ntrees:\n  - path: {}\n---\n",
        home.root.join("trees/app").display()
    );
    file(
        &home.root.join("quests/QEST-20200101-OVERAA/README.md"),
        &over,
    );
    let mut guard = home.guard(parking(&home));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        built.exists(),
        "a survey took the build of a tree a parked session holds"
    );
}

// A survey reads the markers for the quests' trees too: one a quest
// lists stays while a session is parked on it, with no record of who cut
// the tree, and goes once the marker has.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_keeps_the_trees_a_quest_lists_while_a_session_is_parked_on_it() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    fs::remove_file(home.root.join("cut/app.json")).unwrap();
    let id = "QEST-20200101-LISTED";
    let listing = format!(
        "---\nstatus: active\ntrees:\n  - path: {}\n---\n",
        home.root.join("trees/app").display()
    );
    file(&home.root.join(format!("quests/{id}/README.md")), &listing);
    file(
        &home.root.join("sessions/s-parked.json"),
        &format!(
            r#"{{"quest":"{id}","process":{{"pid":400,"bootToken":"test","startTicks":9000}}}}"#
        ),
    );
    let parked = marker(&home.root.join("parked"), "s-parked", id);
    {
        let mut guard = home.guard(parking(&home));
        guard.step(&tick(), &CALM).unwrap();
    }
    assert!(
        built.exists(),
        "a survey took the build of a tree whose quest a session is parked on"
    );
    fs::remove_file(parked).unwrap();
    let mut guard = home.guard(parking(&home));
    guard.step(&tick_at(7300.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a tree of a quest no session works on kept its build"
    );
}
