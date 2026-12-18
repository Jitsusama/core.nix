//! What a session's day is made of, as figures the collection serves
//! beside its words: what the runs it started cost, what is left as its
//! own, and what its last answer cost. On 18 December a cell's page
//! said «the spend watch says its runs in words alone, so what is left
//! as its own is no figure it gives yet» and «the spend watch says what
//! a turn costs of no single cell yet»: the runs were words alone
//! (`helpers`), and no turn's cost was served by session.

use super::collection;
use super::over_tests::{turn, turn_of};
use super::tests::{NOW, config};
use crate::history::History;
use crate::logs::{Event, Kind, Turn};
use crate::money::dollars;
use crate::picture::Picture;
use crate::time::DAY;
use serde_json::{Value, json};

/// A run the harness recorded: its kind, the session that started it,
/// when, what it cost in all and the sessions its agents ran as.
fn run(history: &History, id: &str, kind: &str, parent: &str, started: f64, cost: f64) {
    run_of(history, (id, kind, parent), started, cost, "[]");
}

/// Such a run, whose agents ran as `sessions`, a JSON list of ids.
fn run_of(history: &History, run: (&str, &str, &str), started: f64, cost: f64, sessions: &str) {
    let (id, kind, parent) = run;
    history
        .db
        .execute(
            "INSERT INTO runs VALUES (?1, 'a1', ?2, 'opus', 'critic', ?3, ?4, NULL, ?5,
             0, 0, 0, 0, ?6)",
            rusqlite::params![id, kind, parent, started, cost, sessions],
        )
        .expect("the run is kept");
}

/// A session's header: an agent's own where `kind` names one, and
/// another machine's where `machine` does.
fn session(history: &History, id: &str, kind: Option<&str>, machine: Option<&str>) {
    let header = Event::Session {
        id: id.into(),
        cwd: "/work".into(),
        at: NOW - 4.0 * 3600.0,
        kind: kind.map(str::to_owned),
        machine: machine.map(str::to_owned),
    };
    history.add_event(&header).expect("the session is kept");
}

/// Says `session` is owed its turns, as the forgetting of its only log
/// leaves it until that log is read again to its end.
fn forget(history: &History, session: &str) {
    history
        .db
        .execute(
            "INSERT INTO meta VALUES (?1 || ?3, '0'), (?2 || ?3, '/logs/forgotten.jsonl')",
            [crate::aged::OWED, crate::aged::OWED_LOG, session],
        )
        .expect("the forgetting is kept");
}

/// What the collection says of every session's day, as it is written.
fn days(history: &History) -> Value {
    let config = config();
    let picture = Picture::read(history, &config, NOW).expect("the picture reads");
    let collected = collection(&picture, &[], &config);
    serde_json::to_value(&collected).expect("the collection is JSON")
}

/// A figure as the collection writes one.
fn figure(amount: f64) -> Value {
    json!({"dollars": amount, "estimated": false, "said": dollars(amount)})
}

/// The day one session and its runs make: ten dollars of its own, two
/// councils and a fleet today, and a fleet yesterday.
fn a_day_with_runs() -> History {
    let history = History::memory();
    turn(&history, "01a1271f-aaaa", NOW - 3600.0, 10.0);
    for (id, kind, started, cost) in [
        ("c1", "council", NOW - 1800.0, 4.0),
        ("c2", "council", NOW - 900.0, 3.0),
        ("f1", "fleet", NOW - 600.0, 2.5),
        ("f0", "fleet", NOW - DAY, 9.0),
    ] {
        run(&history, id, kind, "01a1271f-aaaa", started, cost);
    }
    history
}

