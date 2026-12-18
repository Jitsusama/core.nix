//! The tests of what a session told to carry is told of a pass
//! ahead: the number of the pass of its scratch that stands whole on
//! the machine it goes to, which the node that took the pass there
//! lays on the order from its own memory. It says one only of the
//! session and the machine the pass was taken for, forgets it once a
//! carry of that session it carried on has ended, and writes nothing
//! whoever asks the carry said of it.

use super::super::carry_failed::{carried_on, carry_fails};
use super::*;

/// What the one steer HARBOR was told says of a pass ahead, once a
/// node on skiff whose socket is `socket` carried it to tern to
/// ease itself, having kept `stood` first: a pass of HARBOR's
/// session and the machine it stands whole on.
async fn told_of_ahead(socket: &Path, stood: Option<(&str, u64)>) -> Vec<Value> {
    let shared = easing_skiff(socket, &["remote"]).await;
    if let Some((to, pass)) = stood {
        shared.run.ahead.keep("s-harbour", to, pass);
    }
    assert_eq!(
        shared
            .carry_to_ease(&chose("s-harbour", "tern"), None)
            .await,
        Ok(()),
        "the carry is made"
    );
    held_in(&inboxes(socket).join("HARBOR"))
        .iter()
        .map(|steer| steer["ahead"].clone())
        .collect()
}

// The harness packs only what changed since the pass its order
// numbers, so the order numbers the one this node took to tern.
#[tokio::test]
async fn a_session_told_to_carry_is_told_the_pass_that_stands_whole_where_it_goes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");

    let told = told_of_ahead(&socket, Some(("tern", 3))).await;

    assert_eq!(
        told,
        [json!(3)],
        "the one steer numbers no pass, though the third stands whole on tern"
    );
}

// A pass numbered where none stands would have the harness leave
// out files the landing never held: so none is numbered where this
// node took none, or took one to another machine than the carry's.
#[tokio::test]
async fn a_session_whose_pass_stands_nowhere_or_elsewhere_is_told_none() {
    for (name, stood) in [("none", None), ("on osprey", Some(("osprey", 3)))] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");

        let told = told_of_ahead(&socket, stood).await;

        assert_eq!(
            told,
            [Value::Null],
            "the one steer numbers a pass on tern, the pass kept being {name}"
        );
    }
}

// A landing lays the delta a carry brings over the pass it was
// packed against, so that pass serves one carry: once the carry
// ended, however it ended, the next order numbers none until a
// pass taken since stands.
#[tokio::test]
async fn a_pass_is_forgotten_once_the_carry_it_stood_for_has_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    skiff.run.ahead.keep("s-harbour", "tern", 3);

    let failing = carry_fails(
        &skiff,
        (&session, began),
        "WCJQSG",
        ("push", "it was refused"),
    );
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends, nothing to wait for");

    assert_eq!(
        skiff.run.ahead.at("s-harbour", "tern"),
        None,
        "the pass still stands for the next order, its carry having ended"
    );
}
