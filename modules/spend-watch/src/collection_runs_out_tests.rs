//! What a budget's row, its windows' rows and their drawers say of a
//! plan's window running out before it resets, as collected and as
//! served ready: on 18 December budgets.json said it and nothing Joel
//! reads did. A case for each way a window stands: one that runs out,
//! one that ran out, one of two that isn't the window its budget's row
//! is named by, and each window that says nothing of it.

use super::tests::NOW;
use super::{Collection, Line, collection};
use crate::history::History;
use crate::picture::Picture;
use crate::ready::{PLACE, Words, rows};
use serde_json::{Value, json};

/// A Claude plan with two windows, five hours that resets at 16:20 and
/// a week that resets on Monday, beside the default budget.
fn config() -> crate::config::Config {
    serde_json::from_value(json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": "/none", "zone": "UTC",
        "budgets": [
            {"name": "proxy", "label": "Your proxy cap", "kind": "cap",
             "whose": "employer", "default": true},
            {"name": "claude", "label": "Claude Pro", "kind": "plan",
             "whose": "own", "providers": ["claude-code"],
             "price": {"dollars": 20, "per": "month"},
             "allowances": [{"name": "five-hours", "unit": "share", "windowHours": 5,
                             "warn": 0.8},
                            {"name": "week", "unit": "share", "windowHours": 168,
                             "warn": 0.8}]},
        ],
    }))
    .expect("the config reads")
}

/// Keeps one reading of the plan's window `name`, as its feed gives it.
fn read(history: &History, name: &str, used: f64, at: &str, state: &str) {
    let (label, hours, resets) = match name {
        "week" => ("Week", 168, "2026-10-19T00:00:00Z"),
        _ => ("Five Hours", 5, "2026-10-14T16:20:00Z"),
    };
    let share = json!({
        "v": 1, "kind": "cap", "name": name, "label": label, "unit": "share",
        "budget": "claude", "used": used, "windowHours": hours, "warn": 0.8,
        "state": state, "resets": resets, "at": at,
    });
    let record = crate::feed::parse(&share.to_string()).expect("a share's record");
    crate::feed::store(history, "plan", &record, NOW).expect("the reading is kept");
}

/// What's collected of `history` at [`NOW`], 14:30 on 14 October.
fn collected(history: &History) -> Collection {
    collected_at(history, NOW)
}

/// What a pass at `now` collects of `history`.
fn collected_at(history: &History, now: f64) -> Collection {
    let config = config();
    let picture = Picture::read(history, &config, now).expect("a picture");
    collection(&picture, &[], &config)
}

// The collection holds a clock's word it didn't before, and is told to
// the launcher each time its text moves: a run-out is where the
// window's own readings lead, so passes with no new reading of it say
// the same of it, whatever each pass's own clock says.
#[test]
fn passes_with_no_new_reading_of_a_window_say_the_same_run_out() {
    let history = rising();
    let told = |now: f64| {
        let collected = collected_at(&history, now);
        serde_json::to_string(plan(&collected)).expect("the plan's row is told")
    };
    let first = told(NOW + 60.0);
    assert!(
        first.contains("runs out about 15:50"),
        "no run-out to hold still: {first}"
    );
    for later in [5.0 * 60.0, 9.0 * 60.0, 14.0 * 60.0] {
        assert_eq!(
            told(NOW + later),
            first,
            "a pass {later} s on, with nothing read since, said the plan's rows otherwise"
        );
    }
}

/// The plan's row under Budgets.
fn plan(collected: &Collection) -> &Line {
    let budgets = collected.now.iter().find(|line| line.name == "Budgets");
    let rows = &budgets.expect("the Budgets row").rows;
    let plan = rows.iter().find(|row| row.key == "budget:claude");
    plan.expect("the plan's row")
}

/// What a line says after its side, with the role it's said in.
fn out(line: &Line) -> Option<(&str, &str)> {
    line.out.as_ref().map(|out| (out.said.as_str(), out.role))
}

