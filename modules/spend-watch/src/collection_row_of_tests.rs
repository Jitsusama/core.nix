//! A period's spend cut by session, machine or repository, as the
//! collection keeps its rows: each says the one thing it's a row of, so
//! the launcher's Agents can open the session, machine or repository from
//! its row; and a period is cut by machine only once another spent.

use super::over_tests::turn;
use super::tests::{NOW, busy, config};
use super::{SHOWN, collection};
use crate::config::ELSEWHERE;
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

const KELP: &str = "/home/a/src/github.com/me/kelp";
const REEF: &str = "/home/a/src/github.com/me/reef";

/// The machine slate's config, with nothing of its own to read.
fn slate() -> crate::config::Config {
    serde_json::from_value(json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": "/none", "zone": "UTC", "machine": "slate",
    }))
    .expect("the config reads")
}

/// The picture slate reads of a day each of `sessions` spent a dollar in,
/// an hour ago: each by its id, where it worked and the machine its log
/// was brought from. One that worked nowhere has no log.
fn day(sessions: &[(&str, &str, Option<&str>)]) -> Picture {
    let history = History::memory();
    for &(id, cwd, machine) in sessions {
        if !cwd.is_empty() {
            let session = Event::Session {
                id: id.into(),
                cwd: cwd.into(),
                at: NOW - 4.0 * 3600.0,
                kind: None,
                machine: machine.map(str::to_owned),
            };
            history.add_event(&session).expect("the session is kept");
        }
        turn(&history, id, NOW - 3600.0, 1.0);
    }
    Picture::read(&history, &slate(), NOW).expect("the picture reads")
}

/// What slate's collection keeps of `picture`, as JSON.
fn kept_of(picture: &Picture) -> Value {
    serde_json::to_value(collection(picture, &[], &slate())).expect("it is JSON")
}

// Two sessions begun in the same minute or so have ids alike in their
// first eight characters: each is still a row of its own, named by its
// id's last four too. Spend no log here knows is a row of no session,
// machine or repository.
#[test]
fn a_row_of_a_cut_says_the_one_thing_it_is_a_row_of() {
    let kept = kept_of(&day(&[
        ("01a1271f-aaaa", KELP, None),
        ("01a1271f-bbbb", KELP, None),
        ("02b2382a-cccc", KELP, None),
        ("03c3493b-dddd", REEF, Some("teal")),
        (ELSEWHERE, "", None),
    ]));
    let none = Value::Null;
    assert_eq!(
        said(&kept, "today/session", "session"),
        [
            ("elsewhere", &none),
            (
                "github.com/me/kelp · 01a1271f…aaaa",
                &json!("01a1271f-aaaa")
            ),
            (
                "github.com/me/kelp · 01a1271f…bbbb",
                &json!("01a1271f-bbbb")
            ),
            ("github.com/me/kelp · 02b2382a", &json!("02b2382a-cccc")),
            ("github.com/me/reef · 03c3493b", &json!("03c3493b-dddd")),
        ],
        "a session's row didn't say its whole id, two begun together shared a row, or a row \
         of none said one"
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

// A name two sessions still share, their ids alike at both ends, is a row
// of neither; and a name one thing shares with spend that's of nothing,
// as a brought machine named as spend no log knows is, is a row of none.
#[test]
fn a_name_shared_past_its_tail_or_with_no_thing_says_none() {
    let kept = kept_of(&day(&[
        ("04d45a4c-aaaa-zzzz", KELP, None),
        ("04d45a4c-bbbb-zzzz", KELP, None),
        ("05e56b5d-eeee", REEF, Some(ELSEWHERE)),
        (ELSEWHERE, "", None),
    ]));
    let none = Value::Null;
    assert_eq!(
        said(&kept, "today/session", "session"),
        [
            ("elsewhere", &none),
            ("github.com/me/kelp · 04d45a4c…zzzz", &none),
            ("github.com/me/reef · 05e56b5d", &json!("05e56b5d-eeee")),
        ],
        "a row two sessions still share said one of them"
    );
    assert_eq!(
        said(&kept, "today/machine", "machine"),
        [("elsewhere", &none), ("slate", &json!("slate"))],
        "a row a machine shares with spend no log knows said the machine"
    );
}

// Work in a directory that's no checkout and no tree is named by the
// directory, which is no repository to open; another tool's bill names
// no session, machine or repository at all.
#[test]
fn a_directory_s_bare_name_and_another_tool_s_bill_say_none() {
    let mut picture = day(&[
        ("02b2382a-cccc", KELP, None),
        ("06f67c6e-ffff", "/home/a/notes", None),
    ]);
    let mut bill = picture.pieces[0].clone();
    (bill.tool, bill.session, bill.repo) = ("codex".into(), "".into(), "".into());
    picture.pieces.push(bill);
    let kept = kept_of(&picture);
    let none = Value::Null;
    assert_eq!(
        said(&kept, "today/repo", "repository"),
        [
            ("github.com/me/kelp", &json!("github.com/me/kelp")),
            ("no repo (codex)", &none),
            ("notes", &none),
        ],
        "a directory's bare name was said as a repository, or another tool's bill said one"
    );
    assert_eq!(
        said(&kept, "today/session", "session"),
        [
            ("codex (no session)", &none),
            ("github.com/me/kelp · 02b2382a", &json!("02b2382a-cccc")),
            ("notes · 06f67c6e", &json!("06f67c6e-ffff")),
        ],
        "another tool's bill said a session"
    );
    assert_eq!(
        said(&kept, "today/machine", "machine"),
        [("codex (no machine)", &none), ("slate", &json!("slate"))],
        "another tool's bill said a machine"
    );
}

// The row summing those left out past a report's top is a row of none,
// though a machine be named as it is.
#[test]
fn the_row_summing_those_left_out_says_none() {
    let names: Vec<String> = (1..=13)
        .map(|at| format!("m{at:02}"))
        .chain(["2 more".to_owned()])
        .collect();
    let ids: Vec<String> = (0..names.len())
        .map(|at| format!("{at:02}a1271f-aaaa"))
        .collect();
    let sessions: Vec<(&str, &str, Option<&str>)> = ids
        .iter()
        .zip(&names)
        .map(|(id, name)| (id.as_str(), KELP, Some(name.as_str())))
        .collect();
    let kept = kept_of(&day(&sessions));
    let of = |summing: bool| -> Vec<&Value> {
        kept["reports"]["today/machine"]["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|row| row["name"] == "2 more")
            .filter(|row| row["key"].as_str().unwrap_or("").ends_with("/more") == summing)
            .map(|row| &row["machine"])
            .collect()
    };
    assert_eq!(
        of(false),
        [&json!("2 more")],
        "a machine's row didn't say its machine"
    );
    assert_eq!(
        of(true),
        [&Value::Null],
        "the row summing those left out said it's a machine's"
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
