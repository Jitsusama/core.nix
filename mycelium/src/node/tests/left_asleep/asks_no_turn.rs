//! Words that ask no turn steered through the node's socket to
//! DOZING, which rests parked on skiff: they are answered as put and
//! written to its inbox saying `"no_turn": true`, and nothing wakes
//! the session for them, where its presence names its holder's wake
//! file and where only its park marker does. Kept there, they count
//! as no steer that waits: a park dated before now that follows them
//! is written nowhere still. They lie in the inbox until something
//! else wakes the session, as plain words do, and are there beside
//! those words then.

use super::written_nowhere::Resting;
use super::*;

/// Steers words that ask no turn to DOZING, resting parked on skiff
/// with its wake named by its presence or, where `marked`, by its
/// park marker alone, then a park dated before now, then plain words.
async fn kept_and_left_asleep(marked: bool) {
    let skiff = Resting::laid(marked, &json!({})).await;
    let mut client = Speaking::greeted(&skiff.socket).await;
    let quiet = json!({"text": "the build is green", "from": "OAR001", "no_turn": true});
    let put = steered(&mut client, 1, &quiet).await;
    assert_eq!(
        put["steered"]["machine"],
        json!("skiff"),
        "words that ask no turn are answered as put: {put}"
    );
    assert!(
        !skiff.wake.exists(),
        "words that ask no turn wake no session that rests parked"
    );
    assert_eq!(
        skiff.waiting("DOZING"),
        std::slice::from_ref(&quiet),
        "they are kept in its inbox, saying that they ask no turn"
    );
    skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        std::slice::from_ref(&quiet),
        "they count as no steer that waits, so a park after them is written nowhere"
    );
    let plain = json!({"text": "carry on", "from": "OAR001"});
    let put = steered(&mut client, 2, &plain).await;
    assert_eq!(
        put["steered"]["machine"],
        json!("skiff"),
        "plain words are answered as put: {put}"
    );
    assert!(skiff.wake.exists(), "plain words wake it as before");
    let left = skiff.waiting("DOZING");
    assert!(
        left.len() == 2 && left.contains(&quiet) && left.contains(&plain),
        "the words that asked no turn lie there still as it wakes: {left:?}"
    );
}

#[tokio::test]
async fn words_that_ask_no_turn_are_kept_for_a_resting_session_and_wake_it_not() {
    kept_and_left_asleep(false).await;
}

#[tokio::test]
async fn words_that_ask_no_turn_wake_none_whose_wake_only_its_park_marker_names() {
    kept_and_left_asleep(true).await;
}
