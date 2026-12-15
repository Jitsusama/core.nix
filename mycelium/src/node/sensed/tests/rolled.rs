//! That a session whose log rolled from another keeps the senses that
//! one held, each record at its count. WCJQSG's finding of 14 December
//! 2026 on the home node: a session's log rolled over as it was
//! compacted, the session it left went, and its 19 senses were let go
//! and taken anew two seconds on under the fresh session, each at a
//! new count, and a move made between was read as the new baseline.

use super::*;
use crate::record::Session;

/// `cell` as kept by a session whose presence names `from` as the one
/// its log rolled from.
fn rolled(cell: Cell, from: &str) -> Cell {
    Cell {
        rolled_from: Some(from.to_owned()),
        ..cell
    }
}

/// The session `session` names as its log rolled from, where its
/// senses may be handed on, of `sessions` on skiff.
fn rolled_from(session: &Session, sessions: &[Session]) -> Option<String> {
    crate::node::sensing::rolled::from(session, sessions)
}

/// What the cell at AAAAAA kept by `session` reads after `after`.
fn read_by(tray: &Tray, session: &str, after: u64) -> Vec<Value> {
    tray.of(session, "AAAAAA", after, Proof::Alone)
}

/// A tray where AAAAAA, kept by `aaaaaa`, sensed tern and read what it
/// was told, then went at 2 s: its count, and what it had read.
fn gone() -> (Tray, u64, Vec<Value>) {
    let tray = tray();
    tray.stand(&one(&[TERN]), 1_000);
    let seq = tray.seq();
    let before = read_by(&tray, "aaaaaa", 0);
    read_by(&tray, "aaaaaa", seq);
    tray.stand(&BTreeMap::new(), 2_000);
    (tray, seq, before)
}

/// Asserts that the cell at AAAAAA kept by `session` holds `before`,
/// the gone session's record, at the count `seq` it stood at.
fn kept_at_its_count(tray: &Tray, session: &str, seq: u64, before: &[Value]) {
    assert_eq!(tray.seq(), seq, "the node counts on not at all");
    assert_eq!(
        read_by(tray, session, seq),
        [json!(null); 0],
        "so a wait past the count it was told at hears no word"
    );
    assert_eq!(
        read_by(tray, session, 0),
        before,
        "and its record reads as it stood"
    );
}

#[test]
fn a_session_rolled_from_one_gone_keeps_each_record_at_its_count() {
    let (tray, seq, before) = gone();
    let fresh = cells(&[("aaaaaa#2", rolled(cell("AAAAAA", &[TERN]), "aaaaaa"))]);

    let said: Vec<String> = tray.stand(&fresh, 4_000).into_iter().collect();

    kept_at_its_count(&tray, "aaaaaa#2", seq, &before);
    assert_eq!(
        said,
        ["mycelium: aaaaaa#2 keeps 1 sense of aaaaaa, the session its log rolled from"],
        "one line names both sessions"
    );
}

#[test]
fn a_session_naming_none_is_newly_taken_and_leaves_the_records_to_the_one_rolled() {
    let (tray, seq, before) = gone();
    let unnamed = cell("AAAAAA", &[TERN]);

    let said: Vec<String> = tray
        .stand(&cells(&[("aaaaaa#2", unnamed.clone())]), 3_000)
        .into_iter()
        .collect();

    assert_eq!(tray.seq(), seq + 1, "its sense is newly taken");
    assert_eq!(said, [""; 0], "and nothing is said of a roll");

    let both = cells(&[
        ("aaaaaa#2", unnamed),
        ("aaaaaa#3", rolled(cell("AAAAAA", &[TERN]), "aaaaaa")),
    ]);
    tray.stand(&both, 4_000);
    kept_at_its_count(&tray, "aaaaaa#3", seq + 1, &before);
}

#[test]
fn a_session_gone_a_minute_hands_on_nothing() {
    let (tray, seq, _) = gone();
    let fresh = cells(&[("aaaaaa#2", rolled(cell("AAAAAA", &[TERN]), "aaaaaa"))]);

    tray.stand(&fresh, 2_000 + 60_000);

    assert_eq!(
        tray.seq(),
        seq + 1,
        "a minute after the session went its records are let go"
    );
}

#[test]
fn a_session_of_another_address_or_still_standing_takes_nothing() {
    let (tray, seq, _) = gone();
    let other = cells(&[("bbbbbb", rolled(cell("BBBBBB", &[TERN]), "aaaaaa"))]);
    tray.stand(&other, 3_000);
    assert_eq!(tray.seq(), seq + 1, "another cell's senses are its own");

    let standing = cells(&[
        ("aaaaaa", cell("AAAAAA", &[TERN])),
        ("aaaaaa#2", rolled(cell("AAAAAA", &[TERN]), "aaaaaa")),
    ]);
    let before = tray.seq();
    tray.stand(&standing, 4_000);
    assert_eq!(
        tray.seq(),
        before + 2,
        "nor is one handed on while the session named stands"
    );
}

