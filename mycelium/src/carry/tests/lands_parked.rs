//! Which start a carried session arrives by on the machine it goes
//! to: the one that lands it parked and starts no pi, or the one
//! that wakes it.
//!
//! A session at rest that a cell or a node orders carried has
//! nothing to do where it lands until something wakes it, so its
//! start there need begin no pi. The carry asks its hands of each
//! session's done file whether it lands parked
//! ([`Hands::lands_parked`]), and starts it by the parked arrival
//! where they say so and that arrival can say the order. The
//! person's own carry asks of none, since nobody ordered it for a
//! reason the arrival could say, and the hypha's own done file
//! names no session to park.

use super::*;
use crate::carry::{arriving, parked_arriving};

/// The order the realm's orchestrator makes.
fn order() -> Ordered {
    Ordered {
        by: "WCJQSG".to_owned(),
        why: "it needs the camera".to_owned(),
    }
}

/// The done file of `session`, as a carry first reads it.
fn done_of(session: &str) -> Done {
    Done {
        session: session.to_owned(),
        started_before: None,
    }
}

/// The realm whose hands say each of `parked` lands parked.
fn landing(parked: &[&str]) -> Realm {
    Realm {
        by: Some("WCJQSG".to_owned()),
        lands_parked: (
            parked.iter().map(|&one| one.to_owned()).collect(),
            Vec::new(),
        ),
        ..realm()
    }
}

/// The start `realm` was asked that `session` arrives by.
fn start_of<'a>(realm: &'a Realm, session: &str) -> &'a Start {
    (realm.started.iter())
        .find(|start| start.command.get(6).map(String::as_str) == Some(session))
        .expect("its start")
}

#[test]
fn a_session_its_hands_say_lands_parked_starts_by_the_parked_arrival() {
    let mut realm = landing(&["s-naps02", QUEST]);
    let (done, lines) = ordered(&mut realm);
    done.expect("carried");
    let by = order();
    assert_eq!(
        Some(start_of(&realm, "s-naps02")),
        parked_arriving(QUEST, "skiff", "tern", &done_of("s-naps02"), &by).as_ref(),
        "NAPS02 by the start that lands it parked, ordered as its carry was: {lines:?}"
    );
    assert_eq!(
        start_of(&realm, "s-busy01"),
        &arriving(QUEST, "skiff", "tern", &done_of("s-busy01"), Some(&by)),
        "BUSY01, which they say no such thing of, by the start that wakes it: {lines:?}"
    );
    assert_eq!(
        start_of(&realm, QUEST),
        &arriving(QUEST, "skiff", "tern", &done_of(QUEST), Some(&by)),
        "the hypha's own done file names no session to park: {lines:?}"
    );
    assert_eq!(
        realm.lands_parked.1,
        ["s-busy01", "s-naps02", "s-gone"],
        "each session's done file asked of once, the hypha's own never: {lines:?}"
    );
}

#[test]
fn only_a_carry_a_cell_or_a_node_ordered_asks_whether_a_session_lands_parked() {
    let mut realm = landing(&[]);
    let (done, lines) = ordered(&mut realm);
    done.expect("carried");
    assert_eq!(
        realm.lands_parked.1,
        ["s-busy01", "s-naps02", "s-gone"],
        "an orchestrator's carry asks of each: {lines:?}"
    );

    // The person's, from a command and as a node carries it on.
    let mut realm = landing(&["s-busy01", "s-naps02"]);
    let (done, lines) = carried(&mut realm, "tern");
    done.expect("carried");
    let mut carried_on = landing(&["s-busy01"]);
    let _ = itself(&mut carried_on, "s-busy01");
    let (done, said) = told(&mut carried_on, "s-busy01", false, "person");
    done.expect("carried on");
    for (realm, lines) in [(&realm, &lines), (&carried_on, &said)] {
        assert_eq!(
            realm.lands_parked.1, [""; 0],
            "the person's carry asks of none: {lines:?}"
        );
        assert_eq!(
            start_of(realm, "s-busy01"),
            &arriving(QUEST, "skiff", "tern", &done_of("s-busy01"), None),
            "and each session of it starts by the start that wakes it: {lines:?}"
        );
    }
}

// The carry of a session at rest that its machine's node carries
// on, as software ordered it: the one a move at rest is.
#[test]
fn a_carry_a_node_carries_on_lands_its_session_parked_where_the_arrival_can_say_its_order() {
    let why = "skiff is short of memory";
    for by in ["BUSY01", "node@skiff", "BUSY\u{7}01"] {
        let mut realm = landing(&["s-busy01"]);
        let _ = itself(&mut realm, "s-busy01");
        let (done, lines) = told(&mut realm, "s-busy01", false, by);
        done.expect("carried");
        assert_eq!(
            realm.lands_parked.1,
            ["s-busy01"],
            "its hands asked, ordered by {by:?}: {lines:?}"
        );
        let ordered = Ordered {
            by: by.to_owned(),
            why: why.to_owned(),
        };
        let one = done_of("s-busy01");
        // An order whose words the parked arrival can't say whole
        // is said by the start that wakes its session, as ever.
        let parked = parked_arriving(QUEST, "skiff", "tern", &one, &ordered)
            .unwrap_or_else(|| arriving(QUEST, "skiff", "tern", &one, Some(&ordered)));
        assert_eq!(
            start_of(&realm, "s-busy01"),
            &parked,
            "started by the parked arrival where it says the order of {by:?}: {lines:?}"
        );
        assert_eq!(
            parked.command.len() == 9,
            !by.contains('\u{7}'),
            "which says every order but one whose words hold a control: {:?}",
            parked.command
        );
    }
}
