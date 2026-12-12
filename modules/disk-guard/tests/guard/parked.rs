//! What a parked session still holds, by the marker it left: its quest's
//! scratch, its quest's trees and its own. On 10 December a guard took
//! 2,511 entries a quest had left beside its `tmp/` while its session was
//! parked, since a parked session runs no process and no host's roster
//! need hold it.

#[cfg(target_os = "linux")]
use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at, touch};
use crate::discover::{dir, file};
use crate::survey::{DAY, config, now, offers, real, written_ago};
use disk_guard::clock::{Awake, Tick};
#[cfg(target_os = "linux")]
use disk_guard::config::Config;
use disk_guard::parks::{Parks, read};
use disk_guard::workspaces::{Quests, held_trees, idle_trees, unheld_trees};
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// The marker session `name` leaves in `parked` as it parks with `quest`
/// loaded, as the harness writes one.
pub(crate) fn marker(parked: &Path, name: &str, quest: &str) -> PathBuf {
    let path = parked.join(format!("{name}.json"));
    let said = format!(
        r#"{{"session":"{name}","sessionFile":"/log","cwd":"/","addresses":[],"quest":"{quest}",
            "parkedAt":"2026-12-10T14:00:00.000Z","afterMs":1800000,"pid":7,"wake":"/run/wake"}}"#
    );
    file(&path, &said);
    path
}

