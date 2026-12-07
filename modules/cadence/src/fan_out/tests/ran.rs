//! The cases of the runs asked of a run road: which ask costs its
//! asker, whom each is told to, and how the road's table is read.

use std::fs;

use super::*;
use crate::fan_out::copies::{self, table};
use crate::fan_out::runs::{lines, record, unjudged_of};

pub(super) const HEADER: &str = "set\tfrom\ttag\tasker\tcores\tmemory\talone\tbundle\truns\t\
                                 asked\tstate\troom\tsince\ttold\thop\tdone\twhy";

/// An ask of `asker` for 8 cores and 16 of memory, named by `tag`,
/// with `taken` (its `asked`) and `since` as the table holds them, in
/// `state`, with the road's `why`.
pub(super) fn row(
    tag: &str,
    asker: &str,
    state: &str,
    taken: &str,
    since: &str,
    why: &str,
) -> String {
    format!(
        "ask-000001-{tag}\t000001\t{tag}\t{asker}\t8\t16\t0\t0\t1\t{taken}\t{state}\t-\t\
         {since}\t0\t0\t0\t{why}"
    )
}

/// An ask taken `ago` seconds before [`NOW`] and in `state` since.
pub(super) fn ask(tag: &str, asker: &str, state: &str, ago: i64, why: &str) -> String {
    row(tag, asker, state, &at(ago), &at(ago), why)
}

pub(super) fn asked(asks: &[String]) -> Vec<copies::Row> {
    table(&format!("{HEADER}\n{}\n", asks.join("\n")), "set").expect("the road's table reads")
}

#[test]
fn a_run_waiting_ten_minutes_for_a_room_is_said_once_to_the_session_leading_its_asker() {
    let mut scene = Scene::new();
    let road = asked(&[
        ask(
            "build",
            "WORK01",
            "waiting",
            700,
            "no room has 8 cores free",
        ),
        ask("soon", "WORK02", "waiting", 300, "-"),
        ask("going", "WORK03", "running", 5000, "-"),
        ask("over", "WORK03", "ended", 5000, "rc=0"),
        ask("far", "OUTSID", "waiting", 700, "-"),
    ]);
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &road, &mut state);
    assert_eq!(
        told(&due),
        ["HUBAAA"],
        "with no keeper of runs, an ask from outside the lead's sessions was told: {due:?}"
    );
    assert!(
        due[0].text.contains(
            "now, 1: ask-000001-build, asked by WORK01 for 8 cores and 16 GiB, has waited 11 \
             min for a room (no room has 8 cores free)."
        ) && due[0]
            .text
            .contains("work that doesn't stand on the run goes on"),
        "{}",
        due[0].text
    );
    assert_eq!(
        state.runs.len(),
        1,
        "an ask told to nobody was kept as said: {:?}",
        state.runs
    );
    // Ten minutes on, the one that had waited five is due, and the one
    // said before isn't said again.
    let later = lines(&scene.look(NOW + 600), &road, &mut state);
    assert_eq!(told(&later), ["HUBAAA"], "{later:?}");
    assert!(
        later[0]
            .text
            .contains("ask-000001-soon, asked by WORK02 for 8 cores and 16 GiB, has waited 15")
            && later[0].text.contains("(the road gives no why)")
            && !later[0].text.contains("ask-000001-build"),
        "{}",
        later[0].text
    );
    for other in ["ask-000001-going", "ask-000001-over", "ask-000001-far"] {
        assert!(
            !later[0].text.contains(other),
            "one running, ended, or asked from outside was said: {}",
            later[0].text
        );
    }
    // With a keeper of runs, the ask from outside is the keeper's.
    scene
        .who
        .keepers
        .insert("runs".to_owned(), "ROAD01".to_owned());
    let kept = lines(&scene.look(NOW + 1200), &road, &mut state);
    assert_eq!(told(&kept), ["ROAD01"], "{kept:?}");
    assert!(
        kept[0]
            .text
            .contains("now, 1: ask-000001-far, asked by OUTSID"),
        "{}",
        kept[0].text
    );
    // Once placed it costs nothing, and is kept as said no more.
    let placed = asked(&[ask("build", "WORK01", "placed", 700, "-")]);
    let after = lines(&scene.look(NOW + 1800), &placed, &mut state);
    assert_eq!(after, Vec::new(), "an ask placed on a room was said");
    assert!(
        state.runs.is_empty(),
        "asks gone from waiting stayed kept: {:?}",
        state.runs
    );
}

