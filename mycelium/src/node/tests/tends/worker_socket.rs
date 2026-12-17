//! A tender's word that it tends a session a pi host here holds, said
//! at the worker socket: taken as the node's own socket takes it,
//! into the one table, from the hold the kernel names for the asker,
//! and refused in the same words.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::{hosted, said_tending};
use crate::node::tests::{P4242, P4343, alone_with, listed_as};
use crate::node::worker::tests::{Client, presence, worker_within};
use crate::store::memory::Memory;

/// How long a tender waits on the node's answer before its case
/// fails rather than hangs.
const PATIENCE: Duration = Duration::from_secs(10);

/// A connection to the worker socket at `worker` whose first line
/// said it tends `session`, in the bytes a tender writes, with what
/// the node answered.
async fn said_at(worker: &Path, session: &str) -> (Client, Value) {
    let (worker, said) = (worker.to_owned(), json!({"Tends": {"session": session}}));
    let asked = tokio::task::spawn_blocking(move || {
        let mut tender = Client::connect(&worker).patient(PATIENCE);
        let answered = tender.ask(&said);
        (tender, answered)
    });
    asked.await.expect("the tender asks")
}

/// Says, in `dir`'s stand-in for `/proc`, that this process runs
/// below `program` from now on: 4242 is the program of 5e551011 and
/// 4343 of b0b0d1ce.
fn runs_below(dir: &Path, program: u32) {
    let status = format!("Name:\tpi\nPPid:\t{program}\n");
    let its = dir.join("proc").join(std::process::id().to_string());
    fs::write(its.join("status"), status).expect("its status is written");
}

// A worker machine's sessions can't reach their node's own socket,
// so a tender there says its word at the worker socket. The hold the
// kernel names for it holds the session from then until it hangs up.
#[tokio::test]
async fn a_tenders_word_at_the_worker_socket_holds_its_session_until_it_hangs_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("s-one", hosted("s-one"), true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), Some(P4242)));
    let unheld = listed_as(socket.clone(), "s-one", |_| true).await;
    assert_eq!(
        unheld.held, None,
        "nothing holds it before a tender says so"
    );

    let (tender, answered) = said_at(&worker, "s-one").await;
    assert_eq!(answered, json!({"Ok": "Tends"}), "the word is taken");
    let held = listed_as(socket.clone(), "s-one", |one| one.held.is_some()).await;
    assert_eq!(
        held.held.as_deref(),
        Some("5e551011"),
        "the hold the kernel names for its tender holds it"
    );
    drop(tender);
    let let_go = listed_as(socket, "s-one", |one| one.held.is_none()).await;
    assert_eq!(let_go.held, None, "and no longer once its tender hung up");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// One table holds the words of both sockets. A session tended
// through the worker socket is refused a tender at the node's own,
// by the first's hold, until the first hangs up.
#[tokio::test]
async fn a_session_tended_at_the_worker_socket_is_refused_a_tender_at_the_nodes_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("s-one", hosted("s-one"), true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), Some(P4242)));
    let (first, answered) = said_at(&worker, "s-one").await;
    assert_eq!(answered, json!({"Ok": "Tends"}), "the first is taken");

    runs_below(dir.path(), P4343);
    let (_, second) = said_tending(&socket, "s-one").await;
    assert_eq!(
        second,
        Err(
            "skiff keeps s-one tended from 5e551011, whose tender still stands. End that \
             hold first: `mycelium holds 5e551011 end`."
                .to_owned()
        ),
        "a second hold's word at the other socket"
    );
    drop(first);
    let let_go = listed_as(socket.clone(), "s-one", |one| one.held.is_none()).await;
    assert_eq!(let_go.held, None, "the tie goes with its connection");
    let (later, answered) = said_tending(&socket, "s-one").await;
    assert_eq!(answered.as_deref(), Ok("Tends"), "and the session is free");
    let held = listed_as(socket, "s-one", |one| one.held.is_some()).await;
    assert_eq!(held.held.as_deref(), Some("b0b0d1ce"), "{held:?}");
    drop(later);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// And the other way: a presence the worker socket keeps is tended by
