//! The cases of what rows unread hold and for how long: a spell said
//! to the lead, and what was said of each run or merge request, where
//! a row's state or its name doesn't read.

use std::fs;

use serde_json::Value;

use super::queued::{hubbed, rows, standing};
use super::ran::{HEADER, ask, asked};
use super::*;
use crate::fan_out::{merges, runs};

// An ask whose state went unread may be one that waits: with two that
// do it holds the spell of three, where one taken five minutes before
// the read can't have waited ten and holds none.
#[test]
fn a_run_whose_state_went_unread_holds_the_spell_of_three_waiting() {
    let scene = Scene::new();
    let waits = |tag: &str, asker: &str| ask(tag, asker, "waiting", 700, "every room is full");
    let with = |third: String| asked(&[waits("a", "WORK01"), waits("b", "WORK02"), third]);
    let three = with(waits("c", "WORK04"));
    let mut state = State::default();
    let due = runs::lines(&scene.look(NOW), &three, &mut state);
    assert_eq!(told(&due), ["HUBAAA", "LEAD01", "LEAD01"], "{due:?}");
    let stateless = with(ask("c", "WORK04", "-", 700, "-"));
    let blind = runs::lines(&scene.look(NOW + 600), &stateless, &mut state);
    assert!(
        blind.is_empty() && state.runs_waited.is_some(),
        "an ask whose state went unread ended the spell of three: {blind:?}"
    );
    let seen = runs::lines(&scene.look(NOW + 1200), &three, &mut state);
    assert_eq!(
        seen,
        Vec::new(),
        "the spell was said again once the state read anew"
    );
    let lately = with(ask("d", "WORK04", "-", -1500, "-"));
    let fewer = runs::lines(&scene.look(NOW + 1800), &lately, &mut state);
    assert!(
        fewer.is_empty() && state.runs_waited.is_none(),
        "an ask five minutes old, its state unread, held the spell: {fewer:?}"
    );
}

// A hold kept as words, as nothing, or as a time a day ahead, which a
// clock set back leaves: each counts from this read and lasts a day
// from it, not for as long as the clock had been ahead.
#[test]
fn a_hold_kept_as_no_time_or_one_yet_to_come_counts_from_this_read() {
    for kept in [Value::from("soon"), Value::Null, Value::from(NOW + 90_000)] {
        let (mut spell, mut unproven) = (Some(Value::from(NOW - 100)), Some(kept.clone()));
        let did = lapse(&mut spell, &mut unproven, (2, 1), NOW);
        assert_eq!(
            (did, unproven.as_ref().and_then(seconds)),
            (Some(Unproven::Holds), Some(NOW)),
            "a hold kept as {kept} didn't count from this read"
        );
        let later = lapse(&mut spell, &mut unproven, (2, 1), NOW + UNPROVEN);
        assert!(
            later == Some(Unproven::Outlasted) && spell.is_none() && unproven.is_none(),
            "a hold kept as {kept} outlived its day: {later:?} {spell:?} {unproven:?}"
        );
    }
    let (mut unsaid, mut unheld) = (None, None);
    assert_eq!(
        lapse(&mut unsaid, &mut unheld, (2, 1), NOW),
        None,
        "a spell never said was held or ended by rows unread"
    );
    let (mut said, mut fresh) = (Some(Value::from(NOW)), None);
    let fewer = lapse(&mut said, &mut fresh, (1, 1), NOW);
    assert!(
        fewer.is_none() && said.is_none(),
        "a spell with fewer than three possible wasn't ended plainly: {fewer:?} {said:?}"
    );
}

