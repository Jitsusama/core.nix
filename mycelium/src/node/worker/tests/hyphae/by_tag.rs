//! A quest asked for by its tag, the six letters or digits its id
//! ends in, through the worker socket: read from the node's own
//! index where one quest it holds ends in the tag, refused in words
//! that name them where more than one does, and asked of the
//! machines a link reaches where the index holds none, the tag
//! crossing as the ask's word. What a machine answers is taken only
//! where its record's id ends in the tag, the read is remembered
//! under that id, and a round that found none is remembered for the
//! tag and each id that ends in it alike.

use serde_json::{Value, json};

use super::super::beside::{a_machine, carry};
use super::super::far::{LATER, asking, dialled, handed, heard, read_of, record_of, said};
use super::held_none::{NOR_LATELY, answers, has_none, linked, none_of, record};
use super::{KESTRL, OSPREY, PLAN, answered, quest, worker_sharing};

/// The tag kestrel's id ends in.
const KESTRL_TAG: &str = "KESTRL";

/// The tag the id of the quest another machine holds ends in.
const LATER_TAG: &str = "LATER1";

/// An ask for the quest `named`, and its `document` where one is.
pub(super) fn ask(named: &str, document: Option<&str>) -> Value {
    match document {
        Some(document) => json!({"Hyphae": {"quest": named, "document": document}}),
        None => json!({"Hyphae": {"quest": named}}),
    }
}

/// What a session is told of `named` on a machine that hangs from
/// none, and `more` of the machines it asked.
fn alone(named: &str, more: &str) -> Value {
    json!({"Err": format!(
        "this node's index holds no {named}, and it hangs from no machine{more}"
    )})
}

// The hypha tool names a hypha by its tag, and a node's ask was keyed
// by the whole id alone: a session that knew only the tag was told
// the index held no such hypha, though it held the quest.
#[tokio::test]
async fn a_quest_its_index_holds_is_read_by_its_tag_as_by_its_id() {
    reads_as_by_id(KESTRL_TAG, "its tag").await;
}

/// Holds a machine that shares kestrel to reading it by `word`, with
/// its plan and without, as it reads it by its whole id; `what` says
/// what the word is.
pub(super) async fn reads_as_by_id(word: &str, what: &str) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_sharing(dir.path(), Some("\"fence\""));
    for document in [None, Some(PLAN)] {
        let by_id = answered(&machine, ask(KESTRL, document)).await;
        assert_eq!(
            by_id["Ok"]["Hypha"]["record"]["id"],
            json!(KESTRL),
            "the quest is read by its id: {by_id}"
        );
        assert_eq!(
            answered(&machine, ask(word, document)).await,
            by_id,
            "and {what} reads what its id does, the record saying the whole id"
        );
    }
}

#[tokio::test]
async fn a_tag_two_quests_it_holds_end_in_is_refused_through_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_sharing(dir.path(), Some("\"fence\""));
    let later = "QEST-20261201-KESTRL";
    quest(&dir.path().join("quests"), later, "Kestrel Hovers Again");
    let both = json!({"Err": format!(
        "this node holds 2 hyphae whose ids end in -{KESTRL_TAG}: {KESTRL}, {later}. Ask for \
         the one meant by its whole id"
    )});
    for document in [None, Some(PLAN)] {
        assert_eq!(
            answered(&machine, ask(KESTRL_TAG, document)).await,
            both,
            "nothing says which was meant, so neither is answered"
        );
    }
    let by_id = answered(&machine, ask(later, None)).await;
    assert_eq!(
        by_id["Ok"]["Hypha"]["record"]["id"],
        json!(later),
        "each is read by its whole id still: {by_id}"
    );
}

// A session on a machine that knew only the tag of a quest another
// machine keeps read nothing of it: no machine was asked for a word
// that is no whole id.
#[tokio::test]
async fn a_tag_its_index_holds_none_for_is_asked_of_the_machines_beside_and_read_by_its_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, [mut osprey, mut tern, mut wren]) = linked(dir.path()).await;
    let mut read = asking(&skiff, ask(LATER_TAG, None));
    has_none(&mut osprey, &mut read, ("osprey", LATER_TAG)).await;
    // A machine that answers a quest whose id doesn't end in the tag
    // has answered another than was asked, and is not read.
    let asked = answers(&mut tern, &mut read, record(OSPREY)).await;
    assert_eq!(asked, json!(0), "tern is asked, by the tag");
    answers(&mut wren, &mut read, record(LATER)).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("wren", &record(LATER)),
        "the session reads the record wren answered, which says the whole id"
    );
    let index = answered(&skiff, json!({"Hyphae": {}})).await;
    assert_eq!(
        index["Ok"]["Hyphae"]["elsewhere"],
        json!([{"from": "wren", "record": record_of(LATER)}]),
        "and the quest is listed as read from wren under its id, never under the tag"
    );
}

#[tokio::test]
async fn a_tag_crosses_a_link_as_the_word_the_quest_was_asked_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = a_machine(dir.path());
    skiff.lends_from = None;
    let mut tern = dialled(&skiff, &carry("tern")).await;
    let mut read = asking(&skiff, ask(LATER_TAG, Some(PLAN)));
    let asked = handed(&mut tern.0, &mut read).await;
    assert_eq!(
        (
            &asked["asked"]["Hypha"]["quest"],
            &asked["asked"]["Hypha"]["document"]
        ),
        (&json!(LATER_TAG), &json!(PLAN)),
        "tern is asked for the tag and the document, in the words a whole id crosses in: {asked}"
    );
    let plan = json!({"Ok": {"Hypha": {
        "record": record_of(LATER), "document": {"Said": "what the plan says"},
    }}});
    let line = json!({"ask": asked["ask"], "reply": plan});
    said(&mut tern.1, &line).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("tern", &plan),
        "and the document tern answered is read beside the record of the whole id"
    );
}

// KP0L6A's bound on a round, held across the two words a quest is
// asked by: a tag and the id that ends in it would else each buy a
// round of the machines beside inside one minute.
#[tokio::test]
async fn a_tag_and_the_id_that_ends_in_it_share_the_minute_a_round_found_none_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = a_machine(dir.path());
    skiff.lends_from = None;
    let mut tern = dialled(&skiff, &carry("tern")).await;
    let mut read = asking(&skiff, ask(LATER_TAG, None));
    answers(
        &mut tern,
        &mut read,
        json!({"Err": none_of("tern", LATER_TAG)}),
    )
    .await;
    let none = "; nor did any machine beside it that a link here proves answer for it: 1 asked";
    assert_eq!(
        read.await.expect("the reader's run"),
        alone(LATER_TAG, none),
        "tern was asked by the tag, and held none"
    );
    // Inside the minute the id asks no machine either.
    for named in [LATER, LATER_TAG] {
        let told = tokio::select! {
            biased;
            asked = heard(&mut tern.0) => panic!("tern was asked: {asked}"),
            told = asking(&skiff, ask(named, None)) => told,
        };
        assert_eq!(
            told.expect("the reader's run"),
            alone(named, NOR_LATELY),
            "tern is not asked again for {named}, and the refusal says when it will be"
        );
    }
}
