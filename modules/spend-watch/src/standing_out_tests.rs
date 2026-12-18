//! What budgets.json says of a plan's window running out, and of one
//! session when asked: on 14 December a window said how much was used
//! and when it reset, never whether it would last until then.

use super::standing;
use super::tests::{NOW, config, history, standing_now};
use crate::history::History;
use crate::picture::Picture;
use crate::time::HOUR;
use serde_json::{Value, json};

/// Keeps one reading of the plan's window `name`, as its feed gives it.
fn read(history: &History, name: &str, used: f64, at: &str, state: &str) {
    let (label, hours, resets) = match name {
        "week" => ("Week", 168, "2026-10-19T00:00:00Z"),
        _ => ("Five Hours", 5, "2026-10-14T16:20:00Z"),
    };
    let share = json!({
        "v": 1, "kind": "cap", "name": name, "label": label, "unit": "share",
        "used": used, "windowHours": hours, "warn": 0.8, "state": state,
        "resets": resets, "at": at,
    });
    let record = crate::feed::parse(&share.to_string()).expect("a share's record");
    crate::feed::store(history, "plan", &record, NOW).expect("the reading is kept");
}

/// What each window of the plan says of running out as of `now`, by its
/// name, and the dollar window's beside them.
fn runs_out(history: &History, now: f64) -> Value {
    let config = config();
    let picture = Picture::read(history, &config, now).expect("a picture");
    let json = serde_json::to_value(standing(&picture, &config, None)).expect("it's told");
    let budgets = json["budgets"].as_array().expect("the budgets");
    let said: serde_json::Map<String, Value> = budgets
        .iter()
        .flat_map(|budget| budget["allowances"].as_array().into_iter().flatten())
        .map(|window| {
            let name = window["name"].as_str().unwrap_or_default().to_owned();
            (name, window.get("runsOut").cloned().unwrap_or(Value::Null))
        })
        .collect();
    Value::Object(said)
}

// A plan's window says when it runs out at the rate it climbed, how
// pressing that is and when it resets, where that comes before it resets;
// a window in dollars says none here, since the dollar cap's outlook is
// its own.
#[test]
fn a_plan_s_window_says_when_it_runs_out_before_it_resets() {
    let history = history();
    read(&history, "five-hours", 0.72, "2026-10-14T14:30:00Z", "ok");
    read(&history, "week", 0.5, "2026-10-13T12:00:00Z", "ok");
    read(&history, "week", 0.75, "2026-10-14T14:20:00Z", "ok");
    assert_eq!(
        runs_out(&history, NOW),
        json!({
            "five-hours": {"at": "2026-10-14T14:58:00Z", "level": "hour",
                "brief": "runs out about 14:58",
                "said": "runs out about 14:58 at this rate; resets 16:20"},
            "week": {"at": "2026-10-15T16:40:00Z", "level": "hours",
                "brief": "runs out about 16:40 tomorrow",
                "said": "runs out about 16:40 tomorrow at this rate; resets Monday 00:00"},
            "weekly": null,
        }),
        "a window that runs out before it resets didn't say when, or one in dollars did"
    );
}

// A window read once since it began says nothing of running out, and
// neither does one last read too long ago to carry on from.
#[test]
fn a_window_read_once_or_long_ago_says_nothing_of_running_out() {
    let history = history();
    read(&history, "week", 0.5, "2026-10-13T12:00:00Z", "ok");
    read(&history, "week", 0.75, "2026-10-14T14:20:00Z", "ok");
    assert_eq!(
        runs_out(&history, NOW)["five-hours"],
        Value::Null,
        "a window read once since it began said when it runs out"
    );
    assert_eq!(
        runs_out(&history, NOW + 3.0 * HOUR)["week"],
        Value::Null,
        "a window last read three hours ago said when it runs out"
    );
}

// A window its feed says is refusing ran out when it was read so, however
// much it says is used.
#[test]
fn a_window_refusing_requests_ran_out_when_it_was_read_so() {
    let history = history();
    read(
        &history,
        "five-hours",
        0.72,
        "2026-10-14T14:30:00Z",
        "refused",
    );
    assert_eq!(
        runs_out(&history, NOW)["five-hours"],
        json!({"at": "2026-10-14T14:30:00Z", "level": "out", "brief": "ran out at 14:30",
            "said": "ran out at 14:30; resets 16:20"}),
        "a window refusing requests didn't say it ran out"
    );
}

// A session's spend is one amount, all of it, under the budget it
// drew on last, as pi's footer and /budget say it.
#[test]
fn a_session_says_its_spend_under_its_budget() {
    let standing = standing_now(Some("team"));
    let session = standing.session.as_ref().unwrap();
    assert_eq!(session.budget.as_deref(), Some("delta"));
    assert_eq!(session.spent.shown, "$310");
    assert_eq!(standing.sessions["plan"], "claude");
    let json = serde_json::to_value(&standing).unwrap();
    assert_eq!(json["session"]["spent"]["dollars"], 310.0);
}
