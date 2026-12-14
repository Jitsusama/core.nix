//! The process an ask is judged as: the one that connected, and never
//! one that took its number since. An end of the hold it runs in, an
//! end of a hold it names and a watch each refuse a process the node
//! can't tell from another, as a presence and the socket's reads do.

use std::fs;
use std::sync::Arc;

use serde_json::{Value, json};

use super::super::super::Shared;
use super::super::Holdings;
use super::leases::refuses;
use super::reads::{client_with, started, worker_machine};
use super::{Client, presence, said_starting};
use crate::node::asker::Processes;
use crate::store::memory::Memory;

/// What a refusal says of a process that isn't the one that connected.
const TAKEN: &str = "can't be told from one that took its number since";

/// What `client` is answered `ask`, off the node's thread, and the
/// client to ask more of.
pub(super) async fn asked(mut client: Client, ask: Value) -> (Client, Value) {
    let asking = move || {
        let said = client.ask(&ask);
        (client, said)
    };
    tokio::task::spawn_blocking(asking)
        .await
        .expect("the client's run")
}

/// What the node sends `client` next, off the node's thread, and the
/// client to hear more with.
async fn next(mut client: Client) -> (Client, Value) {
    let hearing = move || {
        let said = client.next();
        (client, said)
    };
    tokio::task::spawn_blocking(hearing)
        .await
        .expect("the client's run")
}

/// A client of `machine` that holds a presence of `session`, read as it
/// connected to have started when this process did.
pub(super) async fn present(
    machine: &Shared<Memory>,
    holdings: &Holdings,
    session: &str,
) -> Client {
    let said = json!({"Presence": {"presence": presence(session, "7WRKR3")}});
    let (client, answer) = asked(client_with(machine, holdings), said).await;
    assert_eq!(answer, json!({"Ok": "Present"}), "it is present");
    client
}

/// What a session of its own that this process presents now, as the
/// process that connected, is answered `ask`: the allowing side of a
/// door, beside the session a test has it refuse.
async fn asked_as_itself(machine: &Shared<Memory>, ask: Value) -> Value {
    let said = json!({"Presence": {"presence": presence("01d4", "7WRKR4")}});
    let (client, answer) = asked(client_with(machine, &Holdings::default()), said).await;
    assert_eq!(answer, json!({"Ok": "Present"}), "it is present");
    asked(client, ask).await.1
}

/// Sends the session at `7WRKR3` a word through `machine`'s node, which
/// tells each watch as it reads it; the word's id.
fn sent(machine: &Shared<Memory>, tail: &str) -> String {
    let now = jiff::Timestamp::now();
    let id = format!("{}-P9R1KI-1-{tail}", now.as_millisecond());
    let body = json!({
        "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
        "to": ["@7WRKR3"], "text": "a word",
    });
    machine.store.send_here(&id, body);
    machine.read_message(&id);
    id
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
    let machine = worker_machine(dir.path(), None);
    let record = dir.path().join("held").join("5e551011.json");
    let before = crate::lines::said().len();
    let client = client_with(&machine, &Holdings::default());
    // The node has read who connected once its task waits on a line:
    // it reads it in that task's first run, with no wait before the
    // line's (`serve`), and this runtime has one thread, so one yield
    // runs it that far. Were either to change, the node would read the
    // start set below, end the hold and fail this test at its door.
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
    let unread = client_with(&machine, &Holdings::default());
    let (_, refused) = asked(unread, json!({"EndOwn": {}})).await;
    assert!(refuses(&refused, TAKEN), "no start read: {refused}");
    assert!(record.exists(), "and the hold stands");
    // A start that was read, and one gone before it could be, are no
    // failed read of the node's own: the log says nothing of either.
    let said = crate::lines::said().split_off(before);
    assert!(
        !said.iter().any(|line| line.contains("began wasn't read")),
        "no worker taken up here had a read fail: {said:?}"
    );
    // Where the node reads no start of any process, as on a Mac, the
    // number is all there is, and the process that has it ends its
    // hold. This listing is the machine's own, which no stand-in
    // answers for, so this process is that hold's own program here.
    let mut listed = machine.clone();
    listed.processes = Arc::new(Processes::Listed("/".into()));
    let keeps = fs::read(&record).expect("the hold's record");
    let mut keeps: Value = serde_json::from_slice(&keeps).expect("a record");
    keeps["pid"] = json!(std::process::id());
    fs::write(&record, keeps.to_string()).expect("the record is written");
    let number = client_with(&listed, &Holdings::default());
    let (_, ending) = asked(number, json!({"EndOwn": {}})).await;
    assert_eq!(ending, json!({"Ok": "Ending"}), "a number alone");
}

