use disk_guard::clock::Awake;
use disk_guard::parks::Parks;
use disk_guard::plan::Class;
use disk_guard::workspaces::{
    Began, Quests, Workspace, candidate, find, finished_trees, idle_trees, unheld_trees,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const DAY: f64 = 86_400.0;

fn local(stamp: &str) -> f64 {
    let out = Command::new("date")
        .args(["-d", stamp, "+%s"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}

fn quest(quests: &Path, id: &str, frontmatter: &str) {
    fs::create_dir_all(quests.join(id)).unwrap();
    let readme = format!("---\nid: {id}\n{frontmatter}---\n\n# A Quest\n\nstatus: active\n");
    fs::write(quests.join(id).join("README.md"), readme).unwrap();
}

// The trees nobody holds, in order, with nothing parked, where no
// quest is known to have been made: a case's folder of quests that
// isn't there holds none.
fn unheld(
    records: &Path,
    quests: &Path,
    rosters: Option<&Path>,
    running: impl Fn(u32, f64) -> bool,
) -> Vec<PathBuf> {
    let rests = (rosters, &Parks::default());
    let mut over = unheld_trees(records, &Quests::read(quests, false), rests, running);
    over.sort();
    over
}

fn workspace(status: &str, finished: f64, born: f64) -> Workspace {
    Workspace {
        path: PathBuf::from("/home/u/ws/QEST-20260101-ABC123"),
        status: status.into(),
        finished,
        born,
    }
}

#[test]
fn each_workspace_is_read_with_what_its_quest_says() {
    let root = tempfile::tempdir().unwrap();
    let (spaces, quests) = (root.path().join("ws"), root.path().join("quests"));
    quest(
        &quests,
        "QEST-20261001-ABC123",
        "status: concluded\nupdated: 2026-10-03\n",
    );
    quest(&quests, "QEST-20261002-DEF456", "updated: 2026-10-03\n");
    for id in [
        "QEST-20261001-ABC123",
        "QEST-20261002-DEF456",
        "QEST-20261003-NOREAD",
        "notes",
    ] {
        fs::create_dir_all(spaces.join(id)).unwrap();
    }
    let found = find(&spaces, &quests);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].path, spaces.join("QEST-20261001-ABC123"));
    assert_eq!(found[0].status, "concluded");
    // The end of the day it was last updated, in local time.
    crate::assert_exactly(found[0].finished, local("2026-10-04"));
    assert!((found[0].born - now()).abs() < 60.0, "{}", found[0].born);
}

// A workspace is read by the reading the guard's trees are: a body
// says nothing of its quest, so a byte no text has far down one loses
// no workspace, and one in the frontmatter leaves its quest unread.
#[test]
fn a_workspace_is_read_by_a_readme_whose_body_isnt_text_and_by_no_such_frontmatter() {
    let root = tempfile::tempdir().unwrap();
    let (spaces, quests) = (root.path().join("ws"), root.path().join("quests"));
    let over = "---\nstatus: concluded\nupdated: 2026-10-03\n";
    for (id, rest) in [
        ("ABC123", &b"---\nsaid \xff\n"[..]),
        ("DEF456", &b"note: \xff\n---\n"[..]),
    ] {
        fs::create_dir_all(spaces.join(id)).unwrap();
        fs::create_dir_all(quests.join(id)).unwrap();
        let text = [over.as_bytes(), rest].concat();
        fs::write(quests.join(id).join("README.md"), text).unwrap();
    }
    let found: Vec<PathBuf> = find(&spaces, &quests)
        .into_iter()
        .map(|found| found.path)
        .collect();
    assert_eq!(
        found,
        [spaces.join("ABC123")],
        "read by the body alone, or with a frontmatter that isn't text"
    );
}

#[test]
fn a_quest_minted_bare_has_its_workspace_read_too() {
    let root = tempfile::tempdir().unwrap();
    let (spaces, quests) = (root.path().join("ws"), root.path().join("quests"));
    quest(&quests, "F0BKO3", "status: retired\nupdated: 2026-12-10\n");
    quest(&quests, "Q0BKO3", "status: retired\nupdated: 2026-12-10\n");
    quest(&quests, "g0bko3", "status: retired\nupdated: 2026-12-10\n");
    // Q0BKO3's workspace isn't a directory, and lowercase isn't an id,
    // though a README says it ended: g0bko3, which no other folder's name
    // folds to on a disk that ignores case.
    fs::create_dir_all(spaces.join("F0BKO3")).unwrap();
    fs::create_dir_all(spaces.join("g0bko3")).unwrap();
    fs::write(spaces.join("Q0BKO3"), "").unwrap();
    let found = find(&spaces, &quests);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].path, spaces.join("F0BKO3"));
    assert_eq!(found[0].status, "retired");
}

