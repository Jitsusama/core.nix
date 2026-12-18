//! The cases of a figure held to no days (`day::unheld`): said, held to
//! its bar where it has one, and neither worse nor better than the days
//! before, whatever it stands on. On 17 December the panel's 48 changes
//! read 31 ms against days at 22 and the day asked why (4d5d95c8): 50 of
//! that day's 84 were the agents place's, at 41 ms, and 9 the wifi's, at
//! 111, where the days before were mostly the machine's, near 20.

use super::thin::counted;
use super::*;

const CHANGES: &str = "launcher.changes.presented";
const PANEL: &str = "launcher.changes.presented.on.eDP-1@120Hz";

/// The panel's changes on the three days to 16 December, as they read.
fn the_panels_days() -> Vec<Day> {
    [(22.0, 62), (21.0, 366), (22.0, 238)]
        .iter()
        .map(|(ms, changes)| counted(&[(PANEL, *ms, *changes)]))
        .collect()
}

/// The day's changes on the four days to 10 December, as they read.
fn the_days_before() -> Vec<Day> {
    [(29.0, 354), (27.0, 411), (27.0, 240), (28.0, 144)]
        .iter()
        .map(|(ms, changes)| counted(&[(CHANGES, *ms, *changes)]))
        .collect()
}

#[test]
fn a_screens_changes_slower_than_its_days_are_said_and_not_found() {
    let judged = judge(&counted(&[(PANEL, 31.0, 48)]), &the_panels_days());
    assert!(
        judged.worse.is_empty(),
        "48 changes of other places were found slower than the panel's days: {judged:?}"
    );
    assert_eq!(
        (judged.read, judged.held),
        (1, 0),
        "a figure held to no days wasn't counted read and not held: {judged:?}"
    );
    assert_eq!(
        judged.unheld,
        [
            "a daemon's change's median time in the launcher, line to frame on eDP-1 at \
             120 Hz was 31 ms over 48, held to no days before, since it moves with which \
             places changed"
        ],
        "a figure held to no days wasn't said with what it stood on and why"
    );
    assert!(
        judged.thin.is_empty(),
        "a figure held to no days was said to stand on too few: {judged:?}"
    );
}

#[test]
fn a_days_changes_are_neither_worse_nor_better_than_the_days_before() {
    // 11 December read 35 ms on 379, 176 of them the `on` place's at
    // 49, and 13 December 15 ms on 244, 116 of them the machine's.
    let before = the_days_before();
    for (ms, changes) in [(35.0, 379), (15.0, 244)] {
        let judged = judge(&counted(&[(CHANGES, ms, changes)]), &before);
        assert!(
            judged.worse.is_empty() && judged.better.is_empty(),
            "{changes} changes at {ms} ms were held against days of other places: {judged:?}"
        );
    }
    // As a day file written before counts were kept reads.
    let old = Day {
        figures: [(CHANGES.to_owned(), 35.0)].into(),
        ..Day::default()
    };
    assert_eq!(
        judge(&old, &before).unheld,
        [
            "a daemon's change's median time in the launcher, line to frame was 35 ms, \
             held to no days before, since it moves with which places changed"
        ],
        "a day kept with no counts had its changes judged, or said over a count"
    );
}

#[test]
fn changes_past_their_bar_are_still_found() {
    let judged = judge(&counted(&[(CHANGES, 55.0, 300)]), &the_days_before());
    let found: Vec<_> = judged
        .worse
        .iter()
        .map(|f| (f.words.as_str(), f.bar, f.before))
        .collect();
    assert_eq!(
        found,
        [(
            "a daemon's change's median time in the launcher, line to frame was 55 ms, \
             past its bar of 50 ms",
            Some(50.0),
            None
        )],
        "300 changes at 55 ms weren't found by the 50 ms bar alone: {judged:?}"
    );
}

#[test]
fn a_days_changes_across_its_screens_are_said_once_each_screen() {
    // The day's own was held to its bar alone already, so only each
    // screen's is newly said.
    let today = counted(&[(CHANGES, 41.0, 84), (PANEL, 31.0, 48)]);
    let judged = judge(&today, &the_panels_days());
    assert_eq!(
        (judged.unheld.len(), judged.worse.len()),
        (1, 0),
        "a day's changes across its screens were said twice, or found: {judged:?}"
    );
}

#[test]
fn the_note_counts_the_figures_held_to_no_days_only_on_a_day_with_one() {
    let before = the_panels_days();
    let first = |today: &Day| {
        let note = note(today, &judge(today, &before), before.len(), &[]);
        note.lines().next().map(str::to_owned)
    };
    let keys = "launcher.keys.presented.on.eDP-1@120Hz";
    assert_eq!(
        [
            first(&counted(&[(keys, 17.0, 300)])),
            first(&counted(&[(PANEL, 31.0, 48)])),
            first(&counted(&[(PANEL, 31.0, 48), (keys, 17.0, 26)])),
        ],
        [
            "Day to 2026-12-17: 0 worse, 0 better, of 1 figures read (0 held against 3 days \
             before).",
            "Day to 2026-12-17: 0 worse, 0 better, of 1 figures read (0 held against 3 days \
             before, 1 held to no days).",
            "Day to 2026-12-17: 0 worse, 0 better, of 2 figures read (0 held against 3 days \
             before, 1 on too few to judge, 1 held to no days)."
        ]
        .map(|line| Some(line.to_owned())),
        "the note's first line said a figure held to no days of a day with none, or \
         didn't of one"
    );
}