#[test]
fn a_run_refused_is_said_once_with_its_why_though_its_wait_was_said_before() {
    let scene = Scene::new();
    let waits = asked(&[ask("big", "WORK01", "waiting", 700, "no room has 64 cores")]);
    let mut state = State::default();
    let first = lines(&scene.look(NOW), &waits, &mut state);
    assert_eq!(told(&first), ["HUBAAA"], "{first:?}");
    let refused = asked(&[
        ask(
            "big",
            "WORK01",
            "refused",
            900,
            "64 cores is more than any room has",
        ),
        ask("hubs", "HUBAAA", "refused", 60, "no such bundle"),
        ask("mine", "LEAD01", "refused", 60, "-"),
    ]);
    let due = lines(&scene.look(NOW + 600), &refused, &mut state);
    assert_eq!(
        told(&due),
        ["HUBAAA", "LEAD01"],
        "a hub's own ask, or the lead's, went to another than the lead: {due:?}"
    );
    assert!(
        line_to(&due, "HUBAAA").contains(
            "now, 1: ask-000001-big, asked by WORK01 for 8 cores and 16 GiB, was refused (64 \
             cores is more than any room has)."
        ) && line_to(&due, "HUBAAA").contains("mend what its words name and ask again"),
        "{}",
        line_to(&due, "HUBAAA")
    );
    assert!(
        line_to(&due, "LEAD01").contains(
            "now, 2: ask-000001-hubs, asked by HUBAAA for 8 cores and 16 GiB, was refused (no \
             such bundle); ask-000001-mine, asked by LEAD01 for 8 cores and 16 GiB, was refused \
             (the road gives no why)."
        ),
        "{}",
        line_to(&due, "LEAD01")
    );
    let again = lines(&scene.look(NOW + 1200), &refused, &mut state);
    assert_eq!(again, Vec::new(), "a refusal already said was said again");
}

#[test]
fn a_refusal_a_day_old_is_left_and_a_row_whose_time_doesnt_read_is_counted_not_said() {
    let scene = Scene::new();
    let secs = (NOW - 700).to_string();
    let road = asked(&[
        ask("old", "WORK01", "refused", 90_000, "no such bundle"),
        // Refused by when it came to be so, not by when it was asked.
        row("late", "WORK01", "refused", &at(90_000), &at(700), "-"),
        row("stale", "WORK01", "refused", &at(700), &at(90_000), "-"),
        // With no time since, by when it was asked.
        row("bare", "WORK02", "refused", &at(700), "-", "-"),
        row("ahead", "WORK01", "refused", &at(-600), &at(-600), "-"),
        // A count of seconds is no time the road writes.
        row("secs", "WORK02", "waiting", &secs, &secs, "-"),
        row("odd", "WORK01", "refused", "yesterday", "yesterday", "-"),
        row("going", "WORK01", "running", "yesterday", "yesterday", "-"),
    ]);
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &road, &mut state);
    assert_eq!(told(&due), ["HUBAAA"], "{due:?}");
    assert!(
        due[0]
            .text
            .contains("now, 2: ask-000001-late, asked by WORK01")
            && due[0].text.contains("; ask-000001-bare, asked by WORK02"),
        "a refusal a day old or yet to come, or a row with no time that reads, was said, or \
         one refused within the day went unsaid: {}",
        due[0].text
    );
    assert_eq!(
        unjudged_of(&road),
        3,
        "the rows that wait or were refused with a time unread weren't counted as they are"
    );
}