// a word the node's own socket took, from the hold that word's
// sayer runs in, and a tender at the worker socket is then refused.
#[tokio::test]
async fn a_session_tended_at_the_nodes_own_socket_is_refused_a_tender_at_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), Some(P4242)));
    let presents = worker.clone();
    let present = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&presents).patient(PATIENCE);
        let mut kept = presence("01c3", "HOSTD2");
        kept["hosted"] = json!({"host": "work-background", "conversation": "c-01a2"});
        let said = present.ask(&json!({"Presence": {"presence": kept}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        present
    })
    .await
    .expect("its host presents it");

    runs_below(dir.path(), P4343);
    let (first, answered) = said_tending(&socket, "01c3").await;
    assert_eq!(answered.as_deref(), Ok("Tends"), "the first is taken");
    let held = listed_as(socket, "01c3", |one| one.held.is_some()).await;
    assert_eq!(
        held.held.as_deref(),
        Some("b0b0d1ce"),
        "the hold of the word's sayer, whichever socket kept the presence"
    );
    runs_below(dir.path(), P4242);
    let (_, second) = said_at(&worker, "01c3").await;
    assert_eq!(
        second,
        json!({"Err": "skiff keeps 01c3 tended from b0b0d1ce, whose tender still stands. \
                       End that hold first: `mycelium holds b0b0d1ce end`."}),
        "a second hold's word at the other socket"
    );
    drop((first, present));
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A session's own command runs in the hold that runs that session,
// so it is refused as a hold that runs a session is, in a fence as
// in none, and a word said after a presence is refused on the
// connection that holds it.
#[tokio::test]
async fn a_sessions_own_command_is_refused_at_the_worker_socket_as_its_hold_runs_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("s-one", hosted("s-one"), true);
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(P4242));
    let fenced = given.held.join("5e551011.fenced");
    fs::write(&fenced, "fence").expect("its fence is said");
    fs::set_permissions(&fenced, fs::Permissions::from_mode(0o600))
        .expect("its fence is the node's alone to write");
    let (stop, node) = alone_with(&store, &socket, given);
    let presents = worker.clone();
    let present = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&presents).patient(PATIENCE);
        let said = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        let after = present.ask(&json!({"Tends": {"session": "s-one"}}));
        assert_eq!(
            after,
            json!({"Err": "a tender's word is said on a connection of its own"}),
            "said after a presence"
        );
        present
    })
    .await
    .expect("the session presents");
    listed_as(socket.clone(), "01b2", |one| one.held.is_some()).await;

    let (_, owning) = said_at(&worker, "s-one").await;
    assert_eq!(
        owning,
        json!({"Err": "skiff names 5e551011 for no session but 01b2, which runs in it: a hold \
                       that runs a session tends no other. Say it from a hold that runs none."}),
        "a command of the session that hold runs"
    );
    let unheld = listed_as(socket, "s-one", |_| true).await;
    assert_eq!(unheld.held, None, "and a word refused holds nothing");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The hold is the kernel's word alone: a process the node names no
// hold for is refused whole, the machine first and what to do last.
#[tokio::test]
async fn a_tender_in_no_hold_is_refused_at_the_worker_socket_naming_the_machine_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("s-one", hosted("s-one"), true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), None));

    let (_, unnamed) = said_at(&worker, "s one").await;
    assert_eq!(
        unnamed,
        json!({"Err": "skiff tends no session named so: a session is named in 1 to 256 bytes \
                       of letters, digits, `.`, `_` and `-`. Say the id its presence names it \
                       by."}),
        "a name that is no plain word"
    );
    let (_, unheld) = said_at(&worker, "s-one").await;
    let why = unheld["Err"].as_str().expect("a refusal");
    assert!(
        why.starts_with("skiff names no hold for s-one: ")
            && why.ends_with(". Say it from a process a hold here runs."),
        "{why}"
    );
    let listed = listed_as(socket, "s-one", |_| true).await;
    assert_eq!(listed.held, None, "and a word refused holds nothing");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
