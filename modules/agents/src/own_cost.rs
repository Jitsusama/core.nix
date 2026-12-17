//! What a cell's own harness says its own calls cost, read from the
//! `usage` its presence carries: the floor a page says of a cell
//! spend-watch says no figure of, as a cell on a machine whose logs it
//! isn't brought. The harness counts its own answers at list price by
//! its machine's clock, and no compaction, side call, council or fleet,
//! so each figure is a floor of what the cell spent and never the
//! whole. Where spend-watch says a figure of the cell it alone speaks
//! (`cell_spend.rs`), so no two places say different things of one
//! reading.
//!
//! A usage says today's cost and its last answer's as numbers under
//! `pi.cost.usd`, and the hour's, the week's and the month's each as
//! `{since, until, cost}`. One rule reads all four: a span still
//! running says its cost as a floor, and one that has ended says none
//! of its own calls, since the cell has said nothing since. Today
//! ends at the usage's own `until`; a harness from before that word
//! says only the day it counts (`day`), which is trusted while that is
//! now's date in UTC (B3QV1X's ruling, 2026-12-17). A span the usage
//! has no word of is one its harness is older than.

use serde_json::Value;

use crate::clock;

/// The key a usage keeps what its calls cost under, in dollars.
const COST: &str = "pi.cost.usd";

/// The span a usage says as a bare number, ended by the usage's own
/// `until`.
pub const TODAY: &str = "today";

/// What a cell's own harness says of one span of its own calls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Own {
    /// What they cost so far over a span still running, in dollars.
    Floor(f64),
    /// The span its figure was of has ended and it has said none
    /// since: none of its own calls.
    Over,
    /// Its usage says no such figure: its harness is older than it.
    Older,
    /// It says no usage at all.
    Unsaid,
}

/// The date of `ms` since 1970 in UTC, `2026-12-17`.
fn date(ms: i64) -> String {
    clock::text_of(ms).chars().take(10).collect()
}

/// An amount a usage says: a number that is one, never under nothing.
fn amount(cost: &Value) -> Option<f64> {
    cost.as_f64()
        .filter(|cost| cost.is_finite() && *cost >= 0.0)
}

/// What `usage` says its own calls cost over `span`, one of
/// spend-watch's names for a span, at `now_ms`.
#[must_use]
pub fn over(usage: &Value, span: &str, now_ms: i64) -> Own {
    if !usage.is_object() {
        return Own::Unsaid;
    }
    let costs = &usage[COST];
    let running = |until: &Value| clock::ms_of(until).map(|until| now_ms < until);
    let (cost, running) = if span == TODAY {
        // A harness from before `until` says the day alone, which says
        // nothing of a day that isn't now's.
        let on_its_day = || usage["day"].as_str() == Some(date(now_ms).as_str());
        let running = running(&usage["until"]).or_else(|| on_its_day().then_some(true));
        (&costs[TODAY], running)
    } else {
        (&costs[span]["cost"], running(&costs[span]["until"]))
    };
    match (amount(cost), running) {
        (Some(cost), Some(true)) => Own::Floor(cost),
        (Some(_), Some(false)) => Own::Over,
        _ => Own::Older,
    }
}

/// What `usage` adds to a sum over `span` as a floor: what its own
/// calls cost, nothing where the span has ended, and no figure where
/// it says none.
#[must_use]
pub fn floor(usage: &Value, span: &str, now_ms: i64) -> Option<f64> {
    match over(usage, span, now_ms) {
        Own::Floor(cost) => Some(cost),
        Own::Over => Some(0.0),
        Own::Older | Own::Unsaid => None,
    }
}

/// What `usage` says its last answer cost.
#[must_use]
pub fn last(usage: &Value) -> Option<f64> {
    amount(&usage[COST]["last"])
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Own, date, floor, last, over};
    use crate::clock;

    /// A usage as a harness that says every span writes it, each span
    /// ending `left` milliseconds after `now`, in the text it writes.
    fn usage(now: i64, left: i64) -> Value {
        let (since, until) = (clock::text_of(now - 1000), clock::text_of(now + left));
        let span = |cost: f64| json!({"since": since, "until": until, "cost": cost});
        json!({
            "day": date(now),
            "since": since,
            "until": until,
            "pi.cost.usd": {
                "last": 0.1637, "today": 193.82,
                "hour": span(4.5), "week": span(810.0), "month": span(2400.25),
            },
        })
    }

    const NOW: i64 = 1_797_552_000_000;

    #[test]
    fn a_span_still_running_is_a_floor_and_one_ended_is_none_of_its_own_calls() {
        let (running, ended) = (usage(NOW, 60_000), usage(NOW, 0));
        let spans = ["today", "hour", "week", "month"];
        assert_eq!(
            spans.map(|span| over(&running, span, NOW)),
            [193.82, 4.5, 810.0, 2400.25].map(Own::Floor),
            "each span that ends after now says what its calls cost so far"
        );
        assert_eq!(
            spans.map(|span| over(&ended, span, NOW)),
            [Own::Over; 4],
            "one that ended at now says none: the cell has said nothing since"
        );
        assert_eq!(
            (floor(&running, "hour", NOW), floor(&ended, "hour", NOW)),
            (Some(4.5), Some(0.0)),
            "and a sum takes the floor, nothing of a span that ended"
        );
    }

    #[test]
    fn an_older_harness_says_today_on_its_day_alone_and_no_other_span() {
        let mut old = usage(NOW, 60_000);
        let said = old.as_object_mut().expect("a usage");
        said.remove("until");
        said["pi.cost.usd"] = json!({"last": 0.1637, "today": 193.82});
        assert_eq!(
            ["today", "hour", "week", "month"].map(|span| over(&old, span, NOW)),
            [Own::Floor(193.82), Own::Older, Own::Older, Own::Older],
            "today while its day is now's, and no span it has no word of"
        );
        let day = 24 * 60 * 60 * 1000;
        assert_eq!(
            (
                over(&old, "today", NOW + day),
                floor(&old, "today", NOW + day)
            ),
            (Own::Older, None),
            "a day later its day says nothing of today, which is unread and never none"
        );
    }

    #[test]
    fn a_usage_with_no_cost_is_older_and_no_usage_says_nothing() {
        let tokens = json!({"day": date(NOW), "context": {"used": 1, "limit": 2}});
        assert_eq!(
            (
                over(&tokens, "today", NOW),
                over(&Value::Null, "today", NOW)
            ),
            (Own::Older, Own::Unsaid),
            "a usage that counts no cost is older than the figure, and none is no usage"
        );
        let odd = json!({"day": date(NOW), "pi.cost.usd": {"today": -3.0, "last": "x"}});
        assert_eq!(
            (over(&odd, "today", NOW), last(&odd), last(&usage(NOW, 1))),
            (Own::Older, None, Some(0.1637)),
            "an amount under nothing or in words is none, and a last answer's is read"
        );
    }
}
