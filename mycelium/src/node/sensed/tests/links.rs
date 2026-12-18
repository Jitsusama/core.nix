//! Whose link makes a machine an agents' machine a node answers: one the
//! node keeps in its own process, for as long as it keeps one and whoever
//! carries the node's asks of the machine meanwhile, and no link
//! another process carries to the node.

use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt as _, BufReader, DuplexStream, Lines};
use tokio::task::JoinHandle;

use super::machines::{asked_by_its_link, asks_as, opening, told_to};
use super::*;
use crate::link::carried::{Carries, to_link};
use crate::node::Processes;
use crate::node::tests::{holding_skiff, linked_to_one_answering, reaching_basin};

/// How long a test waits on what should come at once.
const PATIENCE: Duration = Duration::from_secs(30);

/// Why a node refuses a machine no link of its own reaches.
const NO_LINK: &str = "keeps no link in its own process to the machine";

/// A link another process carries to `shared`'s node, reaching
/// `machine`, as the end of a link with it that says `Carry` to the
/// node's socket makes one, once the node's asks of `machine` go
/// through it: the
/// client's end, which hangs up as it is dropped, and the carrying,
/// which ends then.
async fn carried_to(
    shared: &Shared<Memory>,
    machine: &'static str,
) -> (Lines<BufReader<DuplexStream>>, JoinHandle<()>) {
    let (node_end, client_end) = tokio::io::duplex(4096);
    let (reading, writing) = tokio::io::split(node_end);
    let asks = shared.asks.clone();
    let carrying = tokio::spawn(async move {
        let taking = |_| Err("this node takes nothing handed".to_owned());
        let lines = BufReader::new(reading).lines();
        to_link(&asks, (machine, Carries::of([])), lines, writing, taking).await;
    });
    let mut client = BufReader::new(client_end).lines();
    let said = tokio::time::timeout(PATIENCE, client.next_line()).await;
    let said = said.expect("the node answers the carry in time");
    let said = said.expect("its answer is read").expect("a line");
    assert!(said.contains("Carrying"), "the node carries it: {said}");
    (client, carrying)
}

/// Skiff's node in `folder`, asked by its own process and opening
/// [`TERN`] to every cell, and the store it keeps machines in.
fn opening_tern(folder: &Path) -> (Shared<Memory>, Memory) {
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(folder, store.clone(), None, processes);
    skiff.client = i32::try_from(std::process::id()).ok();
    let table = json!({"open": [TERN]});
    skiff.sensing.tray.opened(&opening(folder, &table));
    (skiff, store)
}

/// Skiff's node in `folder` ([`opening_tern`]), with a link it keeps
/// in its own process to wren, run as the node runs one it dialled,
/// and wren told as an agents' machine: the node, and wren's end running,
/// which stopped ends the link.
async fn keeping_wren(folder: &Path) -> (Shared<Memory>, JoinHandle<()>) {
    let (skiff, store) = opening_tern(folder);
    let wren = reaching_basin("wren", false, true);
    let far = linked_to_one_answering((&skiff, &store), folder, wren, Vec::new()).await;
    told_to(&skiff, "wren", &[TERN], 0);
    (skiff, far)
}

/// Waits for the client of a carried link to have hung up and its
/// carrying to have ended, after which nothing carries the node's
/// asks of the machine it reached.
async fn hung_up(client: Lines<BufReader<DuplexStream>>, carrying: JoinHandle<()>) {
    drop(client);
    let ended = tokio::time::timeout(PATIENCE, carrying).await;
    ended
        .expect("the carrying ends in time")
        .expect("as its client hangs up");
}

