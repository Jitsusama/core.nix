//! A cell's footer: the status line a session's presence says a window
//! may draw for it, which its cell says whole where it holds its shape
//! and not at all where it doesn't. And, after it, its mission, which
//! its cell says whole as its session's record does, and what it is
//! answered by, which its cell says of the want that record keeps.
//! Last, that a session's own words are said again only in a record
//! kept for it.
//!
//! Most cases read the footer by [`said_of`], which answers null for a
//! cell that says none, so they would pass a cell saying `footer` as
//! null too: `a_footer_past_a_bound_costs_its_cell_nothing_else` is the
//! one that holds the key is not there at all.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::*;
use crate::node::formed::Formed;
use crate::record::{Ends, Mission, Session};

/// A session at REEF01, in a window titled for what it reads, whose
/// presence says `footer`, a repository and its quest's title.
fn saying(footer: &Value) -> Session {
    session(&json!({
        "repo": "skiff", "footer": footer,
        "questInfo": {"short": "reef01", "title": "The reef"},
    }))
}

/// The session at REEF01, saying `presence`.
fn session(presence: &Value) -> Session {
    serde_json::from_value(json!({
        "id": "019a0000-0000-7000-8000-000000000001",
        "address": "REEF01",
        "machine": "kestrel",
        "groups": ["reef"],
        "state": "busy",
        "title": "Reads the reef",
        "at": "2026-11-15T15:50:00Z",
        "presence": presence,
    }))
    .expect("a session")
}

/// The record of the cell the node makes of `session`.
fn cell_of(session: Session) -> Value {
    let none = BTreeMap::new();
    let dir = tempfile::tempdir().expect("a folder");
    let formed = Formed::at(dir.path().join("formed.json"));
    let sessions = [session];
    let held = Holding {
        machine: "kestrel",
        teams: &none,
        sessions: &sessions,
        machines: &none,
        receptors: &none,
        builders: &none,
        formed: &formed,
        woven: &[],
    };
    let records = records(&held, &|_: &Session| Some("running"));
    records[&daemon::key(KIND, "REEF01")].value()
}

/// The footer the cell made of a presence saying `footer` says, or null
/// where it says none.
fn said_of(footer: &Value) -> Value {
    cell_of(saying(footer))
        .get("footer")
        .cloned()
        .unwrap_or_default()
}

/// A part reading `text`, ranked `rank`.
fn part(text: &str, rank: u8) -> Value {
    json!({"text": text, "rank": rank})
}

/// A footer its session draws itself, with `left` on its left and
/// nothing on its right.
fn with_left(left: &[Value]) -> Value {
    json!({"drawn": true, "left": left, "right": []})
}

/// `many` parts, each reading its place.
fn parts(many: u8) -> Vec<Value> {
    (0..many).map(|n| part(&format!("part {n}"), n)).collect()
}

#[test]
fn a_cell_says_the_footer_its_presence_says() {
    let footer = json!({
        "drawn": false,
        "left": [part("opus", 110), part("main", 80)],
        "right": [part("12% of 200k", 10)],
    });
    assert_eq!(
        said_of(&footer),
        footer,
        "each part in its place, by its side"
    );
    let none = with_left(&[]);
    assert_eq!(said_of(&none), none, "and one of no parts as it is said");
    assert!(
        LIVE.contains(&"footer"),
        "among the fields that change while a cell lives"
    );
}

#[test]
fn a_side_holds_twelve_parts_and_no_thirteenth() {
    let twelve = with_left(&parts(12));
    assert_eq!(said_of(&twelve), twelve, "twelve on the left");
    assert_eq!(
        said_of(&with_left(&parts(13))),
        Value::Null,
        "thirteen on the left"
    );
    let right = |many: u8| json!({"drawn": true, "left": [], "right": parts(many)});
    assert_eq!(said_of(&right(12)), right(12), "twelve on the right");
    assert_eq!(said_of(&right(13)), Value::Null, "thirteen on the right");
}