/// A drawer's facts as one line: each by its label, else its id, with
/// its value and the role it's drawn in after a `!`.
fn facts(line: &Line) -> String {
    let drawn = line.drawn.as_ref().expect("a drawer");
    let said: Vec<String> = drawn
        .facts
        .iter()
        .map(|fact| {
            let name = if fact.label.is_empty() {
                &fact.id
            } else {
                &fact.label
            };
            let role = fact
                .role
                .map_or_else(String::new, |role| format!("!{role}"));
            format!("{name}={}{role}", fact.value)
        })
        .collect();
    said.join("; ")
}

/// Five hours that rose from 30% to 72% in two hours, so it reaches the
/// whole at 15:50, half an hour before it resets; and a week read once.
fn rising() -> History {
    let history = History::memory();
    read(&history, "five-hours", 0.3, "2026-10-14T12:30:00Z", "ok");
    read(&history, "five-hours", 0.72, "2026-10-14T14:30:00Z", "ok");
    read(&history, "week", 0.4, "2026-10-14T14:20:00Z", "ok");
    history
}

// A window that runs out before it resets says when beside its share, on
// its own row and on its budget's, in the warning's role while that is
// over an hour off; its drawer says it is where this rate leads, first
// of its facts, and its budget's drawer says the same under the window.
// The window beside it, read once, says nothing of running out anywhere.
#[test]
fn a_window_that_runs_out_before_it_resets_says_when_on_its_rows_and_drawers() {
    let collected = collected(&rising());
    let plan = plan(&collected);
    assert_eq!(
        (plan.side.as_str(), out(plan)),
        ("72% of 5 h", Some(("runs out about 15:50", "warning"))),
        "the budget's row didn't say when its window runs out"
    );
    assert_eq!(
        facts(plan),
        "Five Hours=72% \u{b7} resets 16:20; runs-out=about 15:50 at this rate!warning; \
         Week=40% \u{b7} resets Monday 00:00; \
         worth=$0 today \u{b7} $0 in 7 days \u{b7} $0 this month; providers=claude-code",
        "the budget's drawer didn't say it under the window that runs out, and only there"
    );
    let [five, week] = plan.rows.as_slice() else {
        panic!("the plan's two windows: {:?}", plan.rows);
    };
    assert_eq!(
        (five.side.as_str(), out(five)),
        ("72%", Some(("runs out about 15:50", "warning"))),
        "the window's row didn't say when it runs out"
    );
    assert_eq!(
        facts(five),
        "runs-out=about 15:50 at this rate!warning; resets=16:20; read=plan at 14:30; \
         warns=at 80%",
        "the window's drawer didn't lead with when it runs out"
    );
    assert_eq!(
        (out(week), facts(week)),
        (
            None,
            "resets=Monday 00:00; read=plan at 14:20; warns=at 80%".to_owned()
        ),
        "a window read once said something of running out: no mark and no never"
    );
}

// Each window that can't be told to run out, or that lasts until it
// resets, says nothing of it on any row or in any drawer: one not
// rising, one that resets first and one not read at all.
#[test]
fn a_window_that_lasts_or_can_t_be_told_says_nothing_of_running_out() {
    let flat = History::memory();
    read(&flat, "five-hours", 0.72, "2026-10-14T12:30:00Z", "ok");
    read(&flat, "five-hours", 0.72, "2026-10-14T14:30:00Z", "ok");
    let slow = History::memory();
    read(&slow, "five-hours", 0.3, "2026-10-14T12:30:00Z", "ok");
    read(&slow, "five-hours", 0.4, "2026-10-14T14:30:00Z", "ok");
    for (history, why) in [
        (flat, "not rising"),
        (slow, "that resets first"),
        (History::memory(), "not read"),
    ] {
        let collected = collected(&history);
        let plan = plan(&collected);
        let lines = std::iter::once(plan).chain(&plan.rows);
        for line in lines {
            assert_eq!(out(line), None, "a window {why} ran out on {}", line.key);
            let facts = facts(line);
            assert!(
                !facts.contains("-out="),
                "a window {why} ran out in {}'s drawer: {facts}",
                line.key
            );
        }
    }
}

