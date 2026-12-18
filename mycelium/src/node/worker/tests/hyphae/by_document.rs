//! A quest asked for by the id of a document its record names,
//! through the worker socket: read from the node's own index where
//! one quest it holds names the document, answered as a quest held
//! nowhere where two do, and asked of the machines a link reaches
//! where the index names it nowhere, the document's id crossing as
//! the ask's word. What a machine answers is taken only where its
//! record names the document, and the read is remembered under the
//! id that record says.

use serde_json::json;

use super::super::far::{LATER, asking, read_of, record_of};
use super::by_tag::{ask, reads_as_by_id};
use super::held_none::{answers, has_none, linked, record};
use super::{KESTRL, OSPREY, PLAN, answered, worker_sharing, write};

/// The id of the plan kestrel's record names.
const HOVERS: &str = "PLAN-20261116-HOVERS";

/// The id of the plan the record another machine answers names.
const FISHES: &str = "PLAN-20261101-FISHES";

// A builder handed a plan's id and no more was told the index held
// no such hypha, on the machine that held the plan: a document's id
// says neither its quest nor the day that quest began, and an ask
// was keyed by a quest's id or its tag alone.
#[tokio::test]
async fn a_quest_its_index_holds_is_read_by_the_id_of_a_document_it_names() {
    reads_as_by_id(HOVERS, "its plan's id").await;
}

#[tokio::test]
async fn a_documents_id_two_quests_it_holds_name_reads_neither() {
    let alone = tempfile::tempdir().expect("a temporary folder");
    let one = worker_sharing(alone.path(), Some("\"fence\""));
    let by_plan = answered(&one, ask(HOVERS, None)).await;
    assert_eq!(
        by_plan["Ok"]["Hypha"]["record"]["id"],
        json!(KESTRL),
        "the one quest that names the plan is read by it: {by_plan}"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_sharing(dir.path(), Some("\"fence\""));
    let store = dir.path().join("quests");
    write(&store, &format!("{OSPREY}/{PLAN}"), "a plan under one id\n");
    assert_eq!(
        answered(&machine, ask(HOVERS, None)).await,
        json!({"Err": "this node's index holds no such hypha"}),
        "nothing says which was meant, so neither is answered"
    );
    let by_id = answered(&machine, ask(OSPREY, None)).await;
    assert_eq!(
        by_id["Ok"]["Hypha"]["record"]["id"],
        json!(OSPREY),
        "each is read by its whole id still: {by_id}"
    );
}

// A session on a machine that knew only the id of a plan another
// machine keeps read nothing of it: no machine was asked for a word
// that is no quest's id and no tag.
#[tokio::test]
async fn a_documents_id_its_index_names_nowhere_is_asked_beside_and_read_by_its_quests_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, [mut osprey, mut tern, mut wren]) = linked(dir.path()).await;
    let mut read = asking(&skiff, ask(FISHES, None));
    has_none(&mut osprey, &mut read, ("osprey", FISHES)).await;
    // A machine that answers a quest whose record names no such
    // document has answered another than was asked, and is not read.
    let mut other = record_of(OSPREY);
    other["documents"] = json!([]);
    let other = json!({"Ok": {"Hypha": {"record": other}}});
    let asked = answers(&mut tern, &mut read, other).await;
    assert_eq!(asked, json!(0), "tern is asked, by the document's id");
    answers(&mut wren, &mut read, record(LATER)).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("wren", &record(LATER)),
        "the session reads the record wren answered, which names the document"
    );
    let index = answered(&skiff, json!({"Hyphae": {}})).await;
    assert_eq!(
        index["Ok"]["Hyphae"]["elsewhere"],
        json!([{"from": "wren", "record": record_of(LATER)}]),
        "and the quest is listed as read from wren under its own id"
    );
}