#[test]
fn a_part_reads_eighty_characters_and_no_more() {
    // Counted as characters, not bytes: each of these is two bytes.
    let eighty = with_left(&[part(&"é".repeat(80), 0)]);
    assert_eq!(said_of(&eighty), eighty, "eighty characters");
    assert_eq!(
        said_of(&with_left(&[part(&"é".repeat(81), 0)])),
        Value::Null,
        "eighty-one"
    );
    let among = json!({
        "drawn": true,
        "left": [part("short", 0)],
        "right": [part("short", 1), part(&"e".repeat(81), 2)],
    });
    assert_eq!(
        said_of(&among),
        Value::Null,
        "one long part among short ones"
    );
}

#[test]
fn a_rank_is_a_whole_number_from_0_to_255() {
    let ranked = |rank: Value| with_left(&[json!({"text": "main", "rank": rank})]);
    for rank in [0, 255] {
        let footer = ranked(json!(rank));
        assert_eq!(said_of(&footer), footer, "ranked {rank}");
    }
    // A whole number written as a float is no whole number here: a
    // writer says 3, never 3.0.
    let other = [json!(256), json!(-1), json!(1.5), json!(3.0), json!("3")];
    for rank in other.into_iter().chain([Value::Null]) {
        assert_eq!(said_of(&ranked(rank.clone())), Value::Null, "ranked {rank}");
    }
}

#[test]
fn a_part_says_how_much_it_wants_the_person_or_nothing_of_it() {
    let toned = |tone: Value| json!({"text": "verify 3", "rank": 100, "tone": tone});
    for tone in ["warning", "alert"] {
        let footer = json!({
            "drawn": false,
            "left": [part("opus", 110)],
            "right": [toned(json!(tone)), part("main", 80)],
        });
        assert_eq!(
            said_of(&footer),
            footer,
            "a part that says {tone}, among parts that say none"
        );
    }
    // A part that says none is written out as it always was, with no
    // `tone` key at all, beside one that says it as much as alone.
    let mixed = said_of(&with_left(&[part("opus", 110), toned(json!("alert"))]));
    let quiet = mixed["left"][0].as_object().expect("a part");
    let keys: BTreeSet<&str> = quiet.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        BTreeSet::from(["rank", "text"]),
        "the keys a part that says no tone is written with"
    );
    // The two it may say are the whole of the word: one that wants
    // nobody says no tone, and says none by leaving the key out.
    let other = [
        json!("quiet"),
        json!("error"),
        json!("Warning"),
        json!("alert "),
        json!(""),
        json!(1),
        json!(true),
        json!(["alert"]),
        Value::Null,
    ];
    for tone in other {
        assert_eq!(
            said_of(&with_left(&[part("opus", 110), toned(tone.clone())])),
            Value::Null,
            "a part whose tone is {tone}"
        );
    }
    let beside = json!({"text": "verify 3", "rank": 100, "tone": "alert", "ink": "red"});
    assert_eq!(
        said_of(&with_left(&[beside])),
        Value::Null,
        "a key beside a toned part's three"
    );
}

#[test]
fn a_footer_of_another_shape_is_not_said_in_part() {
    let whole = json!({"drawn": false, "left": [part("main", 80)], "right": []});
    assert_eq!(said_of(&whole), whole, "the shape itself");
    let other = [
        ("no object", json!("main")),
        ("a list", json!([whole])),
        ("no drawn", json!({"left": [], "right": []})),
        (
            "drawn no boolean",
            json!({"drawn": "false", "left": [], "right": []}),
        ),
        ("no left", json!({"drawn": false, "right": []})),
        ("no right", json!({"drawn": false, "left": []})),
        (
            "a side no list",
            json!({"drawn": false, "left": {}, "right": []}),
        ),
        (
            "a key beside its three",
            json!({"drawn": false, "left": [], "right": [], "centre": []}),
        ),
        ("a part no object", with_left(&[json!("main")])),
        ("a part with no text", with_left(&[json!({"rank": 1})])),
        ("a part with no rank", with_left(&[json!({"text": "main"})])),
        (
            "a part's text no string",
            with_left(&[json!({"text": 7, "rank": 1})]),
        ),
        (
            "a key beside a part's two",
            with_left(&[json!({"text": "main", "rank": 1, "ink": "red"})]),
        ),
        (
            "one part wrong among right ones",
            with_left(&[part("main", 80), json!({"text": "main"})]),
        ),
        (
            "a text that colours a terminal",
            with_left(&[part("\u{1b}[31mmain", 80)]),
        ),
        ("a text of two lines", with_left(&[part("main\nnext", 80)])),
        (
            "a text that turns its direction",
            with_left(&[part("\u{202e}niam", 80)]),
        ),
        (
            "a text holding what draws nothing",
            with_left(&[part("ma\u{200b}in", 80)]),
        ),
        (
            "a text holding a line separator",
            with_left(&[part("main\u{2028}next", 80)]),
        ),
        (
            "a text holding a paragraph separator",
            with_left(&[part("main\u{2029}next", 80)]),
        ),
    ];
    for (why, footer) in other {
        assert_eq!(said_of(&footer), Value::Null, "{why}: {footer}");
    }
}

