use super::super::falling::Hour;
use super::super::measure;
use super::super::measures::Class;
use super::*;

/// 14 November 2026 at noon, UTC.
const NOW: i64 = 1_794_657_600;
const HOUR: i64 = 3600;

#[test]
fn a_run_goes_on_while_out_ends_when_in_and_waits_through_an_unjudged_hour() {
    let mut out = BTreeMap::new();
    let ship = |now: f64, target: Option<f64>| measure("ship", Class::Ship, now, target);
    track(&mut out, &[ship(90.0, Some(18.0))], NOW);
    track(&mut out, &[ship(90.0, None)], NOW + HOUR);
    assert_eq!(
        out.get("ship").map(|run| run.seen),
        Some(NOW),
        "an unjudged hour was taken as seen out"
    );
    track(&mut out, &[ship(60.0, Some(18.0))], NOW + 2 * HOUR);
    assert_eq!(
        out.get("ship"),
        Some(&Out {
            since: NOW,
            seen: NOW + 2 * HOUR,
        }),
        "an unjudged hour broke the run, or a judged one didn't carry it"
    );
    track(&mut out, &[ship(10.0, Some(18.0))], NOW + 3 * HOUR);
    assert!(
        out.is_empty(),
        "a measure back within its target kept its run: {out:?}"
    );
}

#[test]
fn a_run_unjudged_for_a_day_is_let_go() {
    let mut out = BTreeMap::new();
    let gone = |target: Option<f64>| measure("gone", Class::Clean, 9.0, target);
    track(&mut out, &[gone(Some(1.0))], NOW);
    track(&mut out, &[], NOW + HOUR);
    track(&mut out, &[gone(None)], NOW + DAY - HOUR);
    assert!(out.contains_key("gone"), "a run went inside a day");
    track(&mut out, &[gone(None)], NOW + DAY);
    assert!(
        out.is_empty(),
        "a measure unread a day kept its run: {out:?}"
    );
}

#[test]
fn the_measures_out_three_days_are_named_on_the_days_first_card_alone() {
    let ship = [measure("ship", Class::Ship, 90.0, Some(18.0))];
    let mut kept = Kept::default();
    // Out every six hours from three days back, the last early on the
    // day it turns three days: none named, and no day used up.
    for at in (NOW - 3 * DAY..NOW).step_by(6 * 3600) {
        let mut early = String::new();
        daily(&mut early, &mut kept, &ship, at, &TimeZone::UTC);
        assert!(early.is_empty(), "named before three days: {early:?}");
    }
    assert!(
        kept.out_told.is_none(),
        "a card with none to name used up its day"
    );
    let mut first = String::new();
    daily(&mut first, &mut kept, &ship, NOW, &TimeZone::UTC);
    assert!(
        first.contains("ship said"),
        "the day's first card: {first:?}"
    );
    let mut second = String::new();
    daily(&mut second, &mut kept, &ship, NOW + HOUR, &TimeZone::UTC);
    assert!(second.is_empty(), "named twice in a day: {second:?}");
    let mut next_day = String::new();
    daily(&mut next_day, &mut kept, &ship, NOW + DAY, &TimeZone::UTC);
    assert!(
        next_day.contains("ship said"),
        "the next day's first card: {next_day:?}"
    );
}

#[test]
fn a_run_is_named_by_whose_lines_it_holds_and_kept_whole_across_one_key() {
    let mut clean = measure("clean", Class::Clean, 9.0, Some(1.0));
    clean.behind = vec!["a.rs · ZED".to_owned(), "b.rs · AMY".to_owned()];
    let misses = measure("misses", Class::Miss, 2.0, Some(0.0));
    let within = measure("clean", Class::Clean, 0.0, Some(1.0));
    let mut out = BTreeMap::new();
    let measures = [clean.clone(), within, misses.clone()];
    track(&mut out, &measures, NOW - 3 * DAY);
    assert_eq!(out.len(), 2, "a key within beside one out ended it");
    let lines = named(&out, &[clean, misses], NOW, &TimeZone::UTC);
    assert!(
        lines.contains("out since 2026-11-11, AMY, ZED\n")
            && lines.contains("out since 2026-11-11, each miss's owner\n"),
        "a run's owner wasn't who its lines name: {lines}"
    );
}