// A read of the node's own that fails as a worker is taken up, as
// where the node is out of files, left the same unread start as a
// process that had gone, so each ask held to that process was
// refused as a number taken and nothing said the node's read had
// failed (a council on the unread start, 9 December 2026). A stat
// that is a folder stands in for a read that fails.
#[tokio::test]
async fn a_workers_start_the_nodes_own_read_failed_at_is_said_in_its_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let pid = std::process::id();
    let stat = dir.path().join("proc").join(pid.to_string()).join("stat");
    let _ = fs::remove_file(&stat);
    fs::create_dir(&stat).expect("a stat no read reads");

    let before = crate::lines::said().len();
    let client = client_with(&machine, &Holdings::default());
    let (_, refused) = asked(client, json!({"EndOwn": {}})).await;
    let said = crate::lines::said().split_off(before);
    let error = fs::read(&stat).expect_err("no read reads it");
    let line = format!(
        "when process {pid}, a worker just taken up, began wasn't read, so on this \
         connection what is held to its process is refused, and its presence stands for \
         no hold: {error}; said once an hour for each socket and error"
    );
    let unread: Vec<&String> = said
        .iter()
        .filter(|line| line.contains("began wasn't read"))
        .collect();
    assert_eq!(
        unread,
        [&line],
        "said once as the worker is taken up, naming its process and the error its read \
         ended in: {said:?}"
    );
    assert!(
        refuses(&refused, TAKEN),
        "and its ask is refused: {refused}"
    );
}

// The same on the connection that holds a presence, which a process
// its program started may go on writing to once that program ended.
#[tokio::test]
async fn a_presence_whose_number_another_took_ends_no_hold_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let record = dir.path().join("held").join("5e551011.json");
    let client = present(&machine, &Holdings::default(), "01c3").await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"EndOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
    assert!(record.exists(), "and the hold stands");
    // The process that connected, asking as itself, ends its hold.
    let ending = asked_as_itself(&machine, json!({"EndOwn": {}})).await;
    assert_eq!(ending, json!({"Ok": "Ending"}), "its own hold ends");
}

// And where it names the hold: the kernel shows the number below that
// hold's program, yet the process there is no longer the one that
// connected.
#[tokio::test]
async fn a_presence_whose_number_another_took_ends_no_hold_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let record = dir.path().join("held").join("5e551011.json");
    let client = present(&machine, &Holdings::default(), "01c3").await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"End": {"held": "5e551011"}})).await;
    assert!(
        refuses(&refused, "01c3 can't end 5e551011: ") && refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
    assert!(record.exists(), "and the hold stands");
    // The process that connected, asking as itself, ends the hold.
    let ending = asked_as_itself(&machine, json!({"End": {"held": "5e551011"}})).await;
    assert_eq!(ending, json!({"Ok": "Ending"}), "the hold it names ends");
}