#[test]
fn a_footer_past_a_bound_costs_its_cell_nothing_else() {
    let mut within = cell_of(saying(&with_left(&parts(12))));
    let past = cell_of(saying(&with_left(&parts(13))));
    let fields = within.as_object_mut().expect("a record");
    assert!(
        fields.remove("footer").is_some(),
        "the one within its bounds says its footer"
    );
    assert_eq!(
        within, past,
        "and the one past them says every other field as that one does"
    );
    assert_eq!(
        (&past["name"], &past["repo"], &past["window"]),
        (&json!("REEF01"), &json!("skiff"), &json!("Reads the reef")),
        "its name, its repository and its window's title among them"
    );
    let silent = session(&json!({
        "repo": "skiff",
        "questInfo": {"short": "reef01", "title": "The reef"},
    }));
    assert_eq!(
        cell_of(silent),
        past,
        "which is the cell of a presence that says no footer at all"
    );
}

#[test]
fn the_networks_read_a_footer_that_changed() {
    let (one, other) = (with_left(&parts(1)), with_left(&parts(2)));
    assert!(
        !network::reads_the_same(&saying(&one), &saying(&other)),
        "a part more is another reading, so its cell is made again"
    );
    assert!(
        network::reads_the_same(&saying(&one), &saying(&one)),
        "and the same footer written again is the same"
    );
    let presence = json!({"footer": one, "owner": "someone"});
    assert_eq!(
        networks::kept_presence(&presence),
        json!({"footer": one}),
        "what the networks keep of a presence holds its footer whole"
    );
}

/// The session at REEF01 whose record says `mission`.
fn with_mission(mission: &Value) -> Session {
    serde_json::from_value(json!({
        "id": "019a0000-0000-7000-8000-000000000001",
        "address": "REEF01",
        "machine": "kestrel",
        "groups": ["reef"],
        "state": "busy",
        "at": "2026-12-12T15:58:00Z",
        "mission": mission,
    }))
    .expect("a session")
}

