//! Words that ask no turn steered through the node's socket to
//! DOZING, which rests parked on skiff: they are answered as put and
//! written to its inbox saying `"no_turn": true`, and nothing wakes
//! the session for them, where its presence names its holder's wake
//! file and where only its park marker does. Kept there, they count
//! as no steer that waits: a park dated before now that follows them
//! is written nowhere still. They lie in the inbox until something
//! else wakes the session, as plain words do, and are there beside
//! those words then. Words that claim the person are no such words:
//! the node drops a `no_turn` said beside them, so they are written
//! without it and wake the session as the same words do that said
//! nothing of a turn, and its log counts the field it dropped.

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

/// What DOZING, resting parked on skiff, is left once `words` are
/// steered to it: whether its wake file stands, and its inbox.
async fn left_by(words: &Value) -> (bool, Vec<Value>) {
    let skiff = Resting::laid(false, &json!({})).await;
    let mut client = Speaking::greeted(&skiff.socket).await;
    let put = steered(&mut client, 1, words).await;
    assert_eq!(
        put["steered"]["machine"],
        json!("skiff"),
        "{words} is answered as put: {put}"
    );
    (skiff.wake.exists(), skiff.waiting("DOZING"))
}

#[tokio::test]
async fn words_that_claim_the_person_wake_a_resting_session_though_they_said_no_turn() {
    let theirs = json!({"text": "carry on", "from": "person", "id": "talk-1"});
    let mut quiet = theirs.clone();
    quiet["no_turn"] = json!(true);
    let plainly = left_by(&theirs).await;
    assert_eq!(
        plainly,
        (true, vec![theirs]),
        "the person's words wake a resting session and are written as said"
    );
    let opening = "`no_turn` dropped from words that claim the person";
    assert_eq!(
        crate::lines::said_holding(opening),
        Vec::<String>::new(),
        "words that said nothing of a turn are counted for nothing"
    );
    assert_eq!(
        left_by(&quiet).await,
        plainly,
        "the same words saying `no_turn` leave what they did without it: a wake, and no field"
    );
    let dropped = "`no_turn` dropped from words that claim the person: a steer to DOZING, asked \
                   by no surface this node proved, keeps its turn and its waking";
    assert_eq!(
        crate::lines::said_holding(opening),
        [dropped],
        "the node's log counts the one field it dropped"
    );
}
