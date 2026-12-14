//! Whether nobody attends a hold's session, as the session that runs
//! in it is told beside who started the hold: what its node's book
//! of starts keeps of that start, and nothing a session says.

use serde_json::json;

use super::super::reads::worker_machine;
use super::{AT, booked, told};

// The lead's ruling of 11 December 2026: a session started to work
// with nobody watching must put nothing to the person, and what it
// is told as it starts is its starter's to say. So the node that
// started it keeps the word on its book's line, and the session
// reads it where it reads who started its hold, whoever that was.
#[tokio::test]
async fn a_session_is_told_nobody_attends_it_where_its_nodes_book_keeps_its_start_so() {
    for (by, started_by, told_by) in [
        (
            json!({"Agent": "strict"}),
            json!("OSPREY"),
            json!({"cell": "OSPREY"}),
        ),
        (json!("Person"), json!(null), json!("unknown")),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), None);
        let line = json!({"at": AT, "by": by, "started_by": started_by, "unattended": true});
        booked(&machine, line, "skiff", "5e551011");
        assert_eq!(
            told(&machine).await,
            json!({"Ok": {"StartedOwn": {
                "held": "5e551011",
                "by": told_by,
                "unattended": true,
                "at": AT,
            }}}),
            "beside who started it, as the book's line says"
        );
    }
}

// The word is a start's own, by the lead's ruling of 11 December
// 2026: a hold started anew under the same id by a start that says
// nothing is told nothing of it, as the newest start under its id
// is the one it runs in.
#[tokio::test]
async fn a_session_is_told_nothing_of_it_once_a_newer_start_of_its_hold_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let said = json!({"at": AT, "by": {"Agent": "strict"}, "started_by": "OSPREY",
                      "unattended": true});
    booked(&machine, said, "skiff", "5e551011");
    let unsaid = json!({"at": AT + 5, "by": {"Agent": "strict"}, "started_by": "OSPREY"});
    booked(&machine, unsaid, "skiff", "5e551011");
    assert_eq!(
        told(&machine).await,
        json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": {"cell": "OSPREY"},
            "at": AT + 5,
        }}}),
        "the newest start of its hold says nothing of it"
    );
}
