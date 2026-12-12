//! The look ahead of an order, asked the count of every session the
//! order would bring.
//!
//! A command that orders a quest's sessions asks its node first
//! whether their starts would be taken, before any is told, and then
//! orders them one after another. Each order is asked the count of
//! the one session it names, so one at its count ordered after one
//! below its own left those before it told and carried without it.
//! These hold the node's answer to that look: refused for the count
//! where an agent asks it of a carry said ordered, and answered as it
//! was for every other. That a command whose look is refused tells no
//! session is the command's, held by its own cases.

use super::super::weighed::refused;
use super::asked::{ORDERERS, ago, came_back_from, lifts, skiff_orchestrated};
use super::*;
use crate::wire::Taking;

/// The look ahead of a carry to tern of `sessions`, each by its id
/// and in that order, and of `quest`'s own trees after them, as the
/// command that carries a quest asks it: said `ordered` or not.
pub(super) fn looks(quest: &str, sessions: &[&str], ordered: bool) -> Request {
    let starts = (sessions.iter())
        .chain([&quest])
        .map(|session| crate::carry::Done {
            session: (*session).to_owned(),
            started_before: None,
        })
        .map(|one| crate::carry::arriving(quest, "skiff", "tern", &one, None))
        .collect();
    Request::Takes(Taking {
        starts,
        ordered,
        proven: false,
    })
}

/// What skiff's node answers `look`, as it is written.
pub(super) async fn answers(skiff: &Shared<Memory>, look: Request) -> String {
    format!("{:?}", answered(skiff, Ok(look)).await)
}

/// What skiff's node answers `look`, as it is written, where it
/// takes every start on tern. Anything else it answers fails the
/// case here, so what a later answer is held to is no refusal.
pub(super) async fn taken(skiff: &Shared<Memory>, look: Request) -> String {
    let said = answered(skiff, Ok(look)).await;
    assert!(
        matches!(
            &said,
            Answer::Ok(Response::Placement(Placement::Placed { machine, .. }))
                if machine == "tern"
        ),
        "the starts are taken on tern: {said:?}"
    );
    format!("{said:?}")
}

/// HARBOR's quest's three sessions, by their ids.
const THREE: [&str; 3] = ["s-harbour", "s-jetty", "s-wren"];

// What the count leaves as it was. A look nobody ordered, as the
// person's own carry asks it, and the person's look of a carry said
// ordered are asked nothing, as the person's carry is; and an
// agent's look of sessions each below its count is let past it. Each
// is answered word for word as it was with nothing counted, when
// skiff's node took every start on tern.
#[tokio::test]
async fn a_look_ahead_the_count_does_not_hold_is_answered_as_with_nothing_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _) = skiff_orchestrated(dir.path()).await;
    let unordered = taken(&skiff, looks(QUEST, &THREE, false)).await;
    let agents = taken(&skiff, looks(QUEST, &THREE, true)).await;
    vouches(&mut skiff, By::Person);
    let persons = taken(&skiff, looks(QUEST, &THREE, true)).await;
    skiff.vouched = None;
    let now = jiff::Timestamp::now();
    for id in THREE {
        came_back_from(&skiff, id, &[ago(now, 50), ago(now, 40)]);
    }
    assert_eq!(
        answers(&skiff, looks(QUEST, &THREE, true)).await,
        agents,
        "an agent's look of sessions below their count is let past it"
    );
    for id in THREE {
        came_back_from(&skiff, id, &[ago(now, 30)]);
    }
    assert_eq!(
        answers(&skiff, looks(QUEST, &THREE, false)).await,
        unordered,
        "a look nobody ordered is asked nothing"
    );
    vouches(&mut skiff, By::Person);
    assert_eq!(
        answers(&skiff, looks(QUEST, &THREE, true)).await,
        persons,
        "the person's look of a carry said ordered is asked nothing"
    );
}

// Our council on the order's count (000319, 12 December 2026): a
// command ordering several sessions of a quest, one at its count
// behind one below its own, told those before it and carried them
// without it, the quest in two for up to the hour. The look is asked
// before any is told, so it is asked the count of each: of two at
// their count it names the one whose wait ends last, so an asker
// that orders at the minute it is told is let for both, and it is
// refused whichever stands first among those asked. The one whose
// wait ends last is the one whose id sorts first, so a look that
// chose by the id names the other.
#[tokio::test]
async fn an_agents_look_ahead_of_an_order_waits_for_the_session_whose_wait_ends_last() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let harbours = ago(now, 45);
    came_back_from(&skiff, "s-wren", &[ago(now, 20), ago(now, 10)]);
    let jettys = [ago(now, 50), ago(now, 40), ago(now, 30)];
    came_back_from(&skiff, "s-jetty", &jettys);
    came_back_from(&skiff, "s-harbour", &[harbours, ago(now, 35), ago(now, 25)]);
    let waits = format!(
        "HARBOR was closed and run again here by 3 failed carries begun within the hour, so \
         an agent's order to carry it waits until {}: order it again then. Nothing an agent \
         asks lifts that wait: where it must move sooner, a session that meets this tells \
         its orchestrator, as a finding",
        lifts(harbours)
    );
    for sessions in [
        ["s-wren", "s-harbour", "s-jetty"],
        ["s-jetty", "s-harbour", "s-wren"],
    ] {
        let said = answered(&skiff, Ok(looks(QUEST, &sessions, true))).await;
        assert_eq!(
            refused(&said),
            waits,
            "the look of {sessions:?} waits for the one whose wait ends last: {said:?}"
        );
    }
}

// A session's own carry asks the same look, said ordered too, of
// itself alone: it is told in its own carry's words, which name what
// it may do, and not as one that orders another.
#[tokio::test]
async fn the_look_ahead_of_a_sessions_own_carry_waits_in_its_own_carrys_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let first = ago(now, 50);
    came_back_from(&skiff, "s-osprey", &[first, ago(now, 40), ago(now, 30)]);
    let said = answered(&skiff, Ok(looks(ORDERERS, &["s-osprey"], true))).await;
    assert_eq!(
        refused(&said),
        format!(
            "OSPREY was closed and run again here by 3 failed carries begun within the hour, \
             so an agent's carry of it waits until {}: ask it again then. Nothing asked from \
             here lifts that wait: where it must move sooner, tell your orchestrator, as a \
             finding",
            lifts(first)
        ),
        "its own look waits out the hour its first carry began: {said:?}"
    );
}
