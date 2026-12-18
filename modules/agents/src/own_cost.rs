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
//! `{since, until, cost}` (`harness/lib/mesh/usage.ts` writes it). One
//! rule reads all four: a span still running whose calls cost a cent
//! says that as a floor, and one that has ended, or that cost under a
//! cent, says its harness counts nothing, which is no figure: what the
//! cell's runs cost is unknown, and unknown is never said as nothing.
//! Today ends at the usage's own `until`; a harness from before that
//! word says only the day it counts (`day`), which is trusted while
//! that is now's date in UTC (B3QV1X's ruling, 2026-12-17), though the
//! day is its machine's own: one east of UTC and idle past its
//! midnight is so read as today's until UTC's. A harness that says
//! `until` leaves out a span it has counted no call in, which counts
//! nothing; a span one from before that word leaves out is one it is
//! older than. One that ends further off than a span is long was
//! written by no clock near this one's, and says nothing.
//!
//! A span holds the spans inside it, so what a cell spent over it is
//! never less than what it spent over one of those, and no floor of
//! it is said below theirs (B3QV1X's ruling, 2026-12-18, of a harness
//! that said a day's $104 over a week's $90): today says the greater
//! of its own count and this hour's, the week the greater of its own
//! and today's, and the month the greater of its own and the week's,
//! or of its own and today's where the week began before the month
//! did, or where the month it counts has ended and so says nothing of
//! when this one began. A span its harness counts nothing over, or has no word of,
//! says the floor inside it too, which is a figure in hand. Every
//! reader takes a span through `over`, so a page, a sum and a lens
//! say one floor of it, and `within` names the span a floor was
//! taken from, for a drawer to say.
//!
//! The harness now counts a week and a month it begins from the day's
//! own count, so one it seeds says none below its day (core#15145,
//! `harness/lib/mesh/usage.ts`). This guard stays all the same: for a
//! presence seeded before that mend, whose spans were counted apart,
//! and for the three cases the mend leaves, where a span says a later
//! `since` truly and so is under one inside it: a day begun afresh at
//! a carry, under an hour said before it; a span that follows one
//! another clock ended, under the day that clock's calls are in; and
//! a span the log counts apart from a day that says no beginning or
//! has ended.

use serde_json::Value;

use crate::clock;

/// The key a usage keeps what its calls cost under, in dollars.
const COST: &str = "pi.cost.usd";

/// The span a usage says as a bare number, ended by the usage's own
/// `until`.
pub const TODAY: &str = "today";

/// The least a floor is said of, in dollars: under it an amount has no
/// words, as a span under a cent has none in the watch's.
const LEAST: f64 = 0.005;

const HOUR_MS: i64 = 60 * 60 * 1000;

const DAY_MS: i64 = 24 * HOUR_MS;

/// What a cell's own harness says of one span of its own calls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Own {
    /// What they cost so far over a span still running, in dollars: a
    /// cent at the least.
    Floor(f64),
    /// It counts nothing of them over the span: under a cent so far,
    /// or the span its figure was of has ended and it has said none
    /// since.
    Nothing,
    /// Its usage says no such figure: its harness is older than it.
    Older,
    /// It says nothing to read the span by: no usage at all, or a
    /// span that ends further off than one is long.
    Unsaid,
}

/// The vocabulary's word under `agents:spend` for `span` as a cause
/// says it, "this hour": a cell's page and a sum over it say what its
/// harness counts nothing over in one sentence.
#[must_use]
pub fn span_word(span: &str) -> &'static str {
    match span {
        "hour" => "spanHour",
        "week" => "spanWeek",
        "month" => "spanMonth",
        _ => "spanToday",
    }
}

/// The longest `span` has left to run at any moment, in milliseconds,
/// an hour over for a day a clock's change makes longer.
fn longest(span: &str) -> i64 {
    let days = match span {
        "hour" => return HOUR_MS,
        "week" => 7,
        "month" => 31,
        _ => 1,
    };
    (days * 24 + 1) * HOUR_MS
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
/// spend-watch's names for a span, at `now_ms`: what it counts over
/// the span, or the floor of a span inside it where that is more.
#[must_use]
pub fn over(usage: &Value, span: &str, now_ms: i64) -> Own {
    held(usage, span, now_ms).0
}

/// The span inside `span` whose count `over` says as `span`'s floor,
/// where it says one that isn't `span`'s own: what a drawer names, so
/// no figure is taken for a count of the span it stands under.
#[must_use]
pub fn within(usage: &Value, span: &str, now_ms: i64) -> Option<&'static str> {
    held(usage, span, now_ms).1
}

