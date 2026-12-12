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

use super::asked::{ago, came_back_from, skiff_orchestrated};
use super::*;
use crate::wire::Taking;

/// The look ahead of a carry to tern of `sessions`, each by its id
/// and in that order, and of `quest`'s own trees after them, as the
/// command that carries a quest asks it: said `ordered` or not.
fn looks(quest: &str, sessions: &[&str], ordered: bool) -> Request {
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
async fn answers(skiff: &Shared<Memory>, look: Request) -> String {
    format!("{:?}", answered(skiff, Ok(look)).await)
}

/// HARBOR's quest's three sessions, by their ids.
const THREE: [&str; 3] = ["s-harbour", "s-jetty", "s-wren"];

// What the count leaves as it was. A look nobody ordered, as the
// person's own carry asks it, and the person's look of a carry said
// ordered are asked nothing, as the person's carry is; and an
// agent's look of sessions each below its count is let past it. Each
// is answered word for word as it was with nothing counted, whatever
// skiff's node answers a look of these starts.
#[tokio::test]
async fn a_look_ahead_the_count_does_not_hold_is_answered_as_with_nothing_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _) = skiff_orchestrated(dir.path()).await;
    let unordered = answers(&skiff, looks(QUEST, &THREE, false)).await;
    let agents = answers(&skiff, looks(QUEST, &THREE, true)).await;
    vouches(&mut skiff, By::Person);
    let persons = answers(&skiff, looks(QUEST, &THREE, true)).await;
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
