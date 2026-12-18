//! Health's Budgets as it reads spend-watch's own file: each budget by
//! the two lines its row is made by, the worst allowance said, a
//! window that runs out before it resets, and what a shared screen is
//! told.

use serde_json::json;

use super::*;
use crate::spoken::spoken;
use crate::survey::fixture::NOW;

/// Spend-watch's budgets a minute old, holding `budgets`.
fn file(budgets: &Value) -> Value {
    json!({"v": 1, "at": "2026-12-14T11:59:00Z", "budgets": budgets})
}

fn read(budgets: &Value) -> Option<Reading> {
    super::budgets(&spoken(), &file(budgets), false, NOW)
}

/// A plan with the one allowance, listed ahead of a proxy's money
/// well short of its own.
fn plan(allowance: &Value) -> Value {
    json!([
        {"name": "plan", "label": "Your plan", "standing": "85% of 5 hours", "health": "fine",
            "allowances": [allowance]},
        {"name": "proxy", "label": "Your AI proxy token", "standing": "$24,349 of $40,000",
            "allowances": [{"nearest": 0.61, "warn": 0.9, "said": {"state": ""}}]},
    ])
}

/// A reading that steps in to the plan.
fn of_plan(health: Health, said: &str) -> Reading {
    Reading {
        to: Some("budget/plan".to_owned()),
        ..Reading::new(health, said)
    }
}

#[test]
fn budgets_read_as_spend_watchs_own_rows_judge_them() {
    assert_eq!(
        read(&plan(&json!({"nearest": 0.5, "warn": 0.8}))),
        Some(Reading::new(Health::Good, "none near its allowance"))
    );
    let warned = json!({"nearest": 0.85, "warn": 0.8, "said": {"state": "warned"}});
    assert_eq!(
        read(&plan(&warned)),
        Some(of_plan(
            Health::Watch,
            "Your plan 85% of 5 hours \u{b7} warned"
        )),
        "past where it warns, in its own words, stepping in to it"
    );
    assert_eq!(
        read(&plan(&json!({"nearest": 0.8, "warn": 0.8}))).map(|reading| reading.health),
        Some(Health::Watch),
        "at its warning is past it, as spend-watch's row has it"
    );
    assert_eq!(
        read(&plan(&json!({"nearest": 1.0, "warn": 0.8}))),
        Some(of_plan(Health::Bad, "Your plan 85% of 5 hours")),
        "one reached is bad though its feed refuses nothing, as the row draws it"
    );
    assert_eq!(
        read(&plan(&json!({"unit": "share", "warn": 0.8}))),
        None,
        "an allowance with no reading isn't known to be short of its own, so the one \
         read and well beside it doesn't say all are"
    );
    let spent = json!({"unit": "dollars", "standing": "$40 spent", "warn": 0.9});
    assert_eq!(
        read(&plan(&spent)),
        Some(Reading::new(Health::Good, "none near its allowance")),
        "a cap with no amount allowed limits nothing, so it never has a share and \
         holds nothing back"
    );
    let allowed = json!({"unit": "dollars", "allowance": 200.0, "warn": 0.9});
    assert_eq!(
        read(&plan(&allowed)),
        None,
        "dollars against an amount allowed, with no share read"
    );
    assert_eq!(
        [json!({"unit": "tokens", "warn": 0.9}), json!({"warn": 0.9})]
            .map(|unknown| read(&plan(&unknown))),
        [None, None],
        "one of a unit this doesn't know, or that says none, isn't known to limit nothing"
    );
    assert_eq!(
        read(&plan(&json!({"nearest": 0.5, "warn": 0.8}))),
        read(&json!([{"label": "Your plan", "health": "signed-out",
            "allowances": [{"nearest": 0.5, "warn": 0.8}]}])),
        "how a feed reads is spend-watch's own finding, and no judgement here"
    );
}