// Every part of it read, a refusal a day old is kept as said no more:
// only a part unread holds what was said.
#[test]
fn a_refusal_read_whole_is_let_go_once_it_is_a_day_old() {
    let scene = Scene::new();
    let road = asked(&[ask("big", "WORK02", "refused", 700, "-")]);
    let mut state = State::default();
    let first = lines(&scene.look(NOW), &road, &mut state);
    assert!(
        told(&first) == ["HUBAAA"] && state.runs.len() == 1,
        "a refusal went unsaid or unkept: {first:?}"
    );
    let later = lines(&scene.look(NOW + 86_400), &road, &mut state);
    assert!(
        later.is_empty() && state.runs.is_empty(),
        "a refusal a day old, every part of it read, stayed kept: {:?}",
        state.runs
    );
}

// An ask's state, or the name it is kept by, unread for one read: a
// row with no state holds both of its ask's keys, and one that names
// no ask may be any of them. Each is counted for the run's own line.
#[test]
fn an_ask_said_stays_said_while_its_state_or_its_name_goes_unread() {
    let scene = Scene::new();
    let road = asked(&[
        ask("make", "WORK01", "waiting", 700, "-"),
        ask("huge", "WORK02", "refused", 700, "-"),
    ]);
    let mut state = State::default();
    let first = lines(&scene.look(NOW), &road, &mut state);
    assert!(
        told(&first) == ["HUBAAA"] && state.runs.len() == 2,
        "the ask that waits and the one refused weren't both said to the hub: {first:?}"
    );
    let stateless = asked(&[
        ask("make", "WORK01", "-", 700, "-"),
        ask("huge", "WORK02", "-", 700, "-"),
    ]);
    let nameless = asked(&[
        ask("make", "WORK01", "waiting", 700, "-").replace("ask-000001-make", "-"),
        ask("huge", "WORK02", "refused", 700, "-").replace("ask-000001-huge", "-"),
    ]);
    assert_eq!(
        (
            unjudged_of(&road),
            unjudged_of(&stateless),
            unjudged_of(&nameless)
        ),
        (0, 2, 2),
        "the rows with a state or a name unread weren't counted as they are"
    );
    let blind = lines(&scene.look(NOW + 600), &stateless, &mut state);
    let dark = lines(&scene.look(NOW + 1200), &nameless, &mut state);
    let seen = lines(&scene.look(NOW + 1800), &road, &mut state);
    assert_eq!(
        (blind, dark, seen),
        (Vec::new(), Vec::new(), Vec::new()),
        "an ask said before was said again once its state or its name read anew"
    );
}

// What the run says of its own read on stderr counts the rows a part
// of which went unread.
#[test]
fn the_runs_own_line_counts_the_asks_with_a_part_unread() {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("ask-runs.state.tsv");
    let asks = [
        ask("build", "WORK01", "waiting", 700, "-"),
        row("big", "WORK02", "refused", &at(700), "-", "-"),
    ];
    fs::write(&path, format!("{HEADER}\n{}\n", asks.join("\n"))).expect("the road's table");
    let unit = Asked {
        runs: Some(path),
        ..Asked::default()
    };
    let scene = Scene::new();
    let mut state = State::default();
    let (_, read_as) = further(&unit, &scene.look(NOW), &mut state, Err("unasked"));
    assert!(
        read_as
            .iter()
            .any(|read| read == "2 runs asked for read, 1 of them with a part unread"),
        "the run's line didn't count the ask with a part unread: {read_as:?}"
    );
}

