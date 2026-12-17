//! The tests of an arrival this node asks ended for a carry it
//! carries on: what it hands its link with the machine the arrival
//! runs on, and what it makes of that machine's answer.

use super::*;

/// The line skiff's log says as it asks tern to end the hold `h1`.
const ASKING: &str = "asking tern to end h1, the arrival of HARBOR, whose done file tern never \
                      said it holds";

// A carry whose arrival has nothing whole to begin from asks its
// own node to have it ended, since only the node that relayed a
// start has a link's end to ask by, and the machine it runs on ends
// a start for the node that relayed it and for no other.
#[tokio::test]
async fn an_arrival_is_asked_ended_of_its_machine_as_a_start_this_node_relayed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = carried_on(dir.path(), "WCJQSG");
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    let before = crate::lines::said().len();
    let ending = skiff.end_arrival("tern", "HARBOR", "h1");
    tokio::pin!(ending);
    let asked = handed(&mut lines, &mut ending).await;
    assert_eq!(
        asked["asked"],
        json!({"End": {"held": "h1", "by": {"Starter": "HARBOR"}}}),
        "tern is asked to end the hold, for the session whose arrival it is"
    );
    let ended = json!({"Ended": {"machine": "tern", "held": "h1", "ending": "gently"}});
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": {"Ok": ended}}),
    )
    .await;
    assert_eq!(ending.await, Ok(()), "and its end is the carry's yes");
    let since = crate::lines::said().split_off(before);
    assert_eq!(
        since.iter().filter(|line| line.ends_with(ASKING)).count(),
        1,
        "the log says what was asked, once: {since:?}"
    );
}

#[tokio::test]
async fn an_arrival_its_machine_wont_end_is_said_as_that_machines_refusal() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = carried_on(dir.path(), "WCJQSG");
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    let ending = skiff.end_arrival("tern", "HARBOR", "h1");
    tokio::pin!(ending);
    let asked = handed(&mut lines, &mut ending).await;
    let no = "its book says no such start landed as it";
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": {"Err": no}}),
    )
    .await;
    assert_eq!(
        ending.await,
        Err(format!(
            "h1 wasn't ended on tern, which refused in its own words: {no}"
        )),
        "the carry is told who refused, and in whose words"
    );
}

#[tokio::test]
async fn an_arrival_on_a_machine_no_link_reaches_is_said_as_never_asked_to_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = carried_on(dir.path(), "WCJQSG");
    let unasked = skiff.end_arrival("tern", "HARBOR", "h1").await;
    let why = unasked.expect_err("no link stands with tern");
    assert!(
        why.starts_with("h1 wasn't asked to end on tern: "),
        "this node's own word, that nothing went to tern: {why}"
    );
}
