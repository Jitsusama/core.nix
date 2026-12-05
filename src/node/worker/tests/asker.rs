//! The process an ask is judged as: the one that connected, and never
//! one that took its number since. An end of the hold it runs in, an
//! end of a hold it names and a watch each refuse a process the node
//! can't tell from another, as a presence and the socket's reads do.

use std::fs;

use serde_json::{Value, json};

use super::super::super::Shared;
use super::super::Holdings;
use super::leases::refuses;
use super::reads::{client_with, room, started};
use super::{Client, presence};
use crate::store::memory::Memory;

/// What a refusal says of a process that isn't the one that connected.
const TAKEN: &str = "can't be told from one that took its number since";

/// What `client` is answered `ask`, off the node's thread, and the
/// client to ask more of.
async fn asked(mut client: Client, ask: Value) -> (Client, Value) {
    let asking = move || {
        let said = client.ask(&ask);
        (client, said)
    };
    tokio::task::spawn_blocking(asking)
        .await
        .expect("the client's run")
}

/// A client of `room` that holds a presence of `session`, read as it
/// connected to have started when this process did.
async fn present(room: &Shared<Memory>, holdings: &Holdings, session: &str) -> Client {
    let said = json!({"Presence": {"presence": presence(session, "7WRKR3")}});
    let (client, answer) = asked(client_with(room, holdings), said).await;
    assert_eq!(answer, json!({"Ok": "Present"}), "it is present");
    client
}

// A process's number is taken again once it ends. A session in one
// hold could connect, let that process end and wait for one of another
// hold to take its number, and its ask to end the hold it runs in
// would end the other's (our round on #1031, F27): the hold was found
// by the bare number, which only a presence and the reads judged by
// when its process started.
#[tokio::test]
async fn a_process_that_took_an_askers_number_ends_no_hold_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let record = dir.path().join("held").join("5e551011.json");
    let client = client_with(&room, &Holdings::default());
    // The node has read who connected once its task waits on a line.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"EndOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
    // One whose start can't be read is told from no other.
    let stat = dir
        .path()
        .join("proc")
        .join(std::process::id().to_string())
        .join("stat");
    fs::remove_file(stat).expect("its start is unsaid");
    let unread = client_with(&room, &Holdings::default());
    let (_, refused) = asked(unread, json!({"EndOwn": {}})).await;
    assert!(refuses(&refused, TAKEN), "no start read: {refused}");
    assert!(record.exists(), "and the hold stands");
}

// The same on the connection that holds a presence, which a process
// its program started may go on writing to once that program ended.
#[tokio::test]
async fn a_presence_whose_number_another_took_ends_no_hold_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let record = dir.path().join("held").join("5e551011.json");
    let client = present(&room, &Holdings::default(), "01c3").await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"EndOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
    assert!(record.exists(), "and the hold stands");
}

// And where it names the hold: the kernel shows the number below that
// hold's program, yet the process there is no longer the one that
// connected.
#[tokio::test]
async fn a_presence_whose_number_another_took_ends_no_hold_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let record = dir.path().join("held").join("5e551011.json");
    let client = present(&room, &Holdings::default(), "01c3").await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"End": {"held": "5e551011"}})).await;
    assert!(
        refuses(&refused, "01c3 can't end 5e551011: ") && refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
    assert!(record.exists(), "and the hold stands");
}

// A watch is a second connection of the process that holds the
// session. One from a process that took that one's number hears
// nothing of the session: it was found by the bare number too.
#[tokio::test]
async fn a_process_that_took_a_presences_number_watches_nothing_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let holdings = Holdings::default();
    let held = present(&room, &holdings, "01c3").await;
    let watch = json!({"Watch": {"session": "01c3"}});
    let (own, watching) = asked(client_with(&room, &holdings), watch.clone()).await;
    assert_eq!(
        watching,
        json!({"Ok": "Watching"}),
        "its own process watches"
    );
    drop(own);
    started(dir.path(), 501);
    let (_, refused) = asked(client_with(&room, &holdings), watch).await;
    assert!(
        refuses(&refused, "01c3 isn't present through this process"),
        "another process by then: {refused}"
    );
    drop(held);
}
