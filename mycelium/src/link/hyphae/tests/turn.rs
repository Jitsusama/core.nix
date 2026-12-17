//! Proves that a chemosense asked over a link while another holds
//! the one turn they are answered in waits for that turn, and is
//! told to ask again only once its wait is over: never at once, and
//! never left waiting on a node that hangs.

use super::*;
use crate::link::asks::chemosense::Sought;
use crate::link::hyphae::chemosense::Stands;
use crate::link::membership::Hello;
use crate::wire::ReadsAs;

/// Tern's ask of the quests that say night, for `by`, of a session
/// in a hold.
fn sought(by: &str) -> Sought {
    let said = json!({
        "asked": {"words": ["night"], "most": 5},
        "by": by, "held": "hold-1", "session": "5e551011",
    });
    serde_json::from_value(said).expect("a chemosense as a link asks it")
}

/// How long this link waits on its node, and so for a turn.
const WAIT: Duration = Duration::from_secs(1);

// Two recalls a session makes together reach a link a moment apart,
// and the second, refused at once, read this machine as silent. It
// waits for its turn instead. A node that hangs keeps the turn of
// the ask it holds, so that wait is bounded, and the ask is then
// told what one refused at once was told.
#[tokio::test]
async fn a_chemosense_waits_its_whole_wait_for_a_turn_and_is_then_told_to_ask_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let (opened, open) = watch::channel(false);
    let mut node_heard = node(&socket, open, |_| Ok(Response::ReadsAsHere(ReadsAs::Yes)));
    let hello = json!({"machine": "tern", "realm": "work", "version": 1, "chemosense": true});
    let hello: Hello = serde_json::from_value(hello).expect("a hello");
    let answering = Answering::new().within(WAIT).heard(&hello);
    let stands = Stands::of_a_worker(socket.clone());
    let (replies, mut answers) = mpsc::unbounded_channel();
    let asked_for = |by: &str| {
        let (replies, between) = (
            replies.clone(),
            Between {
                here: "skiff".to_owned(),
                other: "tern".to_owned(),
            },
        );
        answering.chemosense(&stands, between, sought(by), move |reply| {
            let _ = replies.send(reply);
        });
    };

    asked_for("one");
    let heard = tokio::time::timeout(PATIENCE, node_heard.recv()).await;
    assert!(heard.is_ok_and(|heard| heard.is_some()), "the node heard");
    let second = Instant::now();
    asked_for("two");
    let mut told = Vec::new();
    for _ in 0..2 {
        let why = next(&mut answers)
            .await
            .expect_err("each is told to ask again");
        told.push((why, second.elapsed()));
    }
    told.sort();

    let whys: Vec<&str> = told.iter().map(|(why, _)| why.as_str()).collect();
    assert_eq!(
        whys,
        [
            "skiff answers tern one chemosense at a time; ask again",
            "skiff's node gave no answer for the chemosense in time; ask again",
        ],
        "the first as one its node was slow to answer, the second as one with no turn"
    );
    assert!(
        told[0].1 >= WAIT,
        "the second waited its whole wait for a turn before it was told so: {:?}",
        told[0].1
    );
    opened.send_replace(true); // The node lets go, so nothing reads on past the test.
}
