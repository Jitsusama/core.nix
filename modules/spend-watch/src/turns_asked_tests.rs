//! One session's turns as the ask `turns` answers them, each case over
//! a history's kept turns.

use super::{Asked, Prices, answer};
use crate::budgets::Budgets;
use crate::estimate::Ratios;
use crate::history::History;
use crate::logs::{Cost, Event, Kind, Tokens, Turn};
use crate::time::DAY;
use serde_json::{Value, json};

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z
const SESSION: &str = "01a1271f-aaaa";

/// A turn of the session `seconds` before now that cost `total` at
/// list, on the provider `p`, its log naming no budget.
fn turn_at(seconds: f64, total: f64) -> Turn {
    Turn {
        session: SESSION.into(),
        at: NOW - seconds,
        model: "opus".into(),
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

fn keep(history: &History, turn: Turn) {
    history
        .add_event(&Event::Turn(turn))
        .expect("the turn is kept");
}

/// A history that knows the session by its header, holding a turn for
/// each of `turns`: how many seconds before now, and its list cost.
fn history(turns: &[(f64, f64)]) -> History {
    let history = History::memory();
    let header = Event::Session {
        id: SESSION.into(),
        cwd: "/work".into(),
        at: NOW - 9.0 * DAY,
        kind: None,
        machine: None,
    };
    history.add_event(&header).expect("the session is kept");
    for (seconds, total) in turns {
        keep(&history, turn_at(*seconds, *total));
    }
    history
}

/// The budgets of an account with a cap, the default, and a plan that
/// claims the provider `plan-code`.
fn budgets() -> Budgets {
    let config: crate::config::Config = serde_json::from_value(json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": "/none", "zone": "UTC",
        "budgets": [
            {"name": "proxy", "label": "The proxy", "kind": "cap", "whose": "employer",
                "default": true},
            {"name": "claude", "label": "Claude Max", "kind": "plan", "whose": "own",
                "providers": ["plan-code"]},
        ],
    }))
    .expect("a config");
    Budgets::of(&config)
}

/// The prices of an account nothing ever billed.
fn list() -> Prices {
    Prices::default()
}

fn asked(limit: usize, before: Option<i64>) -> Asked {
    Asked {
        session: SESSION.into(),
        limit,
        before: Ok(before),
    }
}

fn told(history: &History, prices: &Prices, asked: &Asked) -> Value {
    answer(history, &budgets(), prices, asked, NOW).expect("an answer")
}

/// When a turn a whole count of `seconds` before now was, as the
/// answer says it.
fn at(seconds: f64) -> i64 {
    crate::time::whole_seconds(NOW - seconds) * 1000
}

fn ats(answer: &Value) -> Vec<i64> {
    let turns = answer["turns"].as_array().expect("a list of turns");
    turns
        .iter()
        .filter_map(|turn| turn["at"].as_i64())
        .collect()
}

// A session's turns come newest first, each with when it was, its
// model, its kind, the budget it drew on, its dollars and whether they
// are estimated, and its tokens, the cache's read and written apart so
// a reader can tell a cache gone cold.
#[test]
fn a_session_s_turns_come_newest_first_each_with_its_cost_and_tokens() {
    let history = history(&[(600.0, 2.0)]);
    let mut cold = turn_at(60.0, 4.0);
    cold.kind = Kind::Compaction;
    cold.budget = Some("delta".into());
    cold.tokens = Tokens {
        input: 1200.0,
        output: 300.0,
        cache_read: 0.0,
        cache_write: 90_000.0,
        cache_write_long: 0.0,
    };
    keep(&history, cold);
    let said = told(&history, &list(), &asked(50, None));
    assert_eq!(
        said["turns"],
        json!([
            {"at": at(60.0), "model": "opus", "kind": "compaction", "budget": "delta",
                "dollars": 4.0, "estimated": false,
                "tokens": {"input": 1200, "output": 300, "cache_read": 0,
                    "cache_write": 90_000}},
            {"at": at(600.0), "model": "opus", "kind": "agent", "budget": "proxy",
                "dollars": 2.0, "estimated": false,
                "tokens": {"input": 0, "output": 0, "cache_read": 0, "cache_write": 0}},
        ])
    );
    assert_eq!(said["more"], false);
}

// A time and a count of tokens are said whole, each to the nearest: a
// time cut short would name the millisecond before the one its log
// wrote, since a stamp kept in seconds seldom holds it exactly.
#[test]
fn a_time_and_a_count_are_said_to_the_nearest_whole() {
    let history = history(&[]);
    let mut turn = turn_at(60.0004, 1.0);
    turn.tokens.input = 10.6;
    turn.tokens.cache_read = 0.4;
    keep(&history, turn);
    let said = told(&history, &list(), &asked(50, None));
    assert_eq!(ats(&said), [at(60.0)]);
    assert_eq!(said["over"]["since"], at(60.0));
    assert_eq!(said["turns"][0]["tokens"]["input"], 11);
    assert_eq!(said["turns"][0]["tokens"]["cache_read"], 0);
}