#[test]
fn a_row_whose_time_went_unread_for_one_read_keeps_what_was_said_of_it() {
    let scene = Scene::new();
    let road = asked(&[
        ask("build", "WORK01", "waiting", 700, "-"),
        ask("big", "WORK02", "refused", 700, "-"),
    ]);
    let mut state = State::default();
    let first = lines(&scene.look(NOW), &road, &mut state);
    assert_eq!(told(&first), ["HUBAAA"], "{first:?}");
    assert_eq!(
        state.runs.len(),
        2,
        "the ask that waits and the one refused weren't both said: {:?}",
        state.runs
    );
    let unread = asked(&[
        row("build", "WORK01", "waiting", "-", "-", "-"),
        row("big", "WORK02", "refused", "-", "-", "-"),
    ]);
    let blind = lines(&scene.look(NOW + 600), &unread, &mut state);
    let seen = lines(&scene.look(NOW + 1200), &road, &mut state);
    assert_eq!(
        (blind, seen),
        (Vec::new(), Vec::new()),
        "an ask said before was said again once its time read anew"
    );
}

// An ask's asker, or a refusal's `since`, unread for one read: by when
// it was asked the refusal is a day old, and neither is let go.
#[test]
fn an_ask_said_stays_said_while_its_asker_or_a_refusals_since_goes_unread() {
    let scene = Scene::new();
    let road = asked(&[
        ask("build", "WORK01", "waiting", 700, "-"),
        row("big", "WORK02", "refused", &at(90_000), &at(700), "-"),
    ]);
    let mut state = State::default();
    let first = lines(&scene.look(NOW), &road, &mut state);
    assert!(
        told(&first) == ["HUBAAA"] && state.runs.len() == 2,
        "the ask that waits and the one refused weren't both said to the hub: {first:?}"
    );
    let unread = asked(&[
        row("build", "-", "waiting", &at(700), &at(700), "-"),
        row("big", "WORK02", "refused", &at(90_000), "-", "-"),
    ]);
    let blind = lines(&scene.look(NOW + 600), &unread, &mut state);
    let seen = lines(&scene.look(NOW + 1200), &road, &mut state);
    assert_eq!(
        (blind, seen),
        (Vec::new(), Vec::new()),
        "an ask said before was said again once its asker or its since read anew"
    );
}

// A spell over a day old isn't ended by one read gone blind: rows
// unread hold it a day from the first read that left it to them, and
// no longer. One asked from outside the lead's sessions, or refused,
// holds none.
#[test]
fn rows_unread_alone_hold_the_spell_of_three_waiting_a_day_and_no_longer() {
    let scene = Scene::new();
    let waits = |tag: &str, asker: &str| ask(tag, asker, "waiting", 700, "every room is full");
    let three = asked(&[
        waits("a", "WORK01"),
        waits("b", "WORK02"),
        waits("c", "WORK04"),
    ]);
    let stuck = asked(&[
        waits("a", "WORK01"),
        waits("b", "WORK02"),
        row("c", "WORK04", "waiting", "-", "-", "-"),
    ]);
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &three, &mut state);
    assert_eq!(told(&due), ["HUBAAA", "LEAD01", "LEAD01"], "{due:?}");
    // Two days into the spell, one read gone blind, then all three read.
    let blind = lines(&scene.look(NOW + 172_800), &stuck, &mut state);
    let seen = lines(&scene.look(NOW + 173_400), &three, &mut state);
    assert!(
        blind.is_empty() && seen.is_empty() && state.runs_unproven.is_none(),
        "a spell over a day old was said again after one read gone blind, or the hold \
         outlived that read: {blind:?} {seen:?}"
    );
    let base = NOW + 174_000;
    let held = lines(&scene.look(base), &stuck, &mut state);
    let still = lines(&scene.look(base + 86_399), &stuck, &mut state);
    assert!(
        held.is_empty() && still.is_empty() && state.runs_waited.is_some(),
        "a row unread under a day ended the spell, or a line was due: {held:?} {still:?}"
    );
    let ended = lines(&scene.look(base + 86_400), &stuck, &mut state);
    assert!(
        ended.is_empty() && state.runs_waited.is_none() && state.runs_unproven.is_none(),
        "a row that never reads held the spell past a day: {ended:?}"
    );
    let anew = lines(&scene.look(base + 86_460), &three, &mut state);
    assert_eq!(
        told(&anew),
        ["LEAD01"],
        "three waiting a day on went unsaid, or an ask said before was said again: {anew:?}"
    );
    let apart = asked(&[
        waits("a", "WORK01"),
        waits("b", "WORK02"),
        row("c", "OUTSID", "waiting", "-", "-", "-"),
        row("d", "WORK04", "refused", "-", "-", "-"),
    ]);
    let fewer = lines(&scene.look(base + 86_520), &apart, &mut state);
    assert!(
        fewer.is_empty() && state.runs_waited.is_none(),
        "a row from outside the lead's sessions, or one refused, held the spell: {fewer:?}"
    );
}

