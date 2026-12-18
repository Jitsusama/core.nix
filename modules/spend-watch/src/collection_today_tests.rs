//! The day's model calls as a number, `todaySpent`: the one figure the
//! collection said in words alone that a reader must add to, since the
//! top of AI Spend sums it with the machines' rent (`split.rs`).

use super::over_tests::turn;
use super::tests::{NOW, config};
use super::{collection, held};
use crate::history::History;
use crate::picture::Picture;
use crate::time::DAY;
use serde_json::{Value, json};

/// What a pass at `now` writes, as JSON.
fn written(history: &History, now: f64) -> Value {
    let config = config();
    let picture = Picture::read(history, &config, now).expect("the picture reads");
    serde_json::to_value(collection(&picture, &[], &config)).expect("the collection is JSON")
}

// The day's model calls are one figure of every session's today, the
// dollars today's row says in words, and none of yesterday's.
#[test]
fn the_day_s_model_calls_are_a_figure() {
    let history = History::memory();
    turn(&history, "01a1271f-aaaa", NOW - 3600.0, 10.0);
    turn(&history, "01a1271f-bbbb", NOW - 1800.0, 2.5);
    turn(&history, "01a1271f-aaaa", NOW - DAY, 40.0);
    let said = written(&history, NOW);
    assert_eq!(
        said["todaySpent"],
        json!({"dollars": 12.5, "estimated": false, "said": "$13"}),
        "the day's model calls aren't the sum of today's turns"
    );
    assert!(
        said["now"][0]["side"]
            .as_str()
            .is_some_and(|side| side.starts_with("$13")),
        "the figure isn't the one today's row says: {}",
        said["now"][0]["side"]
    );
}

// The figure moves only when the day's spend does, so it has the
// collection written again no oftener than its words did: two passes
// with nothing spent between them write the same text of it.
#[test]
fn two_passes_with_no_new_spend_write_the_same_figure() {
    let history = History::memory();
    turn(&history, "01a1271f-aaaa", NOW - 3600.0, 10.0);
    let text = |now: f64| written(&history, now)["todaySpent"].to_string();
    assert!(
        text(NOW).contains("\"dollars\":10.0"),
        "no figure: {}",
        text(NOW)
    );
    assert_eq!(text(NOW), text(NOW + 300.0));
    assert_eq!(text(NOW), text(NOW + 3600.0));
}

// A watch on hold read nothing, so it says no figure of the day: the
// key is left out, never a nought.
#[test]
fn a_hold_leaves_the_day_s_figure_out() {
    let said = serde_json::to_value(held(13, None)).expect("the collection is JSON");
    assert_eq!(said.get("todaySpent"), None);
}