#[test]
fn the_worst_allowance_is_said_wherever_the_file_lists_it() {
    let later = json!([
        {"name": "proxy", "label": "Your AI proxy token", "standing": "$24,349 of $40,000",
            "allowances": [{"nearest": 0.61, "warn": 0.9, "said": {"state": ""}}]},
        {"name": "plan", "label": "Your plan", "standing": "50% of 5 hours",
            "allowances": [
                {"nearest": 0.5, "warn": 0.8, "standing": "50% of 5 h"},
                {"nearest": 0.4, "warn": 0.8, "state": "refused", "standing": "40% of a week",
                    "said": {"state": "refusing requests"}},
            ]},
    ]);
    assert_eq!(
        read(&later),
        Some(of_plan(
            Health::Bad,
            "Your plan 40% of a week \u{b7} refusing requests"
        )),
        "one its feed refuses is bad whatever share it says, and the row says that \
         allowance's standing, not the one its budget is named by"
    );
    let alike = json!([
        {"name": "plan", "label": "Your plan", "standing": "85% of 5 hours",
            "allowances": [{"nearest": 0.85, "warn": 0.8, "said": {"state": "warned"}}]},
        {"name": "team/a:b", "label": "The team's\nplan", "standing": "82% of a week",
            "allowances": [{"nearest": 0.82, "warn": 0.8, "said": {"state": "warned"}}]},
    ]);
    assert_eq!(
        read(&alike),
        Some(of_plan(
            Health::Watch,
            "Your plan 85% of 5 hours \u{b7} warned"
        )),
        "of two as ill the first as the file lists them, which lists the nearest first"
    );
    let second = json!([alike[1]]);
    let second = read(&second).expect("a warned allowance is read");
    assert_eq!(
        (second.said.as_str(), second.to.as_deref()),
        (
            "The team's plan 82% of a week \u{b7} warned",
            Some("budget/team%2Fa%3Ab")
        ),
        "a label is held to one line, and a name is written as a place's part is, so \
         neither names another place nor breaks its row"
    );
}

#[test]
fn budgets_with_nothing_weighed_are_not_read_as_well() {
    let unread = json!([{"name": "plan", "label": "Your plan", "standing": "",
        "allowances": [{"unit": "share", "warn": 0.8, "said": {"state": ""}}]}]);
    assert_eq!(
        read(&unread),
        None,
        "no allowance has a share read, so none is known to be short of its own"
    );
    assert_eq!(
        read(&json!([{"name": "plan", "label": "Your plan", "allowances": []}])),
        Some(Reading::new(Health::Good, "none")),
        "a budget with no allowance declared has none to be near"
    );
    assert_eq!(
        read(&json!([])),
        Some(Reading::new(Health::Good, "none")),
        "as no budget at all has"
    );
}

#[test]
fn budgets_too_old_ahead_of_the_clock_or_of_another_version_are_not_read() {
    let spoken = spoken();
    let budgets = json!([{"label": "Your plan", "allowances": []}]);
    let at = |at: Value, v: u64| json!({"v": v, "at": at, "budgets": budgets});
    let read = |file: &Value| super::budgets(&spoken, file, false, NOW);
    assert!(
        read(&at(json!("2026-12-14T11:49:00Z"), 1)).is_some(),
        "eleven minutes old is still a reading"
    );
    assert_eq!(
        read(&at(json!("2026-12-14T11:48:59Z"), 1)),
        None,
        "older, a stopped daemon's file is no reading of now"
    );
    assert_eq!(read(&at(json!("2026-12-14T12:00:01Z"), 1)), None, "ahead");
    assert_eq!(
        read(&at(json!("2026-12-14T11:59:00Z"), 2)),
        None,
        "a version"
    );
    assert_eq!(read(&at(json!(NOW - 1000), 1)), None, "a count is no time");
    assert_eq!(read(&json!({"v": 1, "budgets": budgets})), None, "no time");
}

