//! The process an ask is judged as: the one that connected, and never
//! one that took its number since. An end of the hold it runs in, an
//! end of a hold it names and a watch each refuse a process the node
//! can't tell from another, as a presence and the socket's reads do.
//! A line it says from a hold is said as the session a living
//! connection presents in that hold, and judged as that session's own
//! message is. And the hold a process runs in is found by one
//! reading of its forebears, however many holds are kept.

mod proved;

use std::fs;
use std::sync::Arc;

use serde_json::{Value, json};

use super::super::super::Shared;
use super::super::Holdings;
use super::leases::refuses;
use super::reads::{client_with, started, worker_below, worker_machine};
use super::{Client, presence, said_starting};
use crate::node::asker::Processes;
use crate::store::Store as _;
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

/// A line from `from` to a peer by address, stamped now, saying
/// `intent`, as the command writes one: its id names a process and
/// ends on a tail the node reads nothing of, here the intent, so
/// that two lines of one millisecond bear an id each.
fn line(from: &str, intent: &str) -> (String, Value) {
    let now = jiff::Timestamp::now();
    let id = format!("{}-{from}-4242-{intent}", now.as_millisecond());
    let said = json!({
        "v": 1,
        "id": id,
        "at": format!("{now:.3}"),
        "from": from,
        "to": ["@P9R1KI"],
        "text": "merged",
        "intent": intent,
        "pid": 4242,
    });
    (id, json!({"SendOwn": {"message": said}}))
}

// A command a session runs is another process than the one that
// holds its presence, so it had no connection to say a message on,
// and whatever told a cell its answer had to run where the node is
// the asker's own. The hold is the kernel's word, as for an end or
// a park of it, so a process below a hold's program says as the
// session present in that hold, and as no more than that session
// may say.
#[tokio::test]
async fn a_process_in_a_hold_says_a_line_as_its_holds_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let session = present(&machine, &holdings, "01c3").await;

    // A question that answers one, as a road's line closes its
    // asker's: what it answers is carried as the session's own is.
    let answered = "1795000000000-P9R1KI-7-0c0ffee0";
    let (id, mut saying) = line("7WRKR3", "question");
    saying["SendOwn"]["message"]["re"] = json!(answered);
    let (_, sent) = asked(client_with(&machine, &holdings), saying.clone()).await;
    assert_eq!(
        (&sent["Ok"]["Sent"]["id"], &sent["Ok"]["Sent"]["from"]),
        (&json!(id), &json!("7WRKR3")),
        "it is said as the session its hold presents: {sent}"
    );
    assert_eq!(
        sent["Ok"]["Sent"]["pid"],
        json!(std::process::id()),
        "by the process the kernel names, not the id's 4242: {sent}"
    );
    let kept = machine.store.message(&id).expect("the line is kept");
    assert_eq!(
        (&kept["text"], &kept["to"], &kept["intent"], &kept["re"]),
        (
            &json!("merged"),
            &json!(["@P9R1KI"]),
            &json!("question"),
            &json!(answered)
        ),
        "as it was said: {kept}"
    );

    // Judged as the session's own message is: said once, and nothing
    // a worker's session may not say.
    let (_, again) = asked(client_with(&machine, &holdings), saying).await;
    assert!(refuses(&again, "said already"), "said twice: {again}");
    let (turned, pivots) = line("7WRKR3", "pivot");
    let (_, refused) = asked(client_with(&machine, &holdings), pivots).await;
    assert!(
        refuses(&refused, "a worker can't say a pivot"),
        "no more than its session says: {refused}"
    );
    assert!(machine.store.message(&turned).is_none(), "and none is kept");

    // Asked on the connection that holds the presence, which goes on.
    let (own, saying) = line("7WRKR3", "fyi");
    let (session, sent) = asked(session, saying).await;
    assert_eq!(sent["Ok"]["Sent"]["id"], json!(own), "after a presence");
    let (_, tidies) = asked(session, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");
}

// The hold proves which session a process may say as, and a name
// proves nothing: a line under a name the hold's session doesn't
// answer to is refused, be it another session's here or nobody's.
#[tokio::test]
async fn a_line_from_a_hold_under_another_name_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let _session = present(&machine, &holdings, "01c3").await;
    for another in ["OTHER1", "N0B0DY"] {
        let (id, saying) = line(another, "fyi");
        let (_, refused) = asked(client_with(&machine, &holdings), saying).await;
        assert!(
            refuses(
                &refused,
                &format!("{another} isn't a name of 01c3, present here")
            ),
            "said as {another}: {refused}"
        );
        assert!(machine.store.message(&id).is_none(), "and none is kept");
    }
}

// A process below no hold's program is no session's, whatever name
// its line bears and whoever is present.
#[tokio::test]
async fn a_process_in_no_hold_says_no_line_as_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), None, None);
    let holdings = Holdings::default();
    let _session = present(&machine, &holdings, "01c3").await;
    let (id, saying) = line("7WRKR3", "fyi");
    let (_, refused) = asked(client_with(&machine, &holdings), saying).await;
    assert!(
        refuses(&refused, "this process runs in no hold here"),
        "below no hold: {refused}"
    );
    assert!(machine.store.message(&id).is_none(), "and none is kept");
}

// Which hold a process runs in is asked as each connection of a
// worker's session opens, on the node's one thread, and the
// process's forebears are what tell it. Read anew for each hold
// kept, they are read as often as the machine holds sessions for
// one ask; read once, they tell of every hold. A `ps` that stands
// in for the machine's notes each time it is asked.
#[test]
fn the_hold_a_process_runs_in_is_found_by_one_reading_of_its_forebears() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = super::worker_within(dir.path(), None).held;
    let root = dir.path().join("root");
    fs::create_dir_all(root.join("bin")).expect("its tools' folder");
    let noted = root.join("noted");
    let asker = crate::stand_in::pid(70);
    let program = super::P4343;
    crate::stand_in::program(
        &root.join("bin/ps"),
        &format!(
            "#!/bin/sh\necho asked >> '{}'\necho '{asker} {program} pi'\n\
             echo '{program} 1 holder'\n",
            noted.display()
        ),
    );

    let found = super::super::own::hold_of(&held, asker, &Processes::Listed(root));

    assert_eq!(
        found.as_deref(),
        Ok("b0b0d1ce"),
        "the process runs below the program of the second hold of two, and in no other"
    );
    let readings = fs::read_to_string(&noted).map_or(0, |noted| noted.lines().count());
    assert_eq!(
        readings, 1,
        "its forebears were read {readings} times to tell which of two holds it runs in"
    );
}

// A hold whose session isn't present has nobody to say as: the
// listing's word of who runs there is a presence kept from before,
// which no living connection answers for.
#[tokio::test]
async fn a_hold_no_session_is_present_in_says_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let (id, saying) = line("4UHC5Q", "fyi");
    let (_, refused) = asked(client_with(&machine, &Holdings::default()), saying).await;
    assert_eq!(
        refused,
        json!({"Err": "skiff holds no session present in 5e551011, so a line from a \
                       process in it is nobody's: say it once that hold's session is present"}),
        "nobody present there"
    );
    assert!(machine.store.message(&id).is_none(), "and none is kept");
}