/// A quest still going, by its README in `quests`.
pub(crate) fn going(quests: &Path, id: &str) {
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

pub(crate) fn set(names: &[&str]) -> HashSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

// A quest whose session is parked keeps what a quest a live session works
// on keeps: all it left beside tmp/, and in tmp/ what it wrote within two
// days. One parked over a week ago, or whose session ended with no marker,
// gives both up, as a quest nobody works on does. So it is with no folder
// of sessions' records, and with none named: the markers alone then say
// who is at work, and take nothing from a quest they don't name. A marker
// that says nothing of its quest holds it by its session's record, which
// is the one named for the session, whatever it says of its session. A
// quest a host's roster holds is held with or without the records.
#[test]
fn a_quest_whose_session_is_parked_keeps_what_it_left() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    let workspaces = dir(&home.join("workspaces"));
    let sessions = dir(&home.join("sessions"));
    let parked = dir(&home.join("parked"));
    let says = |id: &str, session: &str, named: &str| {
        going(&quests, id);
        // Its record names a process that has ended, as a park leaves it.
        let record =
            format!(r#"{{{named}"quest":"{id}","process":{{"pid":42,"startTicks":500}}}}"#);
        file(&sessions.join(format!("{session}.json")), &record);
        left_lately(&dir(&workspaces.join(id)))
    };
    let left = |id: &str, session: &str| says(id, session, &format!(r#""sessionId":"{session}","#));
    let resting = left("QEST-20200101-PARKED", "s-parked");
    marker(&parked, "s-parked", "QEST-20200101-PARKED");
    let forgotten = left("QEST-20200101-FORGOT", "s-forgot");
    let old = marker(&parked, "s-forgot", "QEST-20200101-FORGOT");
    written_ago(&old, 7.5 * DAY);
    let ended = left("QEST-20200101-ENDEDA", "s-ended");
    let mut recorded = left("QEST-20200101-RECORD", "s-torn").to_vec();
    recorded.extend(says("QEST-20200101-BYNAME", "s-named", ""));
    recorded.extend(says("QEST-20200101-ODDIDS", "s-seven", r#""sessionId":7,"#));
    for torn in ["s-torn", "s-named", "s-seven"] {
        file(
            &parked.join(format!("{torn}.json")),
            r#"{"session":"s-torn","quest":"#,
        );
    }
    let hosted = says("QEST-20200101-HOSTED", "s-hosted", "");
    let rosters = dir(&home.join("rosters"));
    file(
        &rosters.join("background.json"),
        r#"{"sessions":[{"sessionId":"s-hosted","quest":"QEST-20200101-HOSTED"}]}"#,
    );
    let source = |records: &str| {
        config(&format!(
            r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
                {records} "rosters": "{}", "parked": "{}" }}"#,
            workspaces.display(),
            quests.display(),
            rosters.display(),
            parked.display()
        ))
    };
    let there = format!(r#""sessions": "{}","#, sessions.display());
    let absent = format!(r#""sessions": "{}","#, home.join("absent").display());
    for (records, by_record) in [
        (there.as_str(), true),
        (absent.as_str(), false),
        ("", false),
    ] {
        let found = offers(&source(records), &[], &|_| false);
        let offered: Vec<_> = found.iter().map(|offer| &offer.candidate.path).collect();
        for path in resting.iter().chain(&hosted) {
            assert!(
                !offered.contains(&path),
                "a parked or hosted session's quest gave up {} with {records:?}: {offered:?}",
                path.display()
            );
        }
        for path in forgotten.iter().chain(&ended) {
            assert!(
                offered.contains(&path),
                "a quest nobody is parked on kept {} with {records:?}: {offered:?}",
                path.display()
            );
        }
        for path in &recorded {
            assert_eq!(
                !offered.contains(&path),
                by_record,
                "a quest whose parked session's record names it, read or not ({by_record}), \
                 kept or gave up {} wrongly with {records:?}: {offered:?}",
                path.display()
            );
        }
    }
}

// A marker holds from the boot it was written in and for a week awake.
// Its session is the one its file is named for, whatever it holds, a
// whole one saying another included, and its quest the one it names by
// an id, or none where it says none. It's counted where it tells less
// than it should: torn, too large to read, dated over an hour ahead, or
// naming a quest there's no README of, which is held all the same, since
// one may be there by the time its scratch is walked. A link is no
// marker, and only a `.json` file is one.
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
    going(&quests, "QEST-20200101-LARGEA");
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
    file(&parked.join("s-empty.json"), "{}");
    file(
        &parked.join("s-nulled.json"),
        r#"{"session":"s-nulled","quest":null}"#,
    );
    // Whole, and saying another session than the one it is named for.
    file(
        &parked.join("s-file.json"),
        r#"{"session":"s-said","quest":"QEST-20200101-HELDAA"}"#,
    );
    file(
        &parked.join("s-other.json"),
        r#"{"quest":"QEST-20200101-BEFORE","session":7}"#,
    );
    let lost = marker(&parked, "s-lost", "QEST-20200101-NOREAD");
    let odd = marker(&parked, "s-odd", "../quests/HELDBB");
    let torn = parked.join("s-torn.json");
    file(&torn, r#"{"session":"s-torn","quest":"#);
    let listed = parked.join("s-listed.json");
    file(&listed, r#"{"session":"s-listed","quest":["HELDBB"]}"#);
    let ahead = marker(&parked, "s-ahead", "QEST-20200101-HELDAA");
    written_ago(&ahead, -2.0 * 3600.0);
    written_ago(&marker(&parked, "s-soon", "QEST-20200101-HELDAA"), -1800.0);
    let large = parked.join("s-large.json");
    let padding = " ".repeat(64 * 1024);
    file(
        &large,
        &format!(r#"{{"session":"s-large",{padding}"quest":"QEST-20200101-LARGEA"}}"#),
    );
    file(
        &parked.join("s-held.json.clearing"),
        r#"{"session":"s-aside","quest":"HELDBB"}"#,
    );
    let elsewhere = marker(&home, "s-linked", "QEST-20200101-BEFORE");
    std::os::unix::fs::symlink(&elsewhere, parked.join("s-linked.json")).unwrap();
    // Booted eight days ago, so the week is what ends the oldest.
    let found = read(&parked, &quests, (at - 8.0 * DAY, at), &Awake::default());
    let held = [
        "s-held",
        "s-bare",
        "s-week",
        "s-unloaded",
        "s-empty",
        "s-nulled",
        "s-file",
        "s-other",
        "s-lost",
        "s-odd",
        "s-torn",
        "s-listed",
        "s-ahead",
        "s-soon",
        "s-large",
    ];
    let quests_held = [
        "QEST-20200101-HELDAA",
        "HELDBB",
        "QEST-20200101-BEFORE",
        "QEST-20200101-NOREAD",
    ];
    assert_eq!(
        found,
        Parks {
            sessions: set(&held),
            quests: set(&quests_held),
            untold: vec![ahead, large, listed, lost, odd, torn],
        },
        "the markers of this boot and week weren't read as they say"
    );
    let before = read(&parked, &quests, (at + 3.0 * 3600.0, at), &Awake::default());
    assert_eq!(
        before,
        Parks::default(),
        "a marker from before the machine booted held something"
    );
}

// A marker is read to 64 KiB and no further, as a JSON object and as
// nothing else, and names its session only in words: one a byte larger,
// one holding a list, nothing or a number, and one whose name is no
// words each tell less, and each named in words still holds its session.
#[test]
fn a_marker_is_read_only_as_a_small_object_named_in_words() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    for id in ["QEST-20200101-LARGEA", "QEST-20200101-LARGEB"] {
        going(&quests, id);
    }
    let sized = |name: &str, quest: &str, bytes: usize| {
        let said = format!(r#"{{"quest":"{quest}"}}"#);
        let path = parked.join(format!("{name}.json"));
        file(&path, &format!("{said}{}", " ".repeat(bytes - said.len())));
        path
    };
    sized("s-most", "QEST-20200101-LARGEA", 64 * 1024);
    let over = sized("s-over", "QEST-20200101-LARGEB", 64 * 1024 + 1);
    let shapes = [("s-list", "[]"), ("s-null", "null"), ("s-seven", "7")];
    let [list, null, seven] = shapes.map(|(name, said)| {
        let path = parked.join(format!("{name}.json"));
        file(&path, said);
        path
    });
    // A name in no words, where the disk takes one: a Mac's doesn't.
    let wordless = parked.join(OsStr::from_bytes(b"s-\xff.json"));
    let wordless = fs::write(&wordless, "{}").is_ok().then_some(wordless);
    let mut untold = vec![list, null, over, seven];
    untold.extend(wordless);
    assert_eq!(
        read(&parked, &quests, (0.0, now()), &Awake::default()),
        Parks {
            sessions: set(&["s-most", "s-over", "s-list", "s-null", "s-seven"]),
            quests: set(&["QEST-20200101-LARGEA"]),
            untold,
        },
        "markers of the largest size read, a byte more, no object and no name in words \
         weren't read as they say"
    );
}

// The week is counted awake, as every window of the guard's is: a marker
// nine days old on a machine asleep for eight of them still holds, and
// one the machine was awake a week past doesn't.
#[test]
fn a_marker_ages_only_while_the_machine_is_awake() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    let at = now();
    going(&quests, "QEST-20200101-HELDAA");
    written_ago(
        &marker(&parked, "s-slept", "QEST-20200101-HELDAA"),
        9.0 * DAY,
    );
    let moment = |wall: f64, monotonic: f64, suspended: f64| Tick {
        wall,
        monotonic,
        suspended,
        boot: "b".into(),
    };
    // Awake half a day, asleep eight, awake half a day.
    let mut slept = Awake::default();
    slept.observe(&moment(at - 9.0 * DAY, 0.0, 0.0));
    slept.observe(&moment(at - 8.5 * DAY, 0.5 * DAY, 0.0));
    slept.observe(&moment(at, DAY, 8.0 * DAY));
    let clock = (at - 10.0 * DAY, at);
    assert_eq!(
        read(&parked, &quests, clock, &slept).sessions,
        set(&["s-slept"]),
        "a marker lost its hold to a week the machine slept through"
    );
    let mut woke = Awake::default();
    woke.observe(&moment(at - 9.0 * DAY, 0.0, 0.0));
    woke.observe(&moment(at, 9.0 * DAY, 0.0));
    assert_eq!(
        read(&parked, &quests, clock, &woke),
        Parks::default(),
        "a marker held past a week the machine was awake"
    );
}

// No folder of markers is a machine whose sessions never park; one that
// can't be read holds what a guard that read none held, and is counted.
// One that lists its markers and lets none be looked at holds each by
// its name, since nothing says which are of this boot and week, and
// counts each.
#[test]
fn a_folder_of_markers_that_cannot_be_read_is_counted_and_one_not_there_is_not() {
    use std::os::unix::fs::PermissionsExt;
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    let at = now();
    assert_eq!(
        read(&home.join("absent"), &quests, (0.0, at), &Awake::default()),
        Parks::default(),
        "a folder of markers not there told something"
    );
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    marker(&parked, "s-held", "QEST-20200101-HELDAA");
    fs::set_permissions(&parked, fs::Permissions::from_mode(0o000)).unwrap();
    let found = read(&parked, &quests, (0.0, at), &Awake::default());
    fs::set_permissions(&parked, fs::Permissions::from_mode(0o755)).unwrap();
    let untold = Parks {
        untold: vec![parked.clone()],
        ..Parks::default()
    };
    assert_eq!(
        found, untold,
        "an unreadable folder of markers wasn't counted"
    );
    fs::set_permissions(&parked, fs::Permissions::from_mode(0o444)).unwrap();
    let found = read(&parked, &quests, (0.0, at), &Awake::default());
    fs::set_permissions(&parked, fs::Permissions::from_mode(0o755)).unwrap();
    let named = Parks {
        sessions: set(&["s-held"]),
        untold: vec![parked.join("s-held.json")],
        ..Parks::default()
    };
    assert_eq!(
        found, named,
        "a marker listed that couldn't be looked at didn't hold its session and be counted"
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
            r#"{{"path":"/t/{key}","owners":[{{"pid":200,"startedAt":1000000}}],
                "sessions":["{session}"]}}"#
        );
        file(&records.join(format!("{key}.json")), &body);
    }
    // The last is named by no marker, only by the record of a session
    // that is parked; so is the one after, by a record that says nothing
    // of its session and is named for it.
    for (id, tree, session) in [
        ("QEST-20261115-AAA111", "listed", "s-parked"),
        ("QEST-20261115-BBB222", "idle", "s-gone"),
        ("QEST-20261115-CCC333", "recorded", "s-parked"),
    ] {
        file(
            &quests.join(format!("{id}/README.md")),
            &format!("---\nstatus: active\ntrees:\n  - path: /t/{tree}\n---\n"),
        );
        file(
            &sessions.join(format!("{id}.json")),
            &format!(
                r#"{{"sessionId":"{session}","quest":"{id}",
                    "process":{{"pid":200,"bootToken":"this","startTicks":5}}}}"#
            ),
        );
    }
    file(
        &quests.join("QEST-20261115-DDD444/README.md"),
        "---\nstatus: active\ntrees:\n  - path: /t/named\n---\n",
    );
    file(
        &sessions.join("s-named.json"),
        r#"{"quest":"QEST-20261115-DDD444",
            "process":{"pid":200,"bootToken":"this","startTicks":5}}"#,
    );
    let resting = Parks {
        sessions: set(&["s-parked", "s-named"]),
        quests: set(&["QEST-20261115-AAA111"]),
        untold: Vec::new(),
    };
    let ended = |_: u32, _: f64| false;
    assert_eq!(
        unheld_trees(
            &records,
            &Quests::read(&quests, true),
            (None, &resting),
            ended
        ),
        [PathBuf::from("/t/ended")],
        "a parked session's tree read as nobody's"
    );
    assert_eq!(
        held_trees(&records, (None, &resting), ended),
        [PathBuf::from("/t/resting")],
        "a parked session's tree wasn't held"
    );
    assert_eq!(
        idle_trees(
            &Quests::read(&quests, true),
            &sessions,
            (None, &resting),
            "this",
            |_, _| false
        ),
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

/// `config` with a workspaces source reading the markers in `parked`,
/// and what `more` names beside them, `{0}` the home's root.
#[cfg(target_os = "linux")]
pub(crate) fn marked(home: &Home, mut config: Config, more: &str) -> Config {
    let source = format!(
        r#"{{ "kind": "workspaces", "path": "{0}/workspaces", "quests": "{0}/quests",
              {more} "parked": "{0}/parked" }}"#,
        home.root.display()
    )
    .replace("{0}", &home.root.display().to_string());
    config.sources.insert(
        "workspaces".to_owned(),
        serde_json::from_str(&source).unwrap(),
    );
    config
}

