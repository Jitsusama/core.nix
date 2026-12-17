//! Who a node tells of a failed carry that left a session closed:
//! the cell its line names as the session's starter, and no cell by
//! the node's record of orchestrations.

use super::*;

// A cell the node's record of orchestrations named for a session's
// quest was told of its failed carry beside the session's starter,
// by a record only a session's own claim wrote. The starter the
// carry's line keeps hears, and that record chooses nobody.
#[tokio::test]
async fn a_failed_carry_tells_its_starter_and_no_cell_the_record_of_orchestrations_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    started_by(&skiff, "KESTRL");
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "HARBOR", ("start", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    let told = said_to(&skiff, "KESTRL");
    assert_eq!(told.len(), 1, "its starter is told once: {told:?}");
    let told = said_to(&skiff, "WCJQSG");
    assert!(
        told.is_empty(),
        "the cell the record of orchestrations names for its quest is told nothing: {told:?}"
    );
}

// And of one a stopped node left untold: the node started again
// tells its starter, once, keeps that it told, and tells neither the
// cell that record names nor the session carried, which may be
// closed.
#[tokio::test]
async fn a_carry_a_stop_left_untold_tells_no_cell_the_record_of_orchestrations_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    started_by(&skiff, "KESTRL");
    failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    skiff.settle_carries();
    let told = said_to(&skiff, "KESTRL");
    assert_eq!(
        told.len(),
        1,
        "its starter is told once, however many looks follow: {told:?}"
    );
    let told = said_to(&skiff, "WCJQSG");
    assert!(
        told.is_empty(),
        "the cell the record of orchestrations names for its quest is told nothing: {told:?}"
    );
    let told = said_to(&skiff, "HARBOR");
    assert!(
        told.is_empty(),
        "the session carried, which may be closed, is told nothing: {told:?}"
    );
    assert_eq!(
        told_kept(&skiff, began),
        1,
        "and the record keeps that it told"
    );
}

// Whoever ordered a carry a stop left untold hears once, as who
// ordered it. And a line of a carry another machine's node carried
// on, should this record keep one, is that node's to tell of: skiff
// says nothing of it.
#[tokio::test]
async fn who_ordered_a_carry_left_untold_hears_once_and_of_none_from_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    failed_and_stopped(&skiff, began, Some("it failed"));
    let far = jiff::Timestamp::now();
    let carry = json!({"at": far.to_string(), "by": "KESTRL", "session": "s-reef",
                       "address": "REEF01", "quest": QUEST, "from": "heron",
                       "to": "tern", "why": "heron is short of memory",
                       "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("heron's carry is kept");
    let failure = json!({"failed": format!("s-reef:{far}"), "step": "push",
                         "said": far.to_string(), "why": "it failed"});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.settle_carries();
    let told = said_to(&skiff, "OSPREY");
    let [told] = told.as_slice() else {
        panic!("who ordered it is told once, of skiff's alone: {told:?}");
    };
    let words = format!(
        "The carry of HARBOR ({QUEST}) to tern that you ordered failed at its push step, and \
         skiff's node carries it no further: it failed.{UNBROUGHT}"
    );
    assert!(told.text.ends_with(&words), "{words}: {}", told.text);
    let told = said_to(&skiff, "KESTRL");
    assert!(
        told.is_empty(),
        "who ordered heron's carry hears nothing of it from skiff: {told:?}"
    );
}
