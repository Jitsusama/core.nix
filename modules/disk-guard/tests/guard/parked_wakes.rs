//! What a parked session holds as it wakes: a session woken clears its
//! marker before its record says its new process runs, so what a marker
//! held stays held a little past the marker's going, in a survey as in
//! the minute's look; and a record holds its session's quest whatever
//! it says of its session.

#[cfg(target_os = "linux")]
use crate::daemon::{CALM, Home, tick};
use crate::discover::{dir, file};
use crate::parked::{going, left_lately, marker, set};
use crate::survey::{config, now, offers, real};
use disk_guard::activity::Process;
use disk_guard::clock::Awake;
#[cfg(target_os = "linux")]
use disk_guard::clock::Tick;
use disk_guard::parks::{Lingering, Parks, Token, read_each};
use std::fs;
use std::path::Path;

// The fault of the moment that keeps a marker from being opened
// fails the folder's listing as readily, and a listing that failed
// read no marker at all: a daemon out of open files for a minute let
// go every parked session five minutes on. A listing that fails
// missed nothing, so what the readings before held stays held while
// it does, for as long as it does, and the five minutes count from
// the first whole reading that finds a marker gone, before the
// listing failed or after.
#[test]
fn what_a_marker_held_stays_held_while_the_folders_listing_fails() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    let others = dir(&home.join("others"));
    going(&quests, "QEST-20200101-HELDAA");
    let config = two_sources(&home);
    let aside = home.join("parked-aside");
    // A file where the folder was can't be listed, and is no folder
    // gone; nor is a link to a folder that is.
    let unlist = || {
        fs::rename(&parked, &aside).unwrap();
        fs::write(&parked, "").unwrap();
    };
    let unlink = || {
        fs::rename(&parked, &aside).unwrap();
        std::os::unix::fs::symlink(home.join("gone"), &parked).unwrap();
    };
    let list = || {
        fs::remove_file(&parked).unwrap();
        fs::rename(&aside, &parked).unwrap();
    };
    let held = |lingering: &mut Lingering, at: f64| {
        let mut read = read_each(&config, (0.0, now()), &Token::Unasked, &Awake::default());
        lingering.hold(&mut read, at);
        let parks = &read["w"];
        let quest = parks.quests.contains("QEST-20200101-HELDAA");
        let other = read["o"].sessions.contains("s-other");
        (
            parks.sessions.contains("s-woken"),
            quest,
            parks.short.is_some(),
            other,
        )
    };
    // Gone under a listing that failed: missed by the first whole
    // reading after it. Another source's marker, gone as that one's
    // listing fails, is missed by its own reading, which is whole.
    let woken = marker(&parked, "s-woken", "QEST-20200101-HELDAA");
    let other = marker(&others, "s-other", "QEST-20200101-HELDAA");
    let mut lingering = Lingering::default();
    let whole = held(&mut lingering, 1000.0);
    unlist();
    fs::remove_file(&other).unwrap();
    let unlisted = [1100.0, 2000.0].map(|at| held(&mut lingering, at));
    list();
    fs::remove_file(&woken).unwrap();
    let after = [2100.0, 2400.0, 2401.0].map(|at| held(&mut lingering, at));
    // Gone before the listing failed: missed by the whole reading
    // before it.
    marker(&parked, "s-woken", "QEST-20200101-HELDAA");
    let mut lingering = Lingering::default();
    held(&mut lingering, 1000.0);
    fs::remove_file(&woken).unwrap();
    let missed = held(&mut lingering, 1100.0);
    unlink();
    let failing = [1200.0, 1500.0].map(|at| held(&mut lingering, at));
    list();
    let listed = held(&mut lingering, 1501.0);
    let (kept, short, gone) = (
        (true, true, false, false),
        (true, true, true, false),
        (false, false, false, false),
    );
    let beside = |(woken, quest, cut, _)| (woken, quest, cut, true);
    assert_eq!(
        (whole, unlisted, after, missed, failing, listed),
        (
            beside(kept),
            [beside(short), short],
            [kept, kept, gone],
            kept,
            [short; 2],
            gone
        ),
        "what a marker held wasn't held while its folder's listing failed, or failed \
         as a link to a folder gone, or the reading wasn't told as short; or its five \
         minutes didn't count from the first whole reading that found it gone, after \
         the listing failed or before; or one source's short listing held another's \
         session past its own five minutes"
    );
}