// `before` pages older: each page begins after the turn the last one
// ended on, none said twice and none skipped, and `more` says whether
// an older one is kept. Turns of one millisecond are never split
// between two pages, so a page may hold one more than its limit.
#[test]
fn before_pages_older_turns_with_none_twice_and_none_skipped() {
    let seconds = [60.0, 120.0, 180.0, 180.0, 240.0, 300.0, 360.0];
    let history = History::memory();
    for (index, seconds) in seconds.iter().enumerate() {
        let mut turn = turn_at(*seconds, 1.0);
        // Two turns of one instant differ in what they are.
        turn.tokens.input = f64::from(u8::try_from(index).expect("a small index"));
        keep(&history, turn);
    }
    let first = told(&history, &list(), &asked(3, None));
    assert_eq!(ats(&first), [at(60.0), at(120.0), at(180.0), at(180.0)]);
    assert_eq!(first["more"], true);
    let second = told(&history, &list(), &asked(3, Some(at(180.0))));
    assert_eq!(ats(&second), [at(240.0), at(300.0), at(360.0)]);
    assert_eq!(second["more"], false);
    let past = told(&history, &list(), &asked(3, Some(at(360.0))));
    assert_eq!(ats(&past), Vec::<i64>::new());
    assert_eq!(past["more"], false);
    assert_eq!(
        past["over"]["count"], 7,
        "a page past the oldest counts them all still"
    );
}

// A `before` that is no whole number is refused in words. Answered as
// though the ask named none, a reader paging by a stamp it holds as a
// fraction or as text would be told the newest page for ever.
#[test]
fn a_before_that_is_no_whole_number_is_refused() {
    let history = history(&[(60.0, 1.0), (120.0, 1.0)]);
    for odd in [json!(120_000.0), json!("120000"), json!(true), json!([])] {
        let asked = Asked::of(&json!({"session": SESSION, "before": odd}));
        let refused = answer(&history, &budgets(), &list(), &asked, NOW)
            .expect_err("a before that is no whole number was answered");
        assert_eq!(refused.code, "bad-ask", "of {odd}");
        assert!(
            refused.message.contains(&odd.to_string()),
            "the refusal doesn't say what was asked: {}",
            refused.message
        );
    }
}

// The limit is fifty unless said and two hundred at most; nought is a
// limit said, which answers what the turns are over and none of them.
#[test]
fn the_limit_is_fifty_unless_said_and_two_hundred_at_most() {
    let of = |said: Value| Asked::of(&said).limit;
    assert_eq!(of(json!({"session": SESSION})), 50);
    assert_eq!(of(json!({"session": SESSION, "limit": 7})), 7);
    assert_eq!(of(json!({"session": SESSION, "limit": 200})), 200);
    assert_eq!(of(json!({"session": SESSION, "limit": 201})), 200);
    assert_eq!(of(json!({"session": SESSION, "limit": 0})), 0);
    for odd in [json!(-3), json!(2.5), json!("7"), json!(null)] {
        assert_eq!(
            of(json!({"session": SESSION, "limit": odd})),
            50,
            "of {odd}"
        );
    }
    let said = Asked::of(&json!({"session": SESSION, "before": 1_791_988_140_000_i64}));
    assert_eq!(said, asked(50, Some(1_791_988_140_000)));
    assert_eq!(
        Asked::of(&json!({"session": SESSION, "before": null})),
        asked(50, None)
    );
    let turns: Vec<(f64, f64)> = (1..=210_u32).map(|at| (f64::from(at), 1.0)).collect();
    let history = history(&turns);
    let count = |limit: usize| ats(&told(&history, &list(), &asked(limit, None))).len();
    assert_eq!(count(50), 50);
    assert_eq!(count(200), 200);
    let none = told(&history, &list(), &asked(0, None));
    assert_eq!(none["turns"], json!([]));
    assert_eq!(none["more"], true);
    assert_eq!(none["over"]["count"], 210);
}