/// Why `shared` came to refuse wren, asked again and again until it
/// did, or nothing where it answered wren all of [`PATIENCE`].
async fn wren_refused(shared: &Shared<Memory>) -> Option<String> {
    let refused = tokio::time::timeout(PATIENCE, async {
        loop {
            if let Err(why) = asks_as(shared, "wren", "changes", &[TERN], 0) {
                break why;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    refused.await.ok()
}

#[tokio::test]
async fn a_machine_only_a_link_another_process_carries_reaches_is_told_and_kept_nothing() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let _carried = carried_to(&shared, "gannet").await;
    assert!(
        shared.asks.there("gannet").is_some(),
        "the node's asks of gannet go through the link carried to it"
    );

    let told = asks_as(&shared, "gannet", "changes", &[TERN], 0);

    let why = told.expect_err(
        "a link another process carries proves at most the end of a link, and never a \
         room, so only a link the node keeps itself makes that machine a room it answers",
    );
    assert!(
        why.contains(NO_LINK) && !why.contains("gannet"),
        "it is refused as a machine no link of the node's own reaches, with no name back: {why}"
    );
    assert_eq!(
        found(&shared.sensing.tray, &[line(12, json!({"draft": "no"}))], 2).unwanted,
        1,
        "and nothing it named is kept"
    );
}

#[tokio::test]
async fn a_machine_whose_kept_link_ended_is_refused_though_a_carried_link_reaches_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let (skiff, far) = keeping_wren(dir.path()).await;
    let _carried = carried_to(&skiff, "wren").await;
    let told = asks_as(&skiff, "wren", "changes", &[TERN], 0);
    assert!(
        matches!(told, Ok(Response::MachineSensed { .. })),
        "wren is answered while the node's own link stands, whoever carries the node's \
         asks of it meanwhile: {told:?}"
    );

    // Wren's end stops, so the link the node keeps to it ends.
    far.abort();
    let refused = wren_refused(&skiff).await;

    let why = refused.expect(
        "a room is answered only while a link the node keeps reaches it, so once that \
         link ended wren is refused, though a carried link still reaches it",
    );
    assert!(
        why.contains(NO_LINK),
        "as a machine no link of its own reaches: {why}"
    );
    assert!(
        skiff.asks.there("wren").is_some(),
        "while the node's asks of wren still go through the carried link"
    );
    assert_eq!(
        found(&skiff.sensing.tray, &[line(12, json!({"draft": "no"}))], 2).moved,
        1,
        "and what wren asked of stays kept its five minutes though its link ended"
    );
}

#[tokio::test]
async fn a_machine_stays_answered_though_a_client_took_its_links_asks_and_hung_up() {
    let dir = tempfile::tempdir().expect("a folder");
    let (skiff, _far) = keeping_wren(dir.path()).await;

    let (client, carrying) = carried_to(&skiff, "wren").await;
    hung_up(client, carrying).await;
    assert!(
        skiff.asks.there("wren").is_none(),
        "the client took the node's asks of wren with it, the state a room was refused \
         in; this is known and the link's to mend, so this line goes once a kept link \
         takes its asks back"
    );

    let told = asks_as(&skiff, "wren", "changes", &[TERN], 0);
    assert!(
        matches!(told, Ok(Response::MachineSensed { .. })),
        "the node's own link to wren stands, so wren is answered though a client of the \
         node's socket took the node's asks of wren and hung up: {told:?}"
    );
}

#[tokio::test]
async fn a_machine_of_two_links_is_answered_as_the_newer_goes_and_refused_once_both_went() {
    let dir = tempfile::tempdir().expect("a folder");
    let (skiff, far) = keeping_wren(dir.path()).await;
    // A second link the node keeps to wren, as one opened anew beside
    // one yet to end: it goes as another takes the node's asks.
    let newer = skiff.asks.taking_a_run("wren");

    let (client, carrying) = carried_to(&skiff, "wren").await;
    let gone = tokio::time::timeout(PATIENCE, newer).await;
    assert!(
        gone.expect("the newer link goes in time").is_err(),
        "the newer link went, having taken no run"
    );
    hung_up(client, carrying).await;

    let told = asks_as(&skiff, "wren", "changes", &[TERN], 0);
    assert!(
        matches!(told, Ok(Response::MachineSensed { .. })),
        "each link the node keeps to wren is counted, so wren is answered while the \
         older stands, though the newer went and nothing carries the node's asks of \
         wren: {told:?}"
    );

    // Wren's end stops, so the older link ends too and none is left.
    far.abort();
    let why = wren_refused(&skiff).await.expect(
        "the count comes down as each link ends, so once the older ended too wren is \
         refused, though two links of the node's reached it at once",
    );
    assert!(
        why.contains(NO_LINK),
        "as a machine no link of its own reaches: {why}"
    );
}

#[tokio::test]
async fn a_machine_of_two_links_is_answered_as_the_older_goes_and_refused_once_both_went() {
    let dir = tempfile::tempdir().expect("a folder");
    let (skiff, store) = opening_tern(dir.path());
    // A link the node keeps to wren, then one opened anew beside it,
    // run as the node runs one: the older goes as the newer takes the
    // node's asks, so awaiting the older is the wait for the newer to
    // have reached wren and been counted, which the helper's own wait
    // on a link reaching wren, met by the older, is not. Nothing is
    // to take the node's asks of wren before it.
    let older = skiff.asks.taking_a_run("wren");
    let wren = reaching_basin("wren", false, true);
    let far = linked_to_one_answering((&skiff, &store), dir.path(), wren, Vec::new()).await;
    let gone = tokio::time::timeout(PATIENCE, older).await;
    assert!(
        gone.expect("the older link goes in time").is_err(),
        "the older link went, having taken no run"
    );
    let (client, carrying) = carried_to(&skiff, "wren").await;
    hung_up(client, carrying).await;

    let told = asks_as(&skiff, "wren", "changes", &[TERN], 0);
    assert!(
        matches!(told, Ok(Response::MachineSensed { .. })),
        "a link's count is its own and not the first's to hold, so wren is answered \
         while the newer stands, though the older went and nothing carries the node's \
         asks of wren: {told:?}"
    );

    // Wren's end stops, so the newer link ends too and none is left.
    far.abort();
    let why = wren_refused(&skiff).await.expect(
        "once the newer ended too wren is refused, though two links of the node's \
         reached it at once",
    );
    assert!(
        why.contains(NO_LINK),
        "as a machine no link of its own reaches: {why}"
    );
}