// Its councils and its fleets are each a number and their sum one, of
// today alone, and what is left as its own is its today less them: the
// two add to the today `sessionsOver` says of it, so a reader has all
// three of one reading.
#[test]
fn a_session_s_runs_and_what_is_left_as_its_own_are_figures() {
    let said = days(&a_day_with_runs());
    let day = &said["sessionsToday"]["01a1271f-aaaa"];
    assert_eq!(
        day["runs"],
        json!({
            "dollars": 9.5, "estimated": false, "said": "$9.50",
            "kinds": {"councils": figure(7.0), "fleets": figure(2.5)},
        }),
        "today's runs weren't said as a sum and each kind's figure, by the kind's \
         plural as `helpers` says it"
    );
    assert_eq!(
        day["own"],
        json!({"dollars": 10.0, "estimated": false, "floor": false, "said": dollars(10.0)}),
        "what is left as its own wasn't its today less its runs"
    );
    assert_eq!(
        said["sessionsOver"]["01a1271f-aaaa"]["today"]["dollars"], 19.5,
        "its runs and its own didn't add to the today its spans say"
    );
}

// The socket tells a session's day as one record, cut from the same
// collection, so the record's `today` holds the three new fields as
// the file does, and what was served before stands as it was.
#[test]
fn a_session_s_record_holds_its_day_s_figures_as_the_file_does() {
    let history = a_day_with_runs();
    let config = config();
    let picture = Picture::read(&history, &config, NOW).expect("the picture reads");
    let collected = collection(&picture, &[], &config);
    let file = serde_json::to_value(&collected).expect("the collection is JSON");
    let record = &crate::records::records(&collected)["session:01a1271f-aaaa"];
    let fields = |day: &Value| {
        let named = day.as_object().expect("a day is an object");
        named.keys().cloned().collect::<Vec<_>>()
    };
    assert_eq!(
        fields(&record["today"]),
        ["graph", "own", "rebuilt", "runs", "turn"],
        "a session's record didn't hold its graph, what it rebuilt and the three figures"
    );
    assert_eq!(
        record["today"], file["sessionsToday"]["01a1271f-aaaa"],
        "the record's day isn't the file's"
    );
    assert_eq!(
        (&record["spent"], &record["helpers"]),
        (
            &json!(dollars(19.5)),
            &json!([
                {"on": "councils", "spent": dollars(7.0)},
                {"on": "fleets", "spent": dollars(2.5)},
            ])
        ),
        "what a session's record said before, its spend and its helpers in words, moved"
    );
}