#[test]
fn a_concluded_quests_workspace_is_idle_from_its_last_write_not_its_day() {
    // A README dates only the day it was last updated, so keeping from
    // that day's end kept a quest concluded this morning until midnight.
    let made = candidate(
        &workspace("concluded", 10_000.0, 500.0),
        0.0,
        7,
        &Awake::default(),
        5_000.0,
    )
    .unwrap();
    assert_eq!(made.class, Class::Workspace);
    crate::assert_exactly(made.idle, 4_500.0);
    assert_eq!(made.size, 7);
}

#[test]
fn a_workspace_that_appeared_later_is_kept_from_then() {
    let made = candidate(
        &workspace("concluded", 1_000.0, 3_000.0),
        0.0,
        7,
        &Awake::default(),
        5_000.0,
    )
    .unwrap();
    crate::assert_exactly(made.idle, 2_000.0);
}

#[test]
fn a_write_since_restarts_the_keeping() {
    let made = candidate(
        &workspace("concluded", 1_000.0, 500.0),
        4_500.0,
        7,
        &Awake::default(),
        5_000.0,
    )
    .unwrap();
    crate::assert_exactly(made.idle, 500.0);
}

#[test]
fn a_quest_retired_before_its_workspace_appeared_has_nothing_to_keep() {
    let retired = workspace("retired", 10.0 * DAY, 9.0 * DAY);
    let made = candidate(&retired, 10.0 * DAY, 7, &Awake::default(), 10.0 * DAY).unwrap();
    crate::assert_exactly(made.idle, f64::INFINITY);
    // Retired after it appeared, it's kept like a concluded one.
    let later = workspace("retired", 10.0 * DAY, 11.0 * DAY);
    crate::assert_exactly(
        candidate(&later, 0.0, 7, &Awake::default(), 12.0 * DAY)
            .unwrap()
            .idle,
        DAY,
    );
}

#[test]
fn a_live_quests_workspace_is_no_candidate() {
    for status in ["active", "paused", "blocked", "anything else"] {
        assert_eq!(
            candidate(
                &workspace(status, 0.0, 0.0),
                0.0,
                7,
                &Awake::default(),
                9.0 * DAY
            ),
            None
        );
    }
}

#[test]
fn the_trees_a_finished_quest_lists_are_over_with_it() {
    // A tree's builds belong to the quest that cut it, so they go when it
    // ends, not a week of idle later.
    let root = tempfile::tempdir().unwrap();
    let quests = root.path().join("quests");
    let trees = |paths: &[&str]| {
        let mut listed = String::from("trees:\n");
        for path in paths {
            for part in [
                "  - path: ",
                path,
                "\n    providerId: git-worktree\n    repoRoot: ",
                path,
                "\n",
            ] {
                listed.push_str(part);
            }
        }
        listed
    };
    quest(
        &quests,
        "QEST-20261001-ABC123",
        &format!(
            "status: concluded\nupdated: 2026-10-03\n{}",
            trees(&["/t/one", "/t/two"])
        ),
    );
    quest(
        &quests,
        "QEST-20261002-DEF456",
        &format!(
            "status: active\nupdated: 2026-10-03\n{}",
            trees(&["/t/three"])
        ),
    );
    // A quest minted bare is judged by its own README too.
    quest(
        &quests,
        "GHI789",
        &format!(
            "status: retired\nupdated: 2026-10-03\n{}",
            trees(&["/t/four"])
        ),
    );
    let mut over = finished_trees(&Quests::read(&quests, true));
    over.sort();
    assert_eq!(
        over,
        ["/t/four", "/t/one", "/t/two"].map(PathBuf::from),
        "an active quest's trees are its own"
    );
}

