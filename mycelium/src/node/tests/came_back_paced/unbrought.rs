//! A failed carry the node didn't bring its session back from.
//!
//! The node notes a return ahead of the word it leaves for the
//! session to come back. Where it then doesn't bring the session
//! back, the note stays where its word is left to the session's
//! own holder: where it said no word of the session, or asked the
//! session's start and was refused, the note is taken back and
//! that carry is counted for nothing.

use super::*;

/// Has HARBOR's session leave for a carry begun `minutes` ago
/// ([`leaves_for_a_carry`]) and that carry fail at its push, the
/// node bringing nothing back and asking the session nothing. When
/// that carry began.
async fn is_not_brought_back_from_a_carry(
    skiff: &Shared<Memory>,
    session: &Session,
    minutes: i64,
) -> jiff::Timestamp {
    let began = leaves_for_a_carry(skiff, minutes);
    let asked = said_to(skiff, "HARBOR").len();
    tokio::time::timeout(
        PATIENCE,
        carry_fails(skiff, (session, began), "KESTRL", ("push", WHY)),
    )
    .await
    .expect("it ends once its wait is over");
    assert_eq!(
        said_to(skiff, "HARBOR").len(),
        asked,
        "the node didn't bring it back, so it asked it nothing"
    );
    began
}

// The hold of the harness's join still names the session once the
// node's wait is over, so the node starts nothing and its word is
// left standing; the session runs here only after, on that word.
// The note made ahead of the word stays, and is the one note of
// that return: with one return before it an agent's carry is let
// past, and with one more after it waits.
#[tokio::test]
async fn a_failed_carry_whose_word_is_left_to_its_sessions_holder_is_counted_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    is_not_brought_back_from_a_carry(&skiff, &session, 40).await;
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "its word is left standing"
    );
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the failing laid one note as it left the word, so two are counted"
    );
    comes_back_from_a_carry(&skiff, &session, 30).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "the carry whose word was left to its holder is counted"
    );
}

// No hold names the session and nothing on skiff declares how an
// agent's fence runs a command, so the start the node asks is
// refused, for a cause it asks no more. Two returns were noted
// before: the note made ahead of the word is taken back, so an
// agent's next carry of the session reads two and is let past.
#[tokio::test]
async fn a_failed_carry_whose_start_the_node_asked_and_was_refused_is_counted_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    is_not_brought_back_from_a_carry(&skiff, &session, 30).await;
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "its word stands, though the node asks that start no more"
    );
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the carry whose start was refused is counted for nothing"
    );
}

// The session is seen where its carry went as the carry fails, so
// the node leaves no word for it and starts nothing. Two returns
// were noted before: the note is taken back, so an agent's next
// carry of the session, once it stands here again, reads two.
#[tokio::test]
async fn a_failed_carry_the_node_left_no_word_of_is_counted_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    let began = leaves_for_a_carry(&skiff, 30);
    let there = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                       "busy": true, "state": "working", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    (skiff.store.put_presence("s-harbour", "tern", &there)).expect("tern's word of it is kept");
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "KESTRL", ("push", WHY)),
    )
    .await
    .expect("it ends, nothing to wait for");
    assert_eq!(word_left(&skiff, "s-harbour"), None, "no word is left");
    (skiff.store.remove_presence("s-harbour", "tern")).expect("tern's word of it goes");
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the carry no word was left of is counted for nothing"
    );
}

// A session at its count leaves for a fourth carry, as a road that
// is noted and asked nothing may bring one, and the start the node
// asks of it is refused. The note taken back leaves the three
// before it counted as they were: the wait still runs from the
// first of them, where a count that had let the first go for the
// fourth would run it from the second or let the carry past.
#[tokio::test]
async fn a_note_taken_back_leaves_the_three_before_it_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    comes_back_from_a_carry(&skiff, &session, 30).await;
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    is_not_brought_back_from_a_carry(&skiff, &session, 20).await;
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "the wait runs from the first of the three, as before the fourth"
    );
}