// The networks pass a session's mission beside what it is doing.
// The node's cells are made of
// sessions read lean for the networks, so a word that reading leaves
// out reaches no cell a watch is sent, whatever the command prints.
#[test]
fn a_cell_says_its_sessions_mission_whole_and_is_made_again_when_it_moves() {
    let mission = |changes: u64| {
        json!({
            "purpose": "Read the reef",
            "end": {"when": "the reef is charted"},
            "by": "starter",
            "at": "2026-12-12T15:56:00.000Z",
            "changes": changes,
        })
    };
    let said = cell_of(with_mission(&mission(0)));
    assert_eq!(
        said.get("mission"),
        Some(&mission(0)),
        "whole, as its session's record says it: {said}"
    );
    assert!(
        LIVE.contains(&"mission"),
        "among the fields that change while a cell lives"
    );
    assert!(
        !network::reads_the_same(&with_mission(&mission(0)), &with_mission(&mission(1))),
        "a mission that changed is another reading, so its cell is made again"
    );
    assert!(
        network::reads_the_same(&with_mission(&mission(1)), &with_mission(&mission(1))),
        "and the same mission said again is the same"
    );
    // A session's record holds a mission in its shape or none, so no
    // record read here says another, and one read with a sixth key
    // never reaches a cell. The cell's own road judges what it is
    // handed all the same, as the networks do a record another build
    // wrote: so a session held with a mission out of shape, as no
    // judging leaves one, makes the cell of a session that says none.
    let unsaid = {
        let mut session = with_mission(&mission(0));
        session.mission = None;
        cell_of(session)
    };
    assert_eq!(
        unsaid.get("mission"),
        None,
        "a session that holds none makes a cell that says none: {unsaid}"
    );
    let spoilt = |what: &str, spoil: fn(&mut Mission)| {
        let mut session = with_mission(&mission(0));
        spoil(session.mission.as_deref_mut().expect("its mission"));
        assert_eq!(
            cell_of(session),
            unsaid,
            "a session held with {what} makes the cell of one that says no mission"
        );
    };
    spoilt("a purpose of 241 bytes", |held| {
        held.purpose = "a".repeat(241);
    });
    spoilt("an empty purpose", |held| held.purpose = String::new());
    spoilt("a purpose of two lines", |held| {
        held.purpose = "Read\nthe reef".to_owned();
    });
    spoilt("an end that names no time", |held| {
        held.end = Ends::When(String::new());
    });
    spoilt("a time with no milliseconds", |held| {
        held.at = "2026-12-12T15:56:00Z".to_owned();
    });
    spoilt("a day there is none of", |held| {
        held.at = "2026-02-30T15:56:00.000Z".to_owned();
    });
    spoilt("a count past 2^53 - 1", |held| held.changes = 1 << 53);
}

/// The session at REEF01 whose record says it waits on its person for
/// `wants`.
fn wanting(wants: &Value) -> Session {
    serde_json::from_value(json!({
        "id": "019a0000-0000-7000-8000-000000000001",
        "address": "REEF01",
        "machine": "kestrel",
        "groups": ["reef"],
        "state": "idle",
        "at": "2026-12-14T07:01:00Z",
        "wants": wants,
    }))
    .expect("a session")
}

// The node's cells are made of the sessions it holds as records, so
// what a record drops of a want reaches no cell a watch is sent,
// whatever the networks make of a record that says it.
#[test]
fn a_cell_says_what_its_session_is_answered_by_and_is_made_again_when_that_moves() {
    let asking = |raised: u64| {
        json!({
            "id": "question@2026-12-14T07:00:00.000Z",
            "kind": "question",
            "since": "2026-12-14T07:00:00.000Z",
            "said": "Which tide?",
            "ask": {
                "choices": [{"value": "ebb", "label": "The ebb"},
                            {"value": "flood", "label": "The flood"}],
                "recommended": "flood", "allowOther": true, "raised": raised,
            },
        })
    };
    let said = cell_of(wanting(&asking(1)));
    let four = ["want", "raised", "choices", "other"];
    assert_eq!(
        four.map(|key| said.get(key).cloned()),
        [
            Some(json!("question@2026-12-14T07:00:00.000Z")),
            Some(json!(1)),
            Some(json!([{"value": "flood", "label": "The flood"},
                        {"value": "ebb", "label": "The ebb"}])),
            Some(json!(true)),
        ],
        "the want's id, its raising, its choices and that words are taken, as its \
         session's record keeps them: {said}"
    );
    for key in four {
        assert!(
            LIVE.contains(&key),
            "`{key}` is among the fields that change while a cell lives"
        );
    }
    assert!(
        !network::reads_the_same(&wanting(&asking(1)), &wanting(&asking(2))),
        "an ask raised anew is another reading, so its cell is made again"
    );
    assert!(
        network::reads_the_same(&wanting(&asking(2)), &wanting(&asking(2))),
        "and the same ask said again is the same"
    );
}

// A session's own words are set in the record kept by its address.
// Where the records keep none for it, nothing is said again, so
// whoever asked makes the model, which says its cell.
#[test]
fn a_session_no_record_is_kept_for_has_none_of_its_words_said_again() {
    let session = saying(&with_left(&[part("a branch", 2)]));
    let mut cells = BTreeMap::new();

    let said = said_again(&mut cells, &session, "kestrel", Some("running"));

    assert!(!said, "no record of REEF01 is kept to say them in");
    assert!(cells.is_empty(), "and none is made for it here");
}
