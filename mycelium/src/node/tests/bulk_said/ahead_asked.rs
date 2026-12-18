//! The test of whose word a pass ahead is: the node's alone. A
//! session that numbers one of itself has its carry made, and is
//! told none.

use super::*;

// A session that could number its own pass would have its harness
// leave out whatever it chose, and the landing would start it on
// less than it left with.
#[tokio::test]
async fn an_askers_word_that_a_pass_stands_is_never_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    asks_below(&socket, P7003);
    let ordered = Request::Steer(Tell::to(
        "harbor",
        json!({"act": "self-carry", "to": "tern", "why": "it needs the camera",
                      "ahead": 7}),
    ));

    assert!(
        matches!(
            ask(socket.clone(), ordered).await,
            Ok(Response::Steered { .. })
        ),
        "the carry is made"
    );

    let told = held_in(&inboxes(&socket).join("HARBOR"));
    assert_eq!(
        told.iter().map(|steer| &steer["ahead"]).collect::<Vec<_>>(),
        [&Value::Null],
        "the one steer numbers the pass its session said, which no node took"
    );
}
