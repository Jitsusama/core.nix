//! Whether nobody attends a hold's session, as the session that runs
//! in it is told beside who started the hold: what its node's book
//! of starts keeps of that start, and nothing a session says.

use serde_json::json;

use super::super::reads::worker_machine;
use super::super::{Client, alone_with, own_uid, presence, worker_beside};
use super::{AT, booked, told};
use crate::store::Store;
use crate::store::memory::Memory;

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

// A rehearsal is known as one by its node's word alone: the session
// reads it where it reads who started its hold, off the book's line
// of that start, beside the word that nobody attends it or without
// it, and whatever marks the hold.
#[tokio::test]
async fn a_session_is_told_it_is_a_rehearsal_where_its_nodes_book_keeps_its_start_so() {
    let word = "rehearsal";
    for (unattended, marked) in [(false, false), (true, false), (false, true)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), None);
        let mut line = json!({"at": AT, "by": "Person", "started_by": null});
        let mut says = json!({"held": "5e551011", "by": "unknown", "at": AT});
        for kept in [&mut line, &mut says] {
            kept[word] = json!(true);
            if unattended {
                kept["unattended"] = json!(true);
            }
        }
        booked(&machine, line, "skiff", "5e551011");
        if marked {
            machine.named_own("5e551011");
        }
        assert_eq!(
            told(&machine).await,
            json!({"Ok": {"StartedOwn": says}}),
            "of a rehearsal nobody attends where {unattended}, its hold marked where {marked}"
        );
    }
}

// A session writes its own presence, and a link writes there the
// word its machine's node says of a rehearsal. So that key is struck
// from what a worker presents of itself, with the rest of what only
// a node or a link says: no session makes itself a rehearsal where
// its presence is read on another machine.
#[tokio::test]
async fn a_session_that_presents_a_links_word_of_a_rehearsal_is_kept_without_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let present = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let mut claims = presence("01b2", "7WRKR1");
        claims["rehearsalAs"] = json!(true);
        let said = present.ask(&json!({"Presence": {"presence": claims}}));
        assert_eq!(said, json!({"Ok": "Present"}), "01b2 is present");
        present
    })
    .await
    .expect("the worker's run");
    let kept = store
        .presences()
        .into_iter()
        .find(|one| one.session == "01b2");
    let kept = kept.expect("its presence is kept");
    assert_eq!(
        kept.body.get("rehearsalAs"),
        None,
        "what its node keeps of it: {:?}",
        kept.body
    );
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
