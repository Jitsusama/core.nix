//! The cases of a figure that stands on too few to judge (`Day::thin`):
//! said and held to its bar, never held against the days before, and no
//! day before to a later one. On 17 December 78 drawers read 37 ms
//! against a week whose median was 26, and the day asked the launcher's
//! owner why (4d4ad212): no day of that week stood on fewer than 172.

use std::collections::BTreeMap;

use super::*;

/// A day whose every figure stands on the count beside it.
fn counted(figures: &[(&str, f64, u32)]) -> Day {
    let figure = |(key, figure, _): &(&str, f64, u32)| ((*key).to_owned(), *figure);
    let count = |(key, _, count): &(&str, f64, u32)| ((*key).to_owned(), *count);
    Day {
        date: "2026-12-17".to_owned(),
        figures: figures.iter().map(figure).collect(),
        counted: figures.iter().map(count).collect(),
        ..Day::default()
    }
}

const DRAWERS: &str = "launcher.drawers.presented";
const PANEL: &str = "launcher.drawers.presented.on.eDP-1@120Hz";
const MONITOR: &str = "launcher.drawers.presented.on.DP-4@60Hz";

/// The seven days to 16 December as their drawers read, in ms and how
/// many, each day's as one figure named `key`, `slower` ms added to each.
fn the_week_before(key: &str, slower: f64) -> Vec<Day> {
    [
        (32.0, 182),
        (27.0, 638),
        (20.0, 197),
        (25.0, 172),
        (22.0, 322),
        (26.0, 405),
        (28.0, 301),
    ]
    .iter()
    .map(|(ms, drawers)| counted(&[(key, ms + slower, *drawers)]))
    .collect()
}

/// What each finding says.
fn words(judged: &Judged) -> Vec<&str> {
    judged.worse.iter().map(|f| f.words.as_str()).collect()
}

#[test]
fn a_day_of_too_few_drawers_is_said_and_not_judged() {
    for key in [DRAWERS, PANEL] {
        let thin = judge(&counted(&[(key, 37.0, 78)]), &the_week_before(key, 0.0));
        assert!(
            thin.worse.is_empty() && thin.better.is_empty(),
            "a day of 78 drawers was judged against days of 172 and more: {thin:?}"
        );
        assert_eq!(
            (thin.read, thin.held),
            (1, 0),
            "a figure on too few wasn't counted read and not held: {thin:?}"
        );
    }
    let said = judge(&counted(&[(PANEL, 37.0, 78)]), &the_week_before(PANEL, 0.0));
    assert_eq!(
        said.thin,
        [
            "a row's details' median time in the launcher, key to frame on eDP-1 at 120 Hz \
             was 37 ms over 78, under the 150 it takes to be held against the days before"
        ],
        "a figure on too few wasn't said with what it stood on"
    );
    // A screen's figure is thin by its own count, whatever the day's:
    // the monitor's week read 40 to 52 ms, and 78 there read 58.
    let docked = [
        (DRAWERS, 30.0, 300),
        (PANEL, 26.0, 222),
        (MONITOR, 58.0, 78),
    ];
    let docked = judge(&counted(&docked), &the_week_before(MONITOR, 20.0));
    assert!(
        docked.worse.is_empty(),
        "a screen's 78 drawers were judged, by the day's 300: {docked:?}"
    );
}

#[test]
fn a_day_of_enough_drawers_slower_on_a_screen_is_still_found() {
    let today = counted(&[(DRAWERS, 37.0, 300), (PANEL, 37.0, 300)]);
    let judged = judge(&today, &the_week_before(PANEL, 0.0));
    assert_eq!(
        words(&judged),
        [
            "a row's details' median time in the launcher, key to frame on eDP-1 at 120 Hz \
             went from 26 ms to 37 ms"
        ],
        "300 drawers slower on a screen than that screen's days weren't found, once"
    );
    assert!(
        judged.thin.is_empty(),
        "a figure on enough was said to stand on too few: {judged:?}"
    );
    // The day's own, across its screens, is held to its bar alone.
    let whole = judge(&today, &the_week_before(DRAWERS, 0.0));
    assert!(
        whole.worse.is_empty(),
        "a day's drawers across its screens were held to days at another: {whole:?}"
    );
}

