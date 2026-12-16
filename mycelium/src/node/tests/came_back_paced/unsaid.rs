//! A word the node took back, or found gone, once its wait was over.
//!
//! The note laid ahead of a word stays where the word is left to
//! the session's own holder. Where the node itself takes the word
//! back, as where the session's done file was started from or the
//! session is seen on another machine, or finds it gone, as a
//! carry that gathers takes it, and the done file still stands,
//! nothing is left for the session's own holder to run it on: the
//! note is taken back and that carry is counted for nothing. A
//! word taken back beside a done file that is gone is
//! `aside.rs`'s, and one that couldn't be taken back
//! `stuck.rs`'s: each of those notes stays.

use super::*;

/// Has HARBOR's session, two returns noted, leave for a third carry
/// that fails, as far as the word the node leaves
/// ([`is_given_its_word`]). When the first of the three carries
/// began, what the node does of the third from there, and what lets
/// the join's hold go.
pub(super) async fn third_is_given_its_word<'a>(
    dir: &Path,
    skiff: &'a Shared<Memory>,
    session: &'a Session,
) -> (jiff::Timestamp, Failing<'a>, LetGo) {
    let join = joined(dir, "5e551011");
    let first = comes_back_from_a_carry(skiff, session, 50).await;
    comes_back_from_a_carry(skiff, session, 40).await;
    let (_, failing) = is_given_its_word(skiff, session, 30).await;
    (first, failing, join)
}

/// Has tern say HARBOR's session runs there now, and skiff's node
/// judge its sessions by that.
pub(super) async fn is_seen_on_tern(skiff: &Shared<Memory>) {
    let there = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                       "busy": true, "state": "working", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    (skiff.store.put_presence("s-harbour", "tern", &there)).expect("tern's word of it is kept");
    // Judged before the join's hold goes, as the node's loop judges
    // what a machine tells: a wait whose first look found the hold
    // gone believes the judgement it began with, made before tern's
    // word. Asked as the node asks one, so it is begun after any
    // the node's own wait has under way, and what it makes of the
    // sessions is what stands.
    assert!(
        skiff.judged_anew(PATIENCE).await,
        "skiff's node judges its sessions anew, tern's word among them"
    );
}

/// Whether the last skiff's node told KESTRL, who ordered each
/// carry, says it started nothing since the session is seen on
/// tern: what tells that road from each other that starts nothing.
pub(super) fn told_seen_on_tern(skiff: &Shared<Memory>) -> bool {
    let words = "it is seen on tern by now, so nothing is started on skiff";
    (said_to(skiff, "KESTRL").last()).is_some_and(|told| told.text.contains(words))
}

/// Has the join's hold of HARBOR's session end, and the node do
/// what it has yet to of the failed carry, bringing nothing back.
pub(super) async fn ends_unbrought(
    dir: &Path,
    skiff: &Shared<Memory>,
    failing: Failing<'_>,
    join: LetGo,
) {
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
}

/// Holds that the node took HARBOR's word back from its handover.
pub(super) fn its_word_is_taken_back(skiff: &Shared<Memory>) {
    assert_eq!(
        word_left(skiff, "s-harbour"),
        None,
        "its word is taken back"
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
    let (_, failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    fs::remove_file(handover_of(&skiff).join("s-harbour.carry-failed.json"))
        .expect("its word goes");
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    let told = said_to(&skiff, "KESTRL");
    let words = "the word that its carry failed is gone from its handover";
    assert!(
        (told.last()).is_some_and(|told| told.text.contains(words)),
        "the node starts nothing since {words}, and not since a start was refused: {told:?}"
    );
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the carry whose word was gone is counted for nothing"
    );
}

// The session's done file stands marked as started from as the
// node's wait ends, as a start made elsewhere leaves it. The node
// takes its word back and starts nothing: the note is taken back
// with it.
#[tokio::test]
async fn a_failed_carry_whose_word_the_node_took_back_is_counted_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    vouches(&mut skiff, AGENT);
    let (_, failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    fs::write(handover_of(&skiff).join("s-harbour.started"), "s-harbour\n")
        .expect("its start is marked");
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    its_word_is_taken_back(&skiff);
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
    let (_, failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    is_seen_on_tern(&skiff).await;
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    assert!(
        told_seen_on_tern(&skiff),
        "the node starts nothing since it is seen on tern"
    );
    its_word_is_taken_back(&skiff);
    (skiff.store.remove_presence("s-harbour", "tern")).expect("tern's word of it goes");
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the carry whose session was seen elsewhere is counted for nothing"
    );
}

// The session is seen where its carry went as the node's wait ends,
// and the word is gone already, as a carry that gathered there took
// it. The node finds no word to take back and starts nothing: with
// nothing left to run the session on, the note is taken back.
#[tokio::test]
async fn a_failed_carry_whose_word_was_gone_before_the_node_took_it_back_is_counted_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    vouches(&mut skiff, AGENT);
    let (_, failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    is_seen_on_tern(&skiff).await;
    fs::remove_file(handover_of(&skiff).join("s-harbour.carry-failed.json"))
        .expect("its word goes");
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    assert!(
        told_seen_on_tern(&skiff),
        "the node starts nothing since it is seen on tern, and not since its word is gone"
    );
    (skiff.store.remove_presence("s-harbour", "tern")).expect("tern's word of it goes");
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "the carry whose word was gone already is counted for nothing"
    );
}
