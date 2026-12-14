//! A period's spend cut by session, machine or repository, as the
//! collection keeps its rows: each says the one thing it's a row of, so
//! the launcher's Agents can open the session, machine or repository from
//! its row; and a period is cut by machine only once another spent.

use super::over_tests::turn;
use super::tests::{NOW, busy, config};
use super::{SHOWN, collection};
use crate::history::History;
use crate::logs::Event;
use crate::picture::Picture;
use crate::report::Period;
use serde_json::{Value, json};

/// The names of a report's rows as the collection keeps them, in their
/// names' order, each with what it says under `field`.
fn said<'a>(kept: &'a Value, report: &str, field: &str) -> Vec<(&'a str, &'a Value)> {
    let mut rows: Vec<(&str, &Value)> = kept["reports"][report]["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| (row["name"].as_str().unwrap_or(""), &row[field]))
        .collect();
    rows.sort_by_key(|(name, _)| *name);
    rows
}

// Two sessions whose ids begin alike are one row under the session cut,
// which is a row of neither; spend no log here knows is a row of no
// session, machine or repository.
#[test]
fn a_row_of_a_cut_says_the_one_thing_it_is_a_row_of() {
    let history = History::memory();
    let config: crate::config::Config = serde_json::from_value(json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": "/none", "zone": "UTC", "machine": "slate",
    }))
    .expect("the config reads");
    for (id, cwd, machine) in [
        ("01a1271f-aaaa", "/home/a/src/github.com/me/kelp", None),
        ("01a1271f-bbbb", "/home/a/src/github.com/me/kelp", None),
        ("02b2382a-cccc", "/home/a/src/github.com/me/kelp", None),
        (
            "03c3493b-dddd",
            "/home/a/src/github.com/me/reef",
            Some("teal"),
        ),
    ] {
        let session = Event::Session {
            id: id.into(),
            cwd: cwd.into(),
            at: NOW - 4.0 * 3600.0,
            kind: None,
            machine: machine.map(str::to_owned),
        };
        history.add_event(&session).expect("the session is kept");
        turn(&history, id, NOW - 3600.0, 1.0);
    }
    turn(&history, crate::config::ELSEWHERE, NOW - 3600.0, 1.0);
    let picture = Picture::read(&history, &config, NOW).expect("the picture reads");
    let kept = serde_json::to_value(collection(&picture, &[], &config)).expect("it is JSON");
    let none = Value::Null;
    assert_eq!(
        said(&kept, "today/session", "session"),
        [
            ("elsewhere", &none),
            ("github.com/me/kelp · 01a1271f", &none),
            ("github.com/me/kelp · 02b2382a", &json!("02b2382a-cccc")),
            ("github.com/me/reef · 03c3493b", &json!("03c3493b-dddd")),
        ],
        "a session's row didn't say its whole id, or a row of two sessions or of none said one"
    );
    assert_eq!(
        said(&kept, "today/machine", "machine"),
        [
            ("elsewhere", &none),
            ("slate", &json!("slate")),
            ("teal", &json!("teal")),
        ],
        "a machine's row didn't say its machine, or spend no log knows said one"
    );
    assert_eq!(
        said(&kept, "today/repo", "repository"),
        [
            ("github.com/me/kelp", &json!("github.com/me/kelp")),
            ("github.com/me/reef", &json!("github.com/me/reef")),
            ("no repo (pi)", &none),
        ],
        "a repository's row didn't say its repository, or work in none said one"
    );
    // A row says only what its own cut is of.
    assert_eq!(
        said(&kept, "today/session", "repository")
            .iter()
            .chain(&said(&kept, "today/model", "session"))
            .filter(|(_, of)| !of.is_null())
            .count(),
        0,
        "a row said a thing its cut isn't of"
    );
}

// A machine that brings no other machine's logs has no machines to
// tell apart, so its periods say none; once another machine spent in
// a period, that period's row and drawer cut by machine.
#[test]
fn a_period_cuts_by_machine_only_once_another_spent() {
    let (history, config) = (busy(), config());
    let mut picture = Picture::read(&history, &config, NOW).unwrap();
    let machine_lines = |picture: &Picture, period: Period| {
        let found = crate::detect::all(picture, &history, &config).unwrap();
        let made = collection(picture, &found, &config);
        let key = format!("period:{}", period.id());
        let Some(line) = made.now.iter().find(|line| line.key == key) else {
            return (false, false);
        };
        let cut = format!("{}/machine", period.id());
        let row = line.rows.iter().any(|row| row.key == cut);
        let fact = line
            .drawn
            .as_ref()
            .is_some_and(|drawn| drawn.facts.iter().any(|fact| fact.id == "most-machine"));
        (row, fact)
    };
    assert_eq!(
        machine_lines(&picture, Period::Today),
        (false, false),
        "a machine bringing no logs cut its day by machine"
    );
    let (from, to) = Period::Today.days(&picture.zone, picture.now);
    let first = picture.between(from, to)[0].hour;
    let piece = picture
        .pieces
        .iter_mut()
        .find(|piece| piece.hour == first && piece.dollars >= 1.0)
        .unwrap();
    piece.machine = "teal".into();
    let dollars = std::mem::replace(&mut piece.dollars, 0.0);
    assert_eq!(
        machine_lines(&picture, Period::Today),
        (false, false),
        "a day another machine only took turns on a plan in was cut by machine"
    );
    // Two pieces of a machine's, each too small to show alone, sum to
    // a row that shows, and the cut is that row's.
    let (start, count) = {
        let today = picture.between(from, to);
        let start = picture
            .pieces
            .iter()
            .position(|piece| std::ptr::eq(piece, &raw const today[0]))
            .unwrap();
        (start, today.len())
    };
    let small: Vec<usize> = (start..start + count)
        .filter(|&at| picture.pieces[at].machine.is_empty())
        .take(2)
        .collect();
    assert_eq!(
        small.len(),
        2,
        "the fixture's day has no two pieces to share"
    );
    let before: Vec<_> = small
        .iter()
        .map(|&at| {
            (
                picture.pieces[at].machine.clone(),
                picture.pieces[at].dollars,
            )
        })
        .collect();
    for &at in &small {
        picture.pieces[at].machine = "ochre".into();
        picture.pieces[at].dollars = SHOWN * 0.6;
    }
    assert_eq!(
        machine_lines(&picture, Period::Today),
        (true, true),
        "a machine whose pieces sum past what shows wasn't cut by machine"
    );
    for (&at, (machine, dollars)) in small.iter().zip(before) {
        picture.pieces[at].machine = machine;
        picture.pieces[at].dollars = dollars;
    }
    let piece = picture
        .pieces
        .iter_mut()
        .find(|piece| piece.machine == "teal")
        .unwrap();
    piece.dollars = dollars;
    assert_eq!(
        machine_lines(&picture, Period::Today),
        (true, true),
        "a day another machine spent in wasn't cut by machine"
    );
    assert_eq!(
        machine_lines(&picture, Period::Yesterday),
        (false, false),
        "a day before another machine spent was cut by machine"
    );
}