/// What `over` says of `span`, and the span that was counted over
/// where it isn't `span` itself.
fn held(usage: &Value, span: &str, now_ms: i64) -> (Own, Option<&'static str>) {
    let own = counted(usage, span, now_ms);
    // The week holds today, and the month holds the week only where
    // the week began inside it; the month's first days hold today
    // alone.
    let inner = match span {
        TODAY => "hour",
        "month" if week_in_month(usage, now_ms) => "week",
        "week" | "month" => TODAY,
        _ => return (own, None),
    };
    let (Own::Floor(inside), from) = held(usage, inner, now_ms) else {
        return (own, None);
    };
    match own {
        Own::Floor(cost) if cost >= inside => (own, None),
        _ => (Own::Floor(inside), Some(from.unwrap_or(inner))),
    }
}

/// Whether the week `usage` counts began inside the month it counts,
/// by when each ends: a week is seven days long, and a month as many
/// as its last day's number, read thirteen hours before its end so a
/// clock up to twelve hours either side of UTC reads that day. Each
/// begins at a midnight, so half a day's slack takes in an hour a
/// clock's change adds or drops. A clock further ahead of UTC reads
/// the day before, and takes a week begun on the month's first day
/// as begun before it, which says the lesser floor and no wrong one.
/// A usage that says no end of either says nothing to tell by, and
/// the week is taken as begun before; so is one whose month has
/// ended at `now_ms`, since the week it still counts may have begun
/// in that month and not in the one that runs now.
fn week_in_month(usage: &Value, now_ms: i64) -> bool {
    let ends = |span: &str| clock::ms_of(&usage[COST][span]["until"]);
    let Some((week, month)) = ends("week").zip(ends("month")) else {
        return false;
    };
    if month <= now_ms {
        return false;
    }
    let last = date(month - 13 * HOUR_MS);
    let days = last.get(8..).and_then(|day| day.parse::<i64>().ok());
    days.is_some_and(|days| week - 7 * DAY_MS >= month - days * DAY_MS - DAY_MS / 2)
}

/// What `usage` counts of its own calls over `span` alone, whatever
/// a span inside it says.
fn counted(usage: &Value, span: &str, now_ms: i64) -> Own {
    if !usage.is_object() {
        return Own::Unsaid;
    }
    let costs = &usage[COST];
    let (cost, until) = if span == TODAY {
        (&costs[TODAY], &usage["until"])
    } else {
        // A harness that says when its day ends says each span it has
        // counted a call in, so one it leaves out has none.
        let ends = clock::ms_of(&usage["until"]).is_some();
        if costs[span].is_null() && ends && counts(usage) {
            return Own::Nothing;
        }
        (&costs[span]["cost"], &costs[span]["until"])
    };
    let left = clock::ms_of(until).map(|until| until.saturating_sub(now_ms));
    if left.is_some_and(|left| left > longest(span)) {
        return Own::Unsaid;
    }
    // A harness from before `until` says the day alone, which says
    // nothing of a day that isn't now's.
    let on_its_day = || usage["day"].as_str() == Some(date(now_ms).as_str());
    let running = left
        .map(|left| left > 0)
        .or_else(|| (span == TODAY && on_its_day()).then_some(true));
    match (amount(cost), running) {
        (Some(cost), Some(true)) if cost >= LEAST => Own::Floor(cost),
        (Some(_), Some(_)) => Own::Nothing,
        _ => Own::Older,
    }
}

/// What `usage` adds to a sum over `span` as a floor: what its own
/// calls cost so far, and no figure where it says none or counts
/// nothing.
#[must_use]
pub fn floor(usage: &Value, span: &str, now_ms: i64) -> Option<f64> {
    match over(usage, span, now_ms) {
        Own::Floor(cost) => Some(cost),
        Own::Nothing | Own::Older | Own::Unsaid => None,
    }
}

/// What `usage` says its last answer cost.
#[must_use]
pub fn last(usage: &Value) -> Option<f64> {
    amount(&usage[COST]["last"])
}