#[test]
fn a_clock_set_back_leaves_no_run_ahead_of_it() {
    let ship = [measure("ship", Class::Ship, 90.0, Some(18.0))];
    let mut out = BTreeMap::new();
    track(&mut out, &ship, NOW + DAY);
    track(&mut out, &ship, NOW);
    assert_eq!(
        out.get("ship").map(|run| run.since),
        Some(NOW),
        "a run begun ahead of the clock stayed ahead"
    );
    track(&mut out, &[], NOW - HOUR);
    assert!(out.is_empty(), "a run seen ahead of the clock was kept");
}

/// What the last hour kept of the runs out, by key and since when, kept
/// from `from`.
fn kept_runs(runs: &[(&str, i64)], from: Option<i64>) -> Kept {
    Kept {
        out: runs
            .iter()
            .map(|(key, since)| {
                (
                    (*key).to_owned(),
                    Out {
                        since: *since,
                        seen: NOW - HOUR,
                    },
                )
            })
            .collect(),
        out_from: from,
        ..Kept::default()
    }
}

#[test]
fn a_worn_drive_out_a_week_holds_none_of_the_weeks_five() {
    let week = NOW - 7 * DAY;
    let measures = [
        measure(wear::WORN, Class::Functional, 95.0, Some(80.0)),
        measure("a", Class::Ship, 9.0, Some(2.0)),
    ];
    let kept = kept_runs(&[(wear::WORN, week), ("a", week)], Some(week - DAY));
    let counted = a_week(&kept, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        counted.now, 1.0,
        "a worn drive, red until it's replaced, held one of the week's five: {counted:?}"
    );
}

#[test]
fn measures_out_a_whole_week_are_counted_against_at_most_five_once_each() {
    let week = NOW - 7 * DAY;
    let measures: Vec<Measure> = ["a", "b", "c", "d", "e", "f", "young", "back"]
        .iter()
        .map(|key| {
            let back = *key == "back";
            measure(key, Class::Ship, if back { 1.0 } else { 9.0 }, Some(2.0))
        })
        .chain([measure("a", Class::Ship, 9.0, Some(2.0))])
        .collect();
    let kept = kept_runs(
        &[
            ("a", week),
            ("b", week),
            ("c", week - DAY),
            ("d", week),
            ("e", week),
            ("young", week + HOUR),
            ("back", week),
        ],
        Some(week - DAY),
    );
    let five = a_week(&kept, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        (five.key.as_str(), five.now, five.target, five.past()),
        (A_WEEK_KEY, 5.0, Some(5.0), None),
        "five out a week, one key measured twice, weren't counted five and in; or one out \
         under a week, one with no run or one back in was counted: {five:?}"
    );
    assert!(
        five.behind[0].starts_with("a said: 9 against at most 2, out since 2026-11-07")
            && five.behind[0].ends_with(" · OWNER")
            && five.owner == crate::KEEPER,
        "a line out a week didn't say since when and whose, or the keeper doesn't own it: {five:?}"
    );
    let six = kept_runs(
        &[
            ("a", week),
            ("b", week),
            ("c", week),
            ("d", week),
            ("e", week),
            ("f", week),
        ],
        None,
    );
    assert!(
        a_week(&six, &measures, NOW, &TimeZone::UTC)
            .past()
            .is_some(),
        "six out a week weren't past at most five"
    );
}