// A waiting ask whose asker went unread may be one of the lead's three:
// it holds the spell, where one asked five minutes ago doesn't.
#[test]
fn a_waiting_ask_with_its_asker_unread_holds_the_spell_unless_asked_lately() {
    let scene = Scene::new();
    let waits = |tag: &str, asker: &str| ask(tag, asker, "waiting", 700, "every room is full");
    let with = |third: String| asked(&[waits("a", "WORK01"), waits("b", "WORK02"), third]);
    let three = with(waits("c", "WORK04"));
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &three, &mut state);
    assert_eq!(told(&due), ["HUBAAA", "LEAD01", "LEAD01"], "{due:?}");
    let blind = lines(&scene.look(NOW + 600), &with(waits("c", "-")), &mut state);
    assert!(
        blind.is_empty() && state.runs_waited.is_some(),
        "an ask that waits with its asker unread ended the spell: {blind:?}"
    );
    let seen = lines(&scene.look(NOW + 1200), &three, &mut state);
    assert_eq!(
        seen,
        Vec::new(),
        "the spell was said again once the asker read anew"
    );
    // Asked five minutes before this read, it can't have waited ten.
    let lately = with(ask("d", "-", "waiting", -1500, "-"));
    let fewer = lines(&scene.look(NOW + 1800), &lately, &mut state);
    assert!(
        fewer.is_empty() && state.runs_waited.is_none(),
        "an ask five minutes old, its asker unread, held the spell: {fewer:?}"
    );
}

#[test]
fn three_runs_waiting_under_the_lead_are_said_to_it_once_while_three_wait() {
    let scene = Scene::new();
    let waiting = |tags: &[(&str, &str)]| {
        let each: Vec<String> = tags
            .iter()
            .map(|(tag, asker)| ask(tag, asker, "waiting", 700, "every room is full"))
            .collect();
        asked(&each)
    };
    let three = waiting(&[
        ("a", "WORK01"),
        ("b", "WORK02"),
        ("c", "WORK04"),
        ("z", "OUTSID"),
    ]);
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &three, &mut state);
    assert_eq!(told(&due), ["HUBAAA", "LEAD01", "LEAD01"], "{due:?}");
    let leads = &due[2].text;
    assert!(
        leads.contains(
            "3 runs asked under you have waited ten minutes or more for a room: ask-000001-a, \
             asked by WORK01 for 8 cores and 16 GiB, has waited 11 min for a room (every room \
             is full); ask-000001-b,"
        ) && leads.contains("so the road's keeper and ROOMS1, who keeps the rooms, are the")
            && !leads.contains("ask-000001-z"),
        "{leads}"
    );
    let again = lines(&scene.look(NOW + 600), &three, &mut state);
    assert_eq!(
        again,
        Vec::new(),
        "the spell of three waiting was said twice"
    );
    // One's time unread for a read: it may wait still, so the spell
    // holds and isn't said again once it reads anew.
    let unread = asked(&[
        ask("a", "WORK01", "waiting", 700, "every room is full"),
        ask("b", "WORK02", "waiting", 700, "every room is full"),
        row("c", "WORK04", "waiting", "-", "-", "-"),
    ]);
    let blind = lines(&scene.look(NOW + 660), &unread, &mut state);
    let seen = lines(&scene.look(NOW + 720), &three, &mut state);
    assert_eq!(
        (blind, seen),
        (Vec::new(), Vec::new()),
        "a spell said was said again after a read that left one's time unread"
    );
    let two = waiting(&[("a", "WORK01"), ("b", "WORK02")]);
    let fewer = lines(&scene.look(NOW + 1200), &two, &mut state);
    assert_eq!(fewer, Vec::new(), "two waiting were said to the lead");
    let anew = lines(&scene.look(NOW + 1800), &three, &mut state);
    assert_eq!(
        told(&anew),
        ["LEAD01", "LEAD01"],
        "a spell begun again went unsaid, or an ask said before was said again: {anew:?}"
    );
}