// A watch is a second connection of the process that holds the
// session. One from a process that took that one's number hears
// nothing of the session: it was found by the bare number too.
#[tokio::test]
async fn a_process_that_took_a_presences_number_watches_nothing_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let held = present(&machine, &holdings, "01c3").await;
    let watch = json!({"Watch": {"session": "01c3"}});
    let (own, watching) = asked(client_with(&machine, &holdings), watch.clone()).await;
    assert_eq!(
        watching,
        json!({"Ok": "Watching"}),
        "its own process watches"
    );
    started(dir.path(), 501);
    let (_, refused) = asked(client_with(&machine, &holdings), watch.clone()).await;
    assert!(
        refuses(&refused, "01c3 isn't present through this process"),
        "another process by then: {refused}"
    );
    // One whose start can't be read is none the session's was read as.
    let stat = dir
        .path()
        .join("proc")
        .join(std::process::id().to_string())
        .join("stat");
    fs::remove_file(stat).expect("its start is unsaid");
    let (_, refused) = asked(client_with(&machine, &holdings), watch).await;
    assert!(
        refuses(&refused, "01c3 isn't present through this process"),
        "no start read: {refused}"
    );

    // A watch is judged again at each word the session is sent. The
    // one its own process opened hears a word while the presence is
    // that process's.
    let (own, first) = next(own).await;
    assert!(
        first["MessagesChanged"]["messages"].is_array(),
        "its first state: {first}"
    );
    let word = sent(&machine, "a");
    let (mut own, heard) = next(own).await;
    assert_eq!(
        heard["Message"]["message"]["id"],
        json!(word),
        "its own process hears the session's word: {heard}"
    );
    // Its process ends, and one that took the number presents the
    // session, which the node lets it be once it has taken the first
    // one's hang-up. The watch left open hears nothing of it.
    drop(held);
    started(dir.path(), 501);
    let said = json!({"Presence": {"presence": presence("01c3", "7WRKR3")}});
    let mut taker = None;
    for _ in 0..1_000 {
        let (client, answer) = asked(client_with(&machine, &holdings), said.clone()).await;
        if answer == json!({"Ok": "Present"}) {
            taker = Some(client);
            break;
        }
    }
    let _taker = taker.expect("the node took the hang-up, and the taker is present");
    sent(&machine, "b");
    let ended = tokio::task::spawn_blocking(move || own.hung_up());
    assert!(
        ended.await.expect("the watcher's run"),
        "the watch ends, sent nothing of another process's presence"
    );
}

// And a lane it sprouts: the hold whose tree and fence the lane takes
// is the one the process that connected runs in, so a process that
// took its number since is given neither.
#[tokio::test]
async fn a_process_that_took_an_askers_number_sprouts_below_no_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let client = client_with(&machine, &Holdings::default());
    // As above: the node has read who connected by the first yield.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"Sprout": {"words": ["a lane"]}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
}

// And a builder it borrows, which is lent to the quest of the session
// in that hold.
#[tokio::test]
async fn a_process_that_took_an_askers_number_borrows_as_no_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = worker_machine(dir.path(), None);
    machine.lends_from = Some("osprey".into());
    let client = client_with(&machine, &Holdings::default());
    // As above: the node has read who connected by the first yield.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let lend = json!({"quest": "QEST-20261106-KP0L6A", "id": "01234567".repeat(5)});
    let (_, refused) = asked(client, json!({"Lend": lend})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
}

// Our council on the change that knows a lane's own record by its
// hold's wake alone (000075, F9): the read of this machine's cells
// found its reader's hold by the bare number too, where every other
// read of the socket holds its asker to the process that connected.
// A lane could connect, hand the connection on, let its process end
// and wait for one below another hold to take its number, and be
// handed that hold's own record whole, which the cut withholds from
// every other lane.
#[tokio::test]
async fn a_process_that_took_an_askers_number_reads_no_cells_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    // The process that connected, still itself, is read its cells.
    let (_, read) = asked(
        client_with(&machine, &Holdings::default()),
        json!({"Cells": {}}),
    )
    .await;
    assert!(
        read["Ok"]["Cells"]["sessions"].is_array(),
        "the process that connected reads its machine's cells: {read}"
    );
    let client = client_with(&machine, &Holdings::default());
    // As above: the node has read who connected by the first yield.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"Cells": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then reads no cells: {refused}"
    );
    // One whose start can't be read is told from no other.
    let stat = dir
        .path()
        .join("proc")
        .join(std::process::id().to_string())
        .join("stat");
    fs::remove_file(stat).expect("its start is unsaid");
    let unread = client_with(&machine, &Holdings::default());
    let (_, refused) = asked(unread, json!({"Cells": {}})).await;
    assert!(refuses(&refused, TAKEN), "no start read: {refused}");
    // The node's log says of each that it was refused and which way,
    // in its own fixed words: a number taken again reads as the
    // first, a node that couldn't read its askers' starts as the
    // second. One memory paces these lines for every test here, so
    // they are counted only because no other test's read of the
    // cells is refused so.
    assert_eq!(
        said_starting("a read of this machine's cells was refused"),
        [
            "a read of this machine's cells was refused: the process that asked can't be told \
             from one that took its number since; it began at another time than the process \
             the node found as it took the connection up, or its start isn't read now",
            "a read of this machine's cells was refused: the process that asked can't be told \
             from one that took its number since; the node read no start of it as it took the \
             connection up",
        ],
        "each said once, which way it was among its words, and no hold or number"
    );
}