// What the turns are over says since when, how many, and their median
// and ninety-fifth percentile in dollars, over every turn kept and not
// the page's alone; under five turns the two are left out.
#[test]
fn under_five_turns_say_no_median() {
    let few = history(&[(60.0, 1.0), (120.0, 2.0), (180.0, 3.0), (240.0, 4.0)]);
    let said = told(&few, &list(), &asked(2, None));
    assert_eq!(said["over"], json!({"since": at(240.0), "count": 4}));
    let five = history(&[
        (60.0, 1.0),
        (120.0, 2.0),
        (180.0, 3.0),
        (240.0, 4.0),
        (300.0, 10.0),
    ]);
    let said = told(&five, &list(), &asked(2, None));
    assert_eq!(said["over"]["since"], at(300.0));
    assert_eq!(said["over"]["count"], 5);
    assert_eq!(said["over"]["median"], 3.0);
    let p95 = said["over"]["p95"]
        .as_f64()
        .expect("a ninety-fifth percentile");
    assert!(
        (p95 - 8.8).abs() < 1e-9,
        "the ninety-fifth percentile is {p95}"
    );
}

// A session known by its header whose turns were all let go answers no
// turn and a count of nought, since the eight days kept began.
#[test]
fn a_session_with_no_turn_kept_answers_none() {
    let said = told(&history(&[]), &list(), &asked(50, None));
    assert_eq!(
        said,
        json!({"turns": [], "more": false,
            "over": {"since": at(8.0 * DAY), "count": 0}})
    );
}

// A session the history knows neither a header nor a turn of is refused
// in words, as is no session named: never an empty list, which would
// read as one that spent nothing.
#[test]
fn an_unknown_session_is_refused_in_words() {
    let history = history(&[(60.0, 1.0)]);
    for unknown in ["01a1271f-zzzz", ""] {
        let asked = Asked {
            session: unknown.into(),
            limit: 50,
            before: Ok(None),
        };
        let refused = answer(&history, &budgets(), &list(), &asked, NOW).expect_err("a refusal");
        assert_eq!(refused.code, "no-session");
        assert!(
            refused.message.contains("no session") && refused.message.contains(unknown),
            "refused as: {}",
            refused.message
        );
    }
    // Turns under an id with no header are a session's all the same.
    let headless = History::memory();
    keep(&headless, turn_at(60.0, 1.0));
    assert_eq!(ats(&told(&headless, &list(), &asked(50, None))), [at(60.0)]);
}

// A plan's turn costs nothing past the plan's price: its dollars are
// nought, not estimated, its budget names the plan so the nought reads
// as a true one, and its list price is said nowhere.
#[test]
fn a_plan_s_turn_costs_nothing_and_its_list_price_is_not_said() {
    let history = history(&[]);
    let mut turn = turn_at(60.0, 3.75);
    turn.provider = "plan-code".into();
    keep(&history, turn);
    let fed = Prices {
        ratios: Ratios::fixed(&[("opus", 0.5)]),
        fed: true,
    };
    for prices in [list(), fed] {
        let said = told(&history, &prices, &asked(50, None));
        let turn = &said["turns"][0];
        assert_eq!(turn["budget"], "claude");
        assert_eq!(turn["dollars"], 0.0);
        assert_eq!(turn["estimated"], false);
        let text = said.to_string();
        assert!(
            !text.contains("3.75"),
            "a plan's list price is said: {text}"
        );
    }
}

// A metered turn's dollars are its list price times its model's
// learned ratio of bill to list, said as estimated, since no bill
// names a turn; where nothing ever billed, its list price, which is
// what pi charges at list and no estimate. The budget is the one the
// cuts work out: its provider's, else its log's, else the default.
#[test]
fn a_metered_turn_is_priced_by_its_model_s_learned_ratio() {
    let history = history(&[(60.0, 4.0)]);
    let mut logged = turn_at(120.0, 2.0);
    logged.budget = Some(String::new());
    logged.model = "never-billed".into();
    keep(&history, logged);
    let fed = Prices {
        ratios: Ratios::fixed(&[("opus", 0.5)]),
        fed: true,
    };
    let said = told(&history, &fed, &asked(50, None));
    let priced = |at: usize| {
        let turn = &said["turns"][at];
        (
            turn["budget"].clone(),
            turn["dollars"].clone(),
            turn["estimated"].clone(),
        )
    };
    assert_eq!(priced(0), (json!("proxy"), json!(2.0), json!(true)));
    assert_eq!(
        priced(1),
        (json!("proxy"), json!(2.0), json!(false)),
        "a model with no ratio of its own, where none is learned overall, is said at list"
    );
    // Once enough has billed the ratios hold one of everything
    // together, which a model never billed takes, as the hours do.
    let mut together = fed.clone();
    together.ratios.overall = Some(crate::estimate::Ratio {
        ratio: 0.25,
        ..crate::estimate::Ratio::default()
    });
    let said = told(&history, &together, &asked(50, None));
    assert_eq!(
        (&said["turns"][1]["dollars"], &said["turns"][1]["estimated"]),
        (&json!(0.5), &json!(true)),
        "a model never billed isn't priced by the ratio of everything together"
    );
    assert_eq!(
        said["turns"][0]["dollars"], 2.0,
        "its own ratio comes first"
    );
    let unfed = Prices {
        ratios: Ratios::fixed(&[("opus", 0.5)]),
        fed: false,
    };
    let said = told(&history, &unfed, &asked(50, None));
    assert_eq!(said["turns"][0]["dollars"], 4.0);
    assert_eq!(said["turns"][0]["estimated"], false);
}

