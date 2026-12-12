//! The look a command asks again of the sessions it told, said
//! `told`.
//!
//! A command refused an order looks again at the sessions it told
//! before it, to learn whether their starts would still be taken.
//! Each of their orders was let, an agent's past the count, so the
//! command says that look `told`, and the node asks it no count: a
//! return noted since those orders refuses none of them. A look
//! reads no record of whom its node told, so an agent's look not
//! said `told` is asked the count of a session the node itself
//! told, and every other judgement of a look stands whether the
//! word is said or not.
//!
//! Each look here is laid as it crosses the wire, the word beside
//! its starts. A node built before the word passes over it, and
//! asks an agent's ordered look the count with the word or without.

use super::super::weighed::refused;
use super::among::waits;
use super::asked::{ago, came_back_from, orders, skiff_orchestrated};
use super::looked::looks;
use super::*;

/// HARBOR's quest's three sessions, by their ids.
const THREE: [&str; 3] = ["s-harbour", "s-jetty", "s-wren"];

/// The look ahead of an ordered carry to `to` of `sessions`, each by
/// its id and in that order, and of HARBOR's quest's own trees after
/// them, as it crosses the wire.
fn look(to: &str, sessions: &[&str]) -> Value {
    let starts: Vec<_> = (sessions.iter())
        .chain([&QUEST])
        .map(|session| crate::carry::Done {
            session: (*session).to_owned(),
            started_before: None,
        })
        .map(|one| crate::carry::arriving(QUEST, "skiff", to, &one, None))
        .collect();
    json!({"starts": starts, "ordered": true})
}

/// `look` with `reword` done to it.
fn reworded(look: &Value, reword: impl FnOnce(&mut Value)) -> Value {
    let mut look = look.clone();
    reword(&mut look);
    look
}

/// What skiff's node answers `look`, said `told` where `told`.
async fn asks(skiff: &Shared<Memory>, look: &Value, told: bool) -> Answer {
    let look = reworded(look, |look| {
        if told {
            look["told"] = json!(true);
        }
    });
    let look = serde_json::from_value(json!({ "Takes": look })).expect("a look, as a node reads");
    answered(skiff, Ok(look)).await
}

/// Brings each of `ids` to its count, by three failed carries of an
/// agent's begun within the hour. When the earliest began.
fn at_their_count(skiff: &Shared<Memory>, ids: &[&str]) -> jiff::Timestamp {
    let now = jiff::Timestamp::now();
    for id in ids {
        came_back_from(skiff, id, &[ago(now, 50), ago(now, 40), ago(now, 30)]);
    }
    ago(now, 50)
}

// A look reads no record of whom its node told. A session its own
// node told a carry, by a real order asked while it was below its
// count, comes to its count by a return noted after: a look of it
// not said `told` waits, as a command run anew asks it, whichever
// stands first among those asked.
#[tokio::test]
async fn a_look_not_said_told_waits_for_a_session_the_node_itself_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let first = ago(now, 50);
    came_back_from(&skiff, "s-harbour", &[first, ago(now, 40)]);
    let ordered = orders(&skiff, "HARBOR", "tern").await;
    assert!(
        matches!(ordered, Answer::Ok(Response::Steered { .. })),
        "below its count it is told: {ordered:?}"
    );
    came_back_from(&skiff, "s-harbour", &[ago(now, 30)]);
    for sessions in [["s-jetty", "s-harbour"], ["s-harbour", "s-jetty"]] {
        let said = asks(&skiff, &look("tern", &sessions), false).await;
        assert_eq!(
            refused(&said),
            waits("HARBOR", first),
            "the look of {sessions:?} waits for the one told: {said:?}"
        );
    }
}

