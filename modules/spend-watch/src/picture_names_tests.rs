//! A picture holds each name once, however many of its pieces bear it: a
//! session spends in many hours and a model in most, and each of 263,634
//! hour rows held its nine names as text of its own, which with a window's
//! turns held twice stood a test's process at 372 MB after one pass.

use super::Picture;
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
            {"name": "delta", "label": "Delta team token", "kind": "team", "whose": "team"},
        ],
    }))
    .unwrap()
}

/// A reviewer's `session` on another machine, with a turn of a dollar in
/// each of `hours`, on a quest and a budget its log names.
fn spent_in(history: &History, session: &str, hours: &[i64]) {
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
                 0, 0, 0, 0, 0, 1.0, 0, 0, NULL, 0, 0, NULL, 'delta')",
                rusqlite::params![session, crate::time::hour_start(*hour), hour],
            )
            .unwrap();
    }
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
    let said: Vec<String> = names(one).into_iter().map(|(_, _, text)| text).collect();
    assert_eq!(
        said,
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
