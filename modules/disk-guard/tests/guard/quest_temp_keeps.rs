//! How long a workspaces source says a quest at work keeps what lies
//! unwritten in its `tmp/`, where it says other than a week, and two
//! days for a quest a live session works on.

use crate::discover::{dir, file};
use crate::quest_live::{live_quest, session, surveyed_at};
use crate::quest_temp::aged_all;
use crate::survey::{DAY, config, now, offers, real, written_ago};
use disk_guard::band::Band;
use disk_guard::config::{Config, Source};
use disk_guard::plan::{Candidate, Class, group};
use disk_guard::units::Span;
use std::path::{Path, PathBuf};

const HOUR: f64 = 3_600.0;
const BANDS: [Band; 4] = [
    Band::Healthy,
    Band::Filling,
    Band::NearlyFull,
    Band::CriticallyFull,
];

/// The bands that take an entry of a quest's `tmp/` its source keeps
/// `keeps` hours, `idle` hours unwritten.
fn taking(keeps: f64, idle: f64) -> Vec<Band> {
    let left = Candidate {
        path: PathBuf::from("/w/q/tmp/left"),
        class: Class::QuestTemp {
            keeps: keeps * HOUR,
        },
        idle: idle * HOUR,
        size: 1,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    };
    let takes = |band: &Band| group(&left, *band).is_some();
    BANDS.into_iter().filter(takes).collect()
}

// A week suits a machine with room to spare. One held to more free
// room says a shorter term, and a disk no worse than filling then
// waits that long; a fuller one still waits its day or its six hours,
// and never longer than the source says.
#[test]
fn a_quest_s_tmp_entry_goes_once_unwritten_as_long_as_its_source_says() {
    let fuller = [Band::NearlyFull, Band::CriticallyFull];
    assert_eq!(
        (taking(48.0, 49.0), taking(48.0, 47.0)),
        (BANDS.to_vec(), fuller.to_vec()),
        "two days said: every band takes one past them, and only a fuller disk one short of them"
    );
    assert_eq!(
        (taking(48.0, 23.0), taking(48.0, 5.0)),
        (vec![Band::CriticallyFull], vec![]),
        "two days said: a nearly full disk still waits a day and a critical one six hours"
    );
    assert_eq!(
        (taking(3.0, 4.0), taking(3.0, 2.0)),
        (BANDS.to_vec(), vec![]),
        "three hours said: no band waits longer than the source says, and none takes sooner"
    );
}

/// A quest at work with nobody on it, its config with `more` said of
/// its source, and its `tmp/`.
fn idle_quest(home: &Path, more: &str) -> (Config, PathBuf) {
    let quests = dir(&home.join("quests"));
    file(
        &quests.join("QEST-20200101-ABCDEF/README.md"),
        "---\nid: QEST-20200101-ABCDEF\nstatus: active\nupdated: 2020-01-01\n---\n# At work\n",
    );
    let workspaces = dir(&home.join("workspaces"));
    let config = config(&format!(
        r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}" {more} }}"#,
        workspaces.display(),
        quests.display()
    ));
    (config, dir(&workspaces.join("QEST-20200101-ABCDEF/tmp")))
}

// What no band would take is never sized, and the soonest any takes an
// entry is the sooner of six hours and what its source says: so one
// three hours unwritten is offered where the source keeps two, with
// that term for the plan to go by, and not where it says nothing.
#[test]
fn a_shorter_term_offers_what_six_hours_would_have_kept() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let offered = |more: &str| {
        let (config, tmp) = idle_quest(&home, more);
        for (name, hours) in [("left", 3.0), ("young", 1.0)] {
            let lab = dir(&tmp.join(name));
            file(&lab.join("run.log"), "x");
            aged_all(&lab, hours * HOUR);
        }
        let found = offers(&config, &[], &|_| false);
        let said = |offer: &disk_guard::survey::Offer| {
            let name = offer.candidate.path.file_name().unwrap();
            (name.to_string_lossy().into_owned(), offer.candidate.class)
        };
        found.iter().map(said).collect::<Vec<_>>()
    };
    let two_hours = Class::QuestTemp { keeps: 2.0 * HOUR };
    assert_eq!(
        (offered(""), offered(r#", "temp_keeps": "2h""#)),
        (vec![], vec![("left".to_owned(), two_hours)]),
        "what a source saying nothing, and one keeping two hours, offer of three hours unwritten"
    );
}

// A live session's quest keeps what it wrote within two days, so a
// weekend's pause takes nothing from under it. A machine whose
// sessions never rest that long says a shorter term.
#[test]
fn a_live_quest_keeps_its_tmp_as_long_as_its_source_says() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (mut config, workspace) = live_quest(&home, "QEST-20200101-LIVEAA");
    let tmp = dir(&workspace.join("tmp"));
    // Nothing sets a change time back, so the survey runs later instead.
    let at = now() + 0.6 * DAY;
    let left = dir(&tmp.join("left"));
    file(&left.join("run.log"), "x");
    aged_all(&left, 0.6 * DAY);
    let lately = dir(&tmp.join("lately"));
    file(&lately.join("run.log"), "x");
    written_ago(&lately.join("run.log"), -0.2 * DAY);
    let offered = |config: &Config| {
        let found = surveyed_at(config, &[session(&home)], at);
        let paths = found.iter().map(|offer| offer.candidate.path.clone());
        paths.collect::<Vec<_>>()
    };
    assert_eq!(offered(&config), [] as [PathBuf; 0], "two days unsaid");
    match config.sources.get_mut("workspaces") {
        Some(Source::Workspaces {
            live_temp_keeps, ..
        }) => *live_temp_keeps = Span::parse("12h").unwrap(),
        other => panic!("no workspaces source: {other:?}"),
    }
    assert_eq!(
        offered(&config),
        [left],
        "twelve hours said: what lay fourteen unwritten goes, what was written since stays"
    );
}

// A term of minutes would take a file between the step that wrote it
// and the step that reads it.
#[test]
fn a_term_under_an_hour_is_refused() {
    let parsed = |more: &str| {
        Config::parse(&format!(
            r#"{{ "version": 1, "scope": "user", "sources": {{ "workspaces":
                {{ "kind": "workspaces", "path": "/w", "quests": "/q" {more} }} }} }}"#
        ))
    };
    let terms = |config: &Config| match &config.sources["workspaces"] {
        Source::Workspaces {
            temp_keeps,
            live_temp_keeps,
            ..
        } => (
            temp_keeps.0.as_secs_f64() / HOUR,
            live_temp_keeps.0.as_secs_f64() / HOUR,
        ),
        other => panic!("no workspaces source: {other:?}"),
    };
    assert_eq!(
        terms(&parsed("").unwrap()),
        (168.0, 48.0),
        "a week, and two days for a live session, where a source says neither"
    );
    let said = r#", "temp_keeps": "1h", "live_temp_keeps": "36h""#;
    assert_eq!(terms(&parsed(said).unwrap()), (1.0, 36.0), "as said");
    for name in ["temp_keeps", "live_temp_keeps"] {
        let refused = parsed(&format!(r#", "{name}": "59m""#)).unwrap_err();
        assert!(
            refused.contains(&format!("its {name} is under an hour")),
            "59 minutes of {name}: {refused}"
        );
    }
}