#[test]
fn a_window_that_runs_out_before_it_resets_is_worth_a_look_and_says_when() {
    let out = |level: &str, brief: &str| {
        json!({"at": "2026-12-14T14:58:00Z",
        "level": level, "said": format!("{brief} at this rate; resets 16:20"),
        "brief": brief})
    };
    let rising = json!({"nearest": 0.62, "warn": 0.8, "said": {"state": ""},
        "runsOut": out("hour", "runs out about 14:58")});
    assert_eq!(
        read(&plan(&rising)),
        Some(of_plan(
            Health::Watch,
            "Your plan 85% of 5 hours \u{b7} runs out about 14:58"
        )),
        "short of where it warns, a window that won't last until it resets is said, in \
         the words AI Spend's row of it says"
    );
    let minutes = json!({"nearest": 0.62, "warn": 0.8,
        "runsOut": out("minutes", "runs out about 14:58")});
    assert_eq!(
        read(&plan(&minutes)).map(|reading| reading.health),
        Some(Health::Watch),
        "however soon, it still has some left: only one refused or all used is bad"
    );
    let warned = json!({"nearest": 0.85, "warn": 0.8, "said": {"state": "warned"},
        "runsOut": out("hours", "runs out about 15:40")});
    assert_eq!(
        read(&plan(&warned)).map(|reading| reading.said),
        Some("Your plan 85% of 5 hours \u{b7} warned \u{b7} runs out about 15:40".to_owned()),
        "one past where it warns says when it runs out after what its feed says"
    );
    let used = json!({"nearest": 1.0, "warn": 0.8, "state": "refused",
        "said": {"state": "refusing requests"},
        "runsOut": {"at": "2026-12-14T11:30:00Z", "level": "out",
            "said": "ran out at 11:30; resets 16:20", "brief": "ran out at 11:30"}});
    assert_eq!(
        read(&plan(&used)),
        Some(of_plan(
            Health::Bad,
            "Your plan 85% of 5 hours \u{b7} refusing requests \u{b7} ran out at 11:30"
        )),
        "one that ran out is bad as it was, and says when"
    );
    for unsaid in [
        json!({"nearest": 0.5, "warn": 0.8}),
        json!({"nearest": 0.5, "warn": 0.8, "runsOut": null}),
        json!({"nearest": 0.5, "warn": 0.8,
            "runsOut": {"at": "2026-12-14T14:58:00Z", "level": "hour",
                "said": "runs out about 14:58 at this rate; resets 16:20"}}),
        json!({"nearest": 0.5, "warn": 0.8, "runsOut": {"brief": " "}}),
    ] {
        assert_eq!(
            read(&plan(&unsaid)),
            Some(Reading::new(Health::Good, "none near its allowance")),
            "a window that says no run-out, or one with no words for it, lasts: {unsaid}"
        );
    }
    let shared = super::budgets(&spoken(), &file(&plan(&rising)), true, NOW);
    assert_eq!(
        shared.map(|reading| reading.said),
        Some("Your plan \u{b7} runs out about 14:58".to_owned()),
        "a moment is no amount, so a shared screen is told it"
    );
}

#[test]
fn a_shared_screen_is_told_which_budget_and_not_how_it_stands() {
    let budgets = json!([{"name": "proxy", "label": "Your AI proxy token",
        "standing": "$39,000 of $40,000",
        "allowances": [{"nearest": 0.97, "warn": 0.9, "said": {"state": "warned"}}]}]);
    let shared = super::budgets(&spoken(), &file(&budgets), true, NOW);
    assert_eq!(
        shared.map(|reading| reading.said),
        Some("Your AI proxy token \u{b7} warned".to_owned()),
        "an amount is said on no shared screen"
    );
    let own = json!([{"name": "proxy", "label": "Your AI proxy token",
    "standing": "$24,349 of $40,000",
    "allowances": [
        {"nearest": 0.61, "warn": 0.9, "standing": "$24,349 of $40,000"},
        {"nearest": 0.2, "warn": 0.9, "state": "refused", "standing": "$40 of $200",
            "said": {"state": "refusing requests"}},
    ]}]);
    let shared = super::budgets(&spoken(), &file(&own), true, NOW);
    assert_eq!(
        shared.map(|reading| reading.said),
        Some("Your AI proxy token \u{b7} refusing requests".to_owned()),
        "nor is an allowance's own standing, where it isn't the one its budget is named by"
    );
}