// A window its feed says is refusing ran out when it was first read so,
// to the minute and not at a rate, in the alert's role, and says that
// moment at each reading since, though each is read later than the
// last; and one whose climb leaves it minutes is in the alert's too, as
// the tokens warning is.
#[test]
fn a_window_out_or_minutes_off_says_so_in_the_alerts_role() {
    let refused = History::memory();
    for (at, state) in [
        ("2026-10-14T13:40:00Z", "refused"),
        ("2026-10-14T13:55:00Z", "ok"),
        ("2026-10-14T14:10:00Z", "refused"),
        ("2026-10-14T14:25:00Z", "refused"),
    ] {
        read(&refused, "five-hours", 0.72, at, state);
    }
    let collected_refused = collected(&refused);
    let plan_refused = plan(&collected_refused);
    assert_eq!(
        out(plan_refused),
        Some(("ran out at 14:10", "alert")),
        "a window refusing requests didn't say it ran out"
    );
    assert_eq!(
        facts(&plan_refused.rows[0]),
        "state=refusing requests; ran-out=14:10!alert; resets=16:20; read=plan at 14:25; \
         warns=at 80%",
        "its drawer didn't say when it ran out after what its feed says: since it last \
         began refusing, not when it was last read nor when it refused before"
    );
    // From 50% to 95% in two hours leaves it thirteen minutes.
    let near = History::memory();
    read(&near, "five-hours", 0.5, "2026-10-14T12:30:00Z", "ok");
    read(&near, "five-hours", 0.95, "2026-10-14T14:30:00Z", "ok");
    let collected_near = collected(&near);
    assert_eq!(
        out(plan(&collected_near)),
        Some(("runs out about 14:43", "alert")),
        "a window minutes from running out wasn't in the alert's role"
    );
}

// A window whose moment passed with nothing read since ran out about
// then, as far as its climb says: its rows and its drawer say so in the
// alert's role, still about and at this rate, since no reading said it
// is out; and past two runs missed nothing is said of it at all.
#[test]
fn a_run_out_whose_moment_passed_unread_says_it_ran_out_about_then() {
    let history = rising();
    let passed = collected_at(&history, NOW + 90.0 * 60.0);
    let plan_passed = plan(&passed);
    assert_eq!(
        out(plan_passed),
        Some(("ran out about 15:50", "alert")),
        "at 16:00 the budget's row didn't say its window ran out ten minutes before"
    );
    let five = &plan_passed.rows[0];
    assert_eq!(out(five), out(plan_passed), "nor did the window's own");
    let said = facts(five);
    assert!(
        said.starts_with("ran-out=about 15:50 at this rate!alert; resets=16:20"),
        "its drawer didn't say it ran out about then, where this rate led: {said}"
    );
}

// Of two windows that both run out, a budget's row says the one that
// presses most, whichever it stands by, and of two pressing alike the
// sooner.
#[test]
fn a_budget_s_row_says_the_run_out_that_presses_most_and_of_two_alike_the_sooner() {
    // Five hours runs out at 15:50, over an hour off; the week, at less
    // of its whole, rose 40% in thirteen minutes, which leaves it eleven.
    let pressing = History::memory();
    read(&pressing, "five-hours", 0.3, "2026-10-14T12:30:00Z", "ok");
    read(&pressing, "five-hours", 0.72, "2026-10-14T14:30:00Z", "ok");
    read(&pressing, "week", 0.2, "2026-10-14T14:15:00Z", "ok");
    read(&pressing, "week", 0.6, "2026-10-14T14:28:00Z", "ok");
    let collected_pressing = collected(&pressing);
    let plan_pressing = plan(&collected_pressing);
    assert_eq!(
        (plan_pressing.side.as_str(), out(plan_pressing)),
        ("72% of 5 h", Some(("Week runs out about 14:41", "alert"))),
        "the week, minutes off, gave way to five hours, an hour and more off"
    );
    // Both hours off: five hours at 15:50, the week tomorrow. The row
    // stands by the week here, the fuller, so five hours is named.
    let alike = rising();
    read(&alike, "week", 0.5, "2026-10-13T12:00:00Z", "ok");
    read(&alike, "week", 0.75, "2026-10-14T14:20:00Z", "ok");
    let collected_alike = collected(&alike);
    assert_eq!(
        out(plan(&collected_alike)),
        Some(("Five Hours runs out about 15:50", "warning")),
        "of two run-outs hours off the later was said"
    );
}