/// The lines a guard of `config` journals of the survey its first step
/// makes.
#[cfg(target_os = "linux")]
fn surveys(home: &Home, config: Config) -> Vec<serde_json::Value> {
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    home.journal()
        .into_iter()
        .filter(|line| line["event"] == "survey")
        .collect()
}

// A survey's line in the journal counts the quests its markers held and
// the markers that told less, and names the first three of those, so a
// marker nobody could read shows; one from before this boot is neither.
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
    for torn in ["s-torn", "s-cut", "s-rent", "s-split"] {
        file(&parked.join(format!("{torn}.json")), r#"{"session":"#);
    }
    going(&quests, "QEST-20200101-BEFORE");
    before_boot(&marker(&parked, "s-before", "QEST-20200101-BEFORE"));
    let (config, _) = home.replaced_build("0%");
    let surveys = surveys(
        &home,
        marked(&home, config, r#""sessions": "{0}/sessions","#),
    );
    assert_eq!(
        (&surveys[0]["parked"], &surveys[0]["parked_untold"]),
        (&serde_json::json!(1), &serde_json::json!(4)),
        "a survey's line didn't count what its markers held and which told less: {surveys:?}"
    );
    let named: Vec<_> = ["s-cut", "s-rent", "s-split"]
        .iter()
        .map(|torn| format!("{}/{torn}.json", parked.display()))
        .collect();
    assert_eq!(
        surveys[0]["parked_untold_first"],
        serde_json::json!(named),
        "a survey's line didn't name the first three markers that told less: {surveys:?}"
    );
}

// A marker that told less is said whatever the survey walked: with no
// build root to walk and nothing read, a survey's line is still written
// for it, and none is for markers that told all they should.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_that_walked_nothing_still_says_a_marker_told_less() {
    for (torn, said) in [(true, 1), (false, 0)] {
        let home = Home::new();
        let parked = dir(&home.root.join("parked"));
        dir(&home.root.join("workspaces"));
        going(&dir(&home.root.join("quests")), "QEST-20200101-HELDAA");
        marker(&parked, "s-held", "QEST-20200101-HELDAA");
        if torn {
            file(&parked.join("s-torn.json"), r#"{"session":"#);
        }
        let (mut config, _) = home.replaced_build("0%");
        config.sources.clear();
        let surveys = surveys(&home, marked(&home, config, ""));
        assert_eq!(
            surveys.len(),
            said,
            "a survey that walked nothing said a line wrongly, a marker torn ({torn}): {surveys:?}"
        );
        if torn {
            assert_eq!(
                (&surveys[0]["parked"], &surveys[0]["parked_untold"]),
                (&serde_json::json!(1), &serde_json::json!(1)),
                "the line didn't count what the markers held and which told less: {surveys:?}"
            );
        }
    }
}

/// As `owned_trees`, its sessions' records in `sessions` and the markers
/// of those parked in `parked`.
#[cfg(target_os = "linux")]
pub(crate) fn parking(home: &Home) -> Config {
    let more = r#""trees": "{0}/cut", "sessions": "{0}/sessions","#;
    marked(home, owned_trees(home), more)
}

/// The record of the tree `held_tree` builds, cut for session `session`
/// by a process that has ended.
#[cfg(target_os = "linux")]
pub(crate) fn cut_for(home: &Home, session: &str) {
    let record = format!(
        r#"{{"path":"{}","owners":[{{"pid":400,"startedAt":1000000}}],"sessions":["{session}"]}}"#,
        home.root.join("trees/app").display()
    );
    file(&home.root.join("cut/app.json"), &record);
}

// The minute's look at who holds each tree reads the markers too: a tree
// whose session parks keeps its build as its process ends, still keeps
// it a minute after the marker went, as a session woken needs, and gives
// it up five minutes after the look that first found the marker gone,
// with nothing else holding it.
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
        built.exists(),
        "a tree lost its build within a minute of its session's marker going"
    );
    guard.step(&tick_at(4030.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a tree nobody holds kept its build five minutes after its session's marker went"
    );
}

