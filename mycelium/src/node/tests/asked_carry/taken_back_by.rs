//! What a program's taking back of its order stands on, held as it
//! was before any node took one back: a carry asked with no reason
//! is refused before a session is told, in words the asking node
//! tells such a refusal by, and an asker that is no end of its
//! maker's link is refused whatever it asks.

use super::*;

/// The carry of skiff's session to tern that [`UNIT`] on kestrel
/// asks with no reason, said with `more` beside its words.
fn asks_with_no_reason(more: &Value) -> Request {
    let mut said =
        json!({"quest": QUEST, "to": "tern", "from": "kestrel", "unit": UNIT, "why": ""});
    for (word, value) in more.as_object().expect("words beside the ask's own") {
        said[word.as_str()] = value.clone();
    }
    serde_json::from_value(json!({"CarryAsked": said})).expect("a node of this build reads it")
}

// A taking back is said with no reason so that a node from before
// one, which drops the word it is said by, refuses it as a carry and
// tells no session to leave. The node that asked tells that refusal
// by how it opens and says in its place that nothing was taken back.
// So these words are held whole: changed, a taking back asked of a
// node from before it would be answered in words about a carry.
#[tokio::test]
async fn a_carry_asked_with_no_reason_is_refused_in_these_words_before_any_session_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_with_no_reason(&json!({})))).await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(
        refused(&told),
        "a carry a program asks names the unit that asks, in 128 bytes at most, and says \
         why, both with the machine that asks in a line of 1024 bytes at most that holds no \
         control or format character, so nothing was asked",
        "refused as a carry that says no reason: {told:?}"
    );
    assert!(untold(dir.path()), "and its session is told nothing");
}

// A taking back moves no session, and is still its maker's word
// alone: whoever else opens the node's socket is refused as for a
// carry, with nothing told.
#[tokio::test]
async fn a_taking_back_is_believed_only_as_its_makers_word_handed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asking = asks_with_no_reason(&json!({"withdrawn": true}));
    let told = answered(&machine, Ok(asking)).await;
    assert!(
        refused(&told).contains("this asker isn't believed to hand on that machine's word"),
        "an asker that is no end of its maker's link is refused: {told:?}"
    );
    assert!(untold(dir.path()), "and its session is told nothing");
}