/// A config whose sources `w` and `o` each read markers of their own
/// under `home`, and whose source `bare` names none.
fn two_sources(home: &Path) -> disk_guard::config::Config {
    config(&format!(
        r#""w": {{ "kind": "workspaces", "path": "{0}/w", "quests": "{0}/quests",
                   "parked": "{0}/parked" }},
           "o": {{ "kind": "workspaces", "path": "{0}/o", "quests": "{0}/quests",
                   "parked": "{0}/others" }},
           "bare": {{ "kind": "workspaces", "path": "{0}/w", "quests": "{0}/quests" }}"#,
        home.display()
    ))
}

// What a marker held stays held five minutes past the first reading that
// finds the marker gone, in a daemon that reads them each minute: a
// session woken clears its marker before its record says its new process
// runs. The five minutes count from that first reading however long
// after the last that held it, since a survey may walk for longer than
// that, and a step reads the markers for its look and for each survey,
// so a second reading at the same second holds as the first did. One at
// an earlier second holds too. Past the five minutes the session and the
// quest are both let go, and a marker written again starts them anew.
#[test]
fn what_a_marker_held_lingers_five_minutes_past_the_reading_that_missed_it() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    going(&quests, "QEST-20200101-HELDAA");
    let config = two_sources(&home);
    let reading = || read_each(&config, (0.0, now()), &Token::Unasked, &Awake::default());
    let held = Parks {
        sessions: set(&["s-woken"]),
        quests: set(&["QEST-20200101-HELDAA"]),
        ..Parks::default()
    };
    let minutes = [
        (1060.0, true),
        (1300.0, true),
        (1360.0, true),
        (1361.0, false),
        (1400.0, false),
    ];
    let walked = [
        (5000.0, true),
        (5000.0, true),
        (5300.0, true),
        (5301.0, false),
    ];
    let set_back = [(400.0, true), (100.0, true), (700.0, true), (701.0, false)];
    for later in [&minutes[..], &walked[..], &set_back[..]] {
        let woken = marker(&parked, "s-woken", "QEST-20200101-HELDAA");
        let mut lingering = Lingering::default();
        let mut first = reading();
        lingering.hold(&mut first, 1000.0);
        assert_eq!(
            first.iter().collect::<Vec<_>>(),
            [
                (&"o".to_owned(), &Parks::default()),
                (&"w".to_owned(), &held)
            ],
            "the markers weren't read for the two sources that name them"
        );
        fs::remove_file(woken).unwrap();
        for (at, lingers) in later {
            let mut read = reading();
            lingering.hold(&mut read, *at);
            let wanted = if *lingers { &held } else { &Parks::default() };
            assert_eq!(
                &read["w"], wanted,
                "what a marker held at 1000 was held wrongly at {at}, read after {later:?}"
            );
            assert_eq!(
                read["o"],
                Parks::default(),
                "a source held at {at} what another's marker had"
            );
        }
    }
    // Written again and gone again, it lingers five minutes anew, from
    // the reading that missed it the second time.
    let mut lingering = Lingering::default();
    for (at, there, wanted) in [
        (1000.0, true, &held),
        (1100.0, false, &held),
        (1200.0, true, &held),
        (1450.0, false, &held),
        (1750.0, false, &held),
        (1751.0, false, &Parks::default()),
    ] {
        let path = parked.join("s-woken.json");
        if there {
            marker(&parked, "s-woken", "QEST-20200101-HELDAA");
        } else if path.exists() {
            fs::remove_file(path).unwrap();
        }
        let mut read = reading();
        lingering.hold(&mut read, at);
        assert_eq!(
            &read["w"], wanted,
            "a marker written again and gone again was held wrongly at {at}"
        );
    }
}