/// A tick `days` after the guard's first, the machine asleep for
/// `asleep` of them.
#[cfg(target_os = "linux")]
fn days_on(first: &Tick, days: f64, asleep: f64) -> Tick {
    Tick {
        wall: first.wall + days * DAY,
        monotonic: first.monotonic + (days - asleep) * DAY,
        suspended: asleep * DAY,
        ..first.clone()
    }
}

// The guard itself counts a marker's week, by its own clock and awake:
// eight days on, a tree whose session parked as the guard started has
// lost its build where the machine was awake throughout, and keeps it
// where the machine slept seven of them, or where the marker was written
// again a day before. A marker whose week ended lingers as one gone
// does, so the build is looked for five minutes past the first look
// that found the week over. Its build was used an hour before each time, so
// only who holds the tree decides it: a build a week unused goes anyway.
#[cfg(target_os = "linux")]
#[test]
fn a_guard_holds_a_parked_sessions_tree_for_a_week_awake_and_no_longer() {
    for (asleep, rewritten, kept) in [(0.0, false, false), (7.0, false, true), (0.0, true, true)] {
        let home = Home::new();
        let built = held_tree(&home, 400);
        let mut guard = home.guard(parking(&home));
        let first = tick();
        cut_for(&home, "s-parked");
        let parked = marker(
            &home.root.join("parked"),
            "s-parked",
            "QEST-20200101-ABSENT",
        );
        fs::remove_dir_all(home.root.join("proc/400")).unwrap();
        guard.step(&first, &CALM).unwrap();
        assert!(built.exists(), "a parked session's tree lost its build");
        if rewritten {
            touch(&parked, crate::whole_seconds(first.wall + 7.0 * DAY));
        }
        let target = built.parent().and_then(Path::parent).unwrap();
        touch(
            target,
            crate::whole_seconds(first.wall + 8.0 * DAY - 3600.0),
        );
        let ended = days_on(&first, 8.0, asleep);
        guard.step(&ended, &CALM).unwrap();
        let past = Tick {
            wall: ended.wall + 301.0,
            monotonic: ended.monotonic + 301.0,
            ..ended
        };
        guard.step(&past, &CALM).unwrap();
        assert_eq!(
            built.exists(),
            kept,
            "eight days on, asleep {asleep} of them, its marker written again ({rewritten}), \
             a parked session's tree kept or lost its build wrongly"
        );
    }
}

