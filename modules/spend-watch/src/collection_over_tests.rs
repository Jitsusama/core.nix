//! What each session spent over the spans the launcher's Agents says of
//! it, the last hour, today, this week and this month, as the collection
//! serves them: on 14 December the place had a session's today alone, so
//! its week, its month and what it was spending now were said nowhere.

use super::collection;
use super::tests::{NOW, config};
use crate::history::History;
use crate::logs::{Cost, Event, Kind, Tokens, Turn};
use crate::picture::Picture;
use crate::time::{DAY, HOUR};

/// One turn of `session` that cost `total` dollars at `at`, on no quest
/// and rebuilding nothing. Other files' cases make their turns of it,
/// so a turn's fields are spelled once.
pub(crate) fn turn_of(session: &str, at: f64, total: f64) -> Turn {
    Turn {
        session: session.into(),
        at,
        model: "m".into(),
        provider: "p".into(),
        kind: Kind::Agent,
        tokens: Tokens::default(),
        cost: Cost {
            total,
            ..Cost::default()
        },
        quest: None,
        budget: None,
        gap: None,
        rebuilt: 0.0,
        rebuilt_cost: 0.0,
        cause: None,
    }
}

/// Such a turn, kept in `history`.
pub(super) fn turn(history: &History, session: &str, at: f64, total: f64) {
    history
        .add_event(&Event::Turn(turn_of(session, at, total)))
        .expect("the turn is kept");
}

// NOW is 14:30 on Wednesday 14 October: its week began on Monday the
// 12th and its month on the 1st.
#[test]
fn each_session_says_what_it_spent_over_each_span() {
    let history = History::memory();
    for (session, at, total) in [
        // This clock hour, whole, and half of the one before it: the
        // last sixty minutes reach back to 13:30.
        ("01a1271f-aaaa", NOW - 600.0, 2.0),
        ("01a1271f-aaaa", NOW - 2400.0, 4.0),
        ("01a1271f-aaaa", NOW - 5.0 * HOUR, 6.0),
        ("01a1271f-aaaa", NOW - 2.0 * DAY, 10.0),
        ("01a1271f-aaaa", NOW - 10.0 * DAY, 20.0),
        ("01a1271f-aaaa", NOW - 20.0 * DAY, 40.0),
        // Friday the 9th: in the last seven days, before this week.
        ("01a1271f-bbbb", NOW - 5.0 * DAY, 3.0),
        // The 4th alone: this month, and not in the last seven days.
        ("01a1271f-cccc", NOW - 10.0 * DAY, 5.0),
        // The 24th of September alone: neither.
        ("01a1271f-dddd", NOW - 20.0 * DAY, 9.0),
    ] {
        turn(&history, session, at, total);
    }
    let config = config();
    let picture = Picture::read(&history, &config, NOW).expect("the picture reads");
    let collected = collection(&picture, &[], &config);
    let figure = |dollars: f64, said: &str| {
        serde_json::json!({
            "dollars": dollars, "estimated": said.starts_with("about"), "said": said,
        })
    };
    let collected = serde_json::to_value(&collected).expect("the collection is JSON");
    let named = &collected["sessionsOverNames"];
    // The word and whom it promises are held as one: a rule that came
    // to name fewer, mended in this case alone, would leave the file
    // saying `month` over them (round 000524, F2, F8, F16).
    assert_eq!(
        named, "month",
        "a collection that names the month's spenders didn't say so"
    );
    assert_eq!(
        collected["sessionsOver"],
        serde_json::json!({
            // The hour before gave half of its four dollars as though it
            // were spent evenly, so the last hour is said as about.
            "01a1271f-aaaa": {
                "hour": figure(4.0, "about $4.00"), "today": figure(12.0, "$12"),
                "week": figure(22.0, "$22"), "month": figure(42.0, "$42"),
            },
            "01a1271f-bbbb": {
                "hour": figure(0.0, ""), "today": figure(0.0, ""),
                "week": figure(0.0, ""), "month": figure(3.0, "$3.00"),
            },
            // Named for its month alone: left out, a reader that sums a
            // network's month couldn't tell a session that spent nothing
            // this month from one that spent before the last seven days.
            "01a1271f-cccc": {
                "hour": figure(0.0, ""), "today": figure(0.0, ""),
                "week": figure(0.0, ""), "month": figure(5.0, "$5.00"),
            },
        }),
        "a session's spans weren't each said, or one that spent this month and not in \
         the last seven days wasn't named, or one that spent in neither was"
    );
}