/// Whether `usage` counts what its calls cost at all, which one from
/// a harness older than that count doesn't: one that does and says no
/// last answer's has had none to count.
#[must_use]
pub fn counts(usage: &Value) -> bool {
    amount(&usage[COST][TODAY]).is_some()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{HOUR_MS, Own, counts, date, floor, last, over, within};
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
    fn a_span_still_running_is_a_floor_and_one_ended_counts_nothing() {
        let (running, ended) = (usage(NOW, 60_000), usage(NOW, 0));
        let spans = ["today", "hour", "week", "month"];
        assert_eq!(
            spans.map(|span| over(&running, span, NOW)),
            [193.82, 4.5, 810.0, 2400.25].map(Own::Floor),
            "each span that ends after now says what its calls cost so far"
        );
        assert_eq!(
            spans.map(|span| over(&ended, span, NOW)),
            [Own::Nothing; 4],
            "one that ended at now counts nothing: the cell has said none since"
        );
        assert_eq!(
            (floor(&running, "hour", NOW), floor(&ended, "hour", NOW)),
            (Some(4.5), None),
            "and a sum takes the floor, and no figure of a span that ended"
        );
    }

    #[test]
    fn a_running_span_under_a_cent_counts_nothing_and_one_too_far_off_says_nothing() {
        let mut cheap = usage(NOW, 60_000);
        cheap["pi.cost.usd"]["today"] = json!(0.0);
        cheap["pi.cost.usd"]["hour"]["cost"] = json!(0.0049);
        cheap["pi.cost.usd"]["week"]["cost"] = json!(0.005);
        assert_eq!(
            ["today", "hour", "week"].map(|span| over(&cheap, span, NOW)),
            [Own::Nothing, Own::Nothing, Own::Floor(0.005)],
            "under half a cent is no floor, and nothing a sum counts; a cent is one"
        );
        assert_eq!(
            floor(&cheap, "today", NOW),
            None,
            "so a cell that has made no call yet adds no figure to a sum"
        );
        // Each span ends as far off as one can and a second further.
        let spans = [("today", 25), ("hour", 1), ("week", 169), ("month", 745)];
        for (span, hours) in spans {
            let (most, more) = (hours * HOUR_MS, hours * HOUR_MS + 1000);
            assert_eq!(
                (
                    over(&usage(NOW, most), span, NOW),
                    over(&usage(NOW, more), span, NOW)
                ),
                (over(&usage(NOW, 60_000), span, NOW), Own::Unsaid),
                "{span}: an end no further off than the span is long is believed, and no other"
            );
        }
    }

    /// What `harness/lib/mesh/usage.ts` writes of one call, as its own
    /// test expects it (`harness/tests/lib/mesh/usage.test.ts`) on a
    /// machine whose clock is UTC's, the tokens left out.
    fn written() -> Value {
        json!({
            "day": "2026-11-06",
            "since": "2026-11-06T00:00:00.000Z",
            "until": "2026-11-07T00:00:00.000Z",
            "turns": {"today": 1, "last": {"at": "2026-11-06T22:30:00.000Z"}},
            "pi.cost.usd": {
                "last": 0.25,
                "today": 0.25,
                "hour": {
                    "since": "2026-11-06T22:30:00.000Z",
                    "until": "2026-11-06T23:00:00.000Z",
                    "cost": 0.25,
                },
                "week": {
                    "since": "2026-11-06T22:29:56.000Z",
                    "until": "2026-11-09T00:00:00.000Z",
                    "cost": 0.25,
                },
                "month": {
                    "since": "2026-11-06T22:29:56.000Z",
                    "until": "2026-12-01T00:00:00.000Z",
                    "cost": 0.25,
                },
            },
        })
    }

    #[test]
    fn the_shape_the_harness_writes_is_read_span_by_span() {
        let at = |text: &str| clock::ms_of(&json!(text)).expect("a time");
        let spans = ["today", "hour", "week", "month"];
        let read = |now: i64| spans.map(|span| over(&written(), span, now));
        assert_eq!(
            read(at("2026-11-06T22:45:00.000Z")),
            [Own::Floor(0.25); 4],
            "a quarter of an hour on, every span it wrote still runs"
        );
        assert_eq!(
            read(at("2026-11-06T23:05:00.000Z")),
            [
                Own::Floor(0.25),
                Own::Nothing,
                Own::Floor(0.25),
                Own::Floor(0.25)
            ],
            "past the top of the hour its hour has ended, and the rest run on"
        );
        assert_eq!(
            read(at("2026-11-09T00:00:00.000Z")),
            [Own::Nothing, Own::Nothing, Own::Nothing, Own::Floor(0.25)],
            "on the next Monday only its month still runs"
        );
        // A session that has made no call says nothing counted, and no
        // last answer (`noUsage`).
        let fresh = json!({
            "day": "2026-11-06",
            "until": "2026-11-07T00:00:00.000Z",
            "turns": {"today": 0},
            "pi.cost.usd": {"today": 0},
        });
        assert_eq!(
            (
                over(&fresh, "today", at("2026-11-06T22:45:00.000Z")),
                over(&fresh, "hour", at("2026-11-06T22:45:00.000Z")),
                last(&fresh),
                counts(&fresh),
                counts(&json!({"context": {"used": 1, "limit": 2}}))
            ),
            (Own::Nothing, Own::Nothing, None, true, false),
            "one with no call counts nothing today or this hour, and counts cost all the same"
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
            [
                Own::Floor(193.82),
                Own::Older,
                Own::Floor(193.82),
                Own::Floor(193.82)
            ],
            "today while its day is now's, which the week and the month hold, and no hour"
        );
        assert_eq!(
            ["today", "hour", "week", "month"].map(|span| within(&old, span, NOW)),
            [None, None, Some("today"), Some("today")],
            "and the two it has no word of are named as today's count"
        );
        let day = 24 * 60 * 60 * 1000;
        assert_eq!(
            (
                over(&old, "today", NOW + day),
                floor(&old, "today", NOW + day),
                over(&old, "week", NOW + day)
            ),
            (Own::Older, None, Own::Older),
            "a day later its day says nothing of today, which is unread and never none, \
             and so nothing of the week"
        );
        // The day is matched to UTC's date and no other clock's.
        for other in [NOW - day, NOW + day] {
            old["day"] = json!(date(other));
            assert_eq!(
                over(&old, "today", NOW),
                Own::Older,
                "a day either side of UTC's date is not today's"
            );
        }
    }

    /// A usage whose spans run and cost `[today, hour, week, month]`,
    /// the week ending at `week` and the month at `month`.
    fn spans(now: i64, costs: [f64; 4], week: &str, month: &str) -> Value {
        let mut usage = usage(now, 60_000);
        let [today, hour, weeks, months] = costs;
        usage["pi.cost.usd"]["today"] = json!(today);
        usage["pi.cost.usd"]["hour"]["cost"] = json!(hour);
        usage["pi.cost.usd"]["week"] = json!({"until": week, "cost": weeks});
        usage["pi.cost.usd"]["month"] = json!({"until": month, "cost": months});
        usage
    }

    // A cloud cell's harness said $104 of today and $90 of the week and
    // the month that hold it, and its page said each as counted: a week
    // below its own day (a live machine, 2026-12-18).
    #[test]
    fn a_span_never_says_a_floor_below_one_of_a_span_inside_it() {
        let at = |text: &str| clock::ms_of(&json!(text)).expect("a time");
        let all = ["today", "hour", "week", "month"];
        // Friday 18 December: the week began on Monday the 14th.
        let now = at("2026-12-18T09:00:00.000Z");
        let (week, month) = ("2026-12-21T00:00:00.000Z", "2027-01-01T00:00:00.000Z");
        let said = spans(now, [104.0, 3.0, 90.0, 90.0], week, month);
        assert_eq!(
            all.map(|span| over(&said, span, now)),
            [104.0, 3.0, 104.0, 104.0].map(Own::Floor),
            "the week and the month say today's floor, which is more than their own"
        );
        assert_eq!(
            all.map(|span| within(&said, span, now)),
            [None, None, Some("today"), Some("today")],
            "each named as today's count, the month's through the week's"
        );
        let risen = spans(now, [2.0, 3.0, 2.5, 90.0], week, month);
        assert_eq!(
            (
                all.map(|span| over(&risen, span, now)),
                all.map(|span| within(&risen, span, now))
            ),
            (
                [3.0, 3.0, 3.0, 90.0].map(Own::Floor),
                [Some("hour"), None, Some("hour"), None]
            ),
            "today says this hour's where that is more, the week after it, and a \
             month that counts more says its own"
        );
        // A span that has ended counts nothing, and lifts none over it.
        let mut ended = spans(now, [104.0, 3.0, 90.0, 90.0], week, month);
        ended["until"] = json!(clock::text_of(now));
        ended["pi.cost.usd"]["hour"]["until"] = json!(clock::text_of(now));
        assert_eq!(
            all.map(|span| over(&ended, span, now)),
            [
                Own::Nothing,
                Own::Nothing,
                Own::Floor(90.0),
                Own::Floor(90.0)
            ],
            "a day that ended says nothing of the week, which says its own"
        );
        // A week or a month the harness leaves out counted no call, and
        // holds today's all the same.
        let mut left = spans(now, [104.0, 3.0, 90.0, 90.0], week, month);
        left["pi.cost.usd"]["week"] = Value::Null;
        left["pi.cost.usd"]["month"] = Value::Null;
        assert_eq!(
            (
                all.map(|span| over(&left, span, now)),
                floor(&left, "month", now)
            ),
            ([104.0, 3.0, 104.0, 104.0].map(Own::Floor), Some(104.0)),
            "a span it counts nothing over says the floor inside it, to a sum too"
        );
    }

    // The month was said to hold the week whatever day the week began.
    #[test]
    fn a_month_holds_the_week_only_where_the_week_began_inside_it() {
        let at = |text: &str| clock::ms_of(&json!(text)).expect("a time");
        let month = "2027-01-01T00:00:00.000Z";
        let months = |now: &str, week: &str| {
            let said = spans(at(now), [4.0, 1.0, 90.0, 5.0], week, month);
            (
                over(&said, "month", at(now)),
                within(&said, "month", at(now)),
            )
        };
        assert_eq!(
            months("2026-12-02T12:00:00.000Z", "2026-12-07T00:00:00.000Z"),
            (Own::Floor(5.0), None),
            "a week begun on Monday 30 November spent some of its $90 before December, \
             so December says its own, which is more than today's"
        );
        assert_eq!(
            months("2026-12-09T12:00:00.000Z", "2026-12-14T00:00:00.000Z"),
            (Own::Floor(90.0), Some("week")),
            "one begun on Monday 7 December is inside it, and December says the week's"
        );
        // A machine seven hours behind UTC ends each at its own midnight.
        let west = |now: &str, week: &str| {
            let month = "2027-01-01T07:00:00.000Z";
            let said = spans(at(now), [4.0, 1.0, 90.0, 5.0], week, month);
            over(&said, "month", at(now))
        };
        assert_eq!(
            [
                west("2026-12-02T12:00:00.000Z", "2026-12-07T07:00:00.000Z"),
                west("2026-12-09T12:00:00.000Z", "2026-12-14T07:00:00.000Z")
            ],
            [Own::Floor(5.0), Own::Floor(90.0)],
            "and is read the same by where its ends fall"
        );
        // A machine ten hours ahead of UTC does too.
        let east = |now: &str, week: &str| {
            let month = "2026-12-31T14:00:00.000Z";
            let said = spans(at(now), [4.0, 1.0, 90.0, 5.0], week, month);
            over(&said, "month", at(now))
        };
        assert_eq!(
            [
                east("2026-12-02T12:00:00.000Z", "2026-12-06T14:00:00.000Z"),
                east("2026-12-09T12:00:00.000Z", "2026-12-13T14:00:00.000Z")
            ],
            [Own::Floor(5.0), Own::Floor(90.0)],
            "and so is one whose midnight falls on UTC's day before"
        );
        // A month that has ended says nothing of when the one that runs
        // now began: the week it counts beside it began in December.
        let january = at("2027-01-02T12:00:00.000Z");
        let over_the_end = spans(
            january,
            [4.0, 1.0, 90.0, 5.0],
            "2027-01-04T00:00:00.000Z",
            month,
        );
        assert_eq!(
            (
                over(&over_the_end, "month", january),
                within(&over_the_end, "month", january)
            ),
            (Own::Floor(4.0), Some("today")),
            "so January says today's floor, never the $90 of a week begun on 28 December"
        );
        // A month is as long as its own days: Monday 31 January 2028
        // is inside a month of thirty-one days and before February's
        // twenty-nine.
        let leap = spans(
            at("2028-02-02T12:00:00.000Z"),
            [4.0, 1.0, 90.0, 5.0],
            "2028-02-07T00:00:00.000Z",
            "2028-03-01T00:00:00.000Z",
        );
        assert_eq!(
            over(&leap, "month", at("2028-02-02T12:00:00.000Z")),
            Own::Floor(5.0),
            "a week begun the day before February says nothing of February"
        );
        // A week begun on the month's first day is inside it.
        let february = spans(
            at("2027-02-03T12:00:00.000Z"),
            [4.0, 1.0, 90.0, 5.0],
            "2027-02-08T00:00:00.000Z",
            "2027-03-01T00:00:00.000Z",
        );
        assert_eq!(
            over(&february, "month", at("2027-02-03T12:00:00.000Z")),
            Own::Floor(90.0),
            "Monday 1 February begins both, by February's twenty-eight days"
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
