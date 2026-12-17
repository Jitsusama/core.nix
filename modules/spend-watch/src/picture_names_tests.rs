//! A picture holds each name once, however many of its pieces bear it: a
//! session spends in many hours and a model in most, and each of 263,634
//! hour rows held its nine names as text of its own, which with a window's
//! turns held twice stood a test's process at 372 MB after one pass.
//! Each budget's hours are kept under its name copied once, so they are
//! held here to every piece of it, the first and the ones after.

use super::Picture;
use super::tests::store;
use crate::config::Config;
use crate::history::History;
use crate::series::Piece;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

fn config() -> Config {
    serde_json::from_value(serde_json::json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": "/none", "zone": "UTC",
        "budgets": [
            {"name": "proxy", "label": "Your proxy cap", "kind": "cap",
             "whose": "employer", "default": true},
            {"name": "delta", "label": "Ridge team token", "kind": "team", "whose": "team"},
            {"name": "cistern", "label": "Cistern team token", "kind": "team",
             "whose": "team"},
        ],
    }))
    .unwrap()
}

/// A reviewer's `session` on another machine, with a turn of a dollar in
/// each of `hours`, on a quest and the team's budget, which its log names.
fn spent_in(history: &History, session: &str, hours: &[i64]) {
    logged_on(history, session, "delta", hours);
}

/// A reviewer's `session` on another machine, with a turn of a dollar in
/// each of `hours`, on a quest and on `budget`, which its log names.
fn logged_on(history: &History, session: &str, budget: &str, hours: &[i64]) {
    history
        .db
        .execute(
            "INSERT INTO sessions (id, cwd, repo, started, kind, name, machine)
             VALUES (?1, '/x', 'a-repo', 0, 'council', 'a-reviewer', 'ochre')",
            [session],
        )
        .unwrap();
    for hour in hours {
        history
            .db
            .execute(
                "INSERT INTO turns VALUES (?1, ?2, ?3, 'opus', 'anthropic', 'agent', 'a-quest',
                 0, 0, 0, 0, 0, 1.0, 0, 0, NULL, 0, 0, NULL, ?4)",
                rusqlite::params![session, crate::time::hour_start(*hour), hour, budget],
            )
            .unwrap();
    }
}

/// The warehouse's bill of four dollars for `tool` in each of `hours`, to
/// `session` where the bill names one, on a model no turn here names,
/// settled through the hour after the last.
fn billed_in(history: &History, tool: &str, session: Option<&str>, hours: &[i64]) {
    let at = |hour: i64| crate::time::rfc3339(crate::time::hour_start(hour));
    for hour in hours {
        store(
            history,
            &serde_json::json!({
                "v": 1, "kind": "billed", "source": "warehouse", "hour": at(*hour),
                "tool": tool, "model": "haiku", "session": session, "dollars": 4.0,
            }),
        );
    }
    let through = hours.iter().max().map_or(0, |last| last + 1);
    store(
        history,
        &serde_json::json!({
            "v": 1, "kind": "settled", "source": "warehouse", "through": at(through),
        }),
    );
}

/// A council's run `run`, begun from `parent` in `hour`, of five dollars,
/// its agent's sessions `logs`: none where the agent kept no log.
fn ran(history: &History, run: &str, parent: &str, hour: i64, logs: &[&str]) {
    history
        .db
        .execute(
            "INSERT INTO runs VALUES (?1, 'a1', 'council', 'sonnet', 'critic', ?2, ?3, NULL,
             5.0, 0, 0, 0, 0, ?4)",
            rusqlite::params![
                run,
                parent,
                crate::time::hour_start(hour),
                serde_json::json!(logs).to_string()
            ],
        )
        .unwrap();
}

/// The pieces of `picture` that `mine` picks, in hour order, an hour's
/// by their tools.
fn picked(picture: &Picture, mine: impl Fn(&Piece) -> bool) -> Vec<&Piece> {
    let mut pieces: Vec<&Piece> = picture.pieces.iter().filter(|piece| mine(piece)).collect();
    pieces.sort_by_key(|piece| (piece.hour, piece.tool.to_string()));
    pieces
}

/// What each name of `piece` says.
fn said(piece: &Piece) -> Vec<String> {
    names(piece).into_iter().map(|(_, _, text)| text).collect()
}

