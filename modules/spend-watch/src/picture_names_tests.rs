//! A picture holds each name once, however many of its pieces bear it: a
//! session spends in many hours and a model in most, and a history of
//! 263,634 hour rows held each row's nine names as text of its own, twice
//! over, 372 MB of a daemon's memory at its first pass.

use super::Picture;
use crate::config::Config;
use crate::history::History;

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

/// A reviewer's session on another machine, with a turn of a dollar in
/// each of `hours`, on a quest and a budget its log names.
fn spent_in(history: &History, hours: &[i64]) {
    history
        .db
        .execute(
            "INSERT INTO sessions (id, cwd, repo, started, kind, name, machine)
             VALUES ('s1', '/x', 'a-repo', 0, 'council', 'a-reviewer', 'ochre')",
            [],
        )
        .unwrap();
    for hour in hours {
        history
            .db
            .execute(
                "INSERT INTO turns VALUES ('s1', ?1, ?2, 'opus', 'anthropic', 'agent', 'a-quest',
                 0, 0, 0, 0, 0, 1.0, 0, 0, NULL, 0, 0, NULL, 'delta')",
                rusqlite::params![crate::time::hour_start(*hour), hour],
            )
            .unwrap();
    }
}

// Two hours of one session make two pieces, and every name the two share
// is the one text, held once: where each piece held text of its own, a
// picture's memory grew by nine names a row.
#[test]
fn two_pieces_of_one_session_hold_each_of_its_names_once() {
    let history = History::memory();
    let hour = crate::time::hour_of(NOW);
    spent_in(&history, &[hour - 1, hour]);
    let picture = Picture::read(&history, &config(), NOW).unwrap();
    let [one, other] = picture.pieces.as_slice() else {
        panic!(
            "two hours of one session made {} pieces, not two",
            picture.pieces.len()
        );
    };
    let names = |piece: &crate::series::Piece| {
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
        "the first piece's names aren't the session's"
    );
    let twice: Vec<&str> = names(one)
        .into_iter()
        .zip(names(other))
        .filter(|((_, here, _), (_, there, _))| here != there)
        .map(|((name, _, _), _)| name)
        .collect();
    assert_eq!(
        twice,
        Vec::<&str>::new(),
        "two pieces of one session each hold text of their own for these names"
    );
}