#[test]
fn a_tree_whose_holders_have_all_ended_is_over_unless_a_live_quest_lists_it() {
    // A tree's builds belong to whoever holds it. Once every process the
    // broker's record names has ended, nobody does, unless a quest still
    // going lists the tree as its own and will come back to it.
    let root = tempfile::tempdir().unwrap();
    let (records, quests) = (root.path().join("cut"), root.path().join("quests"));
    fs::create_dir_all(&records).unwrap();
    let record = |key: &str, path: &str, owners: &str| {
        let body =
            format!(r#"{{"identity":{{"key":"{key}"}},"path":"{path}","owners":[{owners}]}}"#);
        fs::write(records.join(format!("{key}.json")), body).unwrap();
    };
    let owner = |pid: u32, started: u64| format!(r#"{{"pid":{pid},"startedAt":{started}}}"#);
    record("held", "/t/held", &owner(100, 1_000_000));
    record("ended", "/t/ended", &owner(200, 1_000_000));
    record("worn", "/t/worn", &owner(300, 1_000_000));
    record(
        "shared",
        "/t/shared",
        &[owner(200, 1_000_000), owner(100, 1_000_000)].join(","),
    );
    record("nobody", "/t/nobody", "");
    record("kept", "/t/kept", &owner(200, 1_000_000));
    fs::write(records.join("torn.json"), "{\"path\":").unwrap();
    // A live quest minted bare keeps its trees as a whole one does.
    quest(
        &quests,
        "DEF456",
        "status: active\nupdated: 2026-10-03\ntrees:\n  - path: /t/kept\n",
    );
    // 100 still runs as started; 300 is a pid the kernel gave another
    // process since, started a minute later; 200 is gone.
    let running = |pid: u32, started: f64| match pid {
        100 => (started - 1_000.4).abs() <= 2.0,
        300 => (started - 1_060.0).abs() <= 2.0,
        _ => false,
    };
    let over = unheld(&records, &quests, None, running);
    assert_eq!(
        over,
        ["/t/ended", "/t/nobody", "/t/worn"].map(PathBuf::from),
        "a tree is held while any owner runs as it started, or a live quest lists it"
    );
}

// A quest whose README says nothing may be going and may list any
// tree, so while one won't read nothing is cleared as nobody's or as
// an idle quest's. Read as far as it went, a going quest cut short as
// it was written would keep fewer trees than it lists; left out, it
// would keep none.
#[test]
fn while_a_quest_wont_read_no_tree_is_cleared_as_nobodys_or_an_idle_quests() {
    let root = tempfile::tempdir().unwrap();
    let (records, quests) = (root.path().join("cut"), root.path().join("quests"));
    let sessions = root.path().join("sessions");
    fs::create_dir_all(&records).unwrap();
    fs::create_dir_all(&sessions).unwrap();
    let body = r#"{"identity":{"key":"other"},"path":"/t/other","owners":[]}"#;
    fs::write(records.join("other.json"), body).unwrap();
    // A quest nobody works on, whose tree is idle while every quest
    // reads.
    quest(
        &quests,
        "JKL012",
        "status: active\ntrees:\n  - path: /t/idle\n",
    );
    // A file named as a quest doesn't stop the folder being read.
    fs::write(quests.join("ABC123"), "kept by a hand\n").unwrap();
    let cleared = || {
        let read = Quests::read(&quests, true);
        let rests = (None, &Parks::default());
        let unheld = unheld_trees(&records, &read, rests, |_, _| false);
        let idle = idle_trees(&read, &sessions, rests, "boot", |_, _| false);
        let unread: Vec<String> = read
            .unread()
            .iter()
            .map(|quest| quest.why.clone())
            .collect();
        (unheld, idle, unread)
    };
    let all = (
        vec![PathBuf::from("/t/other")],
        vec![PathBuf::from("/t/idle")],
        Vec::new(),
    );
    assert_eq!(cleared(), all, "with every quest read");
    let unread = quests.join("DEF456");
    fs::create_dir_all(&unread).unwrap();
    let readme = unread.join("README.md");
    for (text, why) in [
        (
            Some("---\nstatus: active\ntrees:\n  - path: /t/other\n"),
            " has a frontmatter that never closes",
        ),
        (
            Some("---\n---\nstatus: active\n"),
            " has a frontmatter of no lines",
        ),
        (Some("# A Quest\n"), " opens with no frontmatter"),
        (None, ": No such file or directory (os error 2)"),
    ] {
        match text {
            Some(text) => fs::write(&readme, text).unwrap(),
            None => fs::remove_file(&readme).unwrap(),
        }
        let named = vec![format!("{}{why}", disk_guard::quoted(&readme))];
        let none = (Vec::new(), Vec::new(), named);
        assert_eq!(cleared(), none, "while its README{why}");
    }
    fs::write(&readme, "---\nstatus: concluded\n---\n").unwrap();
    assert_eq!(cleared(), all, "once it reads again");
    // A body says nothing of its quest's trees: a byte no text has,
    // pasted far down one, stopped every source clearing until a hand
    // mended it. In the frontmatter it still does.
    fs::write(&readme, b"---\nstatus: concluded\n---\nsaid \xff\n").unwrap();
    assert_eq!(cleared(), all, "with a body that isn't text");
    fs::write(&readme, b"---\nstatus: \xff\n---\n").unwrap();
    let why = " has a frontmatter that isn't text";
    let named = vec![format!("{}{why}", disk_guard::quoted(&readme))];
    let none = (Vec::new(), Vec::new(), named);
    assert_eq!(cleared(), none, "with a frontmatter that isn't text");
}

// A quest over whose README is cut short isn't over yet: the lines
// still to come may list the trees it keeps, or say it was reopened.
// One that reads whole ends its trees beside it, as it always has.
#[test]
fn a_quest_whose_readme_is_cut_short_is_not_over() {
    let root = tempfile::tempdir().unwrap();
    let (quests, workspaces) = (root.path().join("quests"), root.path().join("workspaces"));
    let readme = |id: &str, closes: &str| {
        fs::create_dir_all(quests.join(id)).unwrap();
        fs::create_dir_all(workspaces.join(id)).unwrap();
        let text = format!(
            "---\nstatus: concluded\nupdated: 2026-10-03\ntrees:\n  - path: /t/{id}\n{closes}"
        );
        fs::write(quests.join(id).join("README.md"), text).unwrap();
    };
    readme("GHI789", "---\n");
    readme("MNO345", "");
    let read = Quests::read(&quests, true);
    assert_eq!(
        finished_trees(&read),
        [PathBuf::from("/t/GHI789")],
        "only the quest that read whole ends its tree"
    );
    let over: Vec<PathBuf> = find(&workspaces, &quests)
        .into_iter()
        .map(|found| found.path)
        .collect();
    assert_eq!(
        over,
        [workspaces.join("GHI789")],
        "and only its workspace is read as a quest's"
    );
}

#[test]
fn a_tree_is_held_while_a_hosts_roster_holds_its_session() {
    // On 17 November a pi host restarted at 11:06 and resumed the
    // conversations its roster held, but a tree's record still named the
    // host's old process as its owner. Read as nobody's, the tree's merged
    // branch made it spent, and the guard took its packages four times
    // that afternoon while the session ran its merge gate there.
    let root = tempfile::tempdir().unwrap();
    let (records, quests, rosters) = (
        root.path().join("cut"),
        root.path().join("quests"),
        root.path().join("rosters"),
    );
    fs::create_dir_all(&records).unwrap();
    fs::create_dir_all(&rosters).unwrap();
    let record = |key: &str, sessions: &str| {
        let body = format!(
            r#"{{"path":"/t/{key}","owners":[{{"pid":200,"startedAt":1000000}}],"sessions":[{sessions}]}}"#
        );
        fs::write(records.join(format!("{key}.json")), body).unwrap();
    };
    record("resumed", r#""s-hosted""#);
    record("ended", r#""s-gone""#);
    record("unsaid", "");
    fs::write(
        rosters.join("work-background.json"),
        r#"{"sessions":[{"sessionId":"s-hosted","quest":"QEST-20261115-AAA111"}]}"#,
    )
    .unwrap();
    let running = |_: u32, _: f64| false;
    let over = unheld(&records, &quests, Some(&rosters), running);
    assert_eq!(
        over,
        ["/t/ended", "/t/unsaid"].map(PathBuf::from),
        "a tree whose session a host's roster holds isn't over"
    );
    assert_eq!(
        disk_guard::workspaces::held_trees(&records, (Some(&rosters), &Parks::default()), running),
        Ok(vec![PathBuf::from("/t/resumed")]),
        "a tree whose session a host's roster holds is held"
    );
}

#[test]
fn a_snapshot_is_known_by_its_record_being_shareable() {
    // The broker pins a snapshot at a commit and lets readers share it; a
    // worktree is one session's own, on a branch it edits.
    let root = tempfile::tempdir().unwrap();
    let records = root.path().join("cut");
    fs::create_dir_all(&records).unwrap();
    let record = |key: &str, identity: &str| {
        let body =
            format!(r#"{{{identity}"path":"/t/{key}","owners":[{{"pid":1,"startedAt":1}}]}}"#);
        fs::write(records.join(format!("{key}.json")), body).unwrap();
    };
    record("snapshot", r#""identity":{"key":"s","shareable":true},"#);
    record("worktree", r#""identity":{"key":"w","shareable":false},"#);
    record("unsaid", r#""identity":{"key":"u"},"#);
    record("bare", "");
    record("odd", r#""identity":{"key":"o","shareable":"yes"},"#);
    record("strange", r#""identity":"s","#);
    fs::write(records.join("torn.json"), "{\"path\":").unwrap();
    assert_eq!(
        disk_guard::workspaces::pinned_trees(&records),
        [PathBuf::from("/t/snapshot")],
        "only a record that says it's shareable is a snapshot"
    );
    // What a record is said to be is read only for this, so an identity
    // of another shape never costs a tree its holders.
    let held = disk_guard::workspaces::held_trees(&records, (None, &Parks::default()), |_, _| true);
    let mut held = held.unwrap();
    held.sort();
    assert_eq!(
        held,
        ["bare", "odd", "snapshot", "strange", "unsaid", "worktree"]
            .map(|key| PathBuf::from(format!("/t/{key}"))),
        "a record whose identity reads otherwise is still held"
    );
}

#[test]
fn a_parked_quests_tree_is_over_once_its_holders_have_ended() {
    // A quest put on the bench or left for someday isn't being worked on,
    // so its trees' builds are a cache nobody is using: they go once its
    // sessions end, and come back with a build when it's picked up.
    let root = tempfile::tempdir().unwrap();
    let (records, quests) = (root.path().join("cut"), root.path().join("quests"));
    fs::create_dir_all(&records).unwrap();
    let record = |key: &str, owner: u32| {
        let body =
            format!(r#"{{"path":"/t/{key}","owners":[{{"pid":{owner},"startedAt":1000000}}]}}"#);
        fs::write(records.join(format!("{key}.json")), body).unwrap();
    };
    for (key, owner) in [
        ("bench", 200),
        ("someday", 200),
        ("held", 100),
        ("queued", 200),
    ] {
        record(key, owner);
    }
    let listing = |id: &str, priority: &str, tree: &str| {
        quest(
            &quests,
            id,
            &format!("status: active\npriority: {priority}\ntrees:\n  - path: /t/{tree}\n"),
        );
    };
    listing("QEST-20261002-AAA111", "bench", "bench");
    listing("QEST-20261002-BBB222", "someday", "someday");
    listing("QEST-20261002-CCC333", "bench", "held");
    listing("QEST-20261002-DDD444", "queued", "queued");
    let running = |pid: u32, started: f64| pid == 100 && (started - 1_000.0).abs() <= 2.0;
    let over = unheld(&records, &quests, None, running);
    assert_eq!(
        over,
        ["/t/bench", "/t/someday"].map(PathBuf::from),
        "a parked quest keeps a tree only while a holder runs; a queued one keeps it"
    );
}

#[test]
fn a_quests_trees_are_over_once_none_of_its_sessions_lives() {
    // A quest no session works on leaves its trees' builds a cache nobody
    // uses, so they go with its last session, unless a quest with a live
    // session lists the same tree.
    let root = tempfile::tempdir().unwrap();
    let (sessions, quests) = (root.path().join("sessions"), root.path().join("quests"));
    fs::create_dir_all(&sessions).unwrap();
    let session = |name: &str, quest: &str, process: &str| {
        let body = format!(r#"{{"quest":"{quest}","process":{{{process}}}}}"#);
        fs::write(sessions.join(format!("{name}.json")), body).unwrap();
    };
    let worked = r#""pid":100,"bootToken":"this","startTicks":500"#;
    let ended = r#""pid":200,"bootToken":"this","startTicks":500"#;
    let reused = r#""pid":100,"bootToken":"this","startTicks":900"#;
    let before = r#""pid":100,"bootToken":"last","startTicks":500"#;
    let untimed = r#""pid":300,"bootToken":"this""#;
    // A and B are minted bare, as quests now are: one kept, one over.
    session("a", "AAA111", worked);
    session("b", "BBB222", ended);
    session("c", "QEST-20261002-CCC333", reused);
    session("d", "QEST-20261002-DDD444", before);
    session("e", "QEST-20261002-EEE555", untimed);
    fs::write(sessions.join("torn.json"), "{\"quest\":").unwrap();
    let listing = |id: &str, status: &str, trees: &[&str]| {
        let listed = trees.iter().fold(String::new(), |listed, tree| {
            listed + "  - path: /t/" + tree + "\n"
        });
        quest(&quests, id, &format!("status: {status}\ntrees:\n{listed}"));
    };
    listing("AAA111", "active", &["worked", "shared"]);
    listing("BBB222", "active", &["ended", "shared"]);
    listing("QEST-20261002-CCC333", "active", &["reused"]);
    listing("QEST-20261002-DDD444", "active", &["before"]);
    listing("QEST-20261002-EEE555", "active", &["untimed"]);
    listing("QEST-20261002-FFF666", "active", &["unworked"]);
    // 100 runs as the process that started at tick 500; 200 is gone.
    let alive = |pid: u32, began: Began| pid == 100 && began == Began::Ticks(500);
    let over = idle_trees(
        &Quests::read(&quests, true),
        &sessions,
        (None, &Parks::default()),
        "this",
        alive,
    );
    assert_eq!(
        over,
        ["/t/before", "/t/ended", "/t/reused", "/t/unworked"].map(PathBuf::from),
        "a quest keeps its trees while a session of this boot runs as it started"
    );
}

#[test]
fn a_quest_a_hosts_roster_holds_is_worked_on_while_its_host_is_down() {
    // A hosted conversation's record names the host's process, which a crash
    // or a restart ends for a moment; the host resumes what its roster holds,
    // so the roster says the quest is still worked on.
    let root = tempfile::tempdir().unwrap();
    let (sessions, rosters, quests) = (
        root.path().join("sessions"),
        root.path().join("rosters"),
        root.path().join("quests"),
    );
    fs::create_dir_all(&sessions).unwrap();
    fs::create_dir_all(&rosters).unwrap();
    let ended = r#""pid":200,"bootToken":"this","startTicks":500"#;
    for (name, quest) in [("a", "QEST-20261002-AAA111"), ("b", "QEST-20261002-BBB222")] {
        let body = format!(r#"{{"quest":"{quest}","process":{{{ended}}}}}"#);
        fs::write(sessions.join(format!("{name}.json")), body).unwrap();
    }
    fs::write(
        rosters.join("work-background.json"),
        r#"{"v":1,"key":"work-background","sessions":[{"sessionId":"s","file":"f",
            "cwd":"/c","attended":false,"quest":"QEST-20261002-AAA111","since":1},
            {"sessionId":"t","file":"g","cwd":"/c","attended":true,"since":2}]}"#,
    )
    .unwrap();
    fs::write(
        rosters.join("work-background.json.lock"),
        "QEST-20261002-BBB222",
    )
    .unwrap();
    fs::write(rosters.join("torn.json"), "{\"sessions\":").unwrap();
    quest(
        &quests,
        "QEST-20261002-AAA111",
        "status: active\ntrees:\n  - path: /t/hosted\n",
    );
    quest(
        &quests,
        "QEST-20261002-BBB222",
        "status: active\ntrees:\n  - path: /t/ended\n",
    );
    let over = idle_trees(
        &Quests::read(&quests, true),
        &sessions,
        (Some(&rosters), &Parks::default()),
        "this",
        |_, _| false,
    );
    assert_eq!(
        over,
        [PathBuf::from("/t/ended")],
        "a quest a roster holds keeps its trees, while one only an ended session named doesn't"
    );
}

#[test]
fn with_no_session_records_no_quest_is_idle() {
    let root = tempfile::tempdir().unwrap();
    let quests = root.path().join("quests");
    quest(
        &quests,
        "QEST-20261002-AAA111",
        "status: active\ntrees:\n  - path: /t/a\n",
    );
    let over = idle_trees(
        &Quests::read(&quests, true),
        &root.path().join("absent"),
        (None, &Parks::default()),
        "this",
        |_, _| false,
    );
    assert!(over.is_empty(), "{over:?}");
}

/// A repository outside the workspace with a worktree linked into it, a
/// clone of its own inside, and a repository whose worktree is also inside.
pub(crate) fn linked_fixture(root: &Path) -> (PathBuf, PathBuf) {
    use crate::finished::git;
    let repo = root.join("repo");
    let workspace = root.join("QEST-20261012-ABC123");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(workspace.join("deep")).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "first"]);
    let tree = workspace.join("deep/tree");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feature",
            tree.to_str().unwrap(),
        ],
    );
    let inner = workspace.join("inner");
    fs::create_dir_all(&inner).unwrap();
    git(&inner, &["init", "-q", "-b", "main"]);
    git(&inner, &["commit", "-q", "--allow-empty", "-m", "first"]);
    let inner_tree = workspace.join("inner-tree");
    git(
        &inner,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "x",
            inner_tree.to_str().unwrap(),
        ],
    );
    (repo, workspace)
}

#[test]
fn the_repositories_a_workspace_links_worktrees_from_are_found() {
    let root = tempfile::tempdir().unwrap();
    let (repo, workspace) = linked_fixture(root.path());
    let common = repo.join(".git").canonicalize().unwrap();
    assert_eq!(disk_guard::workspaces::linked(&workspace), [common]);
}

#[test]
fn once_a_workspace_goes_its_worktrees_are_pruned_from_their_repository() {
    use crate::finished::git;
    let root = tempfile::tempdir().unwrap();
    let (repo, workspace) = linked_fixture(root.path());
    let linked = disk_guard::workspaces::linked(&workspace);
    fs::remove_dir_all(&workspace).unwrap();
    for common in &linked {
        disk_guard::workspaces::prune(common).unwrap();
    }
    assert_eq!(
        git(&repo, &["worktree", "list", "--porcelain"])
            .matches("worktree ")
            .count(),
        1
    );
    git(&repo, &["checkout", "-q", "feature"]);
}

// A pass reads who uses what through a `/proc`, a stand-in here as in
// every test of one, so this runs on Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn a_workspace_goes_and_its_worktrees_are_pruned() {
    use crate::finished::git;
    use crate::host::{empty_scan, offer};
    use disk_guard::host::Reclaim;
    use disk_guard::pass::{Outcome, Reclaimer};
    use disk_guard::shared::Ledgers;
    use disk_guard::survey::Action;
    let proc = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(root.path()).unwrap();
    let (repo, workspace) = linked_fixture(&root);
    let offers = [offer(
        &workspace,
        Class::Workspace,
        Action::Workspace {
            root: root.clone(),
            ledgers: Ledgers {
                folders: Vec::new(),
                quest: String::new(),
            },
        },
    )];
    let mut scan = empty_scan(proc.path());
    let mut reclaim = Reclaim::new(&offers, &mut scan);
    assert_eq!(reclaim.reclaim(&offers[0].candidate), Outcome::Reclaimed);
    assert!(!workspace.exists(), "the workspace stayed");
    let listed = git(&repo, &["worktree", "list", "--porcelain"]);
    assert_eq!(listed.matches("worktree ").count(), 1, "{listed}");
    assert_eq!(reclaim.notes(), [] as [String; 0]);
}