#[test]
fn a_session_of_another_address_leaves_the_records_to_the_one_rolled_from_it() {
    let (tray, seq, before) = gone();
    let other = cells(&[("bbbbbb", rolled(cell("BBBBBB", &[TERN]), "aaaaaa"))]);
    tray.stand(&other, 3_000);

    let both = cells(&[
        ("bbbbbb", rolled(cell("BBBBBB", &[TERN]), "aaaaaa")),
        ("aaaaaa#2", rolled(cell("AAAAAA", &[TERN]), "aaaaaa")),
    ]);
    tray.stand(&both, 4_000);

    assert_eq!(
        tray.seq(),
        seq + 1,
        "only the other cell's sense is newly taken, so the record wasn't let go"
    );
    assert_eq!(
        read_by(&tray, "aaaaaa#2", 0),
        before,
        "and the one rolled from the gone session keeps its record as it stood"
    );
}

#[test]
fn a_session_gone_hands_on_once() {
    let (tray, seq, _) = gone();
    let two = cells(&[
        ("aaaaaa#2", rolled(cell("AAAAAA", &[TERN]), "aaaaaa")),
        ("aaaaaa#3", rolled(cell("AAAAAA", &[TERN]), "aaaaaa")),
    ]);

    tray.stand(&two, 4_000);
    assert_eq!(tray.seq(), seq + 1, "one takes it and the other anew");
    tray.stand(&BTreeMap::new(), 5_000);
    let later = cells(&[("aaaaaa#4", rolled(cell("AAAAAA", &[TERN]), "aaaaaa"))]);
    tray.stand(&later, 6_000);
    assert_eq!(
        tray.seq(),
        seq + 2,
        "and none is handed on from a session twice"
    );
}

#[test]
fn a_session_rolled_from_one_is_told_what_moved_between() {
    let twelve = format!("{TERN}/12");
    let tray = tray();
    let both = cells(&[
        ("aaaaaa", cell("AAAAAA", &[&twelve])),
        ("bbbbbb", cell("BBBBBB", &[&twelve])),
    ]);
    tray.stand(&both, 1_000);
    found(&tray, &[line(12, json!({"state": "open"}))], 2);
    let seq = tray.seq();
    read_by(&tray, "aaaaaa", 0);
    read_by(&tray, "aaaaaa", seq);
    tray.stand(&cells(&[("bbbbbb", cell("BBBBBB", &[&twelve]))]), 3_000);
    let moved = found(&tray, &[line(12, json!({"state": "closed"}))], 4);
    assert_eq!(moved.moved, 1, "the other cell's sense holds the unit");

    let fresh = cells(&[
        ("aaaaaa#2", rolled(cell("AAAAAA", &[&twelve]), "aaaaaa")),
        ("bbbbbb", cell("BBBBBB", &[&twelve])),
    ]);
    tray.stand(&fresh, 5_000);

    let told = read_by(&tray, "aaaaaa#2", seq);
    assert_eq!(
        told[0]["told"][0]["changed"],
        json!(["state"]),
        "the move made while it rolled is told as a move: {told:?}"
    );
}

/// The session `id` on skiff in `state`, its cell AAAAAA, held by
/// `held` where it names one, naming `from` as its log rolled from
/// where it names one.
fn session(id: &str, state: &str, held: Option<&str>, from: Option<&str>) -> Session {
    let mut session = json!({
        "id": id,
        "address": "AAAAAA",
        "machine": "skiff",
        "state": state,
        "at": "2026-12-15T12:00:00Z",
        "groups": [],
        "presence": {"session": id},
    });
    if let Some(held) = held {
        session["held"] = json!(held);
    }
    if let Some(from) = from {
        session["presence"]["rolled_from"] = json!(from);
    }
    serde_json::from_value(session).expect("a session")
}

#[test]
fn a_session_names_the_one_its_log_rolled_from_where_that_one_ended() {
    let fresh = session("aaaaaa#2", "busy", Some("h1"), Some("aaaaaa"));
    let ended = session("aaaaaa", "ended", Some("h1"), None);

    assert_eq!(
        rolled_from(&fresh, &[ended.clone(), fresh.clone()]),
        Some("aaaaaa".to_owned()),
        "one that ended in the same hold is named"
    );
    assert_eq!(
        rolled_from(&fresh, std::slice::from_ref(&fresh)),
        Some("aaaaaa".to_owned()),
        "as is one whose presence went"
    );
    let unheld = session("aaaaaa", "ended", None, None);
    assert_eq!(
        rolled_from(&fresh, &[unheld, fresh.clone()]),
        Some("aaaaaa".to_owned()),
        "and one no holder kept, as a node's own account runs it"
    );
}

#[test]
fn a_session_names_none_it_may_not_take_from() {
    let fresh = |from: &str| session("aaaaaa#2", "busy", Some("h1"), Some(from));
    for state in ["busy", "idle", "unreachable"] {
        let live = session("aaaaaa", state, Some("h1"), None);
        assert_eq!(
            rolled_from(&fresh("aaaaaa"), &[live, fresh("aaaaaa")]),
            None,
            "a session {state} is none to take from"
        );
    }
    let elsewhere = session("aaaaaa", "ended", Some("h2"), None);
    assert_eq!(
        rolled_from(&fresh("aaaaaa"), &[elsewhere, fresh("aaaaaa")]),
        None,
        "nor one another holder kept"
    );
    for named in ["", "aaaaaa#2"] {
        assert_eq!(
            rolled_from(&fresh(named), &[fresh(named)]),
            None,
            "nor {named:?}, which names no other"
        );
    }
    let unnamed = session("aaaaaa#2", "busy", Some("h1"), None);
    assert_eq!(
        rolled_from(&unnamed, std::slice::from_ref(&unnamed)),
        None,
        "nor none"
    );
}