#[test]
fn the_roads_table_is_read_as_it_stands_and_a_row_naming_no_asker_costs_no_one() {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("ask-runs.state.tsv");
    assert_eq!(record(&path), Ok(None), "no table yet");
    let rows = [
        ask("build", "WORK01", "waiting", 700, "no room free"),
        ask("lost", "-", "waiting", 700, "-"),
    ];
    fs::write(&path, format!("{HEADER}\n{}\n", rows.join("\n"))).expect("the table");
    let read = record(&path)
        .expect("the table reads")
        .expect("a table there");
    assert_eq!(read.len(), 2, "a row of the table went unread: {read:?}");
    let scene = Scene::new();
    let due = lines(&scene.look(NOW), &read, &mut State::default());
    assert_eq!(
        told(&due),
        ["HUBAAA"],
        "a row naming no asker was told: {due:?}"
    );
    fs::write(&path, "the placer: no state yet\n").expect("another's words");
    assert_eq!(
        record(&path),
        Err("it opens with no header row but: the placer: no state yet".to_owned()),
        "words that are no table were read as one"
    );
}

// One why that refused the runs of three sessions under the lead is
// one thing costing them all, which no asker's own line shows: the
// lead hears of it once while a run stands refused for it, through a
// read that leaves every state unread and through a fall to two
// sessions and a rise to three again, and anew once none had.
#[test]
fn one_why_refusing_the_runs_of_three_sessions_is_said_once_to_the_lead() {
    let scene = Scene::new();
    let why = "bundle 000001 is not in the store";
    let stand = |state: &str, askers: &[(&str, &str)]| {
        let each: Vec<String> = askers
            .iter()
            .map(|(tag, asker)| ask(tag, asker, state, 120, why))
            .collect();
        asked(&each)
    };
    // Two sessions under the lead, one of them twice, and one outside.
    let two = [
        ("a", "WORK01"),
        ("b", "WORK02"),
        ("d", "WORK02"),
        ("z", "OUTSID"),
    ];
    let mut three = two.to_vec();
    three.push(("c", "WORK04"));
    let mut state = State::default();
    let few = lines(&scene.look(NOW), &stand("refused", &two), &mut state);
    assert_eq!(
        told(&few),
        ["HUBAAA"],
        "two sessions' refusals, or one from outside, reached the lead: {few:?}"
    );
    let due = lines(
        &scene.look(NOW + 600),
        &stand("refused", &three),
        &mut state,
    );
    assert_eq!(told(&due), ["LEAD01", "LEAD01"], "{due:?}");
    let leads = &due[1].text;
    assert!(
        leads.contains(
            "runs asked by 3 sessions under you were refused for one why (bundle 000001 is not \
             in the store): WORK01, WORK02, WORK04. Cheapest cure: one mend"
        ) && leads.contains("the road's keeper is the one to ask"),
        "{leads}"
    );
    for (after, in_state, askers, what) in [
        (1200, "refused", &three[..], "at the next read"),
        (1800, "-", &three[..], "with every state unread"),
        (2400, "refused", &three[..], "once every state read anew"),
        (3000, "refused", &two[..], "with two sessions left refused"),
    ] {
        let said = lines(
            &scene.look(NOW + after),
            &stand(in_state, askers),
            &mut state,
        );
        assert!(
            said.is_empty() && state.runs_refused_for.contains_key(why),
            "something was said, or the why let go, {what}: {said:?}"
        );
    }
    // The third session's ask, let go while it wasn't in the table, is
    // said anew as its own; the why, kept through the two, is not.
    let third = lines(
        &scene.look(NOW + 3300),
        &stand("refused", &three),
        &mut state,
    );
    assert!(
        told(&third) == ["LEAD01"] && !third[0].text.contains("for one why"),
        "a why kept at two sessions was said again at three: {third:?}"
    );
    let placed = lines(
        &scene.look(NOW + 3600),
        &stand("placed", &three),
        &mut state,
    );
    assert!(
        placed.is_empty() && state.runs_refused_for.is_empty() && state.runs.is_empty(),
        "a why no run stands refused for, or a run placed, was said or kept: {state:?}"
    );
    let anew = lines(
        &scene.look(NOW + 4200),
        &stand("refused", &three),
        &mut state,
    );
    assert_eq!(
        told(&anew),
        ["HUBAAA", "LEAD01", "LEAD01"],
        "a why that refused three sessions anew went unsaid: {anew:?}"
    );
}

