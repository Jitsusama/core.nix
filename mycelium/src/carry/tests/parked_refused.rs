//! What a carry does where the start that lands a session parked is
//! refused by an end too old to land one.
//!
//! A carry asks the parked arrival only of a machine that said it
//! lands one, but the link to that machine may take another end's
//! asks between that word and the start, and that end weighs the
//! start as too old to land a session parked. Nothing of the start
//! crossed then, and every machine takes the arrival that wakes, so
//! the carry asks that one once for the same done file and goes on
//! by its answer. Any other refusal of the parked start, and a
//! refusal of the waking one asked after it, ends the start as a
//! refusal always has.

use super::*;
use crate::carry::{arriving, parked_arriving};
use crate::link::starts::Asks;

/// What an end too old to land a session parked answers the start
/// that would, as a carry's hands hand it on.
const TOO_OLD: &str = "tern's mycelium is too old to land a session parked";

/// The order the realm's orchestrator makes.
fn order() -> Ordered {
    Ordered {
        by: "WCJQSG".to_owned(),
        why: "it needs the camera".to_owned(),
    }
}

/// The done file of NAPS02, as a carry first reads it.
fn naps() -> Done {
    Done {
        session: "s-naps02".to_owned(),
        started_before: None,
    }
}

/// The start that lands NAPS02 parked on tern, and the one that
/// wakes it there, each as the realm's orchestrator ordered it.
fn starts() -> (Start, Start) {
    let by = order();
    let parked = parked_arriving(QUEST, "skiff", "tern", &naps(), &by)
        .expect("a cell's order rides a parked arrival");
    (parked, arriving(QUEST, "skiff", "tern", &naps(), Some(&by)))
}

/// The realm whose hands say NAPS02 lands parked, and where a start
/// that lands a session parked is refused in the words `refused`.
fn refusing(refused: &str) -> Realm {
    Realm {
        by: Some("WCJQSG".to_owned()),
        lands_parked: (["s-naps02".to_owned()].into(), Vec::new()),
        turned_away: (Some(refused.to_owned()), Vec::new()),
        ..realm()
    }
}

/// The line of `lines` that says a step failed, as it was said.
fn failed(lines: &[Value]) -> &str {
    (lines.iter())
        .find(|line| line["state"] == "failed")
        .and_then(|line| line["said"].as_str())
        .unwrap_or("")
}

#[test]
fn a_parked_start_an_end_too_old_refuses_is_asked_once_more_as_the_one_that_wakes() {
    assert!(
        Asks::too_old_to_land_parked(TOO_OLD),
        "the words this case refuses in are the link's own for such an end"
    );
    let (parked, waking) = starts();
    let mut realm = refusing(TOO_OLD);
    let (done, lines) = ordered(&mut realm);
    let carried = done.unwrap_or_else(|failed| panic!("carried, not {failed:?}: {lines:?}"));
    assert_eq!(
        realm.turned_away.1,
        [parked],
        "the parked start asked once and refused, and nothing else refused: {lines:?}"
    );
    let started: Vec<&Start> = (realm.started.iter())
        .filter(|start| start.command.get(6).map(String::as_str) == Some("s-naps02"))
        .collect();
    assert_eq!(
        started,
        [&waking],
        "then NAPS02 asked once by the start that wakes it: {lines:?}"
    );
    assert!(
        carried.sessions.iter().any(|one| one.address == "NAPS02"),
        "and it arrives among those the carry answers: {lines:?}"
    );
    assert_eq!(failed(&lines), "", "no step says it failed: {lines:?}");
    assert_eq!(
        realm.noted,
        [format!(
            "tern refused the start that lands s-naps02 parked as an end too old to land \
             one, so it is asked by the start that wakes it: {TOO_OLD}"
        )],
        "and the carry's log says which start it fell back from, and why"
    );
}

#[test]
fn a_waking_start_refused_after_the_parked_one_ends_the_start_naming_its_session_once() {
    let (parked, waking) = starts();
    let mut realm = Realm {
        refuses: Some("s-naps02".to_owned()),
        ..refusing(TOO_OLD)
    };
    let (done, lines) = ordered(&mut realm);
    assert_eq!(
        done.err(),
        Some(Failed { step: Step::Start }),
        "the start fails: {lines:?}"
    );
    assert_eq!(
        realm.turned_away.1,
        [parked, waking],
        "the parked start, then the waking one once, and no third: {lines:?}"
    );
    let said = failed(&lines);
    assert_eq!(
        said.matches("NAPS02 didn't start on tern").count(),
        1,
        "NAPS02 named once: {said}"
    );
    assert!(
        said.contains("the machine there refused it") && !said.contains(TOO_OLD),
        "by the refusal of the start asked last: {said}"
    );
}

#[test]
fn a_parked_start_refused_in_any_other_words_is_asked_by_no_other_start() {
    let refused = "tern's mycelium is too old to start sessions";
    assert!(
        !Asks::too_old_to_land_parked(refused),
        "an end too old for something else says nothing of a parked landing"
    );
    let (parked, _) = starts();
    let mut realm = refusing(refused);
    let (done, lines) = ordered(&mut realm);
    assert_eq!(
        done.err(),
        Some(Failed { step: Step::Start }),
        "the start fails: {lines:?}"
    );
    assert_eq!(
        realm.turned_away.1,
        [parked],
        "the parked start alone was asked for NAPS02: {lines:?}"
    );
    let said = failed(&lines);
    assert!(
        said.contains(&format!("NAPS02 didn't start on tern: {refused}")),
        "and its refusal ends the start as any does: {said}"
    );
}