// A run's agents that keep logs are counted at the hours their logs
// have turns in, under the session that started the run: its runs, and
// none of its own. The agent names no day of its own.
#[test]
fn a_run_s_agents_logs_are_its_starter_s_runs_and_none_of_its_own() {
    let history = History::memory();
    turn(&history, "01a1271f-aaaa", NOW - 3600.0, 10.0);
    session(&history, "01a1271f-rvwr", Some("council"), None);
    turn(&history, "01a1271f-rvwr", NOW - 1700.0, 3.0);
    let ran = ("c1", "council", "01a1271f-aaaa");
    run_of(&history, ran, NOW - 1800.0, 4.0, r#"["01a1271f-rvwr"]"#);
    let said = days(&history);
    let day = &said["sessionsToday"]["01a1271f-aaaa"];
    assert_eq!(
        (
            &day["runs"]["dollars"],
            &day["runs"]["kinds"],
            &day["own"]["dollars"]
        ),
        (&json!(4.0), &json!({"councils": figure(4.0)}), &json!(10.0)),
        "a reviewer's logged turns and the rest of its run weren't its starter's runs"
    );
    assert_eq!(
        said["sessionsToday"].get("01a1271f-rvwr"),
        None,
        "a run's agent named a day of its own"
    );
}

// A session that is itself an agent, a swarm's, has its own turns
// under its kind, which `helpers` says in words as though a helper of
// its own. They are its own work: the figures count as runs only what
// it started, so here the figures and the words differ, and the
// figures are the true ones.
#[test]
fn an_agent_s_own_turns_are_its_own_and_no_run_of_its() {
    let history = History::memory();
    session(&history, "01a1271f-swrm", Some("swarm"), None);
    turn(&history, "01a1271f-swrm", NOW - 3600.0, 5.0);
    let said = days(&history);
    let day = &said["sessionsToday"]["01a1271f-swrm"];
    assert_eq!(
        (&day["runs"], &day["own"]["dollars"]),
        (
            &json!({"dollars": 0.0, "estimated": false, "said": "", "kinds": {}}),
            &json!(5.0)
        ),
        "an agent's own turns were said as a run it started"
    );
    assert_eq!(
        said["helpers"]["01a1271f-swrm"],
        json!([{"on": "swarms", "spent": dollars(5.0)}]),
        "the words `helpers` said of an agent's own session moved"
    );
}

// Another machine's runs are recorded on that machine alone, and only
// its logs are brought: of its session the watch has read no run, so
// it says none, not a nought. What it read of the session is all its
// own.
#[test]
fn a_session_of_another_machine_leaves_its_runs_out_and_says_its_own() {
    let history = History::memory();
    session(&history, "01a1271f-teal", None, Some("teal"));
    turn(&history, "01a1271f-teal", NOW - 3600.0, 6.0);
    let said = days(&history);
    let day = &said["sessionsToday"]["01a1271f-teal"];
    assert_eq!(
        (day.get("runs"), &day["own"]),
        (
            None,
            &json!({"dollars": 6.0, "estimated": false, "floor": false, "said": dollars(6.0)})
        ),
        "a session of another machine said a figure of runs nobody here read, or \
         didn't say what was read of it as its own"
    );
}

// Its last answer is its own log's last turn of kind agent: no
// compaction and no side call after it is one, and it may be before
// today. It is said at list, as its log priced it, with when.
#[test]
fn a_session_says_what_its_last_answer_cost_and_when() {
    let history = History::memory();
    turn(&history, "01a1271f-aaaa", NOW - 3600.0, 10.0);
    turn(&history, "01a1271f-aaaa", NOW - 900.0, 0.1637);
    for (kind, at, total) in [
        (Kind::Compaction, NOW - 600.0, 2.0),
        (Kind::Side("title".into()), NOW - 300.0, 0.01),
    ] {
        let after = Turn {
            kind,
            ..turn_of("01a1271f-aaaa", at, total)
        };
        history.add_event(&Event::Turn(after)).expect("it is kept");
    }
    // Yesterday's answer, and today only a compaction.
    turn(&history, "01a1271f-bbbb", NOW - DAY, 0.5);
    let compacted = Turn {
        kind: Kind::Compaction,
        ..turn_of("01a1271f-bbbb", NOW - 1200.0, 3.0)
    };
    history
        .add_event(&Event::Turn(compacted))
        .expect("it is kept");
    let said = days(&history);
    let turn_of = |id: &str| said["sessionsToday"][id]["turn"].clone();
    assert_eq!(
        (turn_of("01a1271f-aaaa"), turn_of("01a1271f-bbbb")),
        (
            json!({"at": "2026-10-14T14:15:00Z", "list": 0.1637, "said": "$0.16"}),
            json!({"at": "2026-10-13T14:30:00Z", "list": 0.5, "said": "$0.50"}),
        ),
        "a session's last answer wasn't its last turn of kind agent, at list, with when"
    );
}

// A session whose day is a run's alone has no turn of its own in the
// history: its last answer is left out, never said as nought.
#[test]
fn a_session_the_history_holds_no_answer_of_says_no_turn() {
    let history = History::memory();
    run(
        &history,
        "c1",
        "council",
        "01a1271f-aaaa",
        NOW - 1800.0,
        4.0,
    );
    let said = days(&history);
    let day = &said["sessionsToday"]["01a1271f-aaaa"];
    assert_eq!(
        (
            day.get("turn"),
            &day["runs"]["dollars"],
            &day["own"]["dollars"]
        ),
        (None, &json!(4.0), &json!(0.0)),
        "a session with no answer in the history said one"
    );
}

// A session whose only log was forgotten has its turns out of the
// hours until that log is read again to its end: what the hours say of
// it meanwhile is part of it, so its own is a floor and says so. One
// that waits on its parent is counted whole, and is no floor.
#[test]
fn a_session_owed_its_turns_says_its_own_as_a_floor() {
    let history = History::memory();
    turn(&history, "01a1271f-aaaa", NOW - 3600.0, 4.0);
    turn(&history, "01a1271f-bbbb", NOW - 3600.0, 2.0);
    forget(&history, "01a1271f-aaaa");
    crate::aged::awaits(&history, "01a1271f-bbbb").expect("the wait is kept");
    let said = days(&history);
    let own = |id: &str| said["sessionsToday"][id]["own"].clone();
    assert_eq!(
        (own("01a1271f-aaaa"), own("01a1271f-bbbb")),
        (
            json!({"dollars": 4.0, "estimated": false, "floor": true, "said": "$4.00+"}),
            json!({"dollars": 2.0, "estimated": false, "floor": false, "said": "$2.00"}),
        ),
        "a session owed its turns didn't say its own as a floor, or one that waits on \
         its parent did"
    );
}

// The history is asked once for each session that spent today and for
// no other, each by one seek of the index that begins with the session
// and its time: no walk of the turns, and no sort.
#[test]
fn the_history_is_asked_only_of_today_s_sessions_each_by_one_seek() {
    let history = History::memory();
    turn(&history, "01a1271f-aaaa", NOW - 3600.0, 1.0);
    turn(&history, "01a1271f-bbbb", NOW - 1800.0, 1.0);
    turn(&history, "01a1271f-cccc", NOW - DAY, 1.0);
    let config = config();
    let picture = Picture::read(&history, &config, NOW).expect("the picture reads");
    let mut asked: Vec<&str> = picture.turns.last.keys().map(String::as_str).collect();
    asked.sort_unstable();
    assert_eq!(
        asked,
        ["01a1271f-aaaa", "01a1271f-bbbb"],
        "the history was asked of other than the sessions that spent today"
    );
    let alone = Picture::read_spend(&history, &config, NOW).expect("the picture reads");
    assert_eq!(
        alone.turns.last.len(),
        0,
        "a picture read for its spend alone asked the history of a session"
    );
    let plan: Vec<String> = history
        .db
        .prepare(&format!(
            "EXPLAIN QUERY PLAN {}",
            crate::session_turns::LAST
        ))
        .and_then(|mut statement| {
            statement
                .query_map(["01a1271f-aaaa"], |row| row.get(3))?
                .collect()
        })
        .expect("the plan reads");
    assert_eq!(
        plan,
        ["SEARCH turns USING INDEX turns_once (session=?)"],
        "a session's last answer isn't one seek of the index by session and time"
    );
}

// The contract's example of a session's day holds what a pass writes
// of one, for a reader of the collection to test against: a session
// with runs, one of another machine, one that is an agent itself, one
// whose day is a run's alone and one owed its turns.
#[test]
fn a_pass_writes_what_the_contract_s_example_of_a_session_s_day_holds() {
    let history = a_day_with_runs();
    turn(&history, "01a1271f-aaaa", NOW - 900.0, 0.25);
    session(&history, "01a1271f-teal", None, Some("teal"));
    turn(&history, "01a1271f-teal", NOW - 3600.0, 6.0);
    session(&history, "01a1271f-swrm", Some("swarm"), None);
    turn(&history, "01a1271f-swrm", NOW - 3600.0, 5.0);
    run(
        &history,
        "c3",
        "council",
        "01a1271f-runs",
        NOW - 1800.0,
        4.0,
    );
    turn(&history, "01a1271f-owed", NOW - 3600.0, 4.0);
    forget(&history, "01a1271f-owed");
    let said = days(&history);
    let written: Value = ["sessions", "sessionsToday", "helpers"]
        .into_iter()
        .map(|key| (key.to_owned(), said[key].clone()))
        .collect::<serde_json::Map<String, Value>>()
        .into();
    let example: Value =
        serde_json::from_str(include_str!("../contract/collection/sessions-today.json"))
            .expect("the example is JSON");
    assert_eq!(
        written, example,
        "a pass wrote other of a session's day than the contract's example holds: mend \
         the pass, or the example and whoever reads it"
    );
}