// In a month's first days the last seven reach into the month before:
// a session that spent then alone is still named, for its week and
// its hour, though its month says nothing. Read here on Friday 2
// October, of a session that spent on Tuesday 29 September.
#[test]
fn a_session_that_spent_in_the_last_seven_days_and_not_this_month_is_still_named() {
    let history = History::memory();
    let read_at = NOW - 12.0 * DAY;
    turn(&history, "01a1271f-eeee", read_at - 3.0 * DAY, 7.0);
    let config = config();
    let picture = Picture::read(&history, &config, read_at).expect("the picture reads");
    let collected = collection(&picture, &[], &config);
    let spans = collected.sessions_over.get("01a1271f-eeee");
    assert_eq!(
        spans.map(|spans| (spans.week.said.as_str(), spans.month.said.as_str())),
        Some(("$7.00", "")),
        "a session that spent last month, in the last seven days, wasn't named with \
         its week and no month"
    );
}

// A build before 15 December named only the last seven days' spenders,
// in the same shape, and a reader can run beside an older watch: so the
// collection says which sessions it names, for a reader to take one it
// doesn't name as having spent nothing this month. A watch on hold
// names none and says neither.
#[test]
fn the_collection_says_its_spans_name_the_months_spenders_and_a_hold_says_neither() {
    let config = config();
    let picture = Picture::read(&History::memory(), &config, NOW).expect("the picture reads");
    let collected =
        serde_json::to_value(collection(&picture, &[], &config)).expect("the collection is JSON");
    assert_eq!(
        collected["sessionsOverNames"], "month",
        "a collection didn't say its spans name each of the month's spenders"
    );
    let held = serde_json::to_value(super::held(1, None)).expect("a hold is JSON");
    assert_eq!(
        (held.get("sessionsOverNames"), &held["sessionsOver"]),
        (None, &serde_json::json!({})),
        "a watch on hold, which read nothing, said whom its spans name"
    );
}

// A reader may take a session the spans don't name as having spent
// nothing this month only where its logs are ones this watch reads, and
// until 15 December nothing in the file said which machines' those
// are: a reader could only infer one from a session it found named.
// The collection names them as its config does, this machine first,
// then each brought here; a watch on hold, which read nothing, names
// none.
#[test]
fn the_collection_names_the_machines_whose_logs_it_reads_and_a_hold_names_none() {
    let brought: crate::config::Config = serde_json::from_value(serde_json::json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": "/none", "zone": "UTC", "machine": "slate",
        "machines": [
            {"name": "teal", "sessions": "/m/teal"},
            {"name": "ochre", "sessions": "/m/ochre"},
        ],
    }))
    .expect("a config that brings two machines' logs");
    let alone = config();
    let read = |config: &crate::config::Config| {
        let picture = Picture::read(&History::memory(), config, NOW).expect("the picture reads");
        serde_json::to_value(collection(&picture, &[], config)).expect("the collection is JSON")
    };
    assert_eq!(
        (
            &read(&brought)["machinesRead"],
            &read(&alone)["machinesRead"]
        ),
        (
            &serde_json::json!(["slate", "teal", "ochre"]),
            &serde_json::json!([alone.machine()])
        ),
        "a collection didn't name this machine and then each whose logs are brought here"
    );
    let held = serde_json::to_value(super::held(1, None)).expect("a hold is JSON");
    assert_eq!(
        held.get("machinesRead"),
        None,
        "a watch on hold, which read nothing, named machines it reads"
    );
}

// The last hour is no part of today: at ten past midnight its sixty
// minutes reach fifty into yesterday, so a session that spent only
// before midnight says a last hour and no today.
#[test]
fn just_after_midnight_the_last_hour_can_be_more_than_today() {
    let history = History::memory();
    let midnight = NOW - 14.5 * HOUR;
    turn(&history, "01a1271f-aaaa", midnight - 1200.0, 6.0);
    let config = config();
    let picture = Picture::read(&history, &config, midnight + 600.0).expect("the picture reads");
    let collected = collection(&picture, &[], &config);
    let spans = collected.sessions_over.get("01a1271f-aaaa");
    assert_eq!(
        spans.map(|spans| (spans.hour.said.as_str(), spans.today.said.as_str())),
        Some(("about $5.00", "")),
        "the last hour didn't reach into yesterday, or yesterday's spend was said as today's"
    );
}

// A day no session has spent on says nothing, rather than "$0.00".
#[test]
fn no_session_spending_says_nothing() {
    let config = config();
    let picture = Picture::read(&History::memory(), &config, NOW).unwrap();
    let collected = collection(&picture, &[], &config);
    assert_eq!(collected.agents_today, "");
    assert!(
        collected.sessions_today.is_empty(),
        "a day with no spending named sessions: {:?}",
        collected.sessions_today
    );
    assert!(
        collected.sessions_over.is_empty(),
        "a history with no spending named sessions over its spans: {:?}",
        collected.sessions_over
    );
}
