//! A word the node took back, or found gone, once its wait was over.
//!
//! The note laid ahead of a word stays while the word may still be
//! run on. Where the node itself takes the word back, since the
//! session may run where another start went, or finds it gone, as
//! a carry that gathers takes it, nothing is left for the
//! session's own holder to run it on: the note is taken back and
//! that carry is counted for nothing.

use super::*;

/// Has HARBOR's session, two returns noted, leave for a third carry
/// that fails, as far as the word the node leaves
/// ([`is_given_its_word`]). What the node does of it from there, and
/// what lets the join's hold go.
async fn third_is_given_its_word<'a>(
    dir: &Path,
    skiff: &'a Shared<Memory>,
    session: &'a Session,
) -> (Failing<'a>, LetGo) {
    let join = joined(dir, "5e551011");
    comes_back_from_a_carry(skiff, session, 50).await;
    comes_back_from_a_carry(skiff, session, 40).await;
    let (_, failing) = is_given_its_word(skiff, session, 30).await;
    (failing, join)
}

/// Has the join's hold of HARBOR's session end, and the node do
/// what it has yet to of the failed carry, bringing nothing back.
async fn ends_unbrought(dir: &Path, skiff: &Shared<Memory>, failing: Failing<'_>, join: LetGo) {
    fs::remove_file(dir.join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    let asked = said_to(skiff, "HARBOR").len();
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once no hold names the session");
    assert_eq!(
        said_to(skiff, "HARBOR").len(),
        asked,
        "the node didn't bring it back, so it asked it nothing"
    );
    assert!(
        !dir.join("given").exists(),
        "no holder is given anything to start"
    );
}

// A carry of all that rests gathers as the node waits and takes the
// word with it. The node finds the word gone and starts nothing:
// the note is taken back, so an agent's next carry reads two.
#[tokio::test]
async fn a_failed_carry_whose_word_the_node_found_gone_is_counted_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    vouches(&mut skiff, AGENT);
    let (failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    fs::remove_file(handover_of(&skiff).join("s-harbour.carry-failed.json"))
        .expect("its word goes");
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the carry whose word was gone is counted for nothing"
    );
}

// The session's done file is gone as the node's wait ends, as where
// a start made elsewhere took it. The node takes its word back and
// starts nothing: the note is taken back with it.
#[tokio::test]
async fn a_failed_carry_whose_word_the_node_took_back_is_counted_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    vouches(&mut skiff, AGENT);
    let (failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    fs::remove_file(handover_of(&skiff).join("s-harbour.done.json")).expect("its done file goes");
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "its word is taken back"
    );
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the carry whose word was taken back is counted for nothing"
    );
}

// The session is seen where its carry went as the node's wait ends,
// as where a start made there after all brought it up. The node
// takes its word back and starts nothing: the note is taken back
// with it.
#[tokio::test]
async fn a_failed_carry_whose_session_is_seen_elsewhere_by_then_is_counted_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    vouches(&mut skiff, AGENT);
    let (failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    let there = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                       "busy": true, "state": "working", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    (skiff.store.put_presence("s-harbour", "tern", &there)).expect("tern's word of it is kept");
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "its word is taken back"
    );
    (skiff.store.remove_presence("s-harbour", "tern")).expect("tern's word of it goes");
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the carry whose session was seen elsewhere is counted for nothing"
    );
}
