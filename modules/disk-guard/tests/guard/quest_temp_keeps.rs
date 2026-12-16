//! How long a workspaces source says a quest at work keeps what lies
//! unwritten in its `tmp/`, where it says other than a week, and two
//! days for a quest a live session works on.

use crate::discover::{dir, file};
use crate::quest_live::{live_quest, session, surveyed_at};
use crate::quest_temp::aged_all;
use crate::survey::{DAY, config, find, now, offers, real, written_ago};
use crate::survey_spares::offers_calm;
use disk_guard::band::Band;
use disk_guard::config::{Config, Source};
use disk_guard::plan::{Candidate, Class, group};
use disk_guard::sizes::Sizes;
use disk_guard::units::Span;
use std::collections::BTreeSet;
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
// waits that long; a nearly full one still waits its day, or no longer
// than the source says, and a critically full one its six hours.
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
        (taking(12.0, 13.0), taking(12.0, 11.0), taking(12.0, 5.0)),
        (BANDS.to_vec(), vec![Band::CriticallyFull], vec![]),
        "twelve hours said: a nearly full disk waits no longer than the source says, and \
         none takes one under six hours"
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

// The plan goes by the term an entry was offered with, so each is
// offered with its source's: a week where it says nothing.
#[test]
fn an_entry_is_offered_with_the_term_its_source_says() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let offered = |more: &str| {
        let (config, tmp) = idle_quest(&home, more);
        for (name, hours) in [("left", 7.0), ("young", 5.0)] {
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
    let keeping = |hours: f64| {
        let keeps = hours * HOUR;
        vec![("left".to_owned(), Class::QuestTemp { keeps })]
    };
    assert_eq!(
        (offered(""), offered(r#", "temp_keeps": "12h""#)),
        (keeping(168.0), keeping(12.0)),
        "what a source saying nothing, and one keeping twelve hours, offer of seven hours \
         unwritten and of five"
    );
}

// On a disk no pass reaches past filling for, what a survey offered
// is offered as found, undated, for as long as such a disk waits for
// its kind: its source's term, so a shorter one has it dated again
// sooner. Its times are set back by hand, which only a reading shows.
#[test]
fn a_calm_disk_s_survey_dates_an_entry_again_once_its_source_s_term_is_gone() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let again = |more: &str| {
        let (config, tmp) = idle_quest(&home, more);
        let lab = dir(&tmp.join("lab"));
        file(&lab.join("run.log"), "x");
        aged_all(&lab, 7.0 * HOUR);
        let device = disk_guard::pool::pool(&tmp).unwrap();
        let calm = BTreeSet::from([device]);
        let began = now();
        let (_, kept) = offers_calm(&config, began, Sizes::default(), &calm);
        aged_all(&lab, 8.0 * DAY);
        // Thirteen hours from the write the first survey found.
        let (found, _) = offers_calm(&config, began + 6.0 * HOUR, kept, &calm);
        let offer = find(&found, &lab);
        (
            offer.candidate.idle >= 7.0 * DAY,
            offer.action.surveyed_write().is_some(),
        )
    };
    assert_eq!(
        (again(""), again(r#", "temp_keeps": "12h""#)),
        ((false, true), (true, false)),
        "thirteen hours from its write, whether an entry was dated again and whether it \
         was offered as found: a week unsaid, then twelve hours said"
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
    let mut say = |name: &str, term: &str| match config.sources.get_mut("workspaces") {
        Some(Source::Workspaces {
            temp_keeps,
            live_temp_keeps,
            ..
        }) => {
            let said = if name == "temp_keeps" {
                temp_keeps
            } else {
                live_temp_keeps
            };
            *said = Span::parse(term).unwrap();
            offered(&config)
        }
        other => panic!("no workspaces source: {other:?}"),
    };
    assert_eq!(
        say("temp_keeps", "6h"),
        [] as [PathBuf; 0],
        "six hours said of a quest at work, two days unsaid of a live one: what lay \
         fourteen hours unwritten in a live quest's went"
    );
    assert_eq!(
        say("live_temp_keeps", "12h"),
        [left],
        "twelve hours said: what lay fourteen unwritten goes, what was written since stays"
    );
}

// No disk takes an entry sooner than six hours unwritten, and a pass
// can reach one hours after the survey that dated it.
#[test]
fn a_term_under_six_hours_is_refused() {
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
    let said = r#", "temp_keeps": "6h", "live_temp_keeps": "36h""#;
    assert_eq!(terms(&parsed(said).unwrap()), (6.0, 36.0), "as said");
    for name in ["temp_keeps", "live_temp_keeps"] {
        let refused = parsed(&format!(r#", "{name}": "359m""#)).unwrap_err();
        assert!(
            refused.contains(&format!("its {name} is under six hours")),
            "a minute under six hours of {name}: {refused}"
        );
    }
}

// A survey kept before an entry said its term names the class alone,
// which reads no more: the whole survey is as none kept, so a plan
// surveys for itself rather than go by an entry with no term.
#[test]
fn a_survey_kept_before_an_entry_said_its_term_reads_as_none_kept() {
    let state = tempfile::tempdir().unwrap();
    let kept = |class: serde_json::Value| {
        let survey = serde_json::json!({
            "version": 1, "at": 5.0,
            "offered": [{ "device": 1, "candidate": {
                "path": "/w/q/tmp/left", "class": class, "idle": 1e6,
                "size": 1, "occupied": false, "spent": false, "checkout": null } }]
        });
        let file = disk_guard::surveyed::path(state.path());
        std::fs::write(file, survey.to_string()).unwrap();
        let read = disk_guard::surveyed::load(None, state.path());
        read.map(|read| read.offered[0].candidate.class)
    };
    let week = 168.0 * HOUR;
    assert_eq!(
        (
            kept(serde_json::json!("QuestTemp")),
            kept(serde_json::json!({ "QuestTemp": { "keeps": week } }))
        ),
        (None, Some(Class::QuestTemp { keeps: week })),
        "what is read of a survey kept before the term, and of one kept with it"
    );
}
