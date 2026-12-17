//! A quest asked for a session of a machine beside this one, neither
//! its worker nor made by it, over a link that proved that machine's
//! name: read to it as to a worker's session, by this machine's own
//! book of starts, where its node says the hold the session runs in.
//! The realm bounds a read and what a machine was given doesn't, so a
//! worker reads from the worker beside it any quest that one's node
//! holds, the machine that made them both asleep or not. What stays
//! out is what stays out of a worker's read: a hold the book started
//! strict, and a quest that keeps its documents home. An ask that
//! names no hold proves no session, and is judged by the word of the
//! machine that made this one, as before.

use super::*;

/// A quest skiff shares that the machine that made it said tern was
/// given too.
const BOTH: &str = "QEST-20261124-SKIFF1";

/// A quest skiff holds and shares that the machine that made it never
/// said tern reaches.
const ALONE: &str = "QEST-20261124-ALONE1";

/// Skiff's link with tern, a machine beside it that linked by a key
/// of its own: skiff holds [`BOTH`] and [`ALONE`], whose README is
/// written as `alone`, its maker said tern was given [`BOTH`], and
/// its node says `reads` of any hold.
async fn linked(reads: &'static str, alone: &str) -> Linked {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("skiff");
    let here = quests_given_to_tern(&kept, &[BOTH, ALONE]);
    std::fs::write(here.quests.join(ALONE).join("README.md"), alone).expect("its README written");
    maker_says(&here, &[BOTH, ALONE], &json!({BOTH: ["tern"]}));
    let (_, lines, writing, _) = skiff_beside_tern(&kept, here).await;
    // Skiff's node says `reads` of any hold, and tells of each ask:
    // it listens where the node that link was made with did.
    std::fs::remove_file(kept.join("node.sock")).expect("the first node's socket gone");
    let asks = book_node(&kept.join("node.sock"), reads);
    Linked {
        asks,
        lines,
        writing,
        _kept: dir,
    }
}

/// Where tern's asking session runs, as tern's node says it.
fn runs() -> Value {
    json!({"held": HELD, "session": SESSION})
}

// Anything on one realm has the same information. Two workers that
// link each other are of one realm, each proved to the other by its
// key, so a session on one reads from the other what the same
// session reads from the machine that made them.
#[tokio::test]
async fn a_machine_beside_this_one_that_names_a_hold_is_read_a_quest_as_here() {
    let mut skiff = linked(YES, "# Ours\n").await;
    assert_eq!(
        skiff.answers(1, ALONE, &json!({})).await,
        (Err(BESIDE.to_owned()), Vec::new()),
        "an ask that names no hold is judged by the maker's word alone, the book asked \
         nothing"
    );
    let before = crate::lines::said().len();
    let (answer, heard) = skiff.answers(2, ALONE, &runs()).await;
    assert_eq!(
        answer,
        Ok(Response::Hypha(Box::new(crate::wire::Hypha {
            record: json!({"id": ALONE}),
            document: None,
        }))),
        "a quest its maker never said tern reaches is answered to a session skiff's book \
         reads as here"
    );
    let asked_by = json!({"machine": "tern", "by": BY});
    assert_eq!(
        heard,
        [
            of_the_book(HELD),
            json!({"Hypha": {"quest": ALONE, "asked_by": asked_by}})
        ],
        "skiff's node is asked of the hold and the session tern's node named, once, and \
         then for the quest"
    );
    let line = format!(
        "mycelium: tern asked skiff for {ALONE}'s record, for {BY:?}, which its node answered"
    );
    assert_eq!(asked_since(before), [line], "and the log says it answered");
    let (answer, heard) = skiff.answers(3, BOTH, &runs()).await;
    assert!(
        matches!(answer, Ok(Response::Hypha(_))),
        "one its maker said both were given is answered as before: {answer:?}"
    );
    assert_eq!(
        heard,
        [json!({"Hypha": {"quest": BOTH, "asked_by": asked_by}})],
        "and of a quest the maker's word reaches the book is asked nothing"
    );
    let cells = json!({"held": HELD, "session": SESSION, "document": "cells"});
    let kept = "skiff says how cells stand to its own workers and the machines it made, never to \
                a machine beside it, as tern is";
    assert_eq!(
        skiff.answers(4, "skiff", &cells).await,
        (Err(kept.to_owned()), Vec::new()),
        "how cells stand is said to no machine beside it, whatever hold its ask names"
    );
}

#[tokio::test]
async fn a_machine_beside_this_one_is_read_no_quest_for_a_hold_its_book_started_strict() {
    let mut skiff = linked(STRICT, "# Ours\n").await;
    let before = crate::lines::said().len();
    assert_eq!(
        skiff.answers(1, ALONE, &runs()).await,
        (
            Err(not_as_here_of(ALONE, "that hold was started strict")),
            vec![of_the_book(HELD)]
        ),
        "refused in the words a worker's strict hold is, its node asked for no quest"
    );
    let line = format!(
        "mycelium: tern asked skiff for {ALONE}'s record, for {BY:?}, which it doesn't reach \
         and its session doesn't read as here (that hold was started strict), and was refused"
    );
    assert_eq!(asked_since(before), [line], "and the log says why");
    let (answer, heard) = skiff.answers(2, BOTH, &runs()).await;
    assert!(
        matches!(answer, Ok(Response::Hypha(_))) && heard.len() == 1,
        "a quest the maker said both were given is read whatever the book says: {answer:?}"
    );
}

#[tokio::test]
async fn a_machine_beside_this_one_is_read_no_quest_that_keeps_its_documents_home() {
    let mut skiff = linked(YES, "---\ndocuments: home\n---\n# Ours\n").await;
    let before = crate::lines::said().len();
    assert_eq!(
        skiff.answers(1, ALONE, &runs()).await,
        (Err(no_document_of(ALONE)), vec![of_the_book(HELD)]),
        "a quest marked to keep its documents home stays, its node asked for no quest"
    );
    let line = format!(
        "mycelium: tern asked skiff for {ALONE}'s record, for {BY:?}, which it doesn't reach, \
         and its session reads as here but the hypha keeps its documents home, or skiff holds \
         no README of it that it can read, and was refused"
    );
    assert_eq!(asked_since(before), [line], "and the log says what kept it");
    assert_eq!(
        skiff.answers(2, "QEST-20261124-NOWHER", &runs()).await,
        (
            Err(no_document_of("QEST-20261124-NOWHER")),
            vec![of_the_book(HELD)]
        ),
        "and a quest skiff doesn't hold is told the same"
    );
}
