//! What the node keeps of each link's word of the sessions it holds
//! twice, and when an end counts a refused word as one.
//!
//! A link's word keeps the least of its sessions up to its bound and
//! counts the rest, so a far end that says many costs the node no
//! more; the machines that hold one session are named least first,
//! whichever link spoke first. A word refused for less than the while
//! is none, however often it was refused before, since a carry on its
//! way is refused too until it lands.

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{Value, json};

use crate::link::twice::{Held, Refused};

/// The most sessions a link's word keeps, as it is ruled, spelt here
/// so a bound moved in the code is a case that fails.
const MOST: usize = 64;

/// The while an end holds a refused word before it is held twice, as
/// it is ruled, spelt here so these tests name nothing that came
/// with it.
const MOVES: Duration = Duration::from_secs(106);

/// `count` session ids that sort as they are numbered, so the least
/// [`MOST`] of any count are the first [`MOST`] numbered, and those
/// past it are the ones numbered after.
fn sessions(count: usize) -> Vec<String> {
    (0..count)
        .map(|number| format!("LANE{number:03}"))
        .collect()
}

/// An end's unkept words, each of `sessions` saying it lives there.
fn living(sessions: &[&str]) -> BTreeMap<String, (Value, ())> {
    (sessions.iter())
        .map(|session| {
            let body = json!({"id": session, "state": "listening"});
            ((*session).to_owned(), (body, ()))
        })
        .collect()
}

#[test]
fn a_link_keeps_the_least_it_holds_twice_up_to_its_bound_and_counts_the_rest() {
    let mut held = Held::default();
    held.open("tern", 1);

    let counted = held.set(("tern", 1), sessions(MOST + 1).into_iter().rev());

    assert_eq!(counted, Some(1), "the one past the bound is counted");
    let by_session = held.by_session();
    let kept: Vec<&String> = by_session.keys().collect();
    let least: Vec<String> = sessions(MOST);
    assert_eq!(kept, least.iter().collect::<Vec<_>>(), "the least are kept");
    assert_eq!(
        held.set(("tern", 1), sessions(MOST + 1)),
        None,
        "the same word said again counts nothing anew"
    );
    assert_eq!(
        held.set(("tern", 1), sessions(MOST)),
        Some(0),
        "and a word back within the bound says none are past it"
    );
}

#[test]
fn a_session_two_machines_hold_twice_names_both_least_first() {
    let mut held = Held::default();
    let mut moved = held.moved();
    held.open("wren", 2);
    held.open("tern", 1);

    held.set(("wren", 2), ["LANE7".to_owned()]);
    held.set(("tern", 1), ["LANE7".to_owned()]);

    let machines = held.by_session().remove("LANE7");
    assert_eq!(
        machines,
        Some(vec!["tern".to_owned(), "wren".to_owned()]),
        "both machines, least first, though wren spoke first"
    );
    moved.mark_unchanged();
    held.close("tern", 1);
    assert!(
        moved.has_changed().expect("the word is held"),
        "a link let go moves it"
    );
    assert_eq!(
        held.by_session().remove("LANE7"),
        Some(vec!["wren".to_owned()])
    );
}

// A test lead's row of 10 December 2026: what moves the watch the
// node wakes on is a link's set of sessions changing, and nothing
// else: neither the count past the bound nor a link let go that
// said none. That a link let go that did say a set moves it is the
// case before's to hold.
#[test]
fn only_a_links_set_changing_moves_what_the_node_wakes_on() {
    let mut held = Held::default();
    let mut moved = held.moved();
    held.open("tern", 1);
    held.open("wren", 2);
    held.set(("tern", 1), sessions(MOST + 1));
    assert!(
        moved.has_changed().expect("the word is held"),
        "a set that changes moves it"
    );

    moved.mark_unchanged();
    held.set(("tern", 1), sessions(MOST + 2));
    assert!(
        !moved.has_changed().expect("the word is held"),
        "one more past the bound counts, and keeps the same set"
    );
    held.set(("tern", 1), sessions(MOST + 2));
    held.close("wren", 2);
    assert!(
        !moved.has_changed().expect("the word is held"),
        "the same word again, or a link let go that said none, moves nothing"
    );

    held.set(("tern", 1), sessions(1));
    assert!(
        moved.has_changed().expect("the word is held"),
        "a set that shrinks moves it"
    );
}

#[tokio::test(start_paused = true)]
async fn a_word_kept_before_its_while_is_past_counts_its_while_anew() {
    let mut refused = Refused::default();
    refused.refused("LANE7");
    tokio::time::advance(MOVES / 2 + MOVES / 3).await;
    assert!(
        refused.twice(&living(&["LANE7"]), MOVES).is_empty(),
        "a word refused for less than the while is none"
    );

    // The carry lands, its word is kept, and a later word is refused.
    refused.kept("LANE7");
    tokio::time::advance(Duration::from_secs(2)).await;
    refused.refused("LANE7");
    tokio::time::advance(MOVES / 2).await;

    assert!(
        refused.twice(&living(&["LANE7"]), MOVES).is_empty(),
        "its while is counted from the later refusal, not the first"
    );
    tokio::time::advance(MOVES / 2 + Duration::from_secs(1)).await;
    assert_eq!(
        refused.twice(&living(&["LANE7"]), MOVES),
        vec!["LANE7".to_owned()]
    );
}

#[tokio::test(start_paused = true)]
async fn a_word_no_longer_unkept_counts_its_while_anew_when_it_comes_again() {
    let mut refused = Refused::default();
    refused.refused("LANE7");
    tokio::time::advance(MOVES / 2).await;

    // The end lets the word go, as one it no longer holds.
    assert_eq!(refused.twice(&living(&[]), MOVES), Vec::<String>::new());
    refused.refused("LANE7");
    tokio::time::advance(MOVES / 2 + Duration::from_secs(1)).await;

    assert!(
        refused.twice(&living(&["LANE7"]), MOVES).is_empty(),
        "the word let go took its while with it"
    );
}
