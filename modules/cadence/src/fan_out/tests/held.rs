//! The cases of what rows unread hold and for how long: a spell said
//! to the lead, and what was said of each run or merge request, where
//! a row's state or its name doesn't read.

use std::fs;

use serde_json::Value;

use super::queued::{hubbed, rows, standing};
use super::ran::{HEADER, ask, asked, row};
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
    assert_eq!(
        state.noted,
        ["the spell of three runs waiting said to the lead is held by rows with a part unread"],
        "the hold wasn't noted for the run's own line"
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

// Which third row holds the spell of three with two that wait: one
// that may be an ask under the lead, and no stray line, no session
// outside the lead's, and no ask a day old.
#[test]
fn only_a_row_that_may_be_an_ask_under_the_lead_holds_the_spell_of_three() {
    let scene = Scene::new();
    let waits = |tag: &str, asker: &str| ask(tag, asker, "waiting", 700, "-");
    let with = |third: String| asked(&[waits("a", "WORK01"), waits("b", "WORK02"), third]);
    let read_with = |third: String| {
        let mut state = State::default();
        let said = runs::lines(&scene.look(NOW), &with(waits("c", "WORK04")), &mut state);
        let blind = runs::lines(&scene.look(NOW + 600), &with(third), &mut state);
        (said.len(), blind.len(), state.runs_waited.is_some())
    };
    for (third, held, what) in [
        (
            ask("c", "WORK04", "", 700, "-"),
            true,
            "its state left empty",
        ),
        (
            ask("c", "WORK04", "queued", 700, "-"),
            true,
            "a state unknown",
        ),
        (ask("c", "OUTSID", "-", 700, "-"), false, "an asker outside"),
        (ask("c", "-", "-", 700, "-"), false, "no asker and no state"),
        (ask("c", "WORK04", "-", 90_000, "-"), false, "a day gone by"),
    ] {
        assert_eq!(
            read_with(third),
            (3, 0, held),
            "a third row with {what} held the spell of three, or didn't, wrongly"
        );
    }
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
    assert_eq!(
        state.noted,
        ["a day on, 1 of the rows naming nothing let go of what was said of the runs asked for"],
        "the day's running out wasn't noted once, when it did"
    );
    let anew = runs::lines(&scene.look(from + 86_460), &road, &mut state);
    assert_eq!(
        told(&anew),
        ["HUBAAA"],
        "an ask let go wasn't said anew once named: {anew:?}"
    );
    let forgotten = runs::lines(&scene.look(from + 2 * 86_400), &road, &mut state);
    assert!(
        forgotten.is_empty() && state.runs_unnamed.is_empty(),
        "a row's words unfound for a day were kept, or the ask was said twice: {:?}",
        state.runs_unnamed
    );
}

// The day is each row's own: one that never names its ask uses up its
// own, and a row that goes nameless after it still holds what was
// said, where one day for the whole table would let it go. Its day
// over, the first holds nothing at any later read.
#[test]
fn a_run_row_long_nameless_leaves_the_day_of_one_that_goes_nameless_after_it() {
    let scene = Scene::new();
    let stray = ask("stray", "WORK02", "waiting", 700, "-").replace("ask-000001-stray", "-");
    let named = ask("make", "WORK01", "waiting", 700, "-");
    let mut state = State::default();
    let only = asked(std::slice::from_ref(&stray));
    let alone = runs::lines(&scene.look(NOW), &only, &mut state);
    // Found again inside its day, so its words are kept through it.
    let within = runs::lines(&scene.look(NOW + UNPROVEN - 600), &only, &mut state);
    let both = asked(&[stray.clone(), named.clone()]);
    let first = runs::lines(&scene.look(NOW + UNPROVEN), &both, &mut state);
    assert!(
        alone.is_empty() && within.is_empty() && told(&first) == ["HUBAAA"],
        "the stray row was said, or the named ask wasn't: {alone:?} {within:?} {first:?}"
    );
    let blink = asked(&[stray, named.replace("ask-000001-make", "-")]);
    let held = runs::lines(&scene.look(NOW + UNPROVEN + 600), &blink, &mut state);
    assert!(
        held.is_empty() && state.runs.len() == 1,
        "a row a day nameless used up the day of one nameless after it: {:?}",
        state.runs
    );
    let back = runs::lines(&scene.look(NOW + UNPROVEN + 1200), &both, &mut state);
    assert_eq!(
        back,
        Vec::new(),
        "an ask held through its row's blink was said again"
    );
    let left = runs::lines(&scene.look(NOW + UNPROVEN + 1800), &only, &mut state);
    assert!(
        left.is_empty() && state.runs.is_empty(),
        "a row whose day was over held what was said at a later read: {:?}",
        state.runs
    );
}

// An ask said, its state then one the signal doesn't know, as a road
// that names its states anew leaves it: what was said of it is kept,
// it isn't said again once its state is known, and it is let go once
// it is placed.
#[test]
fn an_ask_said_stays_said_while_its_state_is_one_the_signal_doesnt_know() {
    let scene = Scene::new();
    let in_state = |state: &str| asked(&[ask("make", "WORK01", state, 700, "-")]);
    let mut state = State::default();
    let first = runs::lines(&scene.look(NOW), &in_state("waiting"), &mut state);
    assert_eq!(told(&first), ["HUBAAA"], "{first:?}");
    let renamed = runs::lines(&scene.look(NOW + 600), &in_state("pending"), &mut state);
    assert!(
        renamed.is_empty() && state.runs.contains_key("ask-000001-make"),
        "an ask in a state unknown was said, or what was said of it let go: {renamed:?} {:?}",
        state.runs
    );
    let known = runs::lines(&scene.look(NOW + 1200), &in_state("waiting"), &mut state);
    assert_eq!(
        known,
        Vec::new(),
        "an ask was said again once its state was known anew"
    );
    let placed = runs::lines(&scene.look(NOW + 1800), &in_state("placed"), &mut state);
    assert!(
        placed.is_empty() && state.runs.is_empty(),
        "an ask placed was said, or kept: {placed:?} {:?}",
        state.runs
    );
}

// A row's words that come and go keep the day they began with; ones
// back after a day unfound begin a day anew; a day's running out is
// counted once, and not at a read where another row still holds; and
// words kept as no time that reads are forgotten.
#[test]
fn words_that_come_and_go_keep_their_day_and_ones_a_day_unfound_begin_anew() {
    let mut found = BTreeMap::new();
    let mut read = |words: &[&str], now: i64| {
        let unnamed = words.iter().map(|word| (*word).to_owned());
        holds_all(&mut found, unnamed, now)
    };
    let half = NOW + UNPROVEN / 2;
    let second = NOW + UNPROVEN + 600;
    for (words, now, wanted, what) in [
        (
            &["stray"][..],
            NOW,
            (true, 0),
            "words first found held nothing",
        ),
        (
            &[][..],
            NOW + 600,
            (false, 0),
            "no row held, or a day ran out",
        ),
        (
            &["stray"][..],
            half,
            (true, 0),
            "words back inside their day",
        ),
        (
            &["stray"][..],
            NOW + UNPROVEN,
            (false, 1),
            "words that came and went began a day anew",
        ),
        (
            &["stray", "fresh"][..],
            second,
            (true, 0),
            "a day's running out was counted twice",
        ),
        (
            &["fresh"][..],
            second + UNPROVEN / 2,
            (true, 0),
            "words found again inside their day held nothing",
        ),
        // The day of `fresh` runs out at this read, where `late` holds.
        (
            &["fresh", "late"][..],
            second + UNPROVEN,
            (true, 0),
            "a day's running out was counted beside a row that holds",
        ),
        (
            &["stray"][..],
            NOW + 4 * UNPROVEN,
            (true, 0),
            "words a day unfound didn't begin anew",
        ),
    ] {
        assert_eq!(read(words, now), wanted, "{what}");
    }
    found.insert("odd".to_owned(), Value::from("soon"));
    let (holds, ran_out) = holds_all(&mut found, std::iter::empty(), NOW + 4 * UNPROVEN);
    assert!(
        !holds && ran_out == 0 && found.len() == 1 && found.contains_key("stray"),
        "words kept as no time were kept, or held: {found:?}"
    );
}

// What a row naming nothing holds is what was said under a week ago:
// a table that gains such a row each day would else hold every key
// ever said.
#[test]
fn a_row_naming_no_ask_holds_only_what_was_said_under_a_week_ago() {
    let scene = Scene::new();
    let named = ask("make", "WORK01", "waiting", 700, "-");
    let mut state = State::default();
    let road = asked(std::slice::from_ref(&named));
    let first = runs::lines(&scene.look(NOW), &road, &mut state);
    assert_eq!(told(&first), ["HUBAAA"], "{first:?}");
    let nameless = asked(&[named.replace("ask-000001-make", "-")]);
    let week = 7 * UNPROVEN;
    let inside = runs::lines(&scene.look(NOW + week - 1), &nameless, &mut state);
    assert!(
        inside.is_empty() && state.runs.len() == 1,
        "a row naming no ask let go of what was said inside a week: {:?}",
        state.runs
    );
    // Found a second before, its day still runs: the week alone ends
    // what it holds.
    let past = runs::lines(&scene.look(NOW + week), &nameless, &mut state);
    assert!(
        past.is_empty() && state.runs.is_empty() && state.runs_unnamed.len() == 1,
        "a row naming no ask, inside its day, held what was said a week before: {:?}",
        state.runs
    );
}

// The week bounds the requests' table too: a row naming no change,
// found a week after a request was said, holds nothing of it.
#[test]
fn a_request_row_naming_no_change_holds_only_what_was_said_under_a_week_ago() {
    let (scene, mut state) = (Scene::new(), State::default());
    let request = standing("417", 3000, "0");
    let hubs = hubbed(&["417"]);
    let said = merges::lines(
        &scene.look(NOW),
        &rows(std::slice::from_ref(&request)),
        &hubs,
        &mut state,
    );
    assert_eq!(told(&said), ["HUBAAA"], "{said:?}");
    let unnamed = rows(&[request.replacen("417", "-", 1)]);
    let before = NOW + HELD_AT_MOST - 1;
    let inside = merges::lines(&scene.look(before), &unnamed, &hubs, &mut state);
    assert!(
        inside.is_empty() && state.merges.len() == 1,
        "a row naming no change let go of a request said inside a week: {:?}",
        state.merges
    );
    // The row was found a second before, so only the week has run out.
    let after = NOW + HELD_AT_MOST;
    let past = merges::lines(&scene.look(after), &unnamed, &hubs, &mut state);
    assert!(
        past.is_empty() && state.merges.is_empty() && state.merges_unnamed.len() == 1,
        "a row naming no change, inside its day, held a request said a week before: {:?}",
        state.merges
    );
}

// A why said to the lead is held through a read that leaves a row
// unjudged for a day from the last read that found a run refused for
// it, and only by a row that may be an ask under the lead refused for
// it: one that waits, one asked from outside, or one whose own why
// reads as another holds none. A kept time yet to come, as a clock set
// back leaves one, counts from this read.
#[test]
fn a_why_said_is_held_a_day_by_a_row_that_may_be_a_refused_ask_under_the_lead() {
    let scene = Scene::new();
    let why = "bundle 000001 is not in the store";
    let stand = |state: &str| {
        let each = [("a", "WORK01"), ("b", "WORK02"), ("c", "WORK04")]
            .map(|(tag, asker)| ask(tag, asker, state, 120, why));
        asked(&each)
    };
    let mut state = State::default();
    let due = runs::lines(&scene.look(NOW), &stand("refused"), &mut state);
    assert_eq!(told(&due), ["HUBAAA", "LEAD01", "LEAD01"], "{due:?}");
    let inside = runs::lines(&scene.look(NOW + UNPROVEN - 1), &stand("-"), &mut state);
    assert!(
        inside.is_empty() && state.runs_refused_for.len() == 1,
        "a why said was let go inside a day of states unread: {inside:?} {:?}",
        state.runs_refused_for
    );
    let past = runs::lines(&scene.look(NOW + UNPROVEN), &stand("-"), &mut state);
    assert!(
        past.is_empty() && state.runs_refused_for.is_empty(),
        "a why said was held past a day of states unread: {past:?} {:?}",
        state.runs_refused_for
    );
    let ahead = Value::from(NOW + 90_000);
    state.runs_refused_for.insert(why.to_owned(), ahead);
    let set_back = runs::lines(&scene.look(NOW), &stand("-"), &mut state);
    assert_eq!(
        state.runs_refused_for.get(why).and_then(seconds),
        Some(NOW),
        "a why kept at a time yet to come didn't count from this read: {set_back:?}"
    );
    // A row whose asker went unread with its state may be one of them.
    let nobodys = asked(&[ask("q", "-", "-", 120, "-")]);
    let no_asker = runs::lines(&scene.look(NOW + 300), &nobodys, &mut state);
    assert!(
        no_asker.is_empty() && state.runs_refused_for.contains_key(why),
        "a row with no asker and no state that read let go of a why said: {no_asker:?}"
    );
    let cannot = asked(&[
        row("a", "WORK01", "waiting", "-", "-", why),
        ask("z", "OUTSID", "-", 120, why),
        ask("r", "WORK02", "-", 120, "no room takes 64 cores"),
    ]);
    let neither = runs::lines(&scene.look(NOW + 600), &cannot, &mut state);
    assert!(
        neither.is_empty() && state.runs_refused_for.is_empty(),
        "a row that waits, is asked from outside or has another why held a why said: \
         {neither:?} {:?}",
        state.runs_refused_for
    );
    // One row that may be refused for it holds it, whatever the rows
    // beside it read as: here one whose why went unread, with another's.
    let said_again = Value::from(NOW + 600);
    state.runs_refused_for.insert(why.to_owned(), said_again);
    let mixed = asked(&[
        ask("r", "WORK02", "-", 120, "no room takes 64 cores"),
        ask("q", "WORK01", "-", 120, "-"),
    ]);
    let one_holds = runs::lines(&scene.look(NOW + 900), &mixed, &mut state);
    assert!(
        one_holds.is_empty() && state.runs_refused_for.contains_key(why),
        "a row whose why went unread, beside one with another why, let go of a why said: \
         {one_holds:?}"
    );
}

// A kept time is whatever the state's file holds. One too far off to
// count from is no fault of the run's: it is the longest ago there
// is, and holds nothing.
#[test]
fn a_kept_time_too_far_off_to_count_from_holds_nothing() {
    let far = Value::from(i64::MIN);
    assert!(
        !holdable(&far, NOW) && elapsed(NOW, i64::MIN) == i64::MAX,
        "a key said at a time past counting from was one a nameless row may hold"
    );
    let (mut spell, mut unproven) = (Some(Value::from(NOW - 60)), Some(far.clone()));
    assert_eq!(
        lapse(&mut spell, &mut unproven, (2, 1), NOW),
        Some(Unproven::Outlasted),
        "a hold kept since a time past counting from didn't end"
    );
    let first_met = Value::from(vec![i64::MIN, NOW]);
    let mut found = BTreeMap::from([("words".to_owned(), first_met)]);
    let nameless = std::iter::once("words".to_owned());
    assert_eq!(
        holds_all(&mut found, nameless, NOW),
        (false, 0),
        "words first found at a time past counting from held what was said"
    );
    // Words last found then are forgotten, and begin a day anew.
    let last_far = Value::from(vec![NOW - 90_000, i64::MIN]);
    let mut anew = BTreeMap::from([("words".to_owned(), last_far)]);
    let again = holds_all(&mut anew, std::iter::once("words".to_owned()), NOW);
    assert!(
        again == (true, 0) && anew["words"] == Value::from(vec![NOW, NOW]),
        "words last found at a time past counting from kept the day they began with: {anew:?}"
    );
    let scene = Scene::new();
    let why = "no room takes 96 cores";
    let mut state = State::default();
    state.runs_refused_for.insert(why.to_owned(), far);
    let unjudged = asked(&[ask("q", "WORK01", "-", 120, "-")]);
    let due = runs::lines(&scene.look(NOW), &unjudged, &mut state);
    assert!(
        due.is_empty() && state.runs_refused_for.is_empty(),
        "a why last found at a time past counting from was held: {due:?}"
    );
}

// A key kept as said at a time yet to come, as a clock set back leaves
// one, is said at this read: a row naming nothing would else hold it
// for as long past the week as the clock had been ahead.
#[test]
fn a_key_said_at_a_time_yet_to_come_is_held_as_said_at_this_read() {
    let scene = Scene::new();
    let mut state = State::default();
    for said in [&mut state.runs, &mut state.merges] {
        said.insert("a key said".to_owned(), Value::from(NOW + 90_000));
    }
    let run = ask("lone", "WORK03", "waiting", 800, "-").replace("ask-000001-lone", "-");
    let of_runs = runs::lines(&scene.look(NOW), &asked(&[run]), &mut state);
    let request = standing("508", 2600, "0").replacen("508", "-", 1);
    let hubs = hubbed(&["508"]);
    let of_requests = merges::lines(&scene.look(NOW), &rows(&[request]), &hubs, &mut state);
    assert!(
        of_runs.is_empty() && of_requests.is_empty(),
        "a row naming nothing was said: {of_runs:?} {of_requests:?}"
    );
    for (keys, table) in [(&state.runs, "runs"), (&state.merges, "merge requests")] {
        let said_at: Vec<Option<i64>> = keys.values().map(seconds).collect();
        assert_eq!(
            said_at,
            [Some(NOW)],
            "a key of the {table} said at a time yet to come wasn't made this read's"
        );
    }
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
    let ran_out = "a day on, 1 of the rows naming nothing let go of what was said of the merge \
                   requests";
    assert_eq!(state.noted, [ran_out], "the day's running out wasn't noted");
    let anew = merges::lines(&scene.look(from + 86_460), &queue, &hubs, &mut state);
    let later = merges::lines(&scene.look(from + 2 * 86_400), &queue, &hubs, &mut state);
    assert!(
        told(&anew) == ["HUBAAA"] && later.is_empty() && state.merges_unnamed.is_empty(),
        "a request let go wasn't said anew once named, or its row's words were kept: {anew:?} \
         {:?}",
        state.merges_unnamed
    );
}

// The same of the requests' table, whose rows are known by their
// branch, when they were asked and the head they were asked at.
#[test]
fn a_request_row_long_nameless_leaves_the_day_of_one_nameless_after_it() {
    let scene = Scene::new();
    let hubs = hubbed(&["231"]);
    let (stray, named) = (standing("77", 2500, "0"), standing("231", 2500, "0"));
    let stray = stray.replacen("77", "-", 1);
    let queue = rows(&[stray.clone(), named.clone()]);
    let mut state = State::default();
    let lone = rows(std::slice::from_ref(&stray));
    let alone = merges::lines(&scene.look(NOW), &lone, &hubs, &mut state);
    // Found half a day on, so its words are kept through its day.
    let midway = merges::lines(&scene.look(NOW + UNPROVEN / 2), &lone, &hubs, &mut state);
    let first = merges::lines(&scene.look(NOW + UNPROVEN), &queue, &hubs, &mut state);
    assert!(
        alone.is_empty() && midway.is_empty() && told(&first) == ["HUBAAA"],
        "the stray row was said, or the named request wasn't: {alone:?} {midway:?} {first:?}"
    );
    let blink = rows(&[stray, named.replacen("231", "-", 1)]);
    let held = merges::lines(&scene.look(NOW + UNPROVEN + 600), &blink, &hubs, &mut state);
    let back = merges::lines(
        &scene.look(NOW + UNPROVEN + 1200),
        &queue,
        &hubs,
        &mut state,
    );
    assert!(
        held.is_empty() && back.is_empty() && state.merges.len() == 1,
        "a row a day nameless used up the day of one nameless after it: {held:?} {back:?}"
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
    // What the rows' readers noted goes on the same line, and is taken.
    let mut state = State {
        noted: vec!["a spell is held".to_owned()],
        ..State::default()
    };
    let look = Scene::new();
    let (due, read_as) = further(&unit, &look.look(NOW), &mut state, Err("unasked"));
    assert!(
        read_as.last().is_some_and(|last| last == "a spell is held") && state.noted.is_empty(),
        "what was noted didn't end the run's line, or was kept: {read_as:?}"
    );
    let wanted = "3 runs asked for read, 1 of them with a part unread, 1 in a state it \
                  doesn't know";
    assert!(
        due.is_empty() && read_as.iter().any(|read| read == wanted),
        "the run's line didn't count the unknown state apart, or a line was due: {read_as:?} \
         {due:?}"
    );
}
