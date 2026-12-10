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
use disk_guard::parks::{Lingering, Parks, read_each};
use std::fs;

// What a marker held stays held five minutes past the marker's going, in
// a daemon that reads them each minute: a session woken clears its marker
// before its record says its new process runs. The reading after the one
// that held it holds it however long after, since a survey may walk for
// longer than that, and the one after that doesn't; nor does a reading
// at an earlier second than the one that held it, past the first.
#[test]
fn what_a_marker_held_lingers_five_minutes_past_its_going() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    going(&quests, "QEST-20200101-HELDAA");
    let config = config(&format!(
        r#""w": {{ "kind": "workspaces", "path": "{0}/w", "quests": "{0}/quests",
                   "parked": "{0}/parked" }},
           "bare": {{ "kind": "workspaces", "path": "{0}/w", "quests": "{0}/quests" }}"#,
        home.display()
    ));
    let reading = || read_each(&config, (0.0, now()), &Awake::default());
    let held = Parks {
        sessions: set(&["s-woken"]),
        quests: set(&["QEST-20200101-HELDAA"]),
        untold: Vec::new(),
    };
    let minutes = [
        (1060.0, true),
        (1300.0, true),
        (1301.0, false),
        (1400.0, false),
    ];
    let walked = [(5000.0, true), (5001.0, false)];
    let set_back = [(400.0, true), (401.0, false)];
    for later in [&minutes[..], &walked[..], &set_back[..]] {
        let woken = marker(&parked, "s-woken", "QEST-20200101-HELDAA");
        let mut lingering = Lingering::default();
        let mut first = reading();
        lingering.hold(&mut first, 1000.0);
        assert_eq!(
            first.iter().collect::<Vec<_>>(),
            [(&"w".to_owned(), &held)],
            "the markers weren't read for the one source that names them"
        );
        fs::remove_file(woken).unwrap();
        for (at, lingers) in later {
            let mut read = reading();
            lingering.hold(&mut read, *at);
            assert_eq!(
                read["w"] == held,
                *lingers,
                "what a marker held at 1000 was held wrongly at {at}, read after {later:?}: \
                 {read:?}"
            );
        }
    }
}

// A survey holds what a marker held as the minute's look does: a survey
// a minute after a marker went still counts its quest as worked on, and
// the next doesn't. The disk is filling throughout, so a step surveys:
// the second finds nothing to take, so the third comes past the six
// hours that rests. A torn marker has each survey say a line.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_holds_what_a_marker_held_a_minute_after_it_went() {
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
    for (at, removed) in [(3600.0, false), (3661.0, true), (25_300.0, true)] {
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
        "the surveys with a marker, a minute after it went and six hours after didn't count \
         its quest as held, held and let go"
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