/// One line asked of `hub` on a connection of its own, and its answer.
fn heard(hub: &std::sync::Arc<crate::interface::Hub>, line: &str) -> Value {
    use std::io::{BufRead, BufReader};
    let (ours, theirs) = std::os::unix::net::UnixStream::pair().expect("a pair of sockets");
    let reading = BufReader::new(theirs.try_clone().expect("a reading half"));
    let (hub, line) = (std::sync::Arc::clone(hub), line.to_owned());
    std::thread::spawn(move || hub.serve(&line, reading, theirs));
    let mut answer = String::new();
    BufReader::new(ours)
        .read_line(&mut answer)
        .expect("an answer");
    serde_json::from_str(&answer).expect("a line of JSON")
}

// The socket answers the ask from the history as it stands when asked,
// priced as the last pass learned, its `id` said back. Until a pass
// has priced, and where the hub serves only what was written and reads
// no history, it is refused as not answering; an unknown session is
// refused in words.
#[test]
fn the_socket_answers_turns_once_a_pass_has_priced() {
    use crate::interface::{Ask, Hub, ask};
    let line = format!(r#"{{"id":7,"ask":"turns","session":"{SESSION}","limit":1}}"#);
    assert_eq!(
        ask(&line),
        Ask::Turns {
            id: json!(7),
            asked: asked(1, None)
        }
    );
    let state = tempfile::tempdir().expect("a folder");
    let config: crate::config::Config = serde_json::from_value(json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": state.path(), "zone": "UTC",
    }))
    .expect("a config");
    let history = History::open(&config.history()).expect("a history");
    let now = crate::time::now().floor();
    for seconds in [60.0, 120.0] {
        let mut turn = turn_at(0.0, 2.0);
        turn.at = now - seconds;
        keep(&history, turn);
    }
    let written = std::sync::Arc::new(Hub::new(0));
    let refused = heard(&written, &line);
    assert_eq!(
        refused["error"]["code"], "not-answering",
        "of a hub that reads none"
    );
    let hub = std::sync::Arc::new(Hub::new(0));
    hub.reading(super::reader(&config));
    let refused = heard(&hub, &line);
    assert_eq!(refused["id"], 7);
    assert_eq!(
        refused["error"]["code"], "not-answering",
        "before a pass has priced"
    );
    hub.priced(&Ratios::fixed(&[("opus", 0.5)]), true);
    let said = heard(&hub, &line);
    assert_eq!(said["id"], 7);
    assert_eq!(ats(&said), [crate::time::whole_seconds(now - 60.0) * 1000]);
    assert_eq!(said["turns"][0]["dollars"], 1.0);
    assert_eq!(said["turns"][0]["estimated"], true);
    assert_eq!(said["more"], true);
    assert_eq!(said["over"]["count"], 2);
    // A turn kept since is answered at the next ask: nothing waits on
    // a pass.
    let mut turn = turn_at(0.0, 2.0);
    turn.at = now - 1.0;
    keep(&history, turn);
    assert_eq!(heard(&hub, &line)["over"]["count"], 3);
    let unknown = heard(&hub, r#"{"id":8,"ask":"turns","session":"01a1271f-zzzz"}"#);
    assert_eq!(unknown["id"], 8);
    assert_eq!(unknown["error"]["code"], "no-session");
    assert_eq!(unknown["error"]["message"], "no session 01a1271f-zzzz here");
}

// The ask reads one session's turns by the index that begins with the
// session, never the whole table: it runs when asked, on a history of
// millions of turns.
#[test]
fn a_session_s_turns_are_one_seek_of_the_index_by_session() {
    let history = history(&[]);
    let plan: Vec<String> = history
        .db
        .prepare(&format!("EXPLAIN QUERY PLAN {}", super::KEPT))
        .and_then(|mut statement| statement.query_map([SESSION], |row| row.get(3))?.collect())
        .expect("the plan reads");
    assert_eq!(plan, ["SEARCH turns USING INDEX turns_once (session=?)"]);
}