#[test]
fn the_note_counts_the_figures_on_too_few_only_on_a_day_with_one() {
    let before = the_week_before(PANEL, 0.0);
    let first = |today: &Day| {
        let note = note(today, &judge(today, &before), before.len(), &[]);
        note.lines().next().map(str::to_owned)
    };
    assert_eq!(
        [
            first(&counted(&[(PANEL, 26.0, 300)])),
            first(&counted(&[(PANEL, 37.0, 78)]))
        ],
        [
            "Day to 2026-12-17: 0 worse, 0 better, of 1 figures read (1 held against 7 days \
             before).",
            "Day to 2026-12-17: 0 worse, 0 better, of 1 figures read (0 held against 7 days \
             before, 1 on too few to judge)."
        ]
        .map(|line| Some(line.to_owned())),
        "the note's first line said too few of a day with none, or didn't of one"
    );
}

#[test]
fn a_thin_day_is_not_among_the_days_a_later_day_is_held_to() {
    // Four sittings of 60 drawers at 45 ms beside three days of 300 at
    // 26: counted, the seven's median is 45, and 300 at 37 no move.
    let mut before: Vec<Day> = (0..4).map(|_| counted(&[(PANEL, 45.0, 60)])).collect();
    before.extend((0..3).map(|_| counted(&[(PANEL, 26.0, 300)])));
    let judged = judge(&counted(&[(PANEL, 37.0, 300)]), &before);
    assert_eq!(
        judged.worse.first().and_then(|f| f.before),
        Some(26.0),
        "a later day was held to days that stood on too few: {judged:?}"
    );
    // With them left out, two days of enough are too few to judge by.
    let two = judge(&counted(&[(PANEL, 37.0, 300)]), &before[..6]);
    assert_eq!(
        (two.worse.len(), two.held),
        (0, 0),
        "a thin day was counted among the days enough to judge by: {two:?}"
    );
}

#[test]
fn a_figure_on_too_few_is_still_held_to_its_bar() {
    let judged = judge(
        &counted(&[(DRAWERS, 60.0, 9)]),
        &the_week_before(DRAWERS, 0.0),
    );
    let found: Vec<_> = judged
        .worse
        .iter()
        .map(|f| (f.key.as_str(), f.bar, f.before))
        .collect();
    assert_eq!(
        found,
        [(DRAWERS, Some(50.0), None)],
        "nine drawers at 60 ms weren't found by the 50 ms bar alone: {judged:?}"
    );
}

#[test]
fn a_day_kept_with_no_counts_is_judged_as_it_was() {
    // As a day file written before counts were kept reads.
    let old = |ms: f64| {
        let json = format!(
            r#"{{"date": "2026-12-10", "from": 0, "to": 0, "named": {{}},
                "figures": {{"launcher.drawers.presented": {ms}}}}}"#
        );
        serde_json::from_str::<Day>(&json).expect("a day kept before counts reads")
    };
    assert_eq!(
        old(26.0).counted,
        BTreeMap::new(),
        "a day kept before counts were was given some"
    );
    let before: Vec<Day> = (0..3).map(|_| old(26.0)).collect();
    let judged = judge(&old(37.0), &before);
    assert_eq!(
        (judged.worse.len(), judged.held, judged.thin.len()),
        (1, 1, 0),
        "a day with no count kept was refused, or not judged: {judged:?}"
    );
    // A day of enough is held to such days too, as to any.
    let held = judge(&counted(&[(DRAWERS, 37.0, 300)]), &before);
    assert_eq!(
        held.worse.len(),
        1,
        "days with no count kept weren't among the days a day is held to: {held:?}"
    );
}

#[test]
fn a_screens_keys_on_too_few_are_not_judged_and_its_changes_are() {
    // On 17 December the monitor's 26 keys read 31% past the bar against
    // days near 21%, and the panel's 138 read 8% against 2.5%.
    let late = "launcher.keys.late.on.DP-4@60Hz";
    let timed = "launcher.keys.presented.on.DP-4@60Hz";
    let changed = "launcher.changes.presented.on.DP-4@60Hz";
    let usual = [(late, 21.0, 300), (timed, 40.0, 300), (changed, 22.0, 300)];
    let before: Vec<Day> = (0..3).map(|_| counted(&usual)).collect();
    let few = [(late, 31.0, 26), (timed, 18.5, 26), (changed, 31.0, 48)];
    let judged = judge(&counted(&few), &before);
    let found: Vec<&str> = judged.worse.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(
        found,
        [changed],
        "a screen's 26 keys were judged, or its changes, which have no least, weren't"
    );
    assert!(
        judged.better.is_empty(),
        "26 keys quicker than the screen's days were said better: {judged:?}"
    );
    let enough = counted(&[(late, 31.0, 150), (timed, 50.0, 150)]);
    assert_eq!(
        judge(&enough, &before).worse.len(),
        2,
        "a screen's keys at the least they are judged on weren't judged"
    );
}
