//! A builder a worker's session borrows through the worker socket, of
//! the machine that made it, over the link that machine dialled.

use std::time::Duration;

use serde_json::{Value, json};

use super::super::super::Given;
use super::super::super::tests::{alone_with, listed_as};
use super::{Client, presence, worker_within};
use crate::node::tests::P4242;
use crate::node::tests::carried::as_end_while;
use crate::store::memory::Memory;

/// The quest the worker's session works on, as its presence says.
const QUEST: &str = "QEST-20261106-KP0L6A";

/// What a lend asked for a quest other than [`QUEST`] is refused
/// with, whole, by the session `7WRKR1` in the hold `5e551011`.
const OF_ANOTHER_QUEST: &str = "7WRKR1 in 5e551011 works on QEST-20261106-KP0L6A, so it borrows \
                                nothing for QEST-20261106-AAAAAA: a builder is lent only for the \
                                quest its session is present on, and no call here lends one for \
                                another: tell your orchestrator, as a finding";

/// A word that names no quest.
const QEST_OF_NONE: &str = "../KP0L6A";

/// A lend's id, as nix-offload names one.
const ID: &str = "0123456789abcdef0123456789abcdef01234567";

/// What the link, as the far end of it would, answers the start it was
/// handed: started there, held as a lend.
fn started_there(handed: &Value) -> Value {
    json!({"ask": handed["ask"], "reply": {"Ok": {"Started": {
        "machine": "osprey", "held": "lend-0123456789ab", "folder": "", "attach": [],
    }}}})
}

// A room's session has only its worker socket, and no node socket to ask
// a start through, so the first borrow from a room asked nothing of the
// machine that made it (4 December). The node relays it as exactly the
// start that machine's gate admits, over the link it dialled.
#[tokio::test]
async fn a_worker_borrows_a_builder_through_the_link_its_maker_dialled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = Given {
        lends_from: Some("osprey".to_owned()),
        state: dir.path().join("state"),
        ..worker_within(dir.path(), Some(P4242))
    };
    let (stop, node) = alone_with(&store, &socket, given);
    // The link osprey dialled carries first: its end is proved by what
    // the kernel says of it as it connects, and this one process
    // stands as the worker's session from then on.
    let (link, procs, state) = (
        socket.clone(),
        dir.path().join("proc"),
        dir.path().join("state"),
    );
    let carrying = tokio::task::spawn_blocking(move || {
        as_end_while(&procs, &state, "osprey", || {
            // A read past this fails, so an ask never handed fails the
            // test rather than holding it.
            let mut carrying = Client::connect(&link).patient(Duration::from_secs(30));
            let carried = carrying.ask(&json!({"Carry": {"machine": "osprey"}}));
            assert_eq!(
                carried,
                json!({"Ok": "Carrying"}),
                "the link carries osprey's asks"
            );
            carrying
        })
    })
    .await
    .expect("the link's end");
    let asked = worker.clone();
    let present = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&asked);
        let said = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}), "the session is present");
        present
    })
    .await
    .expect("the presence");
    let _ = listed_as(socket.clone(), "01b2", |one| one.held.is_some()).await;
    tokio::task::spawn_blocking(move || {
        let mut carrying = carrying;
        refused_with_the_link_up(&worker);

        let mut lending = Client::connect(&worker);
        let borrowing =
            std::thread::spawn(move || lending.ask(&json!({"Lend": {"quest": QUEST, "id": ID}})));
        let handed = carrying.next();
        let start = &handed["asked"]["Start"];
        assert_eq!(
            start["command"],
            json!(["nix-offload", "lend", QUEST, ID]),
            "exactly the lend osprey's gate admits: {handed}"
        );
        assert_eq!(start.get("folder"), None, "with no folder: {handed}");
        assert_eq!(start.get("carries"), None, "and no carry: {handed}");
        carrying.say(&started_there(&handed));
        let lent = borrowing.join().expect("the worker's ask");
        // How to attach is this node's own way to osprey, filled in as for
        // any start it asked, so only what osprey said is asserted.
        let started = &lent["Ok"]["Started"];
        assert_eq!(
            (&started["machine"], &started["held"]),
            (&json!("osprey"), &json!("lend-0123456789ab")),
            "it answers as osprey started it: {lent}"
        );

        let mut lending = Client::connect(&worker);
        let borrowing =
            std::thread::spawn(move || lending.ask(&json!({"Lend": {"quest": QUEST, "id": ID}})));
        let handed = carrying.next();
        carrying.say(&json!({"ask": handed["ask"], "reply": {"Err": "osprey: busy"}}));
        let refused = borrowing.join().expect("the worker's ask");
        assert_eq!(
            refused,
            json!({"Err": "osprey: busy"}),
            "osprey's refusal reaches the worker in its own words"
        );

        // A lend handed to the link that ends before osprey answers may
        // have started there, so it isn't told as one never begun.
        let mut lending = Client::connect(&worker);
        let borrowing =
            std::thread::spawn(move || lending.ask(&json!({"Lend": {"quest": QUEST, "id": ID}})));
        let _handed = carrying.next();
        drop(carrying);
        let lost = borrowing.join().expect("the worker's ask");
        assert!(
            lost["Err"]
                .as_str()
                .is_some_and(|why| why.contains("so it may have started there")),
            "a lend lost once handed says it may have started: {lost}"
        );
    })
    .await
    .expect("the worker's run");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// Asks each lend the node refuses of its worker while the link is up,
/// so a refusal is the node's own and not a link that wasn't there: each
/// says why, and none is handed, since the first start the link is handed
/// after is the lend asked rightly.
fn refused_with_the_link_up(worker: &std::path::Path) {
    // The lead's rule of 11 December 2026 (ce089263): a refusal ends
    // by naming the call that works, or says none does and who to
    // tell. No call lends a builder for a quest its asker isn't
    // present on, so this one is held whole to its end.
    let other = json!({"quest": "QEST-20261106-AAAAAA", "id": ID});
    let said = Client::connect(worker).ask(&json!({"Lend": other}));
    assert_eq!(
        said,
        json!({"Err": OF_ANOTHER_QUEST}),
        "another quest's lend is refused whole, ending on who to tell"
    );
    for (refused, why, says) in [
        (
            json!({"quest": "QEST-20261106-AAAAAA", "id": ID}),
            "another quest",
            "borrows nothing for QEST-20261106-AAAAAA",
        ),
        (
            json!({"quest": QEST_OF_NONE, "id": ID}),
            "no quest's id",
            "no lend is asked",
        ),
        (
            json!({"quest": QUEST, "id": "0123abcd"}),
            "a short id",
            "no lend is asked",
        ),
        (
            json!({"quest": QUEST, "id": ID, "machine": "kestrel"}),
            "a machine named",
            "not an ask of the worker socket",
        ),
    ] {
        let said = Client::connect(worker).ask(&json!({"Lend": refused}));
        assert!(
            said["Err"].as_str().is_some_and(|it| it.contains(says)),
            "{why} is refused, saying {says:?}: {said}"
        );
    }
}

#[tokio::test]
async fn a_node_that_borrows_from_none_lends_its_worker_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), Some(P4242)));
    tokio::task::spawn_blocking(move || {
        let said = Client::connect(&worker).ask(&json!({"Lend": {"quest": QUEST, "id": ID}}));
        assert!(
            said["Err"]
                .as_str()
                .is_some_and(|why| why.contains("--lends-from")),
            "a node naming no machine it borrows from lends nothing: {said}"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