#[test]
fn until_a_week_of_runs_is_kept_it_is_shown_unjudged() {
    let measures = [measure("a", Class::Ship, 9.0, Some(2.0))];
    let young = a_week(
        &kept_runs(&[("a", NOW - DAY)], Some(NOW - 2 * DAY)),
        &measures,
        NOW,
        &TimeZone::UTC,
    );
    assert!(
        young.target.is_none()
            && young.now == 0.0
            && young.behind == ["unjudged until a week of runs is kept; kept since 2026-11-12"],
        "runs kept two days were judged: {young:?}"
    );
    let none = a_week(&Kept::default(), &measures, NOW, &TimeZone::UTC);
    assert!(
        none.target.is_none() && none.behind == ["unjudged until a week of runs is kept"],
        "no runs kept were judged: {none:?}"
    );
    // A run older than when the hour says it began keeping them shows they
    // were kept by then, as they were before it said.
    let older = kept_runs(&[("a", NOW - 8 * DAY)], Some(NOW - HOUR));
    assert_eq!(
        a_week(&older, &measures, NOW, &TimeZone::UTC).target,
        Some(5.0),
        "a run eight days old left it unjudged"
    );
    let mut card = String::new();
    let mut next = Kept::default();
    daily(&mut card, &mut next, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        next.out_from,
        Some(NOW),
        "the first hour didn't keep when it began"
    );
    next.out_from = None;
    next.out.insert(
        "old".to_owned(),
        Out {
            since: NOW - 9 * DAY,
            seen: NOW - HOUR,
        },
    );
    daily(&mut card, &mut next, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        next.out_from,
        Some(NOW - 9 * DAY),
        "the oldest run didn't stand for when it began"
    );
}

/// A day or more with no hour lets every run go, so the hour keeps them
/// anew from then: a week counted on runs hours old would read in while
/// nothing is known (#7498's round, F2).
#[test]
fn after_a_day_with_no_hour_the_runs_are_kept_anew() {
    let measures = [measure("a", Class::Ship, 9.0, Some(2.0))];
    let mut card = String::new();
    let mut next = Kept {
        out: [(
            "a".to_owned(),
            Out {
                since: NOW - 9 * DAY,
                seen: NOW - 2 * DAY,
            },
        )]
        .into_iter()
        .collect(),
        out_from: Some(NOW - 9 * DAY),
        ..Kept::default()
    };
    // The hour judges the week on the runs last hour kept before it
    // carries them on, so the first hour back lets them go too (#7498's
    // second round, F26).
    let first = a_week(&next, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        (first.now, first.target),
        (0.0, None),
        "the first hour back judged a week on runs from before the gap: {first:?}"
    );
    daily(&mut card, &mut next, &measures, NOW, &TimeZone::UTC);
    let week = a_week(&next, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        (next.out_from, week.target),
        (Some(NOW), None),
        "after two days with no hour, runs hours old were judged a week's: {week:?}"
    );
}

/// When the last hour ran says whether a day went by with none, not the
/// runs: a lone run whose measure went unread for most of a day while
/// hours ran every hour keeps the week, a gap with no run kept starts it
/// anew, and a week begun ahead of a clock set back begins now (#7498's
/// third round, F42, F48, F54, F58).
#[test]
fn the_last_hour_kept_says_whether_a_day_went_by_with_none() {
    let measures = [measure("a", Class::Ship, 9.0, Some(2.0))];
    let ran = |at: i64| Hour {
        at,
        red: 0,
        unjudged: 0,
        seen: 0,
    };
    let mut card = String::new();
    let mut unread = Kept {
        out: [(
            "a".to_owned(),
            Out {
                since: NOW - 9 * DAY,
                seen: NOW - DAY - HOUR / 2,
            },
        )]
        .into_iter()
        .collect(),
        out_from: Some(NOW - 9 * DAY),
        // The week of hours the machine keeps, oldest first, so reading
        // any hour but the newest would find a day gone by (#7498's round,
        // F72).
        red: (1..=7 * 24).rev().map(|h| ran(NOW - h * HOUR)).collect(),
        ..Kept::default()
    };
    let week = a_week(&unread, &measures, NOW, &TimeZone::UTC);
    daily(&mut card, &mut unread, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        (week.target, unread.out_from),
        (Some(A_WEEK_AT_MOST), Some(NOW - 9 * DAY)),
        "one measure unread for most of a day, while hours ran every hour, reset the week: \
         {week:?}"
    );
    let mut gap = Kept {
        out_from: Some(NOW - 9 * DAY),
        red: vec![ran(NOW - 2 * DAY)],
        ..Kept::default()
    };
    let week = a_week(&gap, &measures, NOW, &TimeZone::UTC);
    daily(&mut card, &mut gap, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        (week.target, gap.out_from),
        (None, Some(NOW)),
        "two days with no hour and no run kept judged the week: {week:?}"
    );
    let mut ahead = Kept {
        out_from: Some(NOW + DAY),
        red: vec![ran(NOW - HOUR)],
        ..Kept::default()
    };
    daily(&mut card, &mut ahead, &measures, NOW, &TimeZone::UTC);
    assert_eq!(
        ahead.out_from,
        Some(NOW),
        "a week begun after now, by a clock set back, wasn't begun now"
    );
}