/// Each name a piece bears: what it names, where its text lies, and the
/// text.
fn names(piece: &Piece) -> [(&'static str, *const u8, String); 9] {
    [
        ("tool", piece.tool.as_ptr(), piece.tool.to_string()),
        ("model", piece.model.as_ptr(), piece.model.to_string()),
        ("session", piece.session.as_ptr(), piece.session.to_string()),
        (
            "quest",
            piece.quest.as_deref().map_or(std::ptr::null(), str::as_ptr),
            piece.quest.as_deref().unwrap_or_default().to_owned(),
        ),
        ("repo", piece.repo.as_ptr(), piece.repo.to_string()),
        ("kind", piece.kind.as_ptr(), piece.kind.to_string()),
        ("persona", piece.persona.as_ptr(), piece.persona.to_string()),
        ("budget", piece.budget.as_ptr(), piece.budget.to_string()),
        ("machine", piece.machine.as_ptr(), piece.machine.to_string()),
    ]
}

/// The names `one` and `other` each hold text of their own for.
fn held_twice(one: &Piece, other: &Piece) -> Vec<&'static str> {
    names(one)
        .into_iter()
        .zip(names(other))
        .filter(|((_, here, _), (_, there, _))| here != there)
        .map(|((name, _, _), _)| name)
        .collect()
}

// Two sessions alike in all but their ids, each spending in two hours,
// make four pieces, and every name any two of them share is the one text,
// held once: where each piece held text of its own, a picture's memory
// grew by nine names a row. Two pieces of one session share its id too,
// and two sessions' pieces share all but that: their repo, kind, persona
// and machine, which the sessions' rows give, as well as the model, quest
// and budget their turns give.
#[test]
fn pieces_that_share_a_name_hold_it_once() {
    let history = History::memory();
    let hour = crate::time::hour_of(NOW);
    spent_in(&history, "s1", &[hour - 1, hour]);
    spent_in(&history, "s2", &[hour - 1, hour]);
    let picture = Picture::read(&history, &config(), NOW).unwrap();
    let mut pieces: Vec<&Piece> = picture.pieces.iter().collect();
    pieces.sort_by_key(|piece| (piece.session.to_string(), piece.hour));
    let [one, later, other, _] = pieces.as_slice() else {
        panic!(
            "two sessions in two hours made {} pieces, not four",
            pieces.len()
        );
    };
    assert_eq!(
        said(one),
        [
            "pi",
            "opus",
            "s1",
            "a-quest",
            "a-repo",
            "subagent:council",
            "a-reviewer",
            "delta",
            "ochre"
        ],
        "the first piece's names aren't its session's"
    );
    assert_eq!(
        held_twice(one, later),
        Vec::<&str>::new(),
        "two pieces of one session each hold text of their own for these names"
    );
    assert_eq!(
        held_twice(one, other),
        ["session"],
        "two sessions' pieces each hold text of their own for more than their ids"
    );
}

// A bill names its tool, model, session and budget in every hour it
// bills, and those are read beside the hours, by the window's own keeper.
// A session billed in two hours its log said nothing in makes a piece an
// hour from the bill alone, and the two hold one text for each name: the
// names the bill gives, the session's machine, and the empty name each
// bears where a bill says no repo and no persona. Another tool's bill
// names no session, and its tool is its kind too.
#[test]
fn two_hours_of_a_bill_hold_its_names_once() {
    let history = History::memory();
    let hour = crate::time::hour_of(NOW);
    spent_in(&history, "s1", &[hour - 1, hour]);
    billed_in(&history, "pi", Some("s1"), &[hour - 3, hour - 2]);
    billed_in(&history, "cursor", None, &[hour - 3, hour - 2]);
    let picture = Picture::read(&history, &config(), NOW).unwrap();
    let pieces = picked(&picture, |piece| piece.model == "haiku");
    let [another, one, another_later, later] = pieces.as_slice() else {
        panic!(
            "two tools' bills in two hours made {} pieces, not four",
            pieces.len()
        );
    };
    assert_eq!(
        said(another),
        ["cursor", "haiku", "", "", "", "cursor", "", "proxy", ""],
        "another tool's piece isn't called what its bill says"
    );
    assert_eq!(
        held_twice(another, another_later),
        Vec::<&str>::new(),
        "two hours of another tool's bill each hold text of their own for these names"
    );
    assert_eq!(
        said(one),
        ["pi", "haiku", "s1", "", "", "agent", "", "proxy", "ochre"],
        "a bill's piece isn't called what its bill and its session say"
    );
    assert_eq!(
        held_twice(one, later),
        Vec::<&str>::new(),
        "two hours of one bill each hold text of their own for these names"
    );
}