// What stands before the count stands for a look said `told`: with
// every session it names at its count, each look the node refuses
// before it asks the count is refused in the same words said `told`
// or not, and none in the count's. A look not said `told` carries no
// such word, so a node that doesn't know it reads what it always
// read.
#[tokio::test]
async fn a_look_said_told_is_refused_before_the_count_as_one_not_said_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let heron = reaching_basin("heron", false, true);
    skiff.store.put_machine(&heron).expect("it is kept");
    skiff.store.mark_worker("heron", true);
    at_their_count(&skiff, &THREE);
    let three = look("tern", &THREE);
    let one = three["starts"][0].clone();
    let rows = [
        (
            "nothing to start: name a start",
            reworded(&three, |look| look["starts"] = json!([])),
        ),
        (
            "129 starts asked at once",
            reworded(&three, |look| look["starts"] = json!(vec![one; 129])),
        ),
        (
            "nothing to start: name a program",
            reworded(&three, |look| look["starts"][0]["command"] = json!([])),
        ),
        (
            "cores are a run's need",
            reworded(&three, |look| {
                look["starts"][0]["work"]["needs"] = json!([{"cores": 2}]);
            }),
        ),
        (
            "where a carried session doesn't start yet",
            look("heron", &THREE),
        ),
    ];
    for (why, look) in rows {
        let plain = asks(&skiff, &look, false).await;
        let told = asks(&skiff, &look, true).await;
        assert!(
            refused(&plain).contains(why),
            "not said told it is refused for {why:?}: {plain:?}"
        );
        assert_eq!(
            refused(&told),
            refused(&plain),
            "and said told in the same words: {told:?}"
        );
    }
    let written = serde_json::to_value(looks(QUEST, &THREE, true));
    let written = written.expect("a look is written");
    assert_eq!(
        written["Takes"].get("told"),
        None,
        "a look not said told carries no such word: {written}"
    );
}

// The look a command asks again of those it told is asked no count:
// of three sessions, one at its count and one a return short of
// its own, the look said `told` is answered word for word as it was
// with nothing counted, where the same look not said so waits for
// the one at its count.
#[tokio::test]
async fn a_look_said_told_is_asked_no_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let three = look("tern", &THREE);
    let uncounted = asks(&skiff, &three, false).await;
    assert!(
        matches!(
            &uncounted,
            Answer::Ok(Response::Placement(Placement::Placed { machine, .. }))
                if machine == "tern"
        ),
        "with nothing counted the starts are taken on tern: {uncounted:?}"
    );
    let first = at_their_count(&skiff, &["s-harbour"]);
    let now = jiff::Timestamp::now();
    came_back_from(&skiff, "s-jetty", &[ago(now, 20), ago(now, 10)]);
    let plain = asks(&skiff, &three, false).await;
    assert_eq!(
        refused(&plain),
        waits("HARBOR", first),
        "not said told, it waits: {plain:?}"
    );
    let told = asks(&skiff, &three, true).await;
    assert_eq!(
        format!("{told:?}"),
        format!("{uncounted:?}"),
        "said told, it is answered as with nothing counted"
    );
}

// What stands after the count stands for a look said `told` too. A
// carry to a machine the realm doesn't hold is refused as starting
// nowhere: with the session it names at its count, the look said
// `told` is refused in those words, where the same look not said
// so is refused in the count's.
#[tokio::test]
async fn a_look_said_told_is_refused_past_the_count_as_with_nothing_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let nowhere = look("gull", &["s-harbour"]);
    let uncounted = asks(&skiff, &nowhere, false).await;
    assert!(
        refused(&uncounted).contains("gull"),
        "with nothing counted it is refused for where it goes: {uncounted:?}"
    );
    let first = at_their_count(&skiff, &["s-harbour"]);
    let plain = asks(&skiff, &nowhere, false).await;
    assert_eq!(
        refused(&plain),
        waits("HARBOR", first),
        "not said told, it waits: {plain:?}"
    );
    let told = asks(&skiff, &nowhere, true).await;
    assert_eq!(
        refused(&told),
        refused(&uncounted),
        "said told, it is refused as with nothing counted: {told:?}"
    );
}