// Refusals the road gives no why for may be three faults as easily as
// one, so three sessions refused so are no one thing for the lead.
#[test]
fn refusals_the_road_gives_no_why_for_are_no_one_why() {
    let scene = Scene::new();
    let unsaid = [("p", "WORK01"), ("q", "WORK03"), ("r", "WORK04")]
        .map(|(tag, asker)| ask(tag, asker, "refused", 240, "-"));
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &asked(&unsaid), &mut state);
    assert_eq!(
        told(&due),
        ["HUBAAA", "LEAD01"],
        "refusals with no why reached the lead as one: {due:?}"
    );
    assert!(
        state.runs_refused_for.is_empty() && due[0].text.contains("(the road gives no why)"),
        "a why the road never gave was kept as said, or not told as none: {state:?}"
    );
}

// The road's words are another's and go into a line a session reads:
// a control character in them would redraw that session's screen, so
// each is told as a space, in the asker's line and the lead's, and so
// is a mark that breaks a line, in the ask's name as in its why. The
// why is kept as said under its cleaned words, which a row is matched
// to it by.
#[test]
fn a_control_character_in_the_roads_words_is_told_as_a_space() {
    let scene = Scene::new();
    let why = "no\u{1b}[2Jbundle";
    let road = [("s\u{2028}x", "WORK01"), ("t", "WORK02"), ("u", "WORK03")]
        .map(|(tag, asker)| ask(tag, asker, "refused", 180, why));
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &asked(&road), &mut state);
    assert_eq!(told(&due), ["HUBAAA", "LEAD01"], "{due:?}");
    assert!(
        state.runs_refused_for.contains_key("no [2Jbundle"),
        "a why wasn't kept under its cleaned words: {:?}",
        state.runs_refused_for
    );
    assert!(
        due[0].text.contains("was refused (no [2Jbundle)")
            && due[0].text.contains("ask-000001-s x, asked by WORK01")
            && due[1]
                .text
                .contains("for one why (no [2Jbundle): WORK01, WORK02, WORK03")
            && due.iter().all(|line| !line.text.contains(char::is_control)),
        "a control character of the road's reached a line: {due:?}"
    );
    // A row unjudged is matched to the why said by its own why as
    // cleaned: its words as the road wrote them are not the key.
    let unread = asked(&[ask("s", "WORK01", "-", 180, why)]);
    let held = lines(&scene.look(NOW + 600), &unread, &mut state);
    assert!(
        held.is_empty() && state.runs_refused_for.contains_key("no [2Jbundle"),
        "a row unjudged didn't hold the why said that its own cleans to: {held:?} {:?}",
        state.runs_refused_for
    );
}