// What would wake a parked session goes with the machine, so a marker
// from before this boot holds no tree, and one written a minute into it
// does. The guard's clock is an hour past the boot, so both are within
// their week however long the machine has been up, and only the boot
// tells them apart.
#[cfg(target_os = "linux")]
#[test]
fn a_marker_from_before_this_boot_holds_no_tree() {
    let boot = disk_guard::sys::boot(Path::new("/proc/stat")).unwrap();
    let hour_in = |monotonic: f64| Tick {
        wall: boot.wall + 3600.0 + (monotonic - 3600.0),
        ..tick_at(monotonic)
    };
    for (written, held) in [(60, true), (-60, false)] {
        let home = Home::new();
        let built = held_tree(&home, 400);
        let mut guard = home.guard(parking(&home));
        guard.step(&hour_in(3600.0), &CALM).unwrap();
        cut_for(&home, "s-parked");
        let parked = marker(
            &home.root.join("parked"),
            "s-parked",
            "QEST-20200101-ABSENT",
        );
        touch(&parked, crate::whole_seconds(boot.wall) + written);
        fs::remove_dir_all(home.root.join("proc/400")).unwrap();
        guard.step(&hour_in(3661.0), &CALM).unwrap();
        assert_eq!(
            built.exists(),
            held,
            "a marker written {written} seconds after this boot held its session's tree wrongly"
        );
    }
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