// A budget's row is named by its nearest window, so where another of its
// windows is the one that runs out the row says which, by that window's
// own name; that window's own row needs no name.
#[test]
fn a_budget_s_row_names_the_window_that_runs_out_where_it_isn_t_the_one_it_stands_by() {
    let history = History::memory();
    read(&history, "five-hours", 0.85, "2026-10-14T12:30:00Z", "ok");
    read(&history, "five-hours", 0.85, "2026-10-14T14:30:00Z", "ok");
    read(&history, "week", 0.5, "2026-10-13T12:00:00Z", "ok");
    read(&history, "week", 0.75, "2026-10-14T14:20:00Z", "ok");
    let collected = collected(&history);
    let plan = plan(&collected);
    assert_eq!(
        (plan.side.as_str(), out(plan)),
        (
            "85% of 5 h",
            Some(("Week runs out about 16:40 tomorrow", "warning"))
        ),
        "the budget's row didn't name the window that runs out"
    );
    assert_eq!(
        plan.rows.iter().map(out).collect::<Vec<_>>(),
        [None, Some(("runs out about 16:40 tomorrow", "warning"))],
        "each window's own row says its own, unnamed"
    );
}

// Served ready, what a row says of running out is a second item of its
// side in that role's hue, and its drawer's fact is named by the
// vocabulary and drawn in the same hue; a row that says none serves its
// side alone and no fact's hue.
#[test]
fn a_run_out_is_served_as_a_hued_item_of_the_side_and_a_hued_fact() {
    let words = Words::from_vocabulary(
        r#"{"things": [
            {"id": "spend:runs-out", "name": "Runs Out"},
            {"id": "spend:resets", "name": "Resets"}
        ]}"#,
    )
    .expect("the vocabulary reads");
    let collected = collected(&rising());
    let whole = serde_json::to_value(&collected).expect("the collection is told");
    let listed: Vec<&Value> = whole["now"].as_array().expect("its rows").iter().collect();
    let made = rows(PLACE, &listed, &Value::Null, &words);
    let row = |key: &str| {
        let found = made.iter().find(|row| row["key"] == key);
        found.unwrap_or_else(|| panic!("no row {key} was served"))
    };
    let hued = json!({"said": "runs out about 15:50", "hue": "warning"});
    assert_eq!(
        row("row:spend:budget:claude")["side"],
        json!([{"said": "72% of 5 h"}, hued]),
        "the budget's row as served"
    );
    let five = row("row:spend:budget:claude:five-hours");
    assert_eq!(five["side"], json!([{"said": "72%"}, hued]));
    assert_eq!(
        five["drawer"]["facts"][0],
        json!({"name": "Runs Out", "said": "about 15:50 at this rate", "hue": "warning"}),
        "the window's drawer as served"
    );
    let week = row("row:spend:budget:claude:week");
    assert_eq!(week["side"], json!([{"said": "40%"}]));
    assert_eq!(
        week["drawer"]["facts"][0],
        json!({"name": "Resets", "said": "Monday 00:00"}),
        "a fact that warns of nothing has no hue"
    );
}