// A row that names no ask may be any of those said, so it holds them
// all, but only a day from the first read that found one: a row that
// never names its ask would else keep every key for good.
#[test]
fn a_run_row_naming_no_ask_holds_what_was_said_a_day_and_no_longer() {
    let scene = Scene::new();
    let named = ask("make", "WORK01", "waiting", 700, "-");
    let road = asked(std::slice::from_ref(&named));
    let mut state = State::default();
    let first = runs::lines(&scene.look(NOW), &road, &mut state);
    assert_eq!(told(&first), ["HUBAAA"], "{first:?}");
    let nameless = asked(&[named.replace("ask-000001-make", "-")]);
    let from = NOW + 600;
    let held = runs::lines(&scene.look(from), &nameless, &mut state);
    let still = runs::lines(&scene.look(from + 86_399), &nameless, &mut state);
    assert!(
        held.is_empty() && still.is_empty() && state.runs.len() == 1,
        "a row naming no ask let go of what was said inside a day: {:?}",
        state.runs
    );
    let ended = runs::lines(&scene.look(from + 86_400), &nameless, &mut state);
    assert!(
        ended.is_empty() && state.runs.is_empty(),
        "a row naming no ask held what was said past a day: {:?}",
        state.runs
    );
    let anew = runs::lines(&scene.look(from + 86_460), &road, &mut state);
    assert!(
        told(&anew) == ["HUBAAA"] && state.runs_nameless.is_none(),
        "an ask let go wasn't said anew once named, or the hold outlived its rows: {anew:?}"
    );
}

// The same of the merge requests' table: a row that names no change
// holds every request said for a day and no longer.
#[test]
fn a_request_row_naming_no_change_holds_what_was_said_a_day_and_no_longer() {
    let scene = Scene::new();
    let hubs = hubbed(&["231"]);
    let named = standing("231", 2500, "0");
    let queue = rows(std::slice::from_ref(&named));
    let mut state = State::default();
    let first = merges::lines(&scene.look(NOW), &queue, &hubs, &mut state);
    assert_eq!(told(&first), ["HUBAAA"], "{first:?}");
    let nameless = rows(&[named.replacen("231", "-", 1)]);
    let from = NOW + 1200;
    let held = merges::lines(&scene.look(from), &nameless, &hubs, &mut state);
    let still = merges::lines(&scene.look(from + 86_399), &nameless, &hubs, &mut state);
    assert!(
        held.is_empty() && still.is_empty() && state.merges.len() == 1,
        "a row naming no change let go of what was said inside a day: {:?}",
        state.merges
    );
    let ended = merges::lines(&scene.look(from + 86_400), &nameless, &hubs, &mut state);
    assert!(
        ended.is_empty() && state.merges.is_empty(),
        "a row naming no change held what was said past a day: {:?}",
        state.merges
    );
    let anew = merges::lines(&scene.look(from + 86_460), &queue, &hubs, &mut state);
    assert!(
        told(&anew) == ["HUBAAA"] && state.merges_nameless.is_none(),
        "a request let go wasn't said anew once named, or the hold outlived its rows: {anew:?}"
    );
}

// A road that renamed its states would read as one with nothing
// waiting, so a state the signal doesn't know is counted on the run's
// own line, apart from one that went unread.
#[test]
fn the_runs_own_line_counts_the_asks_in_a_state_it_doesnt_know() {
    let unit_at = tempfile::tempdir().expect("a folder for the road's table");
    let table_at = unit_at.path().join("ask-runs.state.tsv");
    let road = [
        ask("build", "WORK01", "queued", 700, "-"),
        ask("big", "WORK02", "placed", 700, "-"),
        ask("odd", "WORK03", "-", 700, "-"),
    ]
    .join("\n");
    fs::write(&table_at, format!("{HEADER}\n{road}\n")).expect("the table is written");
    let unit = Asked {
        runs: Some(table_at),
        ..Asked::default()
    };
    let mut state = State::default();
    let look = Scene::new();
    let (due, read_as) = further(&unit, &look.look(NOW), &mut state, Err("unasked"));
    let wanted = "3 runs asked for read, 1 of them with a part unread, 1 in a state it \
                  doesn't know";
    assert!(
        due.is_empty() && read_as.iter().any(|read| read == wanted),
        "the run's line didn't count the unknown state apart, or a line was due: {read_as:?} \
         {due:?}"
    );
}