// What a marker held lingers in the source that read it and no other,
// each from the reading that first missed its own: two sources' markers
// that go four minutes apart are let go four minutes apart.
#[test]
fn what_a_marker_held_lingers_in_its_own_source_alone() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    let (parked, others) = (dir(&home.join("parked")), dir(&home.join("others")));
    for id in ["QEST-20200101-HELDAA", "QEST-20200101-OTHERA"] {
        going(&quests, id);
    }
    let config = two_sources(&home);
    let woken = marker(&parked, "s-woken", "QEST-20200101-HELDAA");
    let other = marker(&others, "s-other", "QEST-20200101-OTHERA");
    let held = |session: &str, quest: &str| Parks {
        sessions: set(&[session]),
        quests: set(&[quest]),
        ..Parks::default()
    };
    let (ours, theirs) = (
        held("s-woken", "QEST-20200101-HELDAA"),
        held("s-other", "QEST-20200101-OTHERA"),
    );
    let none = Parks::default();
    let mut lingering = Lingering::default();
    let mut gone = [Some(woken), Some(other)];
    for (at, goes, ours_held, theirs_held) in [
        (1000.0, None, true, true),
        (1060.0, Some(0), true, true),
        (1300.0, Some(1), true, true),
        (1360.0, None, true, true),
        (1361.0, None, false, true),
        (1600.0, None, false, true),
        (1601.0, None, false, false),
    ] {
        if let Some(marker) = goes.and_then(|index: usize| gone[index].take()) {
            fs::remove_file(marker).unwrap();
        }
        let mut read = read_each(&config, (0.0, now()), &Token::Unasked, &Awake::default());
        lingering.hold(&mut read, at);
        let wanted = [
            ("o".to_owned(), if theirs_held { &theirs } else { &none }),
            ("w".to_owned(), if ours_held { &ours } else { &none }),
        ];
        assert_eq!(
            read.iter()
                .map(|(name, parks)| (name.clone(), parks))
                .collect::<Vec<_>>(),
            wanted,
            "at {at} the two sources didn't each hold what its own marker held"
        );
    }
}

// A survey holds what a marker held as the minute's look does: a survey
// minutes after a marker went still counts its quest as worked on, and
// the next doesn't. The disk is filling throughout, so a step surveys:
// the first pass rests a minute from its real end, so the second step
// comes over three minutes on; the second finds nothing to take, so the
// third comes ten minutes past the six hours that rests. A torn marker
// has each survey say a line.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_holds_what_a_marker_held_minutes_after_it_went() {
    let home = Home::new();
    let (quests, parked) = (
        dir(&home.root.join("quests")),
        dir(&home.root.join("parked")),
    );
    dir(&home.root.join("workspaces"));
    going(&quests, "QEST-20200101-HELDAA");
    let woken = marker(&parked, "s-woken", "QEST-20200101-HELDAA");
    file(&parked.join("s-torn.json"), r#"{"session":"#);
    let (config, _) = home.replaced_build("100%");
    let mut guard = home.guard(crate::parked::marked(&home, config, ""));
    let mut held = Vec::new();
    let first = tick();
    for (at, removed) in [(3600.0, false), (3800.0, true), (26_000.0, true)] {
        if removed && woken.exists() {
            fs::remove_file(&woken).unwrap();
        }
        let said = home.journal().len();
        let step = Tick {
            wall: first.wall + at - first.monotonic,
            monotonic: at,
            ..first.clone()
        };
        guard.step(&step, &CALM).unwrap();
        let surveys: Vec<_> = home.journal()[said..]
            .iter()
            .filter(|line| line["event"] == "survey")
            .map(|line| line["parked"].clone())
            .collect();
        held.push(surveys);
    }
    let one = serde_json::json!(1);
    assert_eq!(
        held,
        [vec![one.clone()], vec![one], vec![serde_json::Value::Null]],
        "the surveys with a marker, minutes after it went and six hours after didn't count \
         its quest as held, held and let go"
    );
}

