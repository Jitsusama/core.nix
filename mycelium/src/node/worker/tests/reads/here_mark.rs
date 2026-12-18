//! Whether the person is at the machine that made a worker, read through
//! the worker socket by a session on it: answered as the node's own socket
//! answers it, to a hold that reads the realm and no other.

use super::*;

#[tokio::test]
async fn a_fenced_hold_on_a_machine_reads_whether_the_person_is_at_its_maker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let mut reader = client_of(&machine);
    let read = tokio::task::spawn_blocking(move || {
        // Asked again on the one connection, as any read is.
        (
            reader.ask(&json!("HereMark")),
            reader.ask(&json!("HereMark")),
        )
    })
    .await
    .expect("the reader's run");
    let none = json!({"Ok": {"HereMark": null}});
    assert_eq!(read.0, none, "this room reads no maker, so none");
    assert_eq!(read.1, none, "and again");
}

#[tokio::test]
async fn a_strict_hold_is_told_nothing_of_where_the_person_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let strict = worker_machine(dir.path(), Some("\"strict\""));
    let why = refused(&strict, json!("HereMark")).await;
    assert!(
        why.contains("runs in the strict fence"),
        "refused as any read of the realm is: {why}"
    );
}
