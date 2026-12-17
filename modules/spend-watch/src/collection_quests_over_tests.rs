//! What each quest's sessions spent over the spans the launcher's Agents
//! says of a cell, as the collection serves them. A cell outlives its
//! sessions: read by its newest session's id alone, a cell alive since
//! October said its hour, its week and its month as one figure on 15
//! December, the day that session began, and a network's and a
//! machine's sums fell short the same way.

use super::collection;
use super::over_tests::turn_of;
use super::tests::{NOW, config};
use crate::history::History;
use crate::logs::Event;
use crate::picture::Picture;
use crate::time::{DAY, HOUR};

/// A history of four sessions' turns: two on one quest, the second of
/// them on another quest earlier in the month, one on no quest and
/// then under a quest's id its log said as empty, and one that spent
/// on a third quest before the month and the last seven days. The
/// second session started a council yesterday, in an hour it said
/// nothing in, whose one reviewer's log names no quest. A log that
/// calls its session elsewhere names the first quest, and the quest
/// spent on earlier in the month is stored as under the first.
fn spent() -> History {
    let history = History::memory();
    for (session, quest, at, total) in [
        (
            "01a1271f-aaaa",
            Some("QEST-20261001-AAAAAA"),
            NOW - 600.0,
            2.0,
        ),
        (
            "01a1271f-bbbb",
            Some("QEST-20261001-AAAAAA"),
            NOW - 2.0 * DAY,
            10.0,
        ),
        (
            "01a1271f-bbbb",
            Some("QEST-20261001-BBBBBB"),
            NOW - 10.0 * DAY,
            5.0,
        ),
        ("01a1271f-eeee", None, NOW - DAY + 60.0, 2.0),
        (
            crate::config::ELSEWHERE,
            Some("QEST-20261001-AAAAAA"),
            NOW - 3.0 * HOUR,
            7.0,
        ),
        ("01a1271f-cccc", None, NOW - 5.0 * HOUR, 6.0),
        ("01a1271f-cccc", Some(""), NOW - 4.0 * HOUR, 3.0),
        (
            "01a1271f-dddd",
            Some("QEST-20260901-CCCCCC"),
            NOW - 20.0 * DAY,
            9.0,
        ),
    ] {
        let mut turn = turn_of(session, at, total);
        turn.quest = quest.map(str::to_owned);
        history
            .add_event(&Event::Turn(turn))
            .expect("the turn is kept");
    }
    // The reviewer keeps a log this watch reads, so the run's cost is
    // counted at the reviewer's turns and not again at its start.
    history
        .add_event(&Event::Session {
            id: "01a1271f-eeee".into(),
            cwd: "/src/snapshot".into(),
            at: NOW - DAY,
            kind: None,
            machine: None,
        })
        .expect("the session is kept");
    history
        .db
        .execute(
            "INSERT INTO runs VALUES ('c1', 'a1', 'council', 'm', 'critic', '01a1271f-bbbb', ?1,
             NULL, 2.0, 0, 0, 0, 0, '[\"01a1271f-eeee\"]')",
            [NOW - DAY],
        )
        .expect("the run is kept");
    let quest = |id: &str, parent: Option<&str>| crate::quests::Quest {
        id: id.into(),
        title: id.into(),
        parent: parent.map(Into::into),
        ..crate::quests::Quest::default()
    };
    let stored = [
        quest("QEST-20261001-AAAAAA", None),
        quest("QEST-20261001-BBBBBB", Some("QEST-20261001-AAAAAA")),
    ];
    crate::quests::store(&history, &stored).expect("the quests are kept");
    history
}

// NOW is 14:30 on Wednesday 14 October: its week began on Monday the
// 12th and its month on the 1st.
#[test]
fn each_quest_says_what_its_sessions_spent_over_each_span() {
    let config = config();
    let picture = Picture::read(&spent(), &config, NOW).expect("the picture reads");
    let collected =
        serde_json::to_value(collection(&picture, &[], &config)).expect("the collection is JSON");
    let figure = |dollars: f64, said: &str| {
        serde_json::json!({
            "dollars": dollars, "estimated": false, "said": said,
        })
    };
    assert_eq!(
        collected["questsOver"],
        serde_json::json!({
            // Two sessions' spend, as one cell's: its hour and its today
            // are the newer session's, its week and month both, with the
            // council the older one started while on it. None of the
            // quest under it, and none of a session called elsewhere.
            "QEST-20261001-AAAAAA": {
                "hour": figure(2.0, "$2.00"), "today": figure(2.0, "$2.00"),
                "week": figure(14.0, "$14"), "month": figure(14.0, "$14"),
            },
            // What a session spent on the quest it had loaded then,
            // though it loaded another since.
            "QEST-20261001-BBBBBB": {
                "hour": figure(0.0, ""), "today": figure(0.0, ""),
                "week": figure(0.0, ""), "month": figure(5.0, "$5.00"),
            },
        }),
        "a quest's spans weren't the sum of what each session spent while on it and of \
         the runs it started then, or held a quest under it or a session called \
         elsewhere, or spend on no quest or under an empty id, or a quest that spent \
         before the month and the last seven days, was named"
    );
    assert_eq!(
        collected["questsOverNames"], "month",
        "a collection that names the month's quests that spent didn't say so"
    );
    assert_eq!(
        collected["sessionsOver"]["01a1271f-bbbb"]["month"]["dollars"], 17.0,
        "a session's own spans no longer say all it and its runs spent, whatever quest \
         it was on"
    );
}