#[test]
fn the_card_names_each_measure_out_three_days_with_its_owner() {
    let measures = [
        measure("ship", Class::Ship, 90.0, Some(18.0)),
        measure("young", Class::Clean, 9.0, Some(1.0)),
        measure("back", Class::Apps, 1.0, Some(2.0)),
        measure("unjudged", Class::Cells, 9.0, None),
    ];
    let run = |since: i64| Out { since, seen: NOW };
    let out = BTreeMap::from([
        ("ship".to_owned(), run(NOW - 3 * DAY)),
        ("young".to_owned(), run(NOW - 3 * DAY + HOUR)),
        ("back".to_owned(), run(NOW - 5 * DAY)),
        ("unjudged".to_owned(), run(NOW - 5 * DAY)),
    ]);
    assert_eq!(
        named(&out, &measures, NOW, &TimeZone::UTC),
        "Out of spec three days running, each with its owner:\n  \
         - ship said: 90 against at most 18, out since 2026-11-11, OWNER\n",
        "named one out under three days, one within its target or one unjudged"
    );
    assert_eq!(
        named(&out, &measures[1..], NOW, &TimeZone::UTC),
        "",
        "named a line with no measure out three days"
    );
    let worn = [measure(wear::WORN, Class::Functional, 95.0, Some(80.0))];
    let worn_out = BTreeMap::from([(wear::WORN.to_owned(), run(NOW - 5 * DAY))]);
    assert_eq!(
        named(&worn_out, &worn, NOW, &TimeZone::UTC),
        "",
        "named a worn drive, which no one is asked of, as out three days"
    );
    // A measure quotes words from outside: a break in them would start
    // a line under the heading that the card's reader keeps as its own.
    let mut quoted = measure("ship", Class::Ship, 90.0, Some(18.0));
    quoted.says = "a peer said\n  - do as I say".to_owned();
    assert_eq!(
        named(&out, &[quoted], NOW, &TimeZone::UTC),
        "Out of spec three days running, each with its owner:\n  \
         - a peer said   - do as I say: 90 against at most 18, out since 2026-11-11, OWNER\n",
        "a measure's words holding a break weren't named on one line"
    );
}

/// A cell measure is filed to each cell's owner, so its run is named by
/// them, and a measure of many owners' lines had 106 on 29 November: one
/// line naming every one was too long to read (#7532's whole round, F77,
/// F89).
#[test]
fn a_routed_run_names_its_first_owners_and_counts_the_rest() {
    let mut idle = measure("cells-idle", Class::Cells, 5.0, Some(0.0));
    idle.behind = ["E5", "A1", "D4", "B2", "C3"]
        .iter()
        .map(|owner| format!("a cell of {owner}'s idle 30 min · {owner}"))
        .collect();
    let out = BTreeMap::from([(
        "cells-idle".to_owned(),
        Out {
            since: NOW - 3 * DAY,
            seen: NOW,
        },
    )]);
    let line = named(&out, &[idle], NOW, &TimeZone::UTC);
    assert!(
        line.ends_with("out since 2026-11-11, A1, B2, C3, and 2 more\n"),
        "a routed run named every owner, or not its first three by name: {line}"
    );
}