// A survey keeps a tree through a wake as the look before it does, in
// the step that first finds the marker gone, however long after the last
// that held it: on a filling disk, whose every pass would take a build
// nobody holds, a tree cut for a parked session keeps its build through
// a pass six hours after the last reading of its marker, the marker gone
// a moment before, and loses it at the look five minutes on.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_keeps_a_woken_sessions_tree_in_the_step_that_first_misses_its_marker() {
    let home = Home::new();
    let built = crate::daemon::held_tree(&home, 400);
    let mut config = crate::parked::parking(&home);
    config.bands.filling = disk_guard::units::Size::Percent(100.0);
    config.bands.target = disk_guard::units::Size::Percent(100.0);
    let mut guard = home.guard(config);
    let first = tick();
    let step_at = |at: f64| Tick {
        wall: first.wall + at - first.monotonic,
        monotonic: at,
        ..first.clone()
    };
    let passes = |home: &Home| {
        let journal = home.journal();
        journal
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    guard.step(&step_at(3600.0), &CALM).unwrap();
    crate::parked::cut_for(&home, "s-parked");
    let parked = marker(
        &home.root.join("parked"),
        "s-parked",
        "QEST-20200101-ABSENT",
    );
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    // A second pass in a row that takes nothing rests the disk six hours.
    guard.step(&step_at(4500.0), &CALM).unwrap();
    assert_eq!(
        passes(&home),
        2,
        "the filling disk wasn't passed over twice"
    );
    assert!(built.exists(), "a parked session's tree lost its build");
    fs::remove_file(parked).unwrap();
    // Used ten minutes before, so only who holds the tree decides it: a
    // filling disk takes a build hours unused whoever holds its tree.
    let target = built.parent().and_then(Path::parent).unwrap();
    let missed = step_at(26_700.0);
    crate::daemon::touch(target, crate::whole_seconds(missed.wall - 600.0));
    guard.step(&missed, &CALM).unwrap();
    assert_eq!(
        passes(&home),
        3,
        "the step that first missed the marker made no pass"
    );
    assert!(
        built.exists(),
        "a pass took a woken session's build in the step that first missed its marker"
    );
    guard.step(&step_at(27_001.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a tree nobody holds kept its build five minutes after its marker was first missed"
    );
}

// A record that says its session in no words is still its session's: a
// session that runs holds its quest by it, as before records were asked
// for their session at all.
#[test]
fn a_running_sessions_record_holds_its_quest_whatever_it_says_of_its_session() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, workspaces, sessions) = (
        dir(&home.join("quests")),
        dir(&home.join("workspaces")),
        dir(&home.join("sessions")),
    );
    let mut left = Vec::new();
    for (id, named) in [
        ("QEST-20200101-NUMBER", r#""sessionId":7,"#),
        ("QEST-20200101-LISTED", r#""sessionId":["s"],"#),
        ("QEST-20200101-UNSAID", ""),
    ] {
        going(&quests, id);
        file(
            &sessions.join(format!("{id}.json")),
            &format!(r#"{{{named}"quest":"{id}","process":{{"pid":41,"startTicks":500}}}}"#),
        );
        left.extend(left_lately(&dir(&workspaces.join(id))));
    }
    let config = config(&format!(
        r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
            "sessions": "{}", "parked": "{}" }}"#,
        workspaces.display(),
        quests.display(),
        sessions.display(),
        home.join("parked").display()
    ));
    let running = Process {
        pid: 41,
        uid: unsafe { libc::geteuid() },
        start_ticks: 500,
        cwd: Some(home.clone()),
        readable: true,
        ..Process::default()
    };
    let found = offers(&config, &[running], &|_| false);
    let offered: Vec<_> = found.iter().map(|offer| &offer.candidate.path).collect();
    for path in &left {
        assert!(
            !offered.contains(&path),
            "a running session's quest gave up {}: {offered:?}",
            path.display()
        );
    }
}