// A run names the session that began it, its model, its kind and its
// persona, and each run is a row of its own: two runs one session began
// make a piece each of what no log covers, and the two hold one text for
// each name, the run's own and those the session that began them gives.
#[test]
fn two_runs_of_one_session_hold_their_names_once() {
    let history = History::memory();
    let hour = crate::time::hour_of(NOW);
    spent_in(&history, "s1", &[hour - 1, hour]);
    ran(&history, "run-a", "s1", hour - 1, &[]);
    ran(&history, "run-b", "s1", hour, &[]);
    let picture = Picture::read(&history, &config(), NOW).unwrap();
    let pieces = picked(&picture, |piece| piece.persona == "critic");
    let [one, other] = pieces.as_slice() else {
        panic!("two runs made {} pieces, not two", pieces.len());
    };
    assert_eq!(
        said(one),
        [
            "pi",
            "sonnet",
            "s1",
            "a-quest",
            "a-repo",
            "subagent:council",
            "critic",
            "delta",
            "ochre"
        ],
        "a run's piece isn't called what its run and the session that began it say"
    );
    assert_eq!(
        held_twice(one, other),
        Vec::<&str>::new(),
        "two runs of one session each hold text of their own for these names"
    );
}

// A run's agent that keeps a log has its turns shown as the run's: under
// the session that began the run, as the run's kind and persona, and on
// the budget the agent's own log names, which here is neither the one
// that session draws on nor the default a log that names none falls to.
// That budget is read from each turn as it is labelled, so an agent
// spending in two hours makes two pieces that hold one text for each
// name, the budget's among them.
#[test]
fn two_hours_of_a_run_s_agent_hold_its_names_once() {
    let history = History::memory();
    let hour = crate::time::hour_of(NOW);
    spent_in(&history, "s1", &[hour - 1, hour]);
    logged_on(&history, "its-agent", "cistern", &[hour - 1, hour]);
    ran(&history, "run-a", "s1", hour - 1, &["its-agent"]);
    let picture = Picture::read(&history, &config(), NOW).unwrap();
    let pieces = picked(&picture, |piece| {
        piece.persona == "critic" && piece.model == "opus"
    });
    let [one, later] = pieces.as_slice() else {
        panic!(
            "a run's agent in two hours made {} pieces, not two",
            pieces.len()
        );
    };
    assert_eq!(
        said(one),
        [
            "pi",
            "opus",
            "s1",
            "a-quest",
            "a-repo",
            "subagent:council",
            "critic",
            "cistern",
            "ochre"
        ],
        "an agent's piece isn't called what its run, its log and the run's session say"
    );
    assert_eq!(
        held_twice(one, later),
        Vec::<&str>::new(),
        "two hours of a run's agent each hold text of their own for these names"
    );
}

// Every hour's dollars are summed, and each budget's apart. Two sessions
// on the team's budget in the same two hours make two pieces an hour of
// it: the first piece of the budget brings its name, the three after find
// it there, two of them in an hour the budget already holds, and each of
// its hours holds both sessions' dollars. A bill on the default budget in
// two other hours is in that budget's hours alone.
#[test]
fn a_budget_s_hours_hold_every_piece_of_it() {
    let history = History::memory();
    let hour = crate::time::hour_of(NOW);
    spent_in(&history, "s1", &[hour - 1, hour]);
    spent_in(&history, "s2", &[hour - 1, hour]);
    billed_in(&history, "cursor", None, &[hour - 3, hour - 2]);
    let picture = Picture::read(&history, &config(), NOW).unwrap();
    let ago = |hours: &std::collections::BTreeMap<i64, f64>| -> Vec<(i64, f64)> {
        hours
            .iter()
            .map(|(at, dollars)| (hour - at, *dollars))
            .collect()
    };
    let mut budgets: Vec<(&str, Vec<(i64, f64)>)> = picture
        .budget_hours
        .iter()
        .map(|(budget, hours)| (budget.as_str(), ago(hours)))
        .collect();
    budgets.sort_by_key(|(budget, _)| *budget);
    assert_eq!(
        budgets,
        [
            ("delta", vec![(1, 2.0), (0, 2.0)]),
            ("proxy", vec![(3, 4.0), (2, 4.0)]),
        ],
        "a budget's hours, as hours ago and dollars, aren't every piece of it and no other's"
    );
    assert_eq!(
        ago(&picture.hours),
        [(3, 4.0), (2, 4.0), (1, 2.0), (0, 2.0)],
        "an hour's dollars aren't every piece's in it"
    );
}
